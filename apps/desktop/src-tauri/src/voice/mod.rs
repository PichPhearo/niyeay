//! Voice typing: records while the user asks for it and turns the recording
//! into Khmer text.
//!
//! The voice service is optional. It starts with the first recording and ends
//! after a while without use, so typing alone never needs its memory. The sound
//! stays in memory until it is text and is then gone.

mod download;
mod english;
mod install;
mod numbers;
mod parts;
#[cfg(target_os = "macos")]
mod permission;
mod question;
mod recorder;
mod replace;
mod service;
pub mod setup;
mod sound;

use std::{
    cmp::Reverse,
    env, fmt,
    path::Path,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

use niyeay_user_data::SavedWord;
use recorder::{Microphone, Recording};
use serde::{Serialize, Serializer};
use service::{Connection, Place, Source};
use setup::{InstallState, Installer};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::{insertion, user_data};

/// The service ends after this time without use. Must be longer than the
/// longest recording.
const IDLE_TIME: Duration = Duration::from_mins(5);

/// The voice service gets no more of the user's own words than this.
const MOST_WORDS: usize = 300;

/// Sent to the typing box with a [`TalkRequest`].
const TALK_KEY: &str = "talk-key";

/// What can go wrong, in words for the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceError {
    NoMicrophone,
    NotAllowed,
    Microphone,
    NotRecording,
    ModelMissing,
    ModelDamaged,
    Memory,
    TooSlow,
    Service,
}

impl fmt::Display for VoiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoMicrophone => "No microphone was found.",
            Self::NotAllowed => {
                "Windows does not let Niyeay use the microphone. Allow it in Settings, Privacy."
            }
            Self::Microphone => "The microphone stopped working. Please try again.",
            Self::NotRecording => "Nothing was recorded.",
            Self::ModelMissing => {
                "Voice typing is not installed yet. Open Niyeay and choose Voice."
            }
            Self::ModelDamaged => {
                "The voice model is damaged. Open Niyeay, choose Voice, and install it again."
            }
            Self::Memory => "There is not enough free memory for voice typing.",
            Self::TooSlow => "Voice typing took too long and was stopped.",
            Self::Service => "Voice typing did not work. Please try again.",
        })
    }
}

impl Serialize for VoiceError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[derive(Default)]
pub struct Voice {
    recording: Mutex<Owned<Recording>>,
    service: Arc<Service>,
}

impl Voice {
    /// Turns the microphone off and forgets the recording, if it belongs to this
    /// window.
    pub fn cancel(&self, window: &str) {
        lock(&self.recording).take(window);
    }

    /// Ends the service, so that its files can be deleted, and keeps it from
    /// starting until `action` is done.
    fn without_service<T>(&self, action: impl FnOnce() -> T) -> T {
        let mut running = lock(&self.service.0);
        running.connection = None;
        action()
    }
}

/// Belongs to the window that made it, so that the typing box and the main
/// window cannot end or read each other's recording.
struct Owned<T>(Option<(String, T)>);

impl<T> Default for Owned<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T> Owned<T> {
    fn get(&self, window: &str) -> Option<&T> {
        let (owner, value) = self.0.as_ref()?;
        (owner == window).then_some(value)
    }

    fn take(&mut self, window: &str) -> Option<T> {
        let (_, value) = self.0.take_if(|(owner, _)| owner == window)?;
        Some(value)
    }
}

/// The service, running or not.
#[derive(Default)]
struct Service(Mutex<Running>);

#[derive(Default)]
struct Running {
    connection: Option<Connection>,
    last_used: Option<Instant>,
}

impl Service {
    /// Starts the service if needed and loads the model.
    fn prepare(self: &Arc<Self>, app: &AppHandle) -> Result<(), VoiceError> {
        self.with(app, Connection::load)
    }

    fn transcribe(self: &Arc<Self>, app: &AppHandle, sound: &[u8]) -> Result<String, VoiceError> {
        // Without them, voice typing still works.
        let words = user_data::with(app, |store| store.words("")).unwrap_or_default();
        let words = words_to_prefer(words);
        self.with(app, |connection| connection.transcribe(sound, &words))
    }

    /// Waits until the service is free, so a recording that ends early waits for
    /// the model.
    fn with<T>(
        self: &Arc<Self>,
        app: &AppHandle,
        action: impl FnOnce(&mut Connection) -> Result<T, VoiceError>,
    ) -> Result<T, VoiceError> {
        let mut running = lock(&self.0);
        let mut connection = match running.connection.take() {
            Some(connection) => connection,
            None => Connection::start(&find_service(app).ok_or(VoiceError::ModelMissing)?)?,
        };
        // After an error the service is not kept. The next try starts a new one.
        let result = action(&mut connection)?;
        running.connection = Some(connection);
        running.last_used = Some(Instant::now());
        drop(running);
        self.stop_when_idle();
        Ok(result)
    }

    fn stop_when_idle(self: &Arc<Self>) {
        let service = Arc::clone(self);
        thread::spawn(move || {
            thread::sleep(IDLE_TIME);
            let mut running = lock(&service.0);
            if running
                .last_used
                .is_some_and(|used| used.elapsed() >= IDLE_TIME)
            {
                running.connection = None;
            }
        });
    }
}

/// Finds the installed service, or the one that a developer asked for.
fn find_service(app: &AppHandle) -> Option<Place> {
    development_service().or_else(|| install::installed(&setup::folder(app)?))
}

/// The service in the source code folder with the model that `NIYEAY_VOICE_MODEL`
/// names. Without that, a development copy works like that of a user, who can
/// install and remove voice typing.
fn development_service() -> Option<Place> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let model = env::var_os("NIYEAY_VOICE_MODEL")?;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../services/voice");
    let python = folder.join(if cfg!(windows) {
        ".venv/Scripts/python.exe"
    } else {
        ".venv/bin/python"
    });
    let model = folder.join(model);
    (python.is_file() && model.is_dir()).then(|| Place {
        python,
        source: Source::Code(folder.join("src")),
        model,
    })
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether voice typing is installed.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn has_voice(app: AppHandle) -> bool {
    is_ready(&app)
}

pub fn is_ready(app: &AppHandle) -> bool {
    find_service(app).is_some()
}

/// What the page "Voice" needs to know.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceSetup {
    status: VoiceStatus,
    microphones: Vec<Microphone>,
    /// How many bytes an installation downloads.
    download_size: u64,
    /// How many bytes the installed files need.
    installed_size: Option<u64>,
    /// A developer chose the model, so Niyeay must not remove it.
    is_development: bool,
    install: InstallState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum VoiceStatus {
    /// There is no voice typing for this kind of computer.
    NotAvailable,
    NotInstalled,
    Ready,
}

impl VoiceStatus {
    fn current(app: &AppHandle) -> Self {
        if is_ready(app) {
            Self::Ready
        } else if install::is_possible() {
            Self::NotInstalled
        } else {
            Self::NotAvailable
        }
    }
}

/// Does not turn a microphone on.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn voice_setup(app: AppHandle) -> VoiceSetup {
    let development = development_service();
    let installed_size = match &development {
        Some(place) => install::size_of(&place.model).ok(),
        None => setup::folder(&app).and_then(|folder| install::installed_size(&folder)),
    };
    VoiceSetup {
        status: VoiceStatus::current(&app),
        microphones: recorder::microphones(),
        download_size: install::download_size(),
        installed_size,
        is_development: development.is_some(),
        install: app.state::<Installer>().state(),
    }
}

/// Whether a microphone with this `id` can be used now.
pub fn is_connected(id: &str) -> bool {
    recorder::microphones()
        .iter()
        .any(|microphone| microphone.id == id)
}

/// What the typing box should do after the talk shortcut. The box knows whether
/// it is recording, so it decides what a toggle means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum TalkRequest {
    Toggle,
    Start,
    Stop,
}

impl TalkRequest {
    fn from_key(is_held_to_talk: bool, is_pressed: bool) -> Option<Self> {
        match (is_held_to_talk, is_pressed) {
            (false, true) => Some(Self::Toggle),
            (false, false) => None,
            (true, true) => Some(Self::Start),
            (true, false) => Some(Self::Stop),
        }
    }
}

/// The talk shortcut was pressed or released. Opens the typing box first, so the
/// user always sees that Niyeay listens.
pub fn on_talk_key(app: &AppHandle, is_pressed: bool) -> Result<(), String> {
    let settings = user_data::with(app, |store| store.settings()).unwrap_or_default();
    let Some(request) = TalkRequest::from_key(settings.hold_to_talk, is_pressed) else {
        return Ok(());
    };
    let window = app
        .get_webview_window("main")
        .ok_or("The window is closed.")?;
    if is_pressed {
        insertion::open_box(window.clone())?;
    }
    window
        .emit(TALK_KEY, request)
        .map_err(|error| error.to_string())
}

/// The Khmer texts of the user's own words, such as names. Only the newest if
/// there are very many.
fn words_to_prefer(mut words: Vec<SavedWord>) -> Vec<String> {
    words.sort_by_key(|saved| Reverse(saved.id));
    let texts = words.iter().flat_map(|saved| saved.word.khmer());
    texts.take(MOST_WORDS).cloned().collect()
}

/// Turns the microphone on. The model loads while the user speaks.
///
/// A recording of the other window ends, because the user now speaks here.
#[tauri::command(async)]
pub fn start_recording(
    app: AppHandle,
    window: WebviewWindow,
    voice: State<'_, Voice>,
) -> Result<(), VoiceError> {
    // Said before the user speaks for nothing.
    if !is_ready(&app) {
        return Err(VoiceError::ModelMissing);
    }
    let mut recording = lock(&voice.recording);
    if recording.get(window.label()).is_none() {
        // First, so that two recordings never need the microphone together.
        recording.0 = None;
        // Without readable settings, the microphone of Windows is used.
        let settings = user_data::with(&app, |store| store.settings());
        let microphone = settings.ok().and_then(|settings| settings.microphone);
        let started = Recording::start(microphone.as_deref())?;
        // The user may have closed the window while the microphone started.
        if !window.is_visible().unwrap_or(false) {
            return Ok(());
        }
        recording.0 = Some((window.label().to_owned(), started));
        let service = Arc::clone(&voice.service);
        // A failure comes up again when the recording is turned into text.
        thread::spawn(move || service.prepare(&app));
    }
    Ok(())
}

/// How loud the user speaks, from 0 to about 1. `None` if this window does not
/// record.
#[tauri::command(async)]
pub fn recording_level(
    window: WebviewWindow,
    voice: State<'_, Voice>,
) -> Result<Option<f32>, VoiceError> {
    lock(&voice.recording)
        .get(window.label())
        .map(Recording::level)
        .transpose()
}

/// Turns the microphone off and returns what was said. Empty without speech.
#[tauri::command(async)]
pub fn finish_recording(
    app: AppHandle,
    window: WebviewWindow,
    voice: State<'_, Voice>,
) -> Result<String, VoiceError> {
    let recording = lock(&voice.recording).take(window.label());
    let sound = recording.ok_or(VoiceError::NotRecording)?.finish()?;
    let text = voice.service.transcribe(&app, &sound)?;
    // Without readable settings, the digits are 123.
    let settings = user_data::with(&app, |store| store.settings());
    let khmer_numbers = settings.is_ok_and(|settings| settings.khmer_numbers);
    let text = english::write_english(&question::mark_questions(&text));
    Ok(numbers::write_digits(&text, khmer_numbers))
}

/// Used when the user changes their mind.
#[tauri::command(async)]
pub fn cancel_recording(window: WebviewWindow, voice: State<'_, Voice>) {
    voice.cancel(window.label());
}

#[cfg(test)]
mod tests {
    use niyeay_dictionary::OwnWord;

    use super::*;

    #[test]
    fn the_talk_key_can_be_pressed_or_held() {
        let request = TalkRequest::from_key;
        assert_eq!(request(false, true), Some(TalkRequest::Toggle));
        assert_eq!(request(false, false), None);
        assert_eq!(request(true, true), Some(TalkRequest::Start));
        assert_eq!(request(true, false), Some(TalkRequest::Stop));
    }

    #[test]
    fn the_newest_own_words_are_preferred() {
        let saved = |id, khmer: &[&str]| SavedWord {
            id,
            word: OwnWord::new("dara", khmer).unwrap(),
        };
        let words = vec![saved(1, &["សុខា"]), saved(2, &["ដារ៉ា", "តារា"])];
        assert_eq!(words_to_prefer(words), ["ដារ៉ា", "តារា", "សុខា"]);
        let many = (0..400).map(|id| saved(id, &["សុខា"])).collect();
        assert_eq!(words_to_prefer(many).len(), MOST_WORDS);
    }

    #[test]
    fn a_recording_belongs_to_one_window() {
        let mut recording = Owned(Some(("main".to_owned(), 1)));
        assert_eq!(recording.get("home"), None);
        assert_eq!(recording.take("home"), None);
        assert_eq!(recording.get("main"), Some(&1));
        assert_eq!(recording.take("main"), Some(1));
        assert_eq!(recording.get("main"), None);
    }
}
