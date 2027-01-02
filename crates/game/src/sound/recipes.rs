//! How every sound is made: short bursts of noise and a few notes, without any recordings.

use std::f32::consts::{PI, TAU};

use emberfall_core::noise::Rng;
use emberfall_core::weapon::Element;

use super::{Sound, Voice};
use crate::music::SAMPLE_RATE;

const RATE: f32 = SAMPLE_RATE as f32;

fn render(seconds: f32, voice: impl FnMut(f32) -> f32) -> Vec<f32> {
    let count = (seconds * RATE) as usize;
    (0..count).map(|i| i as f32 / RATE).map(voice).collect()
}

/// Noise without what is above and, more gently, below a pitch. The pitch may change.
struct Breath {
    dice: Rng,
    low: f32,
    lower: f32,
}

impl Breath {
    fn new(seed: u64) -> Self {
        Self {
            dice: Rng::new(seed),
            low: 0.0,
            lower: 0.0,
        }
    }

    fn at(&mut self, pitch: f32) -> f32 {
        let share = (TAU * pitch / RATE).min(1.0);
        self.low += share * (self.dice.range(-1.0, 1.0) - self.low);
        self.lower += share * 0.3 * (self.low - self.lower);
        // What is left of the noise is quieter the lower it is.
        (self.low - self.lower) / share.sqrt()
    }
}

/// Rises and falls once.
fn swell(t: f32, seconds: f32) -> f32 {
    (PI * t / seconds).sin().max(0.0)
}

/// A tone that slides from one pitch to another and dies away.
fn thump(t: f32, from: f32, to: f32, decay: f32) -> f32 {
    // The phase is the integral of the pitch.
    let fall = 30.0;
    let phase = to * t + (from - to) * (1.0 - (-fall * t).exp()) / fall;
    (TAU * phase).sin() * (-decay * t).exp()
}

/// A struck bell or coin.
fn ping(t: f32, pitch: f32, decay: f32) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    let tone = (TAU * pitch * t).sin() + 0.4 * (TAU * pitch * 2.76 * t).sin() * (-decay * t).exp();
    tone * (-decay * t).exp() * (t / 0.002).min(1.0)
}

/// How somebody breathes out at one moment of a shout.
struct Breathing {
    pitch: f32,
    strength: f32,
    /// The share of air that only rushes past.
    air: f32,
    /// How much the pitch trembles.
    roughness: f32,
}

/// Where a mouth resounds: pitch, width and strength of each place.
type Mouth = [(f32, f32, f32); 3];

/// The pitch of a human voice and the mouth it comes from, wide open.
fn throat(voice: Voice) -> (f32, Mouth) {
    match voice {
        Voice::Woman => (
            300.0,
            [
                (850.0, 110.0, 1.0),
                (1250.0, 130.0, 0.6),
                (2800.0, 220.0, 0.25),
            ],
        ),
        _ => (
            165.0,
            [
                (720.0, 90.0, 1.0),
                (1100.0, 110.0, 0.6),
                (2450.0, 200.0, 0.25),
            ],
        ),
    }
}

/// A voice: a buzz from the throat, mixed with air and shaped by the mouth. It is as loud as
/// `peak` at its loudest.
fn voiced(
    peak: f32,
    seconds: f32,
    mouth: &Mouth,
    mut breathe: impl FnMut(f32) -> Breathing,
) -> Vec<f32> {
    let mut dice = Rng::new(53);
    let (mut phase, mut tremble) = (0.0f32, 0.0f32);
    let mut echoes = [[0.0f32; 2]; 3];
    let mut samples = render(seconds, |t| {
        let breath = breathe(t);
        tremble += 0.02 * (dice.range(-1.0, 1.0) - tremble);
        phase = (phase + breath.pitch * (1.0 + 4.0 * breath.roughness * tremble) / RATE).fract();
        let buzz = (1.0 - 2.0 * phase) * (1.0 - breath.air);
        let source = breath.strength * (buzz + breath.air * dice.range(-1.0, 1.0));
        let ring = |((pitch, width, share), echo): (&(f32, f32, f32), &mut [f32; 2])| {
            let decay = (-PI * width / RATE).exp();
            let now = (1.0 - decay) * source + 2.0 * decay * (TAU * pitch / RATE).cos() * echo[0]
                - decay * decay * echo[1];
            *echo = [now, echo[0]];
            share * now
        };
        mouth.iter().zip(&mut echoes).map(ring).sum()
    });
    let loudest = samples
        .iter()
        .fold(f32::EPSILON, |most, s| most.max(s.abs()));
    samples
        .iter_mut()
        .for_each(|sample| *sample *= peak / loudest);
    samples
}

pub fn compose(sound: Sound) -> Vec<f32> {
    let mut breath = Breath::new(31);
    let mut samples = match sound {
        Sound::Swing => render(0.2, |t| {
            0.5 * swell(t, 0.2).powi(2) * breath.at(700.0 + 1500.0 * swell(t, 0.2))
        }),
        Sound::Dash => render(0.28, |t| {
            0.35 * swell(t, 0.28) * breath.at(900.0 - 2000.0 * t)
        }),
        Sound::Arrow => render(0.3, |t| {
            let string = thump(t, 210.0, 150.0, 20.0) + 0.5 * thump(t, 420.0, 310.0, 28.0);
            0.5 * string + 0.25 * swell(t, 0.3) * breath.at(2200.0)
        }),
        Sound::Spell(Element::Fire) => render(0.5, |t| {
            let roar = (t / 0.04).min(1.0) * (-6.0 * t).exp();
            0.8 * roar * breath.at(260.0 + 700.0 * (-8.0 * t).exp())
        }),
        Sound::Spell(Element::Lightning) => {
            let mut dice = Rng::new(77);
            let mut spark = 0.0f32;
            render(0.32, |t| {
                // Short discharges, one after the other.
                if dice.chance(0.006) {
                    spark = 1.0;
                }
                spark *= 0.994;
                let buzz = (TAU * 95.0 * t).sin().signum() * 0.2;
                0.6 * (-7.0 * t).exp() * (spark * breath.at(4200.0) + buzz)
            })
        }
        Sound::Spell(Element::Wind) => render(0.55, |t| {
            0.55 * swell(t, 0.55) * breath.at(350.0 + 900.0 * swell(t, 0.55))
        }),
        Sound::Hit => render(0.18, |t| {
            0.7 * thump(t, 190.0, 70.0, 24.0) + 0.5 * (-60.0 * t).exp() * breath.at(1800.0)
        }),
        Sound::Hurt => render(0.3, |t| {
            0.8 * thump(t, 150.0, 52.0, 13.0) + 0.4 * (-35.0 * t).exp() * breath.at(600.0)
        }),
        Sound::Fallen => render(2.0, |t| {
            0.45 * ping(t, 98.0, 1.8) + 0.3 * ping(t - 0.5, 92.5, 2.2)
        }),
        // Steps are heard all the time, so they are dull and hardly there.
        Sound::Step => render(0.11, |t| 0.09 * swell(t, 0.11).powi(2) * breath.at(260.0)),
        Sound::HardStep => render(0.09, |t| {
            0.08 * swell(t, 0.03) * thump(t, 170.0, 95.0, 45.0)
                + 0.05 * swell(t, 0.09).powi(2) * breath.at(600.0)
        }),
        Sound::Splash => render(0.5, |t| {
            0.16 * swell(t, 0.5) * breath.at(500.0 + 900.0 * swell(t, 0.5))
        }),
        // "Ha!"
        Sound::Shout(voice) => {
            let (pitch, mouth) = throat(voice);
            voiced(0.42, 0.34, &mouth, |t| Breathing {
                pitch: pitch * (1.0 + 0.35 * swell(t, 0.34) - 0.5 * t),
                strength: (t / 0.025).min(1.0) * (-9.0 * t).exp(),
                air: 0.5 * (-40.0 * t).exp() + 0.08,
                roughness: 0.25,
            })
        }
        Sound::Call(Voice::Growl) => {
            let mouth = [
                (260.0, 120.0, 1.0),
                (620.0, 200.0, 0.6),
                (1300.0, 400.0, 0.2),
            ];
            voiced(0.34, 0.9, &mouth, |t| Breathing {
                pitch: 74.0 + 26.0 * swell(t, 0.9),
                strength: swell(t, 0.9).sqrt() * (1.0 + 0.5 * (TAU * 27.0 * t).sin()),
                air: 0.5,
                roughness: 0.8,
            })
        }
        Sound::Call(Voice::Moan) => {
            let mouth = [
                (330.0, 70.0, 1.0),
                (640.0, 90.0, 0.5),
                (2300.0, 300.0, 0.06),
            ];
            voiced(0.3, 1.3, &mouth, |t| Breathing {
                pitch: 118.0 - 30.0 * t + 4.0 * (TAU * 4.5 * t).sin(),
                strength: swell(t, 1.3),
                air: 0.35,
                roughness: 0.2,
            })
        }
        Sound::Call(Voice::Hiss) => render(0.5, |t| {
            let rattle = 0.75 + 0.25 * (TAU * 38.0 * t).sin();
            0.3 * swell(t, 0.5) * rattle * breath.at(5200.0)
        }),
        // "Hey!"
        Sound::Call(voice) => {
            let (pitch, mouth) = throat(voice);
            voiced(0.34, 0.5, &mouth, |t| Breathing {
                pitch: pitch * (0.9 + 0.5 * swell(t, 0.6)),
                strength: (t / 0.03).min(1.0) * (1.0 - t / 0.5).max(0.0).sqrt(),
                air: 0.5 * (-30.0 * t).exp() + 0.08,
                roughness: 0.3,
            })
        }
        Sound::Door => render(0.55, |t| {
            let creak = (TAU * (170.0 + 60.0 * t) * t).sin().powi(7) * swell(t, 0.4) * 0.16;
            let latch = if t < 0.33 {
                0.0
            } else {
                thump(t - 0.33, 170.0, 80.0, 26.0)
            };
            let creak = if t < 0.4 { creak } else { 0.0 };
            creak + 0.7 * latch + 0.3 * (-70.0 * t).exp() * breath.at(900.0)
        }),
        Sound::Coins => render(0.5, |t| {
            let coins = [(0.0, 2100.0), (0.07, 2640.0), (0.13, 2350.0)];
            let ring = |(start, pitch)| ping(t - start, pitch, 16.0);
            0.16 * coins.into_iter().map(ring).sum::<f32>()
        }),
        Sound::Drink => render(0.5, |t| {
            // Three gulps, each rising a little.
            let gulp = t % 0.16;
            let is_over = t >= 0.48;
            let tone = (TAU * (240.0 + 900.0 * gulp) * gulp).sin() * swell(gulp, 0.11);
            if is_over || gulp > 0.11 {
                0.0
            } else {
                0.4 * tone
            }
        }),
        Sound::Page => render(0.05, |t| 0.18 * (-90.0 * t).exp() * breath.at(2600.0)),
        Sound::Quest => render(1.4, |t| {
            0.2 * (ping(t, 440.0, 3.2) + ping(t - 0.16, 659.3, 3.2))
        }),
        Sound::Finished => render(2.0, |t| {
            let notes = [(0.0, 329.6), (0.14, 440.0), (0.28, 523.3), (0.42, 659.3)];
            let ring = |(start, pitch)| ping(t - start, pitch, 2.4);
            0.15 * notes.into_iter().map(ring).sum::<f32>()
        }),
        Sound::Level => render(2.2, |t| {
            let notes = [
                (0.0, 293.7),
                (0.1, 440.0),
                (0.2, 587.3),
                (0.3, 740.0),
                (0.45, 880.0),
            ];
            let ring = |(start, pitch)| ping(t - start, pitch, 2.2);
            0.14 * notes.into_iter().map(ring).sum::<f32>()
        }),
    };
    // No sound may end with a click.
    let fade = (0.01 * RATE) as usize;
    for (i, sample) in samples.iter_mut().rev().take(fade).enumerate() {
        *sample *= i as f32 / fade as f32;
    }
    samples
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_quieter_than_everything_that_matters() {
        let loudness = |sound| {
            let samples = compose(sound);
            samples.iter().map(|sample| sample * sample).sum::<f32>()
        };
        for step in [Sound::Step, Sound::HardStep] {
            for other in [Sound::Hit, Sound::Swing, Sound::Shout(Voice::Man)] {
                assert!(
                    loudness(step) * 10.0 < loudness(other),
                    "{step:?} {other:?}"
                );
            }
        }
    }

    #[test]
    fn every_sound_can_be_heard_ends_quietly_and_is_not_distorted() {
        for sound in Sound::ALL {
            let samples = compose(sound);
            let peak = samples.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
            assert!((0.01..1.0).contains(&peak), "{sound:?} peaks at {peak}");
            assert!(samples.iter().all(|sample| sample.is_finite()));
            assert!(samples.last().unwrap().abs() < 0.001, "{sound:?}");
            assert!(samples.len() < 3 * SAMPLE_RATE as usize, "{sound:?}");
        }
    }
}
