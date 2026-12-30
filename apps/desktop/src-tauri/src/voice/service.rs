//! Talks to the voice service, a separate Python program. `services/voice/README.md`
//! describes the messages.

use std::{
    env,
    io::{BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

use serde::Deserialize;
use serde_json::json;

use super::{VoiceError, install};

const PROTOCOL: u32 = 1;
/// Starting and loading take about 3 seconds, but longer on a slow disk.
const LOAD_TIME: Duration = Duration::from_secs(90);
/// The service needs a part of the recording's length. Slow computers get much
/// more, so that only a service that hangs is stopped.
const WORK_TIME: Duration = Duration::from_secs(60);
const WORK_TIME_PER_SECOND: u32 = 5;
const BYTES_PER_SECOND: usize = 32_000;
/// How long the service may take to end by itself.
const STOP_TIME: Duration = Duration::from_secs(1);

/// Where the parts of the service are.
#[derive(Debug, Clone)]
pub struct Place {
    pub python: PathBuf,
    pub source: Source,
    pub model: PathBuf,
}

/// Where Python finds the service.
#[derive(Debug, Clone)]
pub enum Source {
    /// The folder of a developer that contains `niyeay_voice`.
    Code(PathBuf),
    /// The folder that `install.rs` made for Python and everything it needs.
    Installed(PathBuf),
}

/// A running service. Dropping it ends the program and frees its memory.
pub struct Connection {
    /// `None` only while it is being dropped.
    requests: Option<Box<dyn Write + Send>>,
    answers: Receiver<Answer>,
    child: Option<Child>,
    last_id: u32,
}

#[derive(Debug, Deserialize)]
struct Answer {
    /// Only answers to a request have one.
    id: Option<u32>,
    #[serde(flatten)]
    content: Content,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Content {
    Ready { protocol: u32 },
    Loaded,
    Transcript { text: String },
    Error { code: String },
}

impl Connection {
    /// Starts the service without a window. It does not load the model yet.
    pub fn start(place: &Place) -> Result<Self, VoiceError> {
        let mut command = Command::new(&place.python);
        command
            .args(["-m", "niyeay_voice", "--model"])
            .arg(&place.model)
            .env_remove("PYTHONHOME")
            .env_remove("PYTHONPATH")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        match &place.source {
            Source::Code(source) => {
                command.env("PYTHONPATH", source);
            }
            Source::Installed(runtime) => {
                install::write_service(runtime).map_err(|_| VoiceError::Service)?;
                // On Windows, a file beside Python does this.
                if !cfg!(windows) {
                    let folders = [install::LIBRARIES, install::SERVICE_FOLDER];
                    let folders = env::join_paths(folders.map(|folder| runtime.join(folder)))
                        .map_err(|_| VoiceError::Service)?;
                    command
                        .env("PYTHONPATH", folders)
                        .env("PYTHONNOUSERSITE", "1");
                }
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command.spawn().map_err(|_| VoiceError::Service)?;
        let (requests, answers) = (child.stdin.take(), child.stdout.take());
        // From here on, dropping the connection also ends the program.
        let mut connection = Self::new(
            Box::new(requests.ok_or(VoiceError::Service)?),
            answers.ok_or(VoiceError::Service)?,
        );
        connection.child = Some(child);
        connection.wait_until_ready()?;
        Ok(connection)
    }

    fn new(requests: Box<dyn Write + Send>, answers: impl Read + Send + 'static) -> Self {
        let (sender, receiver) = mpsc::channel();
        // Reading cannot be given a time limit, but waiting for this thread can.
        // It ends when the service does.
        thread::spawn(move || {
            for line in BufReader::new(answers).lines().map_while(Result::ok) {
                let Ok(answer) = serde_json::from_str(&line) else {
                    break;
                };
                if sender.send(answer).is_err() {
                    break;
                }
            }
        });
        Self {
            requests: Some(requests),
            answers: receiver,
            child: None,
            last_id: 0,
        }
    }

    fn wait_until_ready(&self) -> Result<(), VoiceError> {
        match self.answer(LOAD_TIME)?.content {
            Content::Ready { protocol } if protocol == PROTOCOL => Ok(()),
            _ => Err(VoiceError::Service),
        }
    }

    /// Loads the model, if it is not loaded yet.
    pub fn load(&mut self) -> Result<(), VoiceError> {
        match self.ask("load", None, LOAD_TIME)? {
            Content::Loaded => Ok(()),
            _ => Err(VoiceError::Service),
        }
    }

    /// Returns the spoken text, or an empty one if there was no speech. The
    /// service prefers `words` if they sound about right.
    pub fn transcribe(&mut self, sound: &[u8], words: &[String]) -> Result<String, VoiceError> {
        let seconds = u32::try_from(sound.len() / BYTES_PER_SECOND).unwrap_or(u32::MAX);
        let limit = Duration::from_secs(1) * seconds.saturating_mul(WORK_TIME_PER_SECOND);
        let request = Some((sound, words));
        match self.ask("transcribe", request, LOAD_TIME + WORK_TIME + limit)? {
            Content::Transcript { text } => Ok(text),
            _ => Err(VoiceError::Service),
        }
    }

    fn ask(
        &mut self,
        kind: &str,
        recording: Option<(&[u8], &[String])>,
        limit: Duration,
    ) -> Result<Content, VoiceError> {
        self.last_id += 1;
        let mut request = json!({ "id": self.last_id, "type": kind });
        let mut sound: &[u8] = &[];
        if let Some((recorded, words)) = recording {
            sound = recorded;
            request["audio_bytes"] = sound.len().into();
            if !words.is_empty() {
                request["words"] = words.into();
            }
        }
        self.send(&format!("{request}\n"), sound)
            .map_err(|_| VoiceError::Service)?;
        let answer = self.answer(limit)?;
        if answer.id != Some(self.last_id) {
            return Err(VoiceError::Service);
        }
        match answer.content {
            Content::Error { code } => Err(match code.as_str() {
                "model_missing" => VoiceError::ModelMissing,
                "model_damaged" => VoiceError::ModelDamaged,
                "out_of_memory" => VoiceError::Memory,
                _ => VoiceError::Service,
            }),
            content => Ok(content),
        }
    }

    fn send(&mut self, request: &str, sound: &[u8]) -> std::io::Result<()> {
        let Some(requests) = &mut self.requests else {
            return Ok(());
        };
        requests.write_all(request.as_bytes())?;
        requests.write_all(sound)?;
        requests.flush()
    }

    fn answer(&self, limit: Duration) -> Result<Answer, VoiceError> {
        self.answers
            .recv_timeout(limit)
            .map_err(|error| match error {
                RecvTimeoutError::Timeout => VoiceError::TooSlow,
                RecvTimeoutError::Disconnected => VoiceError::Service,
            })
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // The service ends by itself when its input closes.
        self.requests = None;
        let Some(child) = &mut self.child else {
            return;
        };
        let started = Instant::now();
        while matches!(child.try_wait(), Ok(None)) {
            if started.elapsed() > STOP_TIME {
                let _ = child.kill();
                let _ = child.wait();
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{env, fs};

    use super::*;

    /// A connection to a pretended service that gives these answers, one per
    /// request. The thread returns everything it was sent.
    fn pretend(answers: &'static [&str]) -> (Connection, thread::JoinHandle<Vec<u8>>) {
        let (mut requests, for_niyeay) = std::io::pipe().unwrap();
        let (from_service, mut own_answers) = std::io::pipe().unwrap();
        let service = thread::spawn(move || {
            for answer in answers {
                own_answers.write_all(answer.as_bytes()).unwrap();
                own_answers.write_all(b"\n").unwrap();
            }
            let mut received = Vec::new();
            requests.read_to_end(&mut received).unwrap();
            received
        });
        (Connection::new(Box::new(for_niyeay), from_service), service)
    }

    #[test]
    fn sends_the_sound_after_the_request() {
        let (mut connection, service) = pretend(&[
            r#"{"type":"ready","protocol":1}"#,
            r#"{"id":1,"type":"loaded","seconds":1.5}"#,
            r#"{"id":2,"type":"transcript","text":"ខ្ញុំ","audio_seconds":1.0,"work_seconds":0.1}"#,
        ]);
        connection.wait_until_ready().unwrap();
        connection.load().unwrap();
        let words = ["ដារ៉ា".to_owned()];
        assert_eq!(connection.transcribe(b"\n\x01\x02{", &words).unwrap(), "ខ្ញុំ");
        drop(connection);

        let received = service.join().unwrap();
        let mut parts = received.splitn(3, |byte| *byte == b'\n');
        let mut request = || serde_json::from_slice::<serde_json::Value>(parts.next().unwrap());
        assert_eq!(request().unwrap(), json!({"id": 1, "type": "load"}));
        assert_eq!(
            request().unwrap(),
            json!({"id": 2, "type": "transcribe", "audio_bytes": 4, "words": ["ដារ៉ា"]})
        );
        assert_eq!(parts.next().unwrap(), b"\n\x01\x02{");
    }

    #[test]
    fn errors_become_messages_for_the_user() {
        let (mut connection, _service) = pretend(&[
            r#"{"id":1,"type":"error","code":"model_missing","message":"config.json is missing"}"#,
            r#"{"id":2,"type":"error","code":"internal","message":"RuntimeError"}"#,
        ]);
        assert_eq!(connection.load(), Err(VoiceError::ModelMissing));
        assert_eq!(connection.transcribe(b"", &[]), Err(VoiceError::Service));
    }

    #[test]
    fn wrong_answers_are_refused() {
        for answer in [
            r#"{"id":7,"type":"loaded"}"#,
            r#"{"id":1,"type":"transcript","text":"a"}"#,
            r#"{"id":1,"type":"unknown"}"#,
            "not json",
        ] {
            let (mut connection, _service) = pretend(Box::leak(Box::new([answer])));
            assert_eq!(connection.load(), Err(VoiceError::Service), "{answer}");
        }
        let (connection, _service) = pretend(&[r#"{"type":"ready","protocol":2}"#]);
        assert_eq!(connection.wait_until_ready(), Err(VoiceError::Service));
    }

    #[test]
    fn a_silent_service_does_not_block_forever() {
        let (connection, _service) = pretend(&[]);
        let answer = connection.answer(Duration::from_millis(20));
        assert_eq!(answer.err(), Some(VoiceError::TooSlow));
    }

    /// Needs the model and a sound file of 16 kHz, one channel, 16 bits, without
    /// a header. Run it with `cargo test -p desktop real_service -- --ignored`.
    /// `NIYEAY_VOICE_MODEL` names the model, or `NIYEAY_VOICE_INSTALLED` the folder
    /// of an installation.
    #[test]
    #[ignore = "needs the voice model and NIYEAY_VOICE_SOUND"]
    fn real_service_writes_text_and_ends() {
        let place = env::var("NIYEAY_VOICE_INSTALLED")
            .map_or_else(
                |_| super::super::development_service(),
                |folder| install::installed(folder.as_ref()),
            )
            .expect("the service is set up");
        let sound = fs::read(env::var("NIYEAY_VOICE_SOUND").unwrap()).unwrap();
        let mut connection = Connection::start(&place).unwrap();
        connection.load().unwrap();
        let text = connection.transcribe(&sound, &[]).unwrap();
        println!("{text}");
        assert!(text.chars().count() > 10);
        assert_eq!(connection.transcribe(&vec![0; 64_000], &[]).unwrap(), "");
        let started = Instant::now();
        drop(connection);
        assert!(started.elapsed() < STOP_TIME, "it had to be stopped");
    }
}
