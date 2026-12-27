# Platform status

"Tested" means the workflow was carried out in the built app, partly by scripts that click and drag in its window. "CI" means the code compiles there and the automated tests pass on a GitHub runner, without anyone opening the app.

| | macOS 27.2, Apple M1 | macOS, Intel | Windows x64 | Linux x64 |
| --- | --- | --- | --- | --- |
| Core, OCR, CLI | Tested | Not tried | CI | CI |
| Desktop app | Tested | Not tried | CI, never opened | CI, never opened |
| Paste, review, draw and resize masks, copy | Tested | | | |
| Drag and drop | The drop handler works with a simulated drop. A real drag from Finder is not tested | | | |
| Open and save dialogs | Written, not tested by hand | | | |
| Private capture | Works when the app is started from a terminal. The shortcut and the permission prompt of an installed app are not tested | | Not implemented | Not implemented |
| Folder watching | Tested | | | |
| Clipboard watching, automatic copy | Tested | | | No change counter, so it is off |
| Tray menu, start at login | Written, not tested by hand | | | |
| Signed installer | No | No | No | No |

The CI workflow runs the lints, the unit tests and the held-out accuracy set on macOS (Apple silicon), Windows and Ubuntu 24.04. It does not open a window, take a screenshot or build installers. An empty cell means nobody has tried it.

## macOS

- Private capture uses the system's own selection tool and needs **Screen & System Audio Recording** in System Settings, Privacy & Security. Restart SnipCensor after allowing it.
- An unsigned build that you compile again counts as a new app, so macOS may ask for the permission again.

## Windows and Linux

- `apps/desktop` needs the usual [Tauri prerequisites](https://tauri.app/start/prerequisites/).
- Private capture is hidden there. Take the screenshot with the system's tool, then paste or open it.
- Wayland and X11 offer no reliable clipboard change counter. Without one SnipCensor could overwrite something you copied later, so clipboard watching stays off.

## Before a public binary release

- Apple Developer ID certificate, notarisation, and the matching secrets in the release workflow
- A code signing certificate for Windows
- A run through the table above on each system
