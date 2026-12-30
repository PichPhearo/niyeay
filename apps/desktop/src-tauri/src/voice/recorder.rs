//! Records a microphone into memory. Nothing is written to disk.

use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

use cpal::{
    Error, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

use serde::Serialize;

use super::{VoiceError, sound};

/// A recording can never grow past this. The page stops it earlier. Must stay
/// below `LONGEST_SECONDS` in `audio.py`.
const LONGEST_SECONDS: usize = 130;
/// How long a microphone may need until it really records.
const START_TIME: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Microphone {
    /// Stays the same when it is plugged in again.
    pub id: String,
    name: String,
    /// Whether Windows uses it when nothing else is chosen.
    is_default: bool,
}

/// The connected microphones. This does not turn them on.
pub fn microphones() -> Vec<Microphone> {
    let host = cpal::default_host();
    let default = host
        .default_input_device()
        .and_then(|device| device.id().ok());
    let Ok(devices) = host.input_devices() else {
        return Vec::new();
    };
    devices
        .filter_map(|device| {
            let id = device.id().ok()?;
            Some(Microphone {
                name: device.description().ok()?.name().to_owned(),
                is_default: default.as_ref() == Some(&id),
                id: id.to_string(),
            })
        })
        .collect()
}

/// The chosen microphone, or the one of Windows if it is not connected.
fn find(chosen: Option<&str>) -> Option<cpal::Device> {
    let host = cpal::default_host();
    chosen
        .and_then(|id| host.device_by_id(&id.parse().ok()?))
        .or_else(|| host.default_input_device())
}

/// A running recording. Dropping it turns the microphone off.
pub struct Recording {
    /// Keeps the microphone on.
    stream: Stream,
    rate: u32,
    captured: Arc<Mutex<Captured>>,
}

#[derive(Default)]
struct Captured {
    /// One channel.
    samples: Vec<f32>,
    limit: usize,
    /// Samples before this one were already used for the level.
    measured: usize,
    failure: Option<ErrorKind>,
}

impl Recording {
    /// `microphone` is the `id` of a [`Microphone`]. Returns when it really
    /// records, so that nothing is lost of what the user says from then on.
    pub fn start(microphone: Option<&str>) -> Result<Self, VoiceError> {
        // Without it, a Mac would only record silence.
        #[cfg(target_os = "macos")]
        if !super::permission::ask() {
            return Err(VoiceError::NotAllowed);
        }
        let device = find(microphone).ok_or(VoiceError::NoMicrophone)?;
        let supported = device
            .default_input_config()
            .map_err(|error| describe(&error))?;
        let config = supported.config();
        let rate = config.sample_rate;
        let captured = Arc::new(Mutex::new(Captured {
            limit: LONGEST_SECONDS * rate as usize,
            ..Captured::default()
        }));
        let stream = match supported.sample_format() {
            SampleFormat::F32 => open::<f32>(&device, config, &captured),
            SampleFormat::I16 => open::<i16>(&device, config, &captured),
            SampleFormat::I24 => open::<cpal::I24>(&device, config, &captured),
            SampleFormat::I32 => open::<i32>(&device, config, &captured),
            _ => return Err(VoiceError::Microphone),
        };
        let stream = stream.map_err(|error| describe(&error))?;
        stream.play().map_err(|error| describe(&error))?;
        wait_for_sound(&captured, START_TIME);
        Ok(Self {
            stream,
            rate,
            captured,
        })
    }

    /// How loud it was since the last call, from 0 to about 1.
    pub fn level(&self) -> Result<f32, VoiceError> {
        lock(&self.captured).level()
    }

    /// Turns the microphone off and returns the sound for the voice service.
    pub fn finish(self) -> Result<Vec<u8>, VoiceError> {
        drop(self.stream);
        let mut captured = lock(&self.captured);
        // Text from the part before a failure is better than nothing.
        if captured.samples.is_empty() && captured.failure.is_some() {
            return Err(VoiceError::Microphone);
        }
        let samples = std::mem::take(&mut captured.samples);
        Ok(sound::to_pcm16(&sound::resample(&samples, self.rate)))
    }
}

impl Captured {
    /// Adds sound whose channels alternate. The channels are averaged.
    fn add<T: Copy>(&mut self, data: &[T], channels: usize)
    where
        f32: FromSample<T>,
    {
        let space = self.limit.saturating_sub(self.samples.len());
        let weight = 1.0 / f32::from(u16::try_from(channels).unwrap_or(1));
        let mono = data.chunks_exact(channels.max(1)).take(space).map(|frame| {
            frame
                .iter()
                .map(|&sample| f32::from_sample_(sample))
                .sum::<f32>()
                * weight
        });
        self.samples.extend(mono);
    }

    #[expect(clippy::cast_precision_loss, reason = "only a rough level")]
    fn level(&mut self) -> Result<f32, VoiceError> {
        if self.failure.is_some() {
            return Err(VoiceError::Microphone);
        }
        let new = &self.samples[self.measured..];
        let power = new.iter().map(|sample| sample * sample).sum::<f32>() / new.len().max(1) as f32;
        self.measured = self.samples.len();
        Ok(power.sqrt())
    }
}

fn open<T>(
    device: &cpal::Device,
    config: StreamConfig,
    captured: &Arc<Mutex<Captured>>,
) -> Result<Stream, Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels);
    let (sound, failure) = (Arc::clone(captured), Arc::clone(captured));
    device.build_input_stream(
        config,
        move |data: &[T], _| lock(&sound).add(data, channels),
        move |error| {
            let still_works = matches!(
                error.kind(),
                ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied
            );
            if !still_works {
                lock(&failure).failure = Some(error.kind());
            }
        },
        None,
    )
}

/// Waits until the first sound arrives. After `limit` the recording goes on
/// without it, and may still get some.
fn wait_for_sound(captured: &Mutex<Captured>, limit: Duration) {
    let started = Instant::now();
    while started.elapsed() < limit {
        let has_answered = {
            let captured = lock(captured);
            !captured.samples.is_empty() || captured.failure.is_some()
        };
        if has_answered {
            return;
        }
        thread::sleep(Duration::from_millis(5));
    }
}

fn describe(error: &Error) -> VoiceError {
    match error.kind() {
        ErrorKind::PermissionDenied => VoiceError::NotAllowed,
        ErrorKind::DeviceNotAvailable => VoiceError::NoMicrophone,
        _ => VoiceError::Microphone,
    }
}

fn lock(captured: &Mutex<Captured>) -> MutexGuard<'_, Captured> {
    captured.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn captured(limit: usize) -> Captured {
        Captured {
            limit,
            ..Captured::default()
        }
    }

    #[test]
    fn channels_are_averaged() {
        let mut sound = captured(10);
        sound.add(&[1.0_f32, 0.0, 0.5, 0.5], 2);
        sound.add(&[i16::MIN, i16::MIN], 2);
        assert_eq!(sound.samples, [0.5, 0.5, -1.0]);
    }

    #[test]
    fn a_recording_stops_growing_at_the_limit() {
        let mut sound = captured(3);
        sound.add(&[0.1_f32, 0.2], 1);
        sound.add(&[0.3_f32, 0.4], 1);
        sound.add(&[0.5_f32], 1);
        assert_eq!(sound.samples, [0.1, 0.2, 0.3]);
    }

    #[test]
    fn a_recording_starts_with_the_first_sound() {
        let sound = Arc::new(Mutex::new(captured(10)));
        let microphone = Arc::clone(&sound);
        let speaker = thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            lock(&microphone).add(&[0.5_f32], 1);
        });
        wait_for_sound(&sound, Duration::from_mins(1));
        assert_eq!(lock(&sound).samples, [0.5]);
        speaker.join().unwrap();
    }

    #[test]
    fn a_silent_microphone_does_not_block_forever() {
        wait_for_sound(&Mutex::new(captured(10)), Duration::from_millis(20));
    }

    #[test]
    fn the_level_covers_only_new_sound() {
        let mut sound = captured(10);
        assert_eq!(sound.level().ok(), Some(0.0));
        sound.add(&[0.5_f32, -0.5], 1);
        assert_eq!(sound.level().ok(), Some(0.5));
        assert_eq!(sound.level().ok(), Some(0.0));
        sound.failure = Some(ErrorKind::DeviceNotAvailable);
        assert!(sound.level().is_err());
    }
}
