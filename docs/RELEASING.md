# Make a release

This builds the setup file for Windows on x86-64. GitHub makes the app for the Mac.

## Build

1. Set the new version in `apps/desktop/src-tauri/tauri.conf.json`. Use the same one in `apps/desktop/package.json` and `apps/desktop/src-tauri/Cargo.toml`.
2. Run the tests.

   ```powershell
   cargo test --workspace
   npm --prefix apps/desktop test
   ```

3. Check that the licenses of all libraries are listed. If not, run the script without `--check` and look at what changed.

   ```powershell
   python scripts/list_libraries.py --check
   ```

4. Build and sign the setup file. PowerShell asks for the password of the key, so that it is not saved in the history.

   ```powershell
   $env:TAURI_SIGNING_PRIVATE_KEY = "$HOME\.tauri\niyeay.key"
   $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = [Net.NetworkCredential]::new("", (Read-Host "Password of the key" -AsSecureString)).Password
   npm --prefix apps/desktop run tauri build -- --config src-tauri/tauri.release.json
   ```

   Without the key, leave out `--config src-tauri/tauri.release.json`. The setup file then works, but installed copies cannot update to it.

5. Write `latest.json`, which tells installed copies about the new version.

   ```powershell
   python scripts/update_info.py
   ```

Everything is written to `target/release/bundle/nsis`. The first build downloads NSIS, which makes the setup file, from the Tauri project.

## The Mac app

It is made without a Mac, by the workflow "Mac app" on GitHub. Use the same commit as for the setup file.

1. Start it, and also the check that runs all tests on a Mac. A push to the branch `mac` starts the first one by itself.

   ```powershell
   gh workflow run mac-app.yml
   gh workflow run mac.yml
   ```

2. When both are done, download the file `Niyeay_…_mac-arm64.zip`. Its SHA-256 value is in the log of the step "Check and pack the app".

   ```powershell
   gh run download --name Niyeay-Mac
   ```

The app is not signed by Apple, and installed copies do not update. `latest.json` only knows Windows. See [ADR 18](ADR/0018-mac-test-version.md).

## Publish

1. Make a release on GitHub with the tag `v` and the version, such as `v0.2.0`.
2. Upload the setup file, `latest.json` and the Mac app. Build and sign again if you change the setup file, because the signature belongs to exactly one file.
3. Do not mark it as a pre-release. Installed copies look at the latest release, and GitHub leaves out drafts and pre-releases.

Installed copies find the new version within a day. The version must be higher than the one before.

## The signing key

Installed copies only accept an update that was signed with the private key of Niyeay. The public key is `pubkey` in `tauri.conf.json`. This signature is not the certificate that Windows asks for.

- Keep the private key and its password out of the repository, and keep a copy of both in a safe place.
- If the private key is lost, installed copies can never update again. Users then have to install the next version by hand.
- If somebody else gets it, they could sign a harmful update. They would also need to upload it to the releases.

A copy without `pubkey` does not look for updates.

## What the setup file does

- It installs Niyeay only for the current user, so it needs no administrator password.
- It adds Niyeay to the Start menu and to the installed apps of Windows.
- It contains the word list. Voice typing is not included. The user can add it on the page "Voice".
- Niyeay needs WebView2 from Microsoft. Windows 11 has it. If it is missing, the setup file downloads it.
- Installing a newer version over an older one keeps the settings and words.
- Uninstalling keeps them too, unless the user chooses to delete the app data.

Never change `identifier` in `tauri.conf.json` after the first release. It names the folder with the settings and words of the user, and a changed name would lose them.

## Check before publishing

Use a Windows 11 computer that never had Niyeay or any development tools.

1. Install it and start it from the Start menu. The main window opens with the guide for new users, and the icon is on the screen.
2. Type `knhom tv psar` without internet.
3. Insert the text into another program.
4. Turn on "Start with Windows" and restart the computer. Only the icon and the tray symbol appear.
5. Install voice typing and speak a sentence.
6. Install the same version again. The words in "My Words" must still be there.
7. From the second release on, install the version before it, choose "Check for updates" on the page "About", and update. Niyeay opens again with the new version, and the words are still there.
8. Uninstall it. Niyeay must be gone from the Start menu and must not start with Windows.

## Warning from Windows

The setup file is not signed, so Windows shows "Windows protected your PC". Users have to choose **More info** and **Run anyway**. Only a certificate for signing programs removes this.

Publish the SHA-256 value with the file, so that users can check their download:

```powershell
Get-FileHash target/release/bundle/nsis/*.exe
```
