//! What the country sounds like after dark. Every piece keeps the instrument of its day, but there is
//! no tune left: low strings that rub against each other, and something that comes closer.

use super::synth::Loop;

#[derive(Clone, Copy)]
enum Voice {
    Bell,
    Bow,
    Choir,
    Flute,
    Pluck,
}
use Voice::*;

pub struct Night {
    /// Seconds for each chord.
    bar: f32,
    chords: &'static [[i32; 4]],
    /// How loud the strings are: the lowest, and the others.
    strings: (f32, f32),
    /// Drums in every bar: when, as a share of the bar, and how loud.
    pulse: &'static [(f32, f32)],
    /// Voice, bar, seconds, note and volume.
    calls: &'static [(Voice, f32, f32, i32, f32)],
    wind: (f32, u32),
}

impl Night {
    pub fn play(&self) -> Vec<f32> {
        let mut piece = Loop::new(self.bar * self.chords.len() as f32);
        let (bass, upper) = self.strings;
        piece.chords(self.bar, self.chords, bass, upper);
        for bar in 0..self.chords.len() {
            for (at, volume) in self.pulse {
                piece.drum((bar as f32 + at) * self.bar, *volume);
            }
        }
        for &(voice, bar, seconds, note, volume) in self.calls {
            let at = bar * self.bar;
            match voice {
                Bell => piece.bell(at, note, volume),
                Bow => piece.bow(at, seconds, note, volume),
                Choir => piece.choir(at, seconds, note, volume),
                Flute => piece.flute(at, seconds, note, volume),
                Pluck => piece.pluck(at, note, volume, seconds),
            }
        }
        piece.wind(self.wind.0, self.wind.1);
        piece.finish(1.1, 0.12)
    }
}

/// A heart that one had not noticed by day, and something that howls and is answered.
pub const WILDS: Night = Night {
    bar: 8.0,
    chords: &[
        [26, 38, 45, 53],
        [26, 38, 44, 51],
        [22, 34, 46, 53],
        [25, 37, 44, 52],
        [26, 39, 45, 51],
        [21, 33, 45, 49],
    ],
    strings: (0.42, 0.13),
    pulse: &[(0.0, 0.5), (0.05, 0.3), (0.5, 0.4), (0.55, 0.24)],
    calls: &[
        (Flute, 0.6, 2.6, 62, 0.09),
        (Flute, 0.9, 3.4, 61, 0.08),
        (Flute, 2.3, 2.2, 56, 0.06),
        (Flute, 2.55, 3.6, 55, 0.06),
        (Bow, 1.5, 1.4, 38, 0.10),
        (Bow, 1.7, 1.8, 39, 0.11),
        (Bow, 4.5, 1.4, 38, 0.11),
        (Bow, 4.7, 1.0, 39, 0.11),
        (Bow, 4.85, 1.9, 44, 0.12),
        (Pluck, 3.2, 4.0, 50, 0.34),
        (Pluck, 3.7, 4.0, 49, 0.34),
        (Choir, 5.0, 6.0, 57, 0.08),
    ],
    wind: (1.8, 4),
};

/// The harp still wanders between the trees, but it has lost its way, and it is not alone.
pub const WOODS: Night = Night {
    bar: 7.0,
    chords: &[
        [33, 45, 52, 60],
        [33, 45, 51, 60],
        [32, 44, 51, 59],
        [33, 46, 52, 58],
        [29, 41, 53, 60],
        [33, 45, 51, 57],
        [28, 40, 52, 56],
    ],
    strings: (0.36, 0.11),
    pulse: &[(0.62, 0.26), (0.68, 0.34)],
    calls: &[
        (Pluck, 0.1, 3.0, 57, 0.36),
        (Pluck, 0.25, 3.0, 60, 0.32),
        (Pluck, 0.4, 3.0, 63, 0.36),
        (Pluck, 1.3, 3.0, 62, 0.30),
        (Pluck, 1.45, 3.0, 57, 0.30),
        (Pluck, 2.2, 3.0, 56, 0.36),
        (Pluck, 2.35, 3.0, 59, 0.32),
        (Pluck, 2.5, 3.0, 62, 0.36),
        (Pluck, 4.1, 3.0, 57, 0.34),
        (Pluck, 4.3, 3.0, 58, 0.34),
        (Pluck, 4.5, 3.0, 57, 0.34),
        (Pluck, 6.4, 3.0, 52, 0.36),
        // Twigs.
        (Bow, 1.8, 0.12, 50, 0.16),
        (Bow, 1.86, 0.10, 51, 0.13),
        (Bow, 5.2, 0.12, 51, 0.16),
        (Bow, 5.24, 0.10, 50, 0.13),
        (Bow, 5.34, 0.14, 45, 0.18),
        (Flute, 3.2, 3.6, 64, 0.06),
        (Flute, 3.7, 4.6, 63, 0.06),
    ],
    wind: (1.2, 5),
};

/// Somebody sings in there when there is no moon, and it is better not to sing along.
pub const FEN: Night = Night {
    bar: 8.0,
    chords: &[
        [26, 38, 44, 51],
        [25, 37, 44, 50],
        [26, 38, 45, 51],
        [24, 36, 42, 51],
        [26, 39, 44, 50],
        [25, 38, 43, 49],
    ],
    strings: (0.40, 0.12),
    pulse: &[(0.0, 0.34)],
    calls: &[
        (Choir, 0.2, 4.0, 45, 0.10),
        (Choir, 0.7, 3.0, 46, 0.10),
        (Choir, 1.1, 5.0, 51, 0.10),
        (Choir, 2.4, 4.0, 50, 0.10),
        (Choir, 2.9, 3.0, 51, 0.10),
        (Choir, 3.3, 5.0, 45, 0.10),
        (Choir, 4.6, 3.0, 45, 0.10),
        (Choir, 4.9, 6.0, 46, 0.10),
        (Pluck, 0.5, 3.5, 50, 0.34),
        (Pluck, 1.8, 3.5, 44, 0.36),
        (Pluck, 3.1, 3.5, 51, 0.34),
        (Pluck, 4.2, 3.5, 45, 0.36),
        (Pluck, 5.6, 3.5, 43, 0.36),
    ],
    wind: (0.8, 3),
};

/// The bells have come down from the sky, and the wind has nothing between it and the hero.
pub const FROST: Night = Night {
    bar: 8.0,
    chords: &[
        [23, 35, 42, 54],
        [23, 35, 41, 54],
        [26, 38, 45, 50],
        [22, 34, 41, 53],
        [28, 40, 47, 52],
        [23, 35, 42, 53],
    ],
    strings: (0.36, 0.13),
    pulse: &[(0.0, 0.42), (0.75, 0.24)],
    calls: &[
        (Bell, 0.3, 0.0, 66, 0.10),
        (Bell, 0.7, 0.0, 65, 0.10),
        (Bell, 1.6, 0.0, 59, 0.12),
        (Bell, 2.4, 0.0, 69, 0.08),
        (Bell, 2.8, 0.0, 63, 0.10),
        (Bell, 3.7, 0.0, 58, 0.12),
        (Bell, 4.5, 0.0, 64, 0.10),
        (Bell, 4.9, 0.0, 58, 0.10),
        (Choir, 1.0, 6.0, 54, 0.09),
        (Choir, 3.0, 6.0, 53, 0.09),
        (Bow, 5.2, 1.8, 35, 0.11),
        (Bow, 5.5, 2.4, 36, 0.12),
    ],
    wind: (4.2, 5),
};

/// The hand drum walks along as by day, only behind the hero now.
pub const DESERT: Night = Night {
    bar: 6.0,
    chords: &[
        [26, 38, 45, 50],
        [26, 38, 45, 51],
        [26, 38, 45, 50],
        [27, 39, 46, 51],
        [26, 38, 44, 50],
        [26, 38, 45, 54],
        [27, 39, 46, 50],
        [26, 38, 45, 50],
    ],
    strings: (0.34, 0.11),
    pulse: &[
        (0.0, 0.5),
        (0.25, 0.22),
        (0.375, 0.28),
        (0.625, 0.36),
        (0.875, 0.22),
    ],
    calls: &[
        (Pluck, 0.5, 3.0, 50, 0.44),
        (Pluck, 0.75, 3.0, 51, 0.42),
        (Pluck, 1.0, 3.5, 50, 0.44),
        (Pluck, 2.5, 3.0, 54, 0.42),
        (Pluck, 2.75, 3.0, 51, 0.42),
        (Pluck, 3.0, 3.5, 50, 0.44),
        (Pluck, 4.5, 3.0, 58, 0.38),
        (Pluck, 4.75, 3.0, 57, 0.38),
        (Pluck, 5.0, 3.0, 54, 0.42),
        (Pluck, 5.5, 3.5, 51, 0.44),
        (Flute, 3.4, 3.2, 62, 0.07),
        (Flute, 3.9, 4.2, 63, 0.07),
        (Flute, 6.2, 5.0, 61, 0.07),
    ],
    wind: (1.6, 4),
};

/// Surf in the dark, and a bell out there that no ship belongs to.
pub const COAST: Night = Night {
    bar: 8.0,
    chords: &[
        [31, 43, 50, 58],
        [30, 42, 49, 57],
        [27, 39, 51, 58],
        [26, 38, 50, 56],
        [31, 43, 49, 58],
        [26, 38, 45, 54],
    ],
    strings: (0.36, 0.11),
    pulse: &[(0.1, 0.30)],
    calls: &[
        (Bell, 0.25, 0.0, 55, 0.14),
        (Bell, 0.5, 0.0, 55, 0.08),
        (Bell, 2.25, 0.0, 55, 0.14),
        (Bell, 2.5, 0.0, 54, 0.09),
        (Bell, 4.25, 0.0, 55, 0.14),
        (Bell, 4.5, 0.0, 55, 0.08),
        (Flute, 1.2, 3.4, 62, 0.07),
        (Flute, 1.6, 4.4, 61, 0.07),
        (Choir, 3.0, 6.0, 50, 0.10),
        (Bow, 5.1, 1.8, 38, 0.10),
        (Bow, 5.4, 2.2, 37, 0.11),
    ],
    wind: (5.0, 6),
};

/// What breathes in the mountain is awake.
pub const ASH: Night = Night {
    bar: 6.0,
    chords: &[
        [28, 40, 46, 52],
        [28, 41, 46, 53],
        [27, 39, 46, 51],
        [28, 40, 47, 53],
        [25, 37, 44, 52],
        [28, 40, 46, 52],
        [29, 41, 47, 53],
        [27, 40, 45, 51],
    ],
    strings: (0.40, 0.13),
    pulse: &[
        (0.0, 0.8),
        (0.07, 0.5),
        (0.5, 0.6),
        (0.57, 0.36),
        (0.9, 0.3),
    ],
    calls: &[
        (Bow, 0.5, 1.8, 28, 0.09),
        (Bow, 1.5, 1.8, 29, 0.09),
        (Bow, 2.5, 1.8, 27, 0.09),
        (Bow, 3.5, 1.2, 28, 0.09),
        (Bow, 3.75, 1.4, 34, 0.09),
        (Bow, 5.5, 1.8, 28, 0.09),
        (Bow, 6.5, 1.8, 29, 0.09),
        (Bow, 7.4, 1.6, 34, 0.09),
        (Bell, 1.0, 0.0, 52, 0.10),
        (Bell, 5.0, 0.0, 53, 0.10),
        (Choir, 4.0, 5.0, 45, 0.07),
    ],
    wind: (1.4, 4),
};

/// They do not sleep either. The drums have moved together, and now there are voices.
pub const WAR: Night = Night {
    bar: 4.0,
    chords: &[
        [31, 43, 50, 55],
        [31, 43, 50, 56],
        [32, 44, 50, 56],
        [31, 43, 49, 55],
        [27, 39, 46, 55],
        [27, 39, 46, 54],
        [32, 44, 51, 56],
        [31, 43, 49, 55],
        [31, 43, 50, 55],
        [34, 46, 52, 58],
        [32, 44, 50, 56],
        [31, 43, 49, 55],
    ],
    strings: (0.34, 0.09),
    pulse: &[
        (0.0, 0.85),
        (0.2, 0.4),
        (0.3, 0.5),
        (0.5, 0.7),
        (0.6, 0.4),
        (0.8, 0.6),
        (0.9, 0.4),
    ],
    calls: &[
        (Choir, 1.0, 3.5, 43, 0.10),
        (Choir, 2.0, 5.0, 44, 0.10),
        (Choir, 5.0, 3.5, 42, 0.10),
        (Choir, 6.0, 5.0, 44, 0.10),
        (Choir, 9.0, 3.5, 46, 0.10),
        (Choir, 10.0, 6.0, 44, 0.10),
        (Bow, 3.0, 1.8, 31, 0.12),
        (Bow, 3.5, 1.8, 32, 0.12),
        (Bow, 7.0, 1.8, 31, 0.12),
        (Bow, 7.5, 1.8, 37, 0.12),
        (Bow, 11.0, 3.6, 31, 0.12),
    ],
    wind: (1.0, 5),
};

/// Somebody is left to sing the hymn after all.
pub const RUINS: Night = Night {
    bar: 8.0,
    chords: &[
        [24, 36, 43, 51],
        [24, 36, 42, 51],
        [20, 32, 44, 51],
        [23, 35, 43, 50],
        [24, 36, 43, 49],
        [19, 31, 43, 47],
    ],
    strings: (0.40, 0.13),
    pulse: &[(0.5, 0.26)],
    calls: &[
        (Bell, 0.0, 0.0, 36, 0.30),
        (Bell, 2.0, 0.0, 36, 0.30),
        (Bell, 4.0, 0.0, 36, 0.30),
        (Choir, 0.5, 5.0, 60, 0.10),
        (Choir, 1.1, 5.0, 59, 0.10),
        (Choir, 1.7, 4.0, 55, 0.11),
        (Choir, 3.0, 5.0, 56, 0.11),
        (Choir, 3.6, 6.0, 54, 0.11),
        (Choir, 4.9, 6.0, 50, 0.11),
        (Flute, 2.4, 4.0, 63, 0.05),
        (Flute, 5.4, 4.0, 62, 0.05),
    ],
    wind: (1.0, 3),
};

/// One lute behind a closed shutter, and a bell that counts for those who lie awake.
pub const TOWN: Night = Night {
    bar: 6.0,
    chords: &[
        [26, 38, 45, 53],
        [26, 38, 46, 53],
        [22, 34, 46, 50],
        [21, 33, 45, 52],
        [26, 38, 45, 53],
        [31, 43, 46, 50],
        [28, 40, 46, 50],
        [21, 33, 45, 49],
    ],
    strings: (0.26, 0.09),
    pulse: &[],
    calls: &[
        (Bell, 0.0, 0.0, 50, 0.16),
        (Bell, 4.0, 0.0, 50, 0.16),
        (Pluck, 0.5, 3.2, 53, 0.38),
        (Pluck, 0.75, 3.2, 52, 0.36),
        (Pluck, 1.0, 3.2, 50, 0.38),
        (Pluck, 2.25, 3.2, 50, 0.34),
        (Pluck, 2.5, 3.2, 53, 0.38),
        (Pluck, 2.75, 3.2, 50, 0.34),
        (Pluck, 3.0, 3.2, 49, 0.38),
        (Pluck, 4.5, 3.2, 57, 0.36),
        (Pluck, 4.75, 3.2, 53, 0.36),
        (Pluck, 5.0, 3.2, 55, 0.36),
        (Pluck, 5.5, 3.2, 50, 0.34),
        (Pluck, 6.0, 3.2, 52, 0.38),
        (Pluck, 6.5, 3.2, 46, 0.34),
        (Pluck, 7.0, 3.2, 49, 0.38),
        // Somebody walks by, and stops.
        (Bow, 3.5, 0.10, 38, 0.10),
        (Bow, 3.62, 0.10, 38, 0.10),
        (Bow, 3.74, 0.10, 38, 0.10),
        (Bow, 7.5, 1.6, 39, 0.05),
    ],
    wind: (1.2, 4),
};
