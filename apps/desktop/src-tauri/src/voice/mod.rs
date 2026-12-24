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

use recorder::Recording;
use serde::{Serialize, Serializer};
use service::{Connection, Place};
use tauri::{State, WebviewWindow};

/// The service ends after this time without use. Must be longer than the
/// longest recording.
const IDLE_TIME: Duration = Duration::from_mins(5);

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
    recording: Mutex<Option<Recording>>,
    service: Arc<Service>,
}

impl Voice {
    /// Turns the microphone off and forgets the recording.
    pub fn cancel(&self) {
        lock(&self.recording).take();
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

/// Turns the microphone on. The model loads while the user speaks.
#[tauri::command(async)]
pub fn start_recording(window: WebviewWindow, voice: State<'_, Voice>) -> Result<(), VoiceError> {
    // Said before the user speaks for nothing.
    if !find_service().is_some_and(|place| place.model.is_dir()) {
        return Err(VoiceError::ModelMissing);
    }
    let mut recording = lock(&voice.recording);
    if recording.is_none() {
        *recording = Some(Recording::start()?);
        // The user may have closed the window while the microphone started.
        if !window.is_visible().unwrap_or(false) {
            *recording = None;
            return Ok(());
        }
        let service = Arc::clone(&voice.service);
        // A failure comes up again when the recording is turned into text.
        thread::spawn(move || service.prepare());
    }
    Ok(())
}

/// How loud the user speaks, from 0 to about 1. `None` if the microphone is off.
#[tauri::command(async)]
pub fn recording_level(voice: State<'_, Voice>) -> Result<Option<f32>, VoiceError> {
    lock(&voice.recording)
        .as_ref()
        .map(Recording::level)
        .transpose()
}

/// Turns the microphone off and returns what was said. Empty without speech.
#[tauri::command(async)]
pub fn finish_recording(voice: State<'_, Voice>) -> Result<String, VoiceError> {
    let recording = lock(&voice.recording).take();
    let sound = recording.ok_or(VoiceError::NotRecording)?.finish()?;
    voice.service.transcribe(&sound)
}

/// Used when the user changes their mind.
#[tauri::command(async)]
pub fn cancel_recording(voice: State<'_, Voice>) {
    voice.cancel();
}
