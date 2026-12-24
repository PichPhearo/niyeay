//! Turns recorded sound into the form the voice service expects: 16 kHz, one
//! channel, 16 bits.

use std::f32::consts::PI;

pub const VOICE_RATE: u32 = 16_000;

/// Zero crossings of the filter on each side. More keep high tones better, but
/// take longer.
const CROSSINGS: f32 = 16.0;
/// Where the filter starts to cut, as a part of the highest possible tone.
const CUTOFF: f32 = 0.92;

/// Changes the sample rate to [`VOICE_RATE`].
///
/// Every new sample is a weighted sum of the old samples around it. The weights
/// (a windowed sinc) also remove tones that are too high for the new rate,
/// which would otherwise come back as noise. The new samples fall on only a few
/// different places between two old ones, so the weights are computed once for
/// each of these places.
pub fn resample(samples: &[f32], rate: u32) -> Vec<f32> {
    if rate == VOICE_RATE || rate == 0 {
        return samples.to_vec();
    }
    let divisor = greatest_common_divisor(rate, VOICE_RATE);
    let (step, places) = ((rate / divisor) as usize, (VOICE_RATE / divisor) as usize);
    let scale = (to_f32(VOICE_RATE) / to_f32(rate)).min(1.0);
    let reach = (CROSSINGS / scale).ceil();
    let filters: Vec<Vec<f32>> = (0..places)
        .map(|place| weights(index_to_f32(place) / index_to_f32(places), scale, reach))
        .collect();
    let reach = filters[0].len() / 2;

    let count = (samples.len() * places).div_ceil(step);
    (0..count)
        .map(|index| {
            let (whole, place) = (index * step / places, index * step % places);
            // The first weight belongs to the sample `reach - 1` before `whole`.
            let skipped = (reach - 1).saturating_sub(whole);
            let first = (whole + 1 + skipped) - reach;
            let near = samples.get(first..).unwrap_or_default();
            let weights = &filters[place][skipped..];
            near.iter().zip(weights).map(|(a, b)| a * b).sum()
        })
        .collect()
}

/// Weights for the old samples around a new one, `offset` after an old sample.
fn weights(offset: f32, scale: f32, reach: f32) -> Vec<f32> {
    let cutoff = scale * CUTOFF;
    let mut weights = Vec::new();
    let mut distance = 1.0 - reach - offset;
    while distance <= reach - offset {
        let angle = PI * distance * cutoff;
        let sinc = if angle.abs() < 1e-4 {
            1.0
        } else {
            angle.sin() / angle
        };
        let window = 0.5 + 0.5 * (PI * distance / (reach + 1.0)).cos();
        weights.push(sinc * window);
        distance += 1.0;
    }
    let sum: f32 = weights.iter().sum();
    for weight in &mut weights {
        *weight /= sum;
    }
    weights
}

/// 16-bit little-endian bytes.
pub fn to_pcm16(samples: &[f32]) -> Vec<u8> {
    samples
        .iter()
        .flat_map(|sample| {
            let scaled = (sample * 32_768.0).round().clamp(-32_768.0, 32_767.0);
            #[expect(clippy::cast_possible_truncation, reason = "clamped to the range")]
            let sample = scaled as i16;
            sample.to_le_bytes()
        })
        .collect()
}

fn greatest_common_divisor(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        greatest_common_divisor(b, a % b)
    }
}

#[expect(clippy::cast_precision_loss, reason = "sample rates are small")]
fn to_f32(rate: u32) -> f32 {
    rate as f32
}

#[expect(clippy::cast_precision_loss, reason = "smaller than the sample rate")]
fn index_to_f32(index: usize) -> f32 {
    index as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(frequency: f32, rate: u32, seconds: f32) -> Vec<f32> {
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let count = (to_f32(rate) * seconds) as usize;
        (0..count)
            .map(|index| 0.5 * (2.0 * PI * frequency * index_to_f32(index) / to_f32(rate)).sin())
            .collect()
    }

    /// The loudest difference, without the edges, where the sound begins and ends.
    fn difference(a: &[f32], b: &[f32]) -> f32 {
        let inner = 100..a.len().min(b.len()) - 100;
        a[inner.clone()]
            .iter()
            .zip(&b[inner])
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max)
    }

    #[test]
    fn speech_tones_stay_the_same_at_every_rate() {
        for rate in [8_000, 11_025, 22_050, 32_000, 44_100, 48_000, 96_000] {
            for frequency in [100.0, 1_000.0, 3_000.0] {
                let changed = resample(&tone(frequency, rate, 0.5), rate);
                let expected = tone(frequency, VOICE_RATE, 0.5);
                assert!(changed.len().abs_diff(expected.len()) <= 2, "{rate}");
                let error = difference(&changed, &expected);
                assert!(error < 0.01, "{frequency} Hz at {rate}: {error}");
            }
        }
    }

    #[test]
    fn tones_that_are_too_high_disappear() {
        for rate in [44_100, 48_000] {
            let changed = resample(&tone(10_000.0, rate, 0.5), rate);
            let silence = vec![0.0; changed.len()];
            assert!(difference(&changed, &silence) < 0.01, "{rate}");
        }
    }

    #[test]
    fn short_and_empty_sounds_work() {
        assert!(resample(&[], 48_000).is_empty());
        assert_eq!(resample(&[0.5], 48_000).len(), 1);
        assert_eq!(resample(&[0.1, 0.2], VOICE_RATE), [0.1, 0.2]);
    }

    #[test]
    fn loud_sound_is_limited_to_16_bits() {
        let bytes = to_pcm16(&[0.0, 0.5, 1.5, -1.5]);
        let samples: Vec<i16> = bytes
            .as_chunks()
            .0
            .iter()
            .map(|pair| i16::from_le_bytes(*pair))
            .collect();
        assert_eq!(samples, [0, 16_384, i16::MAX, i16::MIN]);
    }
}
