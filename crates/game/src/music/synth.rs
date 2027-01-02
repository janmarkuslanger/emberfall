//! The instruments. Everything is played into a loop without a seam: notes that ring past its end
//! continue at its beginning.

use std::f32::consts::TAU;

use emberfall_core::noise::Rng;

pub const SAMPLE_RATE: u32 = 32_000;
const RATE: f32 = SAMPLE_RATE as f32;

/// Packs samples into a 16 bit mono WAV file.
pub fn to_wav(samples: &[f32]) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut wav = Vec::with_capacity(44 + size as usize);
    wav.extend(b"RIFF");
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(SAMPLE_RATE.to_le_bytes());
    wav.extend((SAMPLE_RATE * 2).to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(size.to_le_bytes());
    for sample in samples {
        wav.extend(((sample.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
    }
    wav
}

/// Frequency of a MIDI note number.
fn pitch(note: i32) -> f32 {
    440.0 * 2f32.powf((note - 69) as f32 / 12.0)
}

pub struct Loop(Vec<f32>);

impl Loop {
    pub fn new(seconds: f32) -> Self {
        Self(vec![0.0; (seconds * RATE) as usize])
    }

    /// Mixes in a sound that starts at a time and wraps around the end.
    fn add(&mut self, start: f32, seconds: f32, mut voice: impl FnMut(f32) -> f32) {
        let first = (start * RATE) as usize;
        let length = self.0.len();
        for i in 0..(seconds * RATE) as usize {
            self.0[(first + i) % length] += voice(i as f32 / RATE);
        }
    }

    /// A slow, breathing string-like chord tone made of two slightly detuned voices.
    pub fn pad(&mut self, start: f32, seconds: f32, note: i32, volume: f32) {
        let base = pitch(note);
        // It fades out under the next chord.
        let total = seconds + 2.5;
        self.add(start, total, |t| {
            let envelope = (t / 2.5).min(1.0) * ((total - t) / 2.5).clamp(0.0, 1.0);
            let sway = 1.0 + 0.15 * (TAU * 0.13 * t + note as f32).sin();
            let voice = |detune: f32| {
                let phase = TAU * base * detune * t;
                phase.sin()
                    + 0.45 * (2.0 * phase).sin()
                    + 0.2 * (3.0 * phase).sin()
                    + 0.08 * (4.0 * phase).sin()
            };
            volume * envelope * sway * (voice(0.9985) + voice(1.0015)) * 0.5
        });
    }

    /// Voices that sing without words, somewhere far off.
    pub fn choir(&mut self, start: f32, seconds: f32, note: i32, volume: f32) {
        let base = pitch(note);
        // What makes a tone sound sung: the mouth lets only some of its overtones through.
        let overtones: Vec<f32> = (1..=14)
            .map(|n| {
                let height = base * n as f32;
                let near = |middle: f32, width: f32| (-((height - middle) / width).powi(2)).exp();
                near(430.0, 170.0) + 0.55 * near(820.0, 150.0) + 0.12 * near(2600.0, 420.0)
            })
            .collect();
        let total = seconds + 2.0;
        for (singer, detune) in [0.994, 1.0, 1.007].into_iter().enumerate() {
            let mut phase = singer as f32 * 2.1;
            self.add(start, total, |t| {
                let rate = 4.3 + singer as f32 * 0.5;
                let vibrato = 1.0 + 0.006 * (TAU * rate * t + singer as f32).sin();
                phase += TAU * base * detune * vibrato / RATE;
                let envelope = (t / 2.0).min(1.0) * ((total - t) / 2.0).clamp(0.0, 1.0);
                let sung: f32 = overtones
                    .iter()
                    .zip(1..)
                    .map(|(share, n)| share * (phase * n as f32).sin())
                    .sum();
                volume * envelope * sung * 0.5
            });
        }
    }

    /// A plucked string (Karplus-Strong).
    pub fn pluck(&mut self, start: f32, note: i32, volume: f32, seconds: f32) {
        let period = (RATE / pitch(note)) as usize;
        let mut rng = Rng::new(note as u64);
        let mut string: Vec<f32> = (0..period).map(|_| rng.range(-1.0, 1.0)).collect();
        // Soften the attack.
        for _ in 0..3 {
            for i in 0..period {
                string[i] = 0.5 * (string[i] + string[(i + 1) % period]);
            }
        }
        let mut at = 0;
        self.add(start, seconds, |t| {
            let next = (at + 1) % period;
            let out = string[at];
            string[at] = 0.4985 * (out + string[next]);
            at = next;
            out * volume * ((seconds - t) / 0.3).clamp(0.0, 1.0)
        });
    }

    /// A breathy wooden flute with vibrato.
    pub fn flute(&mut self, start: f32, seconds: f32, note: i32, volume: f32) {
        let base = pitch(note);
        let mut phase = 0.0;
        let mut rng = Rng::new(note as u64 ^ 0xF1);
        self.add(start, seconds, |t| {
            let vibrato = 1.0 + 0.004 * (TAU * 4.8 * t).sin() * (t * 2.0).min(1.0);
            phase += TAU * base * vibrato / RATE;
            let envelope = (t / 0.12).min(1.0) * ((seconds - t) / 0.25).clamp(0.0, 1.0);
            let breath = rng.range(-0.04, 0.04);
            volume * envelope * (phase.sin() + 0.18 * (2.0 * phase).sin() + breath)
        });
    }

    /// A distant bell with inharmonic overtones.
    pub fn bell(&mut self, start: f32, note: i32, volume: f32) {
        let base = pitch(note);
        self.add(start, 7.0, |t| {
            let partial =
                |ratio: f32, decay: f32| (TAU * base * ratio * t).sin() * (-t * decay).exp();
            let strike = partial(1.0, 0.7) + 0.5 * partial(2.76, 1.3) + 0.25 * partial(5.4, 2.6);
            volume * strike * (t / 0.005).min(1.0) * (7.0 - t).min(1.0)
        });
    }

    /// Chords of slow strings, one after the other. The first note of each is the bass.
    pub fn chords(&mut self, bar: f32, chords: &[[i32; 4]], bass: f32, upper: f32) {
        for (i, chord) in chords.iter().enumerate() {
            for (voice, note) in chord.iter().enumerate() {
                let volume = if voice == 0 { bass } else { upper };
                self.pad(i as f32 * bar, bar, *note, volume);
            }
        }
    }

    pub fn drum(&mut self, start: f32, volume: f32) {
        let mut rng = Rng::new(start.to_bits() as u64);
        let mut phase = 0.0;
        self.add(start, 0.7, |t| {
            phase += TAU * (48.0 + 60.0 * (-t * 22.0).exp()) / RATE;
            let skin = phase.sin() * (-t * 6.5).exp();
            let stick = rng.range(-1.0, 1.0) * (-t * 70.0).exp() * 0.35;
            volume * (skin + stick)
        });
    }

    /// A short bowed bass note, the engine of the battle music.
    pub fn bow(&mut self, start: f32, seconds: f32, note: i32, volume: f32) {
        let base = pitch(note);
        self.add(start, seconds, |t| {
            let envelope = (t / 0.02).min(1.0) * ((seconds - t) / 0.06).clamp(0.0, 1.0);
            let bright: f32 = (1..=7)
                .map(|n| (TAU * base * n as f32 * t).sin() / n as f32)
                .sum();
            volume * envelope * bright * (1.0 - 0.4 * t / seconds)
        });
    }

    /// Wind or surf: filtered noise that swells and falls. Whole swells per loop keep the seam
    /// silent.
    pub fn wind(&mut self, volume: f32, swells: u32) {
        let seconds = self.0.len() as f32 / RATE;
        let mut rng = Rng::new(0x817D);
        let (mut low, mut lower) = (0.0, 0.0);
        self.add(0.0, seconds, |t| {
            let swell = 0.5 - 0.5 * (TAU * swells as f32 * t / seconds).cos();
            let cutoff = 0.02 + 0.05 * swell;
            low += cutoff * (rng.range(-1.0, 1.0) - low);
            lower += cutoff * (low - lower);
            volume * lower * swell
        });
    }

    /// Adds a room around everything and brings the piece to a common level.
    pub fn finish(mut self, room: f32, loudness: f32) -> Vec<f32> {
        let dry = self.0.clone();
        let length = dry.len();
        // Echoes at unrelated distances blur into reverberation.
        for (milliseconds, share) in [
            (67, 0.50),
            (113, 0.42),
            (179, 0.34),
            (263, 0.27),
            (389, 0.20),
            (557, 0.14),
            (797, 0.09),
        ] {
            let delay = milliseconds * SAMPLE_RATE as usize / 1000;
            for (i, sample) in dry.iter().enumerate() {
                self.0[(i + delay) % length] += sample * share * room;
            }
        }
        let power = self.0.iter().map(|s| s * s).sum::<f32>() / length as f32;
        let gain = loudness / power.sqrt().max(1e-6);
        // Soft clipping tames the few peaks that remain.
        self.0.iter().map(|s| (s * gain).tanh()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_files_declare_their_true_size() {
        let wav = to_wav(&[0.0, 1.0, -1.0]);
        assert_eq!(wav.len(), 44 + 6);
        assert_eq!(&wav[4..8], (wav.len() as u32 - 8).to_le_bytes());
        assert_eq!(&wav[40..44], 6u32.to_le_bytes());
        assert_eq!(&wav[46..48], 32_767i16.to_le_bytes());
    }
}
