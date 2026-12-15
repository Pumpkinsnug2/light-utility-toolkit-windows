# Light Utility Toolkit Windows

A small native Win32 launcher and window manager in Rust. Run light-utility-toolkit-windows.exe manually on x64 Windows. No installer, startup entry or background service is required.

Type any parts of an app name in any order. Use Up and Down to select, then Enter or double-click to open. Escape hides the launcher while keeping shortcuts active. Reopen it and click X to quit.

| Default shortcut | Action |
| --- | --- |
| Ctrl+Alt+Space | Show or hide the launcher |
| Ctrl+Alt+T | Toggle always-on-top for the active window |
| Ctrl+Alt+Left | Move the active window to the left half of its monitor |
| Ctrl+Alt+Right | Move it to the right half |

Focus the target app before using window shortcuts. Pinning and placement can persist after exit. Toggle again to unpin.

## Configure

Edit shortcuts.txt beside the executable and restart. Use four lines in table order. Combine one or more of Ctrl, Alt, Shift and Win with one letter, digit, Space, Left or Right using + signs. For example, Ctrl+Shift+K. Missing file uses compiled defaults. An invalid or occupied combination stops startup with a warning. Run only one copy.

## Build and test

Use a recent stable Rust toolchain for Windows with a compatible linker. From the project directory run

    cargo test --locked
    cargo build --release --locked

The executable normally appears under target/release. Copy shortcuts.txt beside it for customization. Unit tests cover shortcut parsing, word matching and monitor geometry. To check desktop behavior, open Notepad from search, snap it both ways and toggle pinning twice while switching between windows.

## Limits

Search scans user and shared Start Menu .lnk files once at launch and adds five built-ins. Duplicate names collapse to one result. Store-only apps without shortcuts can be missing. Elevated, fixed-size or full-screen windows may reject changes. Half-screen placement uses the monitor work area without Windows Snap groups. Mixed display scaling and window borders may affect alignment.

## Roadmap

- Batch rename with a before-and-after preview, conflict checks and undo.
- Clipboard tools with opt-in local history, plain-text paste and clear controls.
- Shortcut editor and per-monitor scaling improvements.
