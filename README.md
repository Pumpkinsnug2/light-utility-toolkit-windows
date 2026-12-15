# Light Utility Toolkit Windows

Version 0.2 is a native Rust and Win32 desktop toolkit for x64 Windows. Open light-utility-toolkit-windows.exe to start the dark dashboard. No installer, startup entry or service is required. Run one copy at a time.

## Using the dashboard

Select a tool in the left sidebar. Workspace returns to Home. Escape minimizes the dashboard. Closing the dashboard exits the toolkit and ends temporary power requests.

| Tool | How to use it |
| --- | --- |
| Window layouts | Choose 50/50, 60/40 or 70/30. Focus the target app and use the left or right shortcut. The larger zone is on the left. |
| Batch rename | Paste an absolute folder path into the first box and a filename prefix into the second. Preview, review all names and confirm Apply. It affects all regular files directly in that folder. |
| Color picker | Click Pick, then hover over the desired pixel for three seconds. Copy the HEX or RGB result when the window returns. |
| Clipboard | Enable history to record up to 20 distinct text entries in memory. Select one and click Copy selected. Pause stops collection. Clear removes app history. |
| Text tools | Paste text and convert case or remove duplicate lines, keeping the first occurrence. Select output to copy it. |
| File overview | Enter a full folder path and scan for totals and the 100 largest direct files. Nested folders are excluded. |
| Stay awake | Keep the system or display awake for the current session. Restore defaults to release the request. |
| Shortcuts | Edit the four bindings, save and restart. |
| App launcher | Click the top tab, type words from an app name, then use the arrows and Enter or double-click. Escape or X hides the launcher. |

## Default global shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+Alt+Space | Show or hide app search |
| Ctrl+Alt+T | Toggle always-on-top for the active window |
| Ctrl+Alt+Left | Snap to the left zone |
| Ctrl+Alt+Right | Snap to the right zone |

The shortcuts.txt file beside the executable uses the table order. Use one or more of Ctrl, Alt, Shift and Win with one letter, digit, Space, Left or Right joined with + signs. Missing file uses compiled defaults. An occupied or invalid shortcut stops startup with a warning. Edit the file manually to recover.

## Limits and privacy

- Clipboard history starts off. Pause before copying sensitive material. Long text may be truncated. Clearing toolkit history leaves the system clipboard and Windows clipboard history alone. Exit discards the session.
- Rename never replaces an existing destination. A batch can stop partway through. Undo tracks the latest batch in memory by path only. Use it before moving, replacing or editing files. Test on copies first.
- Layouts reset on restart. Pinning and window placement can persist after exit. Toggle again to unpin. Elevated or fixed-size windows may reject changes. Display scaling and borders can affect placement.
- Search scans user and shared Start Menu shortcuts at startup plus five built-ins. Duplicate names collapse. Some Store apps may be missing.
- The dashboard is fixed size. Large directories can temporarily block it during a scan.

## Build and test

Use recent stable Rust on Windows with a compatible linker. Run from the project directory

    cargo test --locked
    cargo build --release --locked

Find the executable under target/release. Copy shortcuts.txt alongside it for customization. Tests cover binding parsing, search, monitor geometry, line deduplication and temporary-file rename, conflict prevention and undo.

## Roadmap

- Batch rename with find-and-replace, numbering and selective file picking.
- Clipboard tools with per-app exclusions and optional timed clearing.
- Custom window zones, resizable panels and improved keyboard navigation.

## Releases and feedback

[Download the Windows x64 ZIP](https://github.com/Pumpkinsnug2/light-utility-toolkit-windows/releases/latest) from Assets. Extract it before launching. The current binary is unsigned.

[Share a workflow or report a bug](https://github.com/Pumpkinsnug2/light-utility-toolkit-windows/issues/new/choose). Please use sample data. Reports are public. For fixes, link the issue in your pull request and describe the test that verifies it.

## Maintenance record

- 0.2.0 introduced the dashboard, configurable split ratios, file and text utilities, clipboard history, color sampling and power controls. Five unit tests passed. Desktop testing covered the dashboard layout.
- 0.1.0 provided the initial app search and foreground window controls.

## License

[MIT](LICENSE)
