//! Starts Niyeay together with Windows or macOS.
//!
//! The system itself keeps this setting. Niyeay does not save it a second time,
//! because the user can also change it there, such as in the Task Manager.

use std::env;

#[cfg(target_os = "macos")]
pub use on_mac::{is_on, turn};
#[cfg(windows)]
pub use on_windows::{is_on, turn};

/// Tells Niyeay that Windows or macOS started it, not the user.
const BY_WINDOWS: &str = "--by-windows";

/// Whether the user opened Niyeay and expects to see its main window.
pub fn is_opened_by_user() -> bool {
    !env::args().any(|argument| argument == BY_WINDOWS)
}

/// Whether this copy of Niyeay can start with the system. A development build
/// cannot, because it needs its development server.
pub fn is_possible() -> bool {
    #[cfg(target_os = "macos")]
    let is_possible = on_mac::is_installed();
    #[cfg(not(target_os = "macos"))]
    let is_possible = cfg!(windows);
    is_possible && !tauri::is_dev()
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn is_on() -> bool {
    false
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn turn(_on: bool) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

/// macOS starts what is described by a file in `~/Library/LaunchAgents`.
#[cfg(target_os = "macos")]
mod on_mac {
    use std::{
        env, fs,
        io::{self, ErrorKind},
        path::{Path, PathBuf},
    };

    use super::BY_WINDOWS;

    /// The same as `identifier` in `tauri.conf.json`.
    const NAME: &str = "io.github.pichphearo.niyeay";

    /// False for an app that was not moved to its place yet. macOS then runs it from
    /// a folder that is gone after the next start.
    pub fn is_installed() -> bool {
        env::current_exe().is_ok_and(|program| {
            let program = program.to_string_lossy();
            program.contains(".app/Contents/MacOS/") && !program.contains("/AppTranslocation/")
        })
    }

    pub fn is_on() -> bool {
        let there = folder().and_then(|folder| Ok(is_on_in(&folder, &env::current_exe()?)));
        there.unwrap_or(false)
    }

    pub fn turn(on: bool) -> io::Result<()> {
        turn_in(&folder()?, &env::current_exe()?, on)
    }

    fn folder() -> io::Result<PathBuf> {
        let home = env::home_dir().ok_or(ErrorKind::NotFound)?;
        Ok(home.join("Library/LaunchAgents"))
    }

    fn file(folder: &Path) -> PathBuf {
        folder.join(format!("{NAME}.plist"))
    }

    fn is_on_in(folder: &Path, program: &Path) -> bool {
        fs::read_to_string(file(folder)).is_ok_and(|text| text == description(program))
    }

    fn turn_in(folder: &Path, program: &Path, on: bool) -> io::Result<()> {
        if on {
            fs::create_dir_all(folder)?;
            return fs::write(file(folder), description(program));
        }
        match fs::remove_file(file(folder)) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }

    fn description(program: &Path) -> String {
        let program = program.to_string_lossy();
        let program = program.replace('&', "&amp;").replace('<', "&lt;");
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{NAME}</string>
    <key>AssociatedBundleIdentifiers</key>
    <string>{NAME}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{program}</string>
        <string>{BY_WINDOWS}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#
        )
    }

    #[cfg(test)]
    mod tests {
        use std::process;

        use super::*;

        /// Uses its own folder, not the real one.
        #[test]
        fn turns_on_and_off() {
            let folder = env::temp_dir().join(format!("niyeay-autostart-{}", process::id()));
            let program = Path::new("/Applications/A & B.app/Contents/MacOS/Niyeay");
            turn_in(&folder, program, false).unwrap();
            turn_in(&folder, program, true).unwrap();
            assert!(is_on_in(&folder, program));
            assert!(!is_on_in(&folder, Path::new("/Applications/Other")));
            let check = process::Command::new("plutil")
                .arg("-lint")
                .arg(file(&folder))
                .status();
            assert!(check.unwrap().success());
            turn_in(&folder, program, false).unwrap();
            assert!(!is_on_in(&folder, program));
            fs::remove_dir(&folder).unwrap();
        }
    }
}

#[cfg(windows)]
mod on_windows {
    use std::{env, io};

    use winreg::{RegKey, enums::HKEY_CURRENT_USER};

    use super::BY_WINDOWS;

    /// The same as `productName`, because the uninstaller removes that name.
    const NAME: &str = "Niyeay";
    const FOLDER: &str = r"Software\Microsoft\Windows\CurrentVersion";

    pub fn is_on() -> bool {
        command().is_ok_and(|command| is_on_in(FOLDER, &command))
    }

    pub fn turn(on: bool) -> io::Result<()> {
        turn_in(FOLDER, &command()?, on)
    }

    /// Starts this program. The quotes are needed for a folder with spaces.
    fn command() -> io::Result<String> {
        let program = env::current_exe()?;
        Ok(format!("\"{}\" {BY_WINDOWS}", program.display()))
    }

    /// The commands that Windows starts.
    fn run(folder: &str) -> String {
        format!(r"{folder}\Run")
    }

    /// Where the Task Manager notes which of them the user turned off.
    fn approved(folder: &str) -> String {
        format!(r"{folder}\Explorer\StartupApproved\Run")
    }

    fn is_on_in(folder: &str, command: &str) -> bool {
        let user = RegKey::predef(HKEY_CURRENT_USER);
        let run = user.open_subkey(run(folder));
        let saved: io::Result<String> = run.and_then(|run| run.get_value(NAME));
        let is_there = saved.is_ok_and(|saved| saved.eq_ignore_ascii_case(command));
        let approved = user.open_subkey(approved(folder));
        let note = approved.and_then(|approved| approved.get_raw_value(NAME));
        // An odd first byte means "turned off".
        let is_off = note.is_ok_and(|note| note.bytes.first().is_some_and(|byte| byte % 2 == 1));
        is_there && !is_off
    }

    fn turn_in(folder: &str, command: &str, on: bool) -> io::Result<()> {
        let user = RegKey::predef(HKEY_CURRENT_USER);
        let (run, _) = user.create_subkey(run(folder))?;
        if !on {
            return ignore_missing(run.delete_value(NAME));
        }
        let (approved, _) = user.create_subkey(approved(folder))?;
        ignore_missing(approved.delete_value(NAME))?;
        run.set_value(NAME, &command)
    }

    fn ignore_missing(result: io::Result<()>) -> io::Result<()> {
        match result {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }

    #[cfg(test)]
    mod tests {
        use std::process;

        use winreg::{RegValue, enums::REG_BINARY};

        use super::*;

        /// Uses its own place in the registry, not the real one.
        #[test]
        fn turns_on_and_off_and_respects_the_task_manager() {
            let folder = format!(r"Software\Niyeay-test-{}", process::id());
            let command = r#""C:\Some Folder\niyeay.exe""#;
            let is_on = || is_on_in(&folder, command);
            assert!(!is_on());
            turn_in(&folder, command, false).unwrap();
            turn_in(&folder, command, true).unwrap();
            assert!(is_on());
            assert!(!is_on_in(&folder, r#""C:\Another\niyeay.exe""#));

            let user = RegKey::predef(HKEY_CURRENT_USER);
            let (approved, _) = user.create_subkey(approved(&folder)).unwrap();
            let turned_off = RegValue {
                bytes: vec![3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0].into(),
                vtype: REG_BINARY,
            };
            approved.set_raw_value(NAME, &turned_off).unwrap();
            assert!(!is_on());
            turn_in(&folder, command, true).unwrap();
            assert!(is_on());
            turn_in(&folder, command, false).unwrap();
            assert!(!is_on());
            user.delete_subkey_all(&folder).unwrap();
        }
    }
}
