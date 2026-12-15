use super::*;
use std::path::PathBuf;
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::{Graphics::Dwm::*, Storage::FileSystem::MoveFileW, System::Power::*};
const PAGES: [(&str, &str, &str, &str, &str); 9] = [
    (
        "Home",
        "Choose a tool from the sidebar or open a shortcut below.",
        "App launcher",
        "Window layouts",
        "Batch rename",
    ),
    (
        "Window layouts",
        "Choose a split, then focus the target window and use your snap shortcuts.",
        "50 / 50",
        "60 / 40",
        "70 / 30",
    ),
    (
        "Batch rename",
        "Paste a folder path, then a prefix. Preview all files before applying.",
        "Preview",
        "Apply preview",
        "Undo last batch",
    ),
    (
        "Color picker",
        "Start sampling, move the pointer onto a pixel, then wait three seconds.",
        "Pick in 3 seconds",
        "Copy HEX",
        "Copy RGB",
    ),
    (
        "Clipboard",
        "Text only. History is off by default. Enable only when copying non-sensitive text.",
        "Enable history",
        "Copy selected",
        "Clear history",
    ),
    (
        "Text tools",
        "Paste text below. Select the result and press Ctrl+C to copy.",
        "UPPERCASE",
        "lowercase",
        "Remove duplicates",
    ),
    (
        "File overview",
        "Paste a folder path to inspect the largest files directly inside it.",
        "Scan folder",
        "",
        "",
    ),
    (
        "Stay awake",
        "Keep Windows awake during a presentation. Exiting restores normal behavior.",
        "Keep awake",
        "Keep screen on",
        "Restore defaults",
    ),
    (
        "Shortcuts",
        "One shortcut per line. Save and restart to use the new bindings.",
        "Save for restart",
        "Load defaults",
        "",
    ),
];
unsafe fn label(h: HWND, s: &str) {
    SetWindowTextW(h, wide(s).as_ptr());
}
unsafe fn read(h: HWND) -> String {
    let mut b = vec![0; GetWindowTextLengthW(h) as usize + 1];
    let n = GetWindowTextW(h, b.as_mut_ptr(), b.len() as i32);
    String::from_utf16_lossy(&b[..n as usize])
}
unsafe fn copy_text(e: HWND, s: &str) {
    if !s.is_empty() {
        label(e, s);
        SendMessageW(e, 0xb1, 0, -1);
        SendMessageW(e, WM_COPY, 0, 0);
        label(e, "");
    }
}
type Plan = Vec<(PathBuf, PathBuf)>;
fn folder(path: &str) -> Result<Vec<PathBuf>, String> {
    let dir = Path::new(path.trim().trim_matches('"'));
    if !dir.is_absolute() {
        return Err("Enter a full folder path.".into());
    }
    let mut files = vec![];
    for item in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        if item.file_type().map_err(|e| e.to_string())?.is_file() {
            files.push(item.path())
        }
    }
    files.sort();
    Ok(files)
}
fn plan(path: &str, prefix: &str) -> Result<Plan, String> {
    if prefix.trim().is_empty()
        || prefix.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*'])
        || prefix.chars().any(char::is_control)
    {
        return Err("Use a valid, nonempty filename prefix.".into());
    }
    let mut p = vec![];
    for src in folder(path)? {
        let name = src
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or("Unsupported filename")?;
        let dest = src.with_file_name(format!("{prefix}{name}"));
        if dest.try_exists().map_err(|e| e.to_string())? {
            return Err(format!("Already exists: {}", dest.display()));
        }
        p.push((src, dest))
    }
    Ok(p)
}
fn describe(p: &Plan) -> String {
    format!(
        "{} files\r\n\r\n{}",
        p.len(),
        p.iter()
            .map(|(a, b)| format!(
                "{}   ->   {}",
                a.file_name().unwrap().to_string_lossy(),
                b.file_name().unwrap().to_string_lossy()
            ))
            .collect::<Vec<_>>()
            .join("\r\n")
    )
}
fn apply(p: &Plan) -> (Plan, String) {
    let mut undo = vec![];
    for (a, b) in p {
        let z = |v: &PathBuf| v.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>();
        if !a.is_file() || unsafe { MoveFileW(z(a).as_ptr(), z(b).as_ptr()) } == 0 {
            return (
                undo,
                format!(
                    "Stopped at {}. Check permissions and name conflicts.",
                    a.display()
                ),
            );
        }
        undo.push((b.clone(), a.clone()))
    }
    (undo, format!("Renamed {} files.", p.len()))
}
fn unique(s: &str) -> String {
    let mut seen = std::collections::HashSet::new();
    s.lines()
        .filter(|v| seen.insert(*v))
        .collect::<Vec<_>>()
        .join("\r\n")
}
pub struct Desk {
    pub h: HWND,
    pub ratio: i32,
    page: usize,
    title: HWND,
    hint: HWND,
    input: HWND,
    prefix: HWND,
    out: HWND,
    actions: Vec<HWND>,
    nav: Vec<HWND>,
    scratch: HWND,
    list: HWND,
    history: Vec<String>,
    enabled: bool,
    preview: Plan,
    undo: Plan,
    hex: String,
    rgb: String,
    settings: String,
    awake: String,
    values: [String; 9],
    results: [String; 9],
}
impl Desk {
    pub unsafe fn new(class: *const u16, instance: HINSTANCE, settings: &str) -> Self {
        let h = CreateWindowExW(
            0,
            class,
            wide(TITLE).as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            980,
            635,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        let dark = 1i32;
        DwmSetWindowAttribute(h, 20, (&dark as *const i32).cast(), 4);
        let font = |size: i32, weight| {
            CreateFontW(
                -size,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                wide("Segoe UI").as_ptr(),
            )
        };
        let regular = font(16, 400);
        let bold = font(17, 600);
        let large = font(28, 600);
        let make = |kind: &str, s: &str, id: usize, x, y, w, height, style, f| {
            let c = CreateWindowExW(
                0,
                wide(kind).as_ptr(),
                wide(s).as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                x,
                y,
                w,
                height,
                h,
                id as HMENU,
                instance,
                null(),
            );
            SendMessageW(c, WM_SETFONT, f as usize, 1);
            c
        };
        let link = |s: &str, id, x, y, w| make("STATIC", s, id, x, y, w, 38, 0x301, bold);
        link("Light   /   Toolkit", 100, 12, 12, 200);
        link("Workspace", 100, 235, 12, 150);
        link("App launcher", 120, 395, 12, 160);
        link("Shortcuts", 108, 565, 12, 140);
        make("STATIC", "  TOOLBOX", 0, 22, 76, 184, 28, 0, regular);
        let nav = PAGES
            .iter()
            .enumerate()
            .map(|(i, p)| link(p.0, 100 + i, 14, 110 + i as i32 * 48, 198))
            .collect();
        let title = make("STATIC", "", 0, 245, 78, 690, 46, 0, large);
        let hint = make("STATIC", "", 0, 245, 128, 690, 48, 0, regular);
        let actions = (0..3)
            .map(|i| link("", 130 + i, 245 + i as i32 * 234, 182, 218))
            .collect();
        let multi = (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32 | WS_VSCROLL | WS_BORDER;
        let input = make("EDIT", "", 0, 245, 240, 686, 105, multi, regular);
        let prefix = make(
            "EDIT",
            "new_",
            0,
            245,
            284,
            686,
            30,
            WS_BORDER | ES_AUTOHSCROLL as u32,
            regular,
        );
        let out = make(
            "EDIT",
            "",
            0,
            245,
            240,
            686,
            300,
            multi | ES_READONLY as u32,
            regular,
        );
        let list = make(
            "LISTBOX",
            "",
            0,
            245,
            240,
            686,
            300,
            WS_VSCROLL | WS_BORDER,
            regular,
        );
        let scratch = make("EDIT", "", 0, 0, 0, 1, 1, multi, regular);
        ShowWindow(scratch, SW_HIDE);
        make("STATIC","  LIGHT   /   0.2       Local workspace                                      Esc  Hide       Close  Quit",0,22,555,910,30,0x200,regular);
        let mut d = Self {
            h,
            ratio: 50,
            page: 0,
            title,
            hint,
            input,
            prefix,
            out,
            actions,
            nav,
            scratch,
            list,
            history: vec![],
            enabled: false,
            preview: vec![],
            undo: vec![],
            hex: String::new(),
            rgb: String::new(),
            settings: settings.to_string(),
            awake: "Normal power settings".into(),
            values: Default::default(),
            results: Default::default(),
        };
        d.values[8] = settings.lines().collect::<Vec<_>>().join("\r\n");
        d.show(0);
        ShowWindow(h, SW_SHOW);
        d
    }
    unsafe fn show(&mut self, i: usize) {
        self.values[self.page] = read(self.input);
        self.page = i;
        let p = PAGES[i];
        label(self.title, p.0);
        label(self.hint, p.1);
        for (j, &c) in self.nav.iter().enumerate() {
            label(
                c,
                &format!("{}{}", if i == j { ">   " } else { "" }, PAGES[j].0),
            )
        }
        for (j, &c) in self.actions.iter().enumerate() {
            let s = [p.2, p.3, p.4][j];
            label(c, s);
            ShowWindow(c, if s.is_empty() { SW_HIDE } else { SW_SHOW });
        }
        if self.enabled && i == 4 {
            label(self.actions[0], "Pause history")
        }
        let vis = |c, b| {
            ShowWindow(c, if b { SW_SHOW } else { SW_HIDE });
        };
        vis(self.input, matches!(i, 2 | 5 | 6 | 8));
        vis(self.prefix, i == 2);
        vis(self.list, i == 4);
        vis(self.out, i != 4);
        label(self.input, &self.values[i]);
        MoveWindow(
            self.input,
            245,
            240,
            686,
            if i == 2 || i == 6 { 32 } else { 110 },
            1,
        );
        let y = match i {
            2 => 330,
            5 | 8 => 365,
            6 => 290,
            _ => 240,
        };
        MoveWindow(self.out, 245, y, 686, 540 - y, 1);
        let k = self.settings.lines().collect::<Vec<_>>();
        self.results[0]=format!("\r\n  WORKSPACE\r\n\r\n  {}     Open app search\r\n  {}     Pin or unpin the active window\r\n  {}  /  {}     Snap left or right\r\n\r\n  SESSION\r\n\r\n  Window split     {} / {}\r\n  Clipboard history     {}\r\n  Power     {}",k[0],k[1],k[2],k[3],self.ratio,100-self.ratio,if self.enabled{"On"}else{"Off"},self.awake);
        self.results[1]=format!("Active split   {} / {}\r\n\r\n{}     Left zone\r\n{}     Right zone\r\n{}     Always on top",self.ratio,100-self.ratio,k[2],k[3],k[1]);
        self.results[7] = self.awake.clone();
        if self.results[8].is_empty() {
            self.results[8] =
                "Order: launcher, pin, left, right. Use Ctrl, Alt, Win or Shift plus a key.".into()
        }
        label(self.out, &self.results[i]);
    }
    pub unsafe fn event(&mut self, m: &MSG, launcher: HWND, edit: HWND) -> bool {
        if m.hwnd != self.h {
            return false;
        }
        if m.message == WM_TIMER && m.wParam == 42 {
            KillTimer(self.h, 42);
            let mut pt = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            let dc = GetDC(null_mut());
            let c = GetPixel(dc, pt.x, pt.y);
            ReleaseDC(null_mut(), dc);
            if c == u32::MAX {
                alert("Unable to sample this pixel.");
                return true;
            }
            let (r, g, b) = (c & 255, (c >> 8) & 255, (c >> 16) & 255);
            self.hex = format!("#{r:02X}{g:02X}{b:02X}");
            self.rgb = format!("rgb({r}, {g}, {b})");
            self.results[3] = format!("{}\r\n\r\n{}", self.hex, self.rgb);
            self.show(3);
            ShowWindow(self.h, SW_RESTORE);
            return true;
        }
        if m.message == WM_CLIPBOARDUPDATE && self.enabled {
            label(self.scratch, "");
            SendMessageW(self.scratch, WM_PASTE, 0, 0);
            let s = read(self.scratch);
            label(self.scratch, "");
            if !s.is_empty() {
                self.history.retain(|v| v != &s);
                self.history.insert(0, s);
                self.history.truncate(20);
                SendMessageW(self.list, LB_RESETCONTENT, 0, 0);
                for v in &self.history {
                    SendMessageW(
                        self.list,
                        LB_ADDSTRING,
                        0,
                        wide(&v.replace(['\r', '\n'], " ")).as_ptr() as isize,
                    );
                }
                SendMessageW(self.list, LB_SETCURSEL, 0, 0);
            }
            return true;
        }
        if m.message != WM_APP + 1 {
            return false;
        }
        match m.wParam {
            100..=108 => self.show(m.wParam - 100),
            120 => {
                ShowWindow(launcher, SW_RESTORE);
                SetForegroundWindow(launcher);
                SetFocus(edit);
            }
            130..=132 => {
                let j = m.wParam - 130;
                let i = self.page;
                let s = read(self.input);
                match i {
                    0 => {
                        PostMessageW(self.h, WM_APP + 1, [120, 101, 102][j], 0);
                    }
                    1 => {
                        self.ratio = 50 + 10 * j as i32;
                        self.show(1)
                    }
                    2 => {
                        let p = plan(&s, &read(self.prefix));
                        if j == 0 {
                            self.preview.clear();
                            self.results[i] = match p {
                                Ok(v) => {
                                    self.preview = v;
                                    describe(&self.preview)
                                }
                                Err(e) => e,
                            }
                        } else if j == 1 {
                            if self.preview.is_empty() || p.as_ref().ok() != Some(&self.preview) {
                                alert("Preview the current folder and prefix first.")
                            } else if MessageBoxW(
                                self.h,
                                wide(&format!(
                                    "Rename {} files? This replaces the previous undo list.",
                                    self.preview.len()
                                ))
                                .as_ptr(),
                                wide(TITLE).as_ptr(),
                                MB_YESNO | MB_DEFBUTTON2,
                            ) == IDYES
                            {
                                (self.undo, self.results[i]) = apply(&self.preview);
                                self.preview.clear();
                            }
                        } else if !self.undo.is_empty()
                            && MessageBoxW(
                                self.h,
                                wide("Restore the names from the last batch?").as_ptr(),
                                wide(TITLE).as_ptr(),
                                MB_YESNO | MB_DEFBUTTON2,
                            ) == IDYES
                        {
                            let (done, msg) = apply(&self.undo);
                            self.undo.drain(..done.len());
                            self.results[i] = msg;
                            self.preview.clear();
                        } else if self.undo.is_empty() {
                            self.results[i] = "No batch to undo.".into()
                        }
                    }
                    3 => match j {
                        0 => {
                            if SetTimer(self.h, 42, 3000, None) != 0 {
                                ShowWindow(self.h, SW_HIDE);
                            }
                        }
                        1 => copy_text(self.scratch, &self.hex),
                        _ => copy_text(self.scratch, &self.rgb),
                    },
                    4 => match j {
                        0 => {
                            if self.enabled {
                                RemoveClipboardFormatListener(self.h);
                                self.enabled = false
                            } else {
                                self.enabled = AddClipboardFormatListener(self.h) != 0
                            }
                            self.show(4)
                        }
                        1 => {
                            if let Some(v) =
                                self.history
                                    .get(SendMessageW(self.list, LB_GETCURSEL, 0, 0) as usize)
                            {
                                copy_text(self.scratch, v)
                            }
                        }
                        _ => {
                            self.history.clear();
                            SendMessageW(self.list, LB_RESETCONTENT, 0, 0);
                        }
                    },
                    5 => {
                        self.results[i] = match j {
                            0 => s.to_uppercase(),
                            1 => s.to_lowercase(),
                            _ => unique(&s),
                        }
                    }
                    6 => {
                        self.results[i] = match folder(&s) {
                            Err(e) => e,
                            Ok(v) => {
                                let mut files: Vec<_> = v
                                    .iter()
                                    .filter_map(|p| {
                                        Some((
                                            p.metadata().ok()?.len(),
                                            p.file_name()?.to_string_lossy(),
                                        ))
                                    })
                                    .collect();
                                files.sort_by(|a, b| b.0.cmp(&a.0));
                                format!(
                                    "{} files   /   {:.2} MiB\r\n\r\n{}",
                                    files.len(),
                                    files.iter().map(|v| v.0).sum::<u64>() as f64 / 1048576.,
                                    files
                                        .iter()
                                        .take(100)
                                        .map(|(size, n)| format!(
                                            "{:.2} MiB     {n}",
                                            *size as f64 / 1048576.
                                        ))
                                        .collect::<Vec<_>>()
                                        .join("\r\n")
                                )
                            }
                        }
                    }
                    7 => {
                        if SetThreadExecutionState(
                            ES_CONTINUOUS
                                | [
                                    ES_SYSTEM_REQUIRED,
                                    ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED,
                                    0,
                                ][j],
                        ) != 0
                        {
                            self.awake = [
                                "Keeping system awake",
                                "Keeping display awake",
                                "Normal power settings",
                            ][j]
                                .into();
                            self.show(7)
                        } else {
                            alert("Power request failed")
                        }
                    }
                    8 => {
                        if j == 1 {
                            label(
                                self.input,
                                &include_str!("../shortcuts.txt")
                                    .lines()
                                    .collect::<Vec<_>>()
                                    .join("\r\n"),
                            )
                        } else {
                            let keys: std::collections::HashSet<_> =
                                s.lines().filter_map(shortcut).collect();
                            self.results[i] = if keys.len() != 4 || s.lines().count() != 4 {
                                "Enter four distinct valid shortcuts.".into()
                            } else {
                                match fs::write(
                                    env::current_exe().unwrap().with_file_name("shortcuts.txt"),
                                    s,
                                ) {
                                    Ok(_) => "Saved. Restart the toolkit to activate.".into(),
                                    Err(e) => e.to_string(),
                                }
                            }
                        }
                    }
                    _ => (),
                }
                label(self.out, &self.results[i]);
            }
            _ => (),
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines() {
        assert_eq!(unique("A\r\nB\r\nA"), "A\r\nB")
    }
    #[test]
    fn batch() {
        let root = env::temp_dir().join(format!("light-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.to_str().unwrap();
        fs::write(root.join("file.txt"), "sample").unwrap();
        assert!(plan(path, "../").is_err());
        let p = plan(path, "new_").unwrap();
        let (back, _) = apply(&p);
        assert_eq!(back.len(), 1);
        fs::write(root.join("file.txt"), "other").unwrap();
        assert!(plan(path, "new_").is_err());
        assert!(apply(&back).0.is_empty());
        fs::remove_file(root.join("file.txt")).unwrap();
        assert_eq!(apply(&back).0.len(), 1);
        assert_eq!(fs::read_to_string(root.join("file.txt")).unwrap(), "sample");
        fs::remove_file(root.join("file.txt")).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
