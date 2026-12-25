//! Lets the page "Voice" install and remove voice typing.

use std::{
    path::PathBuf,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use super::{
    Voice,
    download::Listener,
    install::{self, InstallError},
    lock,
};
use crate::{preferences, shortcuts};

/// Sent to the pages with an [`InstallState`].
const PROGRESS: &str = "voice-install";
/// Sent to the pages when voice typing was installed or removed.
const CHANGED: &str = "voice-changed";
/// Often enough for a smooth bar.
const REPORT_EVERY: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
enum Stage {
    #[default]
    Idle,
    Downloading,
    /// The user cancelled, and the download is about to end.
    Stopping,
    Unpacking,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallState {
    stage: Stage,
    /// Downloaded bytes.
    done: u64,
    /// Why the last try did not work.
    error: Option<String>,
}

#[derive(Default)]
pub struct Installer {
    state: Mutex<InstallState>,
    is_cancelled: AtomicBool,
}

impl Installer {
    pub fn state(&self) -> InstallState {
        lock(&self.state).clone()
    }

    pub fn is_busy(&self) -> bool {
        lock(&self.state).stage != Stage::Idle
    }

    /// Returns false if it already runs.
    fn begin(&self) -> bool {
        let mut state = lock(&self.state);
        if state.stage != Stage::Idle {
            return false;
        }
        self.is_cancelled.store(false, Ordering::Relaxed);
        *state = InstallState {
            stage: Stage::Downloading,
            ..InstallState::default()
        };
        true
    }

    fn end(&self, result: Result<(), InstallError>) {
        let error = result.err().filter(|e| *e != InstallError::Cancelled);
        *lock(&self.state) = InstallState {
            error: error.map(|error| error.to_string()),
            ..InstallState::default()
        };
    }

    /// Too late once the files are being unpacked, which takes a few seconds.
    fn cancel(&self) {
        let mut state = lock(&self.state);
        if state.stage == Stage::Downloading {
            state.stage = Stage::Stopping;
            self.is_cancelled.store(true, Ordering::Relaxed);
        }
    }
}

/// Where voice typing is installed.
pub fn folder(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_local_data_dir().ok()?.join("voice"))
}

struct Reporter {
    app: AppHandle,
    last: Instant,
}

impl Listener for Reporter {
    fn on_bytes(&mut self, bytes: u64) {
        lock(&self.app.state::<Installer>().state).done += bytes;
        if self.last.elapsed() >= REPORT_EVERY {
            self.last = Instant::now();
            report(&self.app);
        }
    }

    fn is_cancelled(&self) -> bool {
        let installer = self.app.state::<Installer>();
        installer.is_cancelled.load(Ordering::Relaxed)
    }
}

fn report(app: &AppHandle) {
    // A page that opens later asks for the state itself.
    let _ = app.emit(PROGRESS, app.state::<Installer>().state());
}

/// Starts the download. Only called by a click of the user, who sees its size.
/// The page hears about its progress.
#[tauri::command(async)]
pub fn install_voice(app: AppHandle) -> Result<(), String> {
    if !install::is_possible() {
        return Err("Voice typing is not available for this computer.".to_owned());
    }
    install::check_windows().map_err(|error| error.to_string())?;
    let folder = folder(&app).ok_or("The folder for the files was not found.")?;
    if !app.state::<Installer>().begin() {
        return Ok(());
    }
    report(&app);
    thread::spawn(move || {
        let mut reporter = Reporter {
            app: app.clone(),
            last: Instant::now(),
        };
        let result = install::install(&folder, &mut reporter, || {
            lock(&app.state::<Installer>().state).stage = Stage::Unpacking;
            report(&app);
        });
        let is_installed = result.is_ok();
        app.state::<Installer>().end(result);
        report(&app);
        if is_installed {
            on_changed(&app);
        }
    });
    Ok(())
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn cancel_voice_install(app: AppHandle) {
    app.state::<Installer>().cancel();
    report(&app);
}

/// Deletes what [`install_voice`] made. Never touches the files of a development
/// copy.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn remove_voice(app: AppHandle) -> Result<(), String> {
    let folder = folder(&app).ok_or("The folder for the files was not found.")?;
    let installer = app.state::<Installer>();
    // Held to the end, so that no installation starts meanwhile.
    let state = lock(&installer.state);
    if state.stage != Stage::Idle {
        return Err("Voice typing is being installed.".to_owned());
    }
    let removed = app
        .state::<Voice>()
        .without_service(|| install::remove(&folder));
    drop(state);
    on_changed(&app);
    removed.map_err(|error| error.to_string())
}

/// The talk shortcut only belongs to Niyeay while voice typing works.
fn on_changed(app: &AppHandle) {
    shortcuts::update_talk(app);
    if let Err(error) = preferences::announce(app) {
        eprintln!("The pages do not know about the shortcut: {error}");
    }
    let _ = app.emit(CHANGED, ());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_once_and_can_be_cancelled_until_it_unpacks() {
        let installer = Installer::default();
        installer.cancel();
        assert_eq!(installer.state().stage, Stage::Idle);
        assert!(installer.begin());
        assert!(!installer.begin());
        installer.cancel();
        assert_eq!(installer.state().stage, Stage::Stopping);
        assert!(installer.is_cancelled.load(Ordering::Relaxed));
        installer.end(Err(InstallError::Cancelled));
        assert_eq!(installer.state().error, None);

        assert!(installer.begin());
        assert!(!installer.is_cancelled.load(Ordering::Relaxed));
        lock(&installer.state).stage = Stage::Unpacking;
        installer.cancel();
        assert_eq!(installer.state().stage, Stage::Unpacking);
        installer.end(Err(InstallError::Server(404)));
        assert!(installer.state().error.unwrap().contains("404"));
    }
}
