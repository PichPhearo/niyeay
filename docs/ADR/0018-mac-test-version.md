# ADR 18: A first test version for the Mac

Status: accepted, as a test version

## Context

Niyeay was made for Windows. The engine and the pages work everywhere, but putting text into other programs, the floating window, starting with the computer and voice typing use Windows directly. Two people with an Apple chip can test.

## Decision

- The test version does everything except updates. A copy that is not signed by Apple would need its permissions again after each one. The page "About" links to the releases instead.
- `external_window/macos.rs` has the same functions as the Windows file. A program counts as one window, because macOS brings whole programs to the front.
- A click on the icon brings Niyeay to the front on a Mac. So `mac.rs` remembers each program that the user goes to, before the click. Only programs in the Dock count, because the questions of macOS also come to the front.
- Niyeay inserts with Cmd+V, and presses and lets go of Command itself. Without that, macOS thought that Command was still held. The user has to allow that in the system settings under "Accessibility". The guide and the page "General" explain it.
- Cmd+Enter inserts, because Control with Enter opens a menu on newer Macs. The other shortcuts are the same keys, with their Mac names. `system.ts` changes the names in all texts.
- The window is only as large as the icon while the box is closed, because `click_area.rs` cannot let clicks through on a Mac.
- The floating window becomes a panel (`float_everywhere`). macOS shows only a panel over a program in full screen, and Tauri cannot make one.
- Converting selected text presses Cmd+C and Cmd+V, like on Windows. `mac_clipboard.rs` keeps what was on the clipboard, up to 64 MB, and puts it back. It marks its own text as temporary, so that programs with a clipboard history leave it out.
- A file in `~/Library/LaunchAgents` starts Niyeay with the Mac. The user also sees it in the system settings under "Login Items". It is not offered while the app runs from the "Downloads" folder, because macOS then runs it from a place that changes.
- Voice typing uses the same model and the same service. The makers of Python have no small copy for the Mac, so Niyeay downloads the one of python-build-standalone, which `uv` also uses. `parts.rs` names one exact version of each file.
- macOS asks the user before Niyeay may use the microphone. Without that permission a Mac records silence, so `permission.rs` asks before each recording.
- The feature `macos-private-api` of Tauri makes the window see-through. Apple does not allow it in the App Store.
- GitHub makes the app (`mac-app.yml`) without secrets. Then `scripts/try_mac.sh` types with it in TextEdit there and takes pictures.

## Consequences

- The app is not signed by Apple. macOS warns before the first start, and the user has to allow it in "Privacy & Security".
- After each new test version the user probably has to allow "Accessibility" and the microphone again, because the signature changes. The list of macOS then still shows Niyeay as turned on. So the button "Open the system settings" removes the old entry first, with `tccutil`.
- A version without warnings needs an Apple Developer account.
- Macs with an Intel chip are not covered. macOS 13.3 is the oldest version, because the pages need its web view. Voice typing needs macOS 14, because ONNX Runtime does.
