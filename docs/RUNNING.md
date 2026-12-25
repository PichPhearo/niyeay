# Run and stop Niyeay

This is the development way to run Niyeay on Windows. [Make a release](RELEASING.md) explains how to build the setup file.

## Commands

Run these in PowerShell.

| Command | What it does |
| --- | --- |
| `cd C:\Coding\Niyeay\apps\desktop` | Goes to the app folder. Change the path if your copy is elsewhere. |
| `npm run tauri dev` | Builds and starts Niyeay |
| `Ctrl+C` in that terminal | Stops the development command |

## Run

1. Go to the app folder.
2. Run `npm run tauri dev`.
3. Wait for the main window and the Niyeay icon. It takes longer after the Rust code changed.

Keep the terminal open while you use the app.

## Stop

Right-click the Niyeay symbol in the tray near the clock and choose **Exit**. If the terminal command does not end, press `Ctrl+C` in it.

Closing the window with X only hides Niyeay in the tray.

If it is stuck, close it by force. Unfinished text in the box is lost. Change the path if your copy is elsewhere.

```powershell
Get-Process desktop | Where-Object Path -eq 'C:\Coding\Niyeay\target\debug\desktop.exe' | Stop-Process
```

## If it does not start

- **"Port 1420 is already in use":** an old copy is still running. Quit it, and press `Ctrl+C` in its terminal.
- **Nothing new appears:** Niyeay may already be running. Look in the tray or press your shortcut, at first `Ctrl+Alt+K`.
