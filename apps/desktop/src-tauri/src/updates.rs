//! Looks for a newer Niyeay, and installs it when the user agrees.
//!
//! Only the number of the newest version is asked for, from the releases on GitHub.
//! The updater of Tauri refuses a file that was not signed with the key of Niyeay.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, async_runtime};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

use crate::{preferences, tray, voice::setup::Installer};

/// Sent to the pages with an [`UpdateState`].
const CHANGED: &str = "update-changed";
/// Niyeay should be ready for typing first.
const FIRST_CHECK: Duration = Duration::from_secs(20);
const CHECK_EVERY: Duration = Duration::from_hours(24);
/// How often to see whether a check is due. Also the pause after a failed one.
const PAUSE: Duration = Duration::from_hours(1);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
/// Without any new bytes. A slow download may take longer.
const READ_TIMEOUT: Duration = Duration::from_secs(30);
/// Often enough for a smooth bar.
const REPORT_EVERY: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
enum Stage {
    #[default]
    Idle,
    Checking,
    Downloading,
    /// Niyeay is about to close.
    Installing,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateState {
    stage: Stage,
    /// The newer version, if there is one.
    version: Option<String>,
    /// The last check found nothing newer.
    is_newest: bool,
    /// Downloaded bytes.
    done: u64,
    /// All bytes, if the server says so.
    size: Option<u64>,
    /// The user chose "Later", which counts until the next check that works.
    is_postponed: bool,
    /// Why the last try did not work.
    error: Option<String>,
}

#[derive(Default)]
pub struct Updates {
    state: Mutex<UpdateState>,
    found: Mutex<Option<Update>>,
}

impl Updates {
    /// Returns false if something already runs.
    fn begin(&self, stage: Stage) -> bool {
        let mut state = lock(&self.state);
        if state.stage != Stage::Idle {
            return false;
        }
        *state = UpdateState {
            stage,
            version: state.version.take(),
            // Without internet there is a new try every hour, which must not ask again.
            is_postponed: state.is_postponed && stage == Stage::Checking,
            ..UpdateState::default()
        };
        true
    }

    fn end(&self, error: Option<String>) {
        let mut state = lock(&self.state);
        state.stage = Stage::Idle;
        state.error = error;
    }

    fn end_check(&self, version: Option<String>) {
        let mut state = lock(&self.state);
        *state = UpdateState {
            is_newest: version.is_none(),
            version,
            ..UpdateState::default()
        };
    }

    fn postpone(&self) {
        lock(&self.state).is_postponed = true;
    }

    /// The newer version, if there is one.
    pub fn version(&self) -> Option<String> {
        lock(&self.state).version.clone()
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether this copy of Niyeay can update itself. A copy that somebody built without
/// the public key cannot check where an update comes from.
pub fn is_possible(app: &AppHandle) -> bool {
    let updater = app.config().plugins.0.get("updater");
    let key = updater.and_then(|updater| updater.get("pubkey")?.as_str());
    cfg!(windows) && !tauri::is_dev() && key.is_some_and(|key| !key.is_empty())
}

/// Looks once a day, as long as the user allows it.
pub fn keep_looking(app: AppHandle) {
    if !is_possible(&app) {
        return;
    }
    thread::spawn(move || {
        let mut last_check: Option<Instant> = None;
        thread::sleep(FIRST_CHECK);
        loop {
            let is_due = last_check.is_none_or(|last| last.elapsed() >= CHECK_EVERY);
            if is_due && preferences::checks_updates(&app) {
                match async_runtime::block_on(look(&app)) {
                    Ok(()) => last_check = Some(Instant::now()),
                    // Often there is just no internet, so the user is not bothered.
                    Err(error) => eprintln!("No check for a newer version: {error}"),
                }
            }
            thread::sleep(PAUSE);
        }
    });
}

/// Does nothing if a check or an update already runs.
async fn look(app: &AppHandle) -> Result<(), String> {
    let updates = app.state::<Updates>();
    if !updates.begin(Stage::Checking) {
        return Ok(());
    }
    report(app);
    let result = newest(app).await;
    let answer = match result {
        Ok(found) => {
            updates.end_check(found.as_ref().map(|update| update.version.clone()));
            *lock(&updates.found) = found;
            tray::refresh(app);
            Ok(())
        }
        Err(error) => {
            updates.end(None);
            Err(check_problem(&error))
        }
    };
    report(app);
    answer
}

async fn newest(app: &AppHandle) -> Result<Option<Update>, Error> {
    app.updater_builder()
        .configure_client(|client| {
            client
                .connect_timeout(CONNECT_TIMEOUT)
                .read_timeout(READ_TIMEOUT)
        })
        // Without the arguments of this start. With `--by-windows` the main window
        // would stay closed, although the user just clicked in it.
        .restart_after_install(false)
        .installer_arg("/R")
        .build()?
        .check()
        .await
}

fn report(app: &AppHandle) {
    // A page that opens later asks for the state itself.
    let _ = app.emit(CHANGED, lock(&app.state::<Updates>().state).clone());
}

fn check_problem(error: &Error) -> String {
    match error {
        Error::Reqwest(_) | Error::Network(_) | Error::ReleaseNotFound => {
            "Niyeay could not look for a newer version. Check the internet and try again."
                .to_owned()
        }
        error => format!("Niyeay could not look for a newer version: {error}"),
    }
}

fn install_problem(error: &Error) -> String {
    match error {
        Error::Reqwest(_) | Error::Network(_) => {
            "The update could not be downloaded. Check the internet and try again.".to_owned()
        }
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::MissingSignedVersion
        | Error::SignedVersionMismatch { .. } => {
            "The update is damaged or does not come from Niyeay, so it was not installed."
                .to_owned()
        }
        error => format!("The update could not be installed: {error}"),
    }
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn update_state(app: AppHandle) -> UpdateState {
    lock(&app.state::<Updates>().state).clone()
}

/// Only called by a click of the user, who then also hears about problems.
#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> Result<(), String> {
    if !is_possible(&app) {
        return Err("This copy of Niyeay cannot update itself.".to_owned());
    }
    look(&app).await
}

/// Hides the offer. The menus still have it.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn postpone_update(app: AppHandle) {
    app.state::<Updates>().postpone();
    report(&app);
}

/// Downloads the update that was found, closes Niyeay and installs it. The setup file
/// then opens Niyeay again. Only called by a click of the user.
#[tauri::command(async)]
pub fn install_update(app: AppHandle) -> Result<(), String> {
    let updates = app.state::<Updates>();
    if app.state::<Installer>().is_busy() {
        return Err("Voice typing is being installed.".to_owned());
    }
    let Some(update) = lock(&updates.found).clone() else {
        return Err("There is no newer version.".to_owned());
    };
    if !updates.begin(Stage::Downloading) {
        return Ok(());
    }
    report(&app);
    let app = app.clone();
    async_runtime::spawn(async move {
        // Installing ends this program, so only a problem comes back.
        if let Err(error) = download_and_install(&app, &update).await {
            app.state::<Updates>().end(Some(install_problem(&error)));
            report(&app);
        }
    });
    Ok(())
}

async fn download_and_install(app: &AppHandle, update: &Update) -> Result<(), Error> {
    let updates = app.state::<Updates>();
    let mut last_report = Instant::now();
    let on_bytes = |bytes: usize, size: Option<u64>| {
        {
            let mut state = lock(&updates.state);
            state.done += bytes as u64;
            state.size = size;
        }
        if last_report.elapsed() >= REPORT_EVERY {
            last_report = Instant::now();
            report(app);
        }
    };
    let file = update.download(on_bytes, || ()).await?;
    lock(&updates.state).stage = Stage::Installing;
    report(app);
    update.install(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn does_one_thing_at_a_time() {
        let updates = Updates::default();
        assert!(updates.begin(Stage::Checking));
        assert!(!updates.begin(Stage::Downloading));
        updates.end_check(Some("0.2.0".to_owned()));
        assert!(updates.begin(Stage::Downloading));
        assert!(!updates.begin(Stage::Checking));
    }

    #[test]
    fn a_failed_try_keeps_the_version_that_was_found() {
        let updates = Updates::default();
        updates.end_check(Some("0.2.0".to_owned()));
        assert!(updates.begin(Stage::Downloading));
        updates.end(Some("No internet.".to_owned()));
        assert_eq!(updates.version().as_deref(), Some("0.2.0"));
        assert!(lock(&updates.state).error.is_some());
        // The next try starts without the old problem.
        assert!(updates.begin(Stage::Checking));
        assert_eq!(lock(&updates.state).error, None);
        assert_eq!(updates.version().as_deref(), Some("0.2.0"));
    }

    #[test]
    fn later_counts_until_the_next_check_that_works() {
        let updates = Updates::default();
        let is_postponed = || lock(&updates.state).is_postponed;
        updates.end_check(Some("0.2.0".to_owned()));
        updates.postpone();
        assert!(updates.begin(Stage::Checking));
        updates.end(None);
        assert!(is_postponed());
        assert!(updates.begin(Stage::Checking));
        updates.end_check(Some("0.2.0".to_owned()));
        assert!(!is_postponed());
    }

    #[test]
    fn knows_when_it_is_the_newest() {
        let updates = Updates::default();
        assert!(!lock(&updates.state).is_newest);
        assert!(updates.begin(Stage::Checking));
        updates.end_check(None);
        assert!(lock(&updates.state).is_newest);
        assert_eq!(updates.version(), None);
    }

    #[test]
    fn says_when_a_file_is_not_from_niyeay() {
        let problem = install_problem(&Error::SignatureUtf8(String::new()));
        assert!(problem.contains("does not come from Niyeay"));
    }
}
