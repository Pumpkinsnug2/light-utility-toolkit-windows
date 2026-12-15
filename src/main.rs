#![windows_subsystem = "windows"]
use std::{
    env, fs,
    os::windows::ffi::OsStrExt,
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Input::KeyboardAndMouse::*, Shell::ShellExecuteW, WindowsAndMessaging::*},
};
mod dashboard;
const TITLE: &str = "Light Utility Toolkit Windows";
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn shortcut(s: &str) -> Option<(u32, u32)> {
    let s = s.trim().to_ascii_uppercase();
    let mut parts = s.split('+').map(str::trim);
    let key = match parts.next_back()? {
        "SPACE" => 32,
        "LEFT" => 37,
        "RIGHT" => 39,
        k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => k.as_bytes()[0] as u32,
        _ => return None,
    };
    let mut mods = 0;
    for p in parts {
        let bit = match p {
            "CTRL" => MOD_CONTROL,
            "SHIFT" => MOD_SHIFT,
            "ALT" => MOD_ALT,
            "WIN" => MOD_WIN,
            _ => return None,
        };
        if mods & bit != 0 {
            return None;
        }
        mods |= bit;
    }
    (mods != 0).then_some((mods | MOD_NOREPEAT, key))
}
fn matches(name: &str, q: &str) -> bool {
    let n = name.to_lowercase();
    q.to_lowercase().split_whitespace().all(|w| n.contains(w))
}
fn apps(dir: &Path, out: &mut Vec<(String, Vec<u16>)>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() {
                apps(&p, out)
            } else if t.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
                out.push((
                    p.file_stem().unwrap().to_string_lossy().into_owned(),
                    p.as_os_str().encode_wide().chain([0]).collect(),
                ))
            }
        }
    }
}
unsafe fn alert(s: &str) {
    MessageBoxW(
        null_mut(),
        wide(s).as_ptr(),
        wide(TITLE).as_ptr(),
        MB_ICONWARNING,
    );
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    if m == WM_COMMAND && w >> 16 == 0 && (100..=132).contains(&w) {
        PostMessageW(h, WM_APP + 1, w, 0);
        return 0;
    }
    if m == WM_CLOSE && GetWindowLongPtrW(h, GWLP_USERDATA) == 1 {
        ShowWindow(h, SW_HIDE);
        return 0;
    }
    if matches!(m, WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX) {
        let id = GetDlgCtrlID(l as HWND);
        let color = match id {
            130 => 0xf3bd70,
            100..=132 => 0x373332,
            _ => 0x242222,
        };
        SetTextColor(w as HDC, if id == 130 { 0x171513 } else { 0xf4f2f1 });
        SetBkColor(w as HDC, color);
        SetDCBrushColor(w as HDC, color);
        return GetStockObject(DC_BRUSH) as isize;
    }
    if m == WM_DESTROY {
        PostQuitMessage(0);
        return 0;
    }
    if m == WM_COMMAND && w >> 16 == LBN_DBLCLK as usize {
        PostMessageW(h, WM_KEYDOWN, 13, 0);
        return 0;
    }
    DefWindowProcW(h, m, w, l)
}
fn half(r: RECT, right: bool, ratio: i32) -> (i32, i32, i32, i32) {
    let mid = r.left + ((r.right - r.left) as i64 * ratio as i64 / 100) as i32;
    let (x, end) = if right { (mid, r.right) } else { (r.left, mid) };
    (x, r.top, end - x, r.bottom - r.top)
}
unsafe fn control(id: usize, own: HWND, ratio: i32) {
    let h = GetForegroundWindow();
    if h.is_null() || h == own || h == GetShellWindow() || h == GetDesktopWindow() {
        return;
    }
    let ok = if id == 1 {
        let pinned = GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0;
        SetWindowPos(
            h,
            if pinned { HWND_NOTOPMOST } else { HWND_TOPMOST },
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    } else {
        let mut info = std::mem::zeroed::<MONITORINFO>();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return;
        }
        let (x, y, w, height) = half(info.rcWork, id == 3, ratio);
        if IsZoomed(h) != 0 {
            ShowWindow(h, SW_RESTORE);
        }
        SetWindowPos(
            h,
            null_mut(),
            x,
            y,
            w,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
    if ok == 0 {
        alert("Windows could not change this window.")
    }
}
fn main() {
    unsafe { run() }
}
unsafe fn run() {
    SetProcessDPIAware();
    let cfg = env::current_exe().unwrap().with_file_name("shortcuts.txt");
    let data = match fs::read_to_string(cfg) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            include_str!("../shortcuts.txt").into()
        }
        Err(_) => return alert("Cannot read shortcuts.txt"),
    };
    let keys: Vec<_> = data.trim_start_matches('\u{feff}').lines().collect();
    if keys.len() != 4 {
        return alert("Expected four lines in shortcuts.txt");
    }
    let instance = GetModuleHandleW(null());
    let class = wide("LightToolkitLauncher");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: instance,
        lpszClassName: class.as_ptr(),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hbrBackground: CreateSolidBrush(0x1c1b1a),
        ..std::mem::zeroed()
    };
    if RegisterClassW(&wc) == 0 {
        return alert("Cannot register launcher");
    }
    let h = CreateWindowExW(
        0,
        class.as_ptr(),
        wide(TITLE).as_ptr(),
        WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        550,
        390,
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if h.is_null() {
        return alert("Cannot create launcher");
    }
    for (i, k) in keys.iter().enumerate() {
        let Some((mods, key)) = shortcut(k) else {
            return alert(&format!("Invalid shortcut on line {}", i + 1));
        };
        if RegisterHotKey(h, i as i32 + 10, mods, key) == 0 {
            return alert(&format!(
                "{k} is unavailable. Close another instance or edit shortcuts.txt."
            ));
        }
    }
    let child = |kind: &str, label: &str, y, height, style| {
        let c = CreateWindowExW(
            0,
            wide(kind).as_ptr(),
            wide(label).as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            18,
            y,
            496,
            height,
            h,
            null_mut(),
            instance,
            null(),
        );
        SendMessageW(c, WM_SETFONT, GetStockObject(DEFAULT_GUI_FONT) as usize, 1);
        c
    };
    child(
        "STATIC",
        &format!("SEARCH APPS     /     {} to toggle launcher", keys[0]),
        16,
        20,
        0,
    );
    let edit = child("EDIT", "", 40, 28, WS_BORDER | ES_AUTOHSCROLL as u32);
    let list = child(
        "LISTBOX",
        "",
        80,
        220,
        WS_BORDER | WS_VSCROLL | LBS_NOTIFY as u32,
    );
    child(
        "STATIC",
        "Up / Down   Select       Enter   Open       Esc   Hide       Close window   Quit",
        315,
        24,
        0,
    );
    if edit.is_null() || list.is_null() {
        return alert("Cannot create search controls");
    }
    let mut items = vec![];
    for (name, file) in [
        ("Calculator", "calc.exe"),
        ("Notepad", "notepad.exe"),
        ("File Explorer", "explorer.exe"),
        ("Settings", "ms-settings:"),
        ("Paint", "mspaint.exe"),
    ] {
        items.push((name.to_string(), wide(file)))
    }
    for root in ["APPDATA", "ProgramData"] {
        if let Some(p) = env::var_os(root) {
            apps(
                &Path::new(&p).join(r"Microsoft\Windows\Start Menu\Programs"),
                &mut items,
            )
        }
    }
    items.sort_by_key(|i| i.0.to_lowercase());
    items.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));
    let mut found = vec![];
    let mut prev = None;
    let mut msg = std::mem::zeroed::<MSG>();
    SetWindowLongPtrW(h, GWLP_USERDATA, 1);
    let mut desk = dashboard::Desk::new(class.as_ptr(), instance, &data);
    loop {
        let mut buf = [0; 512];
        let n = GetWindowTextW(edit, buf.as_mut_ptr(), 512);
        let q = String::from_utf16_lossy(&buf[..n as usize]);
        if prev.as_ref() != Some(&q) {
            found.clear();
            SendMessageW(list, LB_RESETCONTENT, 0, 0);
            for (i, (name, _)) in items.iter().enumerate() {
                if matches(name, &q) {
                    SendMessageW(list, LB_ADDSTRING, 0, wide(name).as_ptr() as isize);
                    found.push(i);
                }
            }
            SendMessageW(list, LB_SETCURSEL, 0, 0);
            prev = Some(q);
        }
        if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
            break;
        }
        if desk.event(&msg, h, edit) {
            continue;
        }
        if msg.message == WM_KEYDOWN && (msg.hwnd == desk.h || IsChild(desk.h, msg.hwnd) != 0) {
            if msg.wParam == 27 {
                ShowWindow(desk.h, SW_MINIMIZE);
            } else {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            continue;
        }
        if msg.message == WM_HOTKEY {
            let id = msg.wParam - 10;
            if id != 0 {
                control(id, h, desk.ratio)
            } else if GetForegroundWindow() == h && IsIconic(h) == 0 {
                ShowWindow(h, SW_HIDE);
            } else {
                ShowWindow(h, SW_RESTORE);
                SetForegroundWindow(h);
                SetFocus(edit);
                SendMessageW(edit, 0x00B1, 0, -1);
            }
            continue;
        }
        if msg.message == WM_KEYDOWN {
            let sel = SendMessageW(list, LB_GETCURSEL, 0, 0);
            match msg.wParam {
                27 => {
                    ShowWindow(h, SW_HIDE);
                    continue;
                }
                38 | 40 => {
                    let next = sel + if msg.wParam == 38 { -1 } else { 1 };
                    if next >= 0 && next < found.len() as isize {
                        SendMessageW(list, LB_SETCURSEL, next as usize, 0);
                    }
                    continue;
                }
                13 => {
                    if let Some(&i) = found.get(sel as usize) {
                        if ShellExecuteW(
                            h,
                            null(),
                            items[i].1.as_ptr(),
                            null(),
                            null(),
                            SW_SHOWNORMAL,
                        ) as usize
                            <= 32
                        {
                            alert("Could not open this app.")
                        } else {
                            ShowWindow(h, SW_HIDE);
                        }
                    }
                    continue;
                }
                _ => (),
            }
        }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
        if msg.message == WM_LBUTTONUP && msg.hwnd == list {
            SetFocus(edit);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys() {
        assert_eq!(
            shortcut("alt + Ctrl + k"),
            Some((MOD_ALT | MOD_CONTROL | MOD_NOREPEAT, 75))
        );
        for s in ["K", "Ctrl+Ctrl+A", "Alt+", "foo+K"] {
            assert!(shortcut(s).is_none())
        }
    }
    #[test]
    fn search() {
        assert!(matches("File Explorer", "EXP fi"));
        assert!(!matches("Paint", "paint x"))
    }
    #[test]
    fn split() {
        let r = RECT {
            left: -901,
            right: 0,
            top: 10,
            bottom: 800,
        };
        assert_eq!(half(r, false, 50), (-901, 10, 450, 790));
        assert_eq!(half(r, true, 50), (-451, 10, 451, 790));
    }
}
