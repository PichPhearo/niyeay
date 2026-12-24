//! Voice typing: records while the user asks for it and turns the recording
//! into Khmer text.
//!
//! The voice service is optional. It starts with the first recording and ends
//! after a while without use, so typing alone never needs its memory. The sound
//! stays in memory until it is text and is then gone.

mod recorder;
mod service;
mod sound;

use std::{
    env, fmt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

use recorder::{Microphone, Recording};
use serde::{Serialize, Serializer};
use service::{Connection, Place};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::{insertion, user_data};

/// The service ends after this time without use. Must be longer than the
/// longest recording.
const IDLE_TIME: Duration = Duration::from_mins(5);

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
            Self::ModelMissing => "The voice model is not installed yet.",
            Self::ModelDamaged => "The voice model is damaged. Please install it again.",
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
    fn prepare(self: &Arc<Self>) -> Result<(), VoiceError> {
        self.with(Connection::load)
    }

    fn transcribe(self: &Arc<Self>, sound: &[u8]) -> Result<String, VoiceError> {
        self.with(|connection| connection.transcribe(sound))
    }

    /// Waits until the service is free, so a recording that ends early waits for
    /// the model.
    fn with<T>(
        self: &Arc<Self>,
        action: impl FnOnce(&mut Connection) -> Result<T, VoiceError>,
    ) -> Result<T, VoiceError> {
        let mut running = lock(&self.0);
        let mut connection = match running.connection.take() {
            Some(connection) => connection,
            None => Connection::start(&find_service().ok_or(VoiceError::Service)?)?,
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

/// Finds the service. Only development builds have it so far.
fn find_service() -> Option<Place> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../services/voice");
    let python = folder.join(if cfg!(windows) {
        ".venv/Scripts/python.exe"
    } else {
        ".venv/bin/python"
    });
    let model = env::var_os("NIYEAY_VOICE_MODEL")
        .map_or_else(|| folder.join("models/krama-v3"), PathBuf::from);
    python.is_file().then(|| Place {
        python,
        source: folder.join("src"),
        model,
    })
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether this copy of Niyeay contains voice typing.
#[tauri::command]
pub fn has_voice() -> bool {
    find_service().is_some()
}

/// What the page "Voice" needs to know.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceSetup {
    status: VoiceStatus,
    microphones: Vec<Microphone>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum VoiceStatus {
    /// This copy of Niyeay does not contain voice typing.
    NotIncluded,
    ModelMissing,
    Ready,
}

impl VoiceStatus {
    fn current() -> Self {
        match find_service() {
            None => Self::NotIncluded,
            Some(place) if place.model.is_dir() => Self::Ready,
            Some(_) => Self::ModelMissing,
        }
    }
}

/// Does not turn a microphone on.
#[tauri::command(async)]
pub fn voice_setup() -> VoiceSetup {
    VoiceSetup {
        status: VoiceStatus::current(),
        microphones: recorder::microphones(),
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
    if VoiceStatus::current() != VoiceStatus::Ready {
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
        thread::spawn(move || service.prepare());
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
    window: WebviewWindow,
    voice: State<'_, Voice>,
) -> Result<String, VoiceError> {
    let recording = lock(&voice.recording).take(window.label());
    let sound = recording.ok_or(VoiceError::NotRecording)?.finish()?;
    voice.service.transcribe(&sound)
}

/// Used when the user changes their mind.
#[tauri::command(async)]
pub fn cancel_recording(window: WebviewWindow, voice: State<'_, Voice>) {
    voice.cancel(window.label());
}

#[cfg(test)]
mod tests {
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
    fn a_recording_belongs_to_one_window() {
        let mut recording = Owned(Some(("main".to_owned(), 1)));
        assert_eq!(recording.get("home"), None);
        assert_eq!(recording.take("home"), None);
        assert_eq!(recording.get("main"), Some(&1));
        assert_eq!(recording.take("main"), Some(1));
        assert_eq!(recording.get("main"), None);
    }
}
