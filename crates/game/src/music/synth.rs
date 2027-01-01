//! Composes the soundtrack in code. Every piece is a loop without a seam: notes that ring past
//! its end continue at its beginning.

use std::f32::consts::TAU;

use emberfall_core::noise::Rng;

pub const SAMPLE_RATE: u32 = 32_000;
const RATE: f32 = SAMPLE_RATE as f32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mood {
    Wilds,
    Settlement,
    Battle,
}

impl Mood {
    pub const ALL: [Self; 3] = [Self::Wilds, Self::Settlement, Self::Battle];
}

/// Renders a piece to samples between -1 and 1.
pub fn compose(mood: Mood) -> Vec<f32> {
    match mood {
        Mood::Wilds => wilds(),
        Mood::Settlement => settlement(),
        Mood::Battle => battle(),
    }
}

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

struct Loop(Vec<f32>);

impl Loop {
    fn new(seconds: f32) -> Self {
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
    fn pad(&mut self, start: f32, seconds: f32, note: i32, volume: f32) {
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

    /// A plucked string (Karplus-Strong).
    fn pluck(&mut self, start: f32, note: i32, volume: f32, seconds: f32) {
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
    fn flute(&mut self, start: f32, seconds: f32, note: i32, volume: f32) {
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
    fn bell(&mut self, start: f32, note: i32, volume: f32) {
        let base = pitch(note);
        self.add(start, 7.0, |t| {
            let partial =
                |ratio: f32, decay: f32| (TAU * base * ratio * t).sin() * (-t * decay).exp();
            let strike = partial(1.0, 0.7) + 0.5 * partial(2.76, 1.3) + 0.25 * partial(5.4, 2.6);
            volume * strike * (t / 0.005).min(1.0) * (7.0 - t).min(1.0)
        });
    }

    fn drum(&mut self, start: f32, volume: f32) {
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
    fn bow(&mut self, start: f32, seconds: f32, note: i32, volume: f32) {
        let base = pitch(note);
        self.add(start, seconds, |t| {
            let envelope = (t / 0.02).min(1.0) * ((seconds - t) / 0.06).clamp(0.0, 1.0);
            let bright: f32 = (1..=7)
                .map(|n| (TAU * base * n as f32 * t).sin() / n as f32)
                .sum();
            volume * envelope * bright * (1.0 - 0.4 * t / seconds)
        });
    }

    /// Wind: filtered noise that swells and falls. Whole swells per loop keep the seam silent.
    fn wind(&mut self, volume: f32) {
        let seconds = self.0.len() as f32 / RATE;
        let mut rng = Rng::new(0x817D);
        let (mut low, mut lower) = (0.0, 0.0);
        self.add(0.0, seconds, |t| {
            let swell = 0.5 - 0.5 * (TAU * 5.0 * t / seconds).cos();
            let cutoff = 0.02 + 0.05 * swell;
            low += cutoff * (rng.range(-1.0, 1.0) - low);
            lower += cutoff * (low - lower);
            volume * lower * swell
        });
    }

    /// Adds a room around everything and brings the piece to a common level.
    fn finish(mut self, room: f32, loudness: f32) -> Vec<f32> {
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

/// D minor, slow and empty: a low drone, drifting chords, wind and a few lonely notes.
fn wilds() -> Vec<f32> {
    const BAR: f32 = 9.0;
    // D minor, B flat, G minor, A suspended, D minor, F, E half-diminished, A.
    const CHORDS: [[i32; 4]; 8] = [
        [38, 50, 57, 65],
        [34, 50, 58, 65],
        [31, 50, 55, 62],
        [33, 52, 57, 62],
        [38, 50, 57, 69],
        [29, 48, 57, 65],
        [28, 50, 55, 58],
        [33, 49, 57, 64],
    ];
    let mut piece = Loop::new(BAR * CHORDS.len() as f32);
    for (bar, chord) in CHORDS.iter().enumerate() {
        let start = bar as f32 * BAR;
        for (voice, note) in chord.iter().enumerate() {
            piece.pad(start, BAR, *note, if voice == 0 { 0.34 } else { 0.15 });
        }
    }
    // Times in bars.
    for (at, note) in [
        (0.4, 74),
        (0.75, 77),
        (1.5, 70),
        (2.3, 67),
        (2.6, 74),
        (3.5, 69),
        (4.35, 81),
        (4.7, 77),
        (5.5, 72),
        (6.4, 70),
        (6.75, 67),
        (7.45, 73),
    ] {
        piece.pluck(at * BAR, note, 0.42, 5.0);
    }
    for (at, note) in [(1.0, 62), (3.0, 57), (5.0, 65), (7.0, 61)] {
        piece.bell(at * BAR, note, 0.10);
    }
    for (at, length, note) in [
        (4.0, 3.2, 69),
        (4.42, 1.6, 72),
        (4.64, 4.5, 74),
        (5.25, 2.6, 72),
        (5.6, 4.6, 69),
        (6.2, 3.4, 67),
        (6.66, 2.2, 65),
        (7.0, 5.5, 64),
    ] {
        piece.flute(at * BAR, length, note, 0.11);
    }
    piece.wind(1.6);
    piece.finish(0.8, 0.13)
}

/// A walking lute and a flute by the fire, in F major.
fn settlement() -> Vec<f32> {
    const BEAT: f32 = 60.0 / 84.0;
    // Three beats a bar: F, C, D minor, B flat, F, B flat, C, F.
    const CHORDS: [[i32; 4]; 8] = [
        [41, 57, 60, 65],
        [36, 55, 60, 64],
        [38, 57, 62, 65],
        [34, 58, 62, 65],
        [41, 57, 60, 69],
        [34, 58, 62, 70],
        [36, 55, 64, 67],
        [41, 57, 60, 65],
    ];
    let bars = CHORDS.len() * 2;
    let mut piece = Loop::new(bars as f32 * 3.0 * BEAT);
    for bar in 0..bars {
        let chord = CHORDS[bar % CHORDS.len()];
        let start = bar as f32 * 3.0 * BEAT;
        for note in [chord[0] + 12, chord[1], chord[2]] {
            piece.pad(start, 3.0 * BEAT, note, 0.05);
        }
        piece.pluck(start, chord[0], 0.5, 2.6);
        for (i, voice) in [1, 2, 3, 2, 1].into_iter().enumerate() {
            let at = start + (i + 1) as f32 * BEAT / 2.0;
            piece.pluck(at, chord[voice], 0.34, 1.8);
        }
    }
    // The tune enters with the second round. Beats, length, note.
    let tune = [
        (0.0, 2.0, 72),
        (2.0, 1.0, 74),
        (3.0, 2.0, 76),
        (5.0, 1.0, 72),
        (6.0, 2.0, 77),
        (8.0, 1.0, 76),
        (9.0, 3.0, 74),
        (12.0, 1.5, 72),
        (13.5, 0.5, 74),
        (14.0, 1.0, 72),
        (15.0, 2.0, 70),
        (17.0, 1.0, 69),
        (18.0, 2.0, 67),
        (20.0, 1.0, 64),
        (21.0, 2.8, 65),
    ];
    for (at, length, note) in tune {
        piece.flute((24.0 + at) * BEAT, length * BEAT * 0.95, note, 0.17);
    }
    piece.finish(0.45, 0.13)
}

/// Driving strings and drums in D minor.
fn battle() -> Vec<f32> {
    const BEAT: f32 = 60.0 / 138.0;
    const ROOTS: [i32; 8] = [38, 38, 34, 36, 38, 38, 31, 33];
    let mut piece = Loop::new(ROOTS.len() as f32 * 4.0 * BEAT);
    for (bar, root) in ROOTS.into_iter().enumerate() {
        let start = bar as f32 * 4.0 * BEAT;
        // Eighths grouped 3-3-2.
        for eighth in 0..8 {
            let accent = matches!(eighth, 0 | 3 | 6);
            let at = start + eighth as f32 * BEAT / 2.0;
            let note = if accent { root } else { root + 12 };
            piece.bow(at, BEAT * 0.45, note, if accent { 0.34 } else { 0.18 });
            if accent {
                piece.drum(at, 0.85);
            }
        }
        piece.drum(start + 3.5 * BEAT, 0.5);
        // The chord of A is major, all others are built on a fifth.
        let third = if root == 33 { 28 } else { 31 };
        for note in [root + 24, root + third, root + 36] {
            piece.pad(start, 4.0 * BEAT - 1.5, note, 0.07);
        }
    }
    for (at, length, note) in [
        (0.0, 3.0, 62),
        (3.0, 1.0, 65),
        (4.0, 4.0, 69),
        (8.0, 3.0, 70),
        (11.0, 1.0, 69),
        (12.0, 4.0, 67),
        (16.0, 3.0, 69),
        (19.0, 1.0, 72),
        (20.0, 4.0, 74),
        (24.0, 2.0, 70),
        (26.0, 2.0, 67),
        (28.0, 4.0, 69),
    ] {
        piece.bow(at * BEAT, length * BEAT, note, 0.13);
    }
    piece.finish(0.35, 0.15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_is_audible_and_never_overdriven() {
        for mood in Mood::ALL {
            let piece = compose(mood);
            let peak = piece.iter().fold(0.0_f32, |peak, s| peak.max(s.abs()));
            assert!(piece.iter().all(|sample| sample.is_finite()));
            assert!((0.2..0.95).contains(&peak), "{mood:?} peaks at {peak}");
            // No stretch of two seconds falls silent.
            for part in piece.as_chunks::<{ 2 * SAMPLE_RATE as usize }>().0 {
                let power = part.iter().map(|s| s * s).sum::<f32>() / part.len() as f32;
                assert!(power.sqrt() > 0.015, "{mood:?} falls silent");
            }
        }
    }

    #[test]
    fn loops_have_no_click_at_the_seam() {
        for mood in Mood::ALL {
            let piece = compose(mood);
            let steps = piece.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            let largest = steps.fold(0.0_f32, f32::max);
            let seam = (piece[0] - piece[piece.len() - 1]).abs();
            assert!(seam <= largest, "{mood:?}: {seam} against {largest}");
        }
    }

    #[test]
    fn wav_files_declare_their_true_size() {
        let wav = to_wav(&[0.0, 1.0, -1.0]);
        assert_eq!(wav.len(), 44 + 6);
        assert_eq!(&wav[4..8], (wav.len() as u32 - 8).to_le_bytes());
        assert_eq!(&wav[40..44], 6u32.to_le_bytes());
        assert_eq!(&wav[46..48], 32_767i16.to_le_bytes());
    }
}
