# Make a release

GitHub tests, builds, signs and publishes Niyeay for Windows on x86-64 and for Macs with an Apple chip. See [ADR 21](ADR/0021-releases-made-on-github.md).

## Prepare

1. Set the new version in `apps/desktop/src-tauri/tauri.conf.json`. Use the same one in `apps/desktop/package.json` and `apps/desktop/src-tauri/Cargo.toml`. It must be higher than the one before.
2. Write what is new in `docs/releases/`, in a file with the name of the version, such as `0.2.0.md`. Use the last one as an example. The SHA-256 values are added by themselves.
3. If a library was added or updated, run `python scripts/list_libraries.py` and look at what changed.
4. Run the tests of voice typing. GitHub does not run them.

   ```powershell
   uv run --project services/voice pytest services/voice tests
   ```

5. Push everything to `main`.

## Release

1. Try everything first. This signs the setup file, but publishes nothing.

   ```powershell
   gh workflow run release.yml
   ```

2. When GitHub asks for the approval, look at the page of the run. It shows the version, the code and the SHA-256 values. **Only approve it if you started it yourself.** Otherwise reject it, change the password of GitHub, and sign out all other devices.
3. Publish it, and approve it again.

   ```powershell
   gh workflow run release.yml -f publish=true
   ```

GitHub locks a published release, so nobody can add or change a file. A mistake needs a new version. Installed copies on Windows find the new version within a day.

The Mac app is not signed by Apple, and installed copies do not update. `latest.json` only knows Windows. See [ADR 18](ADR/0018-mac-test-version.md).

## Set it up once

In the settings of the repository, the environment "release" needs:

- The maintainer as required reviewer, and `main` as the only branch.
- The secret `TAURI_SIGNING_PRIVATE_KEY`: the content of the private key.
- The secret `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: its password.

They must be secrets of the environment, not of the repository. Every workflow could read those.

## Without GitHub

If GitHub cannot make the release, build it on Windows with the copy of the key. PowerShell asks for the password, so that it is not saved in the history.

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "path of the key"
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = [Net.NetworkCredential]::new("", (Read-Host "Password of the key" -AsSecureString)).Password
npm --prefix apps/desktop run tauri build -- --config src-tauri/tauri.release.json
python scripts/update_info.py
python scripts/check_signature.py
```

Everything is written to `target/release/bundle/nsis`. Then make a release with the tag `v` and the version, and upload the setup file and `latest.json`. Do not mark it as a pre-release, because installed copies would not find it.

To only build a setup file for yourself, run `npm --prefix apps/desktop run tauri build`. It works, but installed copies cannot update to it.

## The signing key

Installed copies only accept an update that was signed with the private key of Niyeay. The public key is `pubkey` in `tauri.conf.json`. This signature is not the certificate that Windows asks for.

- Keep the private key and its password out of the repository, and off computers that are used every day. Keep a copy of both in safe places, but never together.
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
