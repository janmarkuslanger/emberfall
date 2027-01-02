//! The soundtrack, composed in code.

use super::nights;
use super::synth::Loop;

/// What the music is like. Every kind of country and shelter has a piece of its own, and every kind
/// of country has another one for the night.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mood {
    /// Only for the story that every run begins with.
    Awakening,
    Wilds,
    Woods,
    Fen,
    Frost,
    Desert,
    Coast,
    Ash,
    /// The land of the orcs.
    War,
    Ruins,
    Depths,
    Settlement,
    City,
    Hearth,
    Battle,
    WildNight,
    WoodNight,
    FenNight,
    FrostNight,
    DesertNight,
    CoastNight,
    AshNight,
    WarNight,
    RuinNight,
    TownNight,
}

impl Mood {
    pub const ALL: [Self; 25] = [
        // Composed first, because it is the first to be needed.
        Self::Awakening,
        Self::Wilds,
        Self::Woods,
        Self::Fen,
        Self::Frost,
        Self::Desert,
        Self::Coast,
        Self::Ash,
        Self::War,
        Self::Ruins,
        Self::Depths,
        Self::Settlement,
        Self::City,
        Self::Hearth,
        Self::Battle,
        Self::WildNight,
        Self::WoodNight,
        Self::FenNight,
        Self::FrostNight,
        Self::DesertNight,
        Self::CoastNight,
        Self::AshNight,
        Self::WarNight,
        Self::RuinNight,
        Self::TownNight,
    ];

    /// What it turns into after dark. Under a roof and in a cave, the night makes no difference.
    pub fn by_night(self) -> Option<Self> {
        match self {
            Self::Wilds => Some(Self::WildNight),
            Self::Woods => Some(Self::WoodNight),
            Self::Fen => Some(Self::FenNight),
            Self::Frost => Some(Self::FrostNight),
            Self::Desert => Some(Self::DesertNight),
            Self::Coast => Some(Self::CoastNight),
            Self::Ash => Some(Self::AshNight),
            Self::War => Some(Self::WarNight),
            Self::Ruins => Some(Self::RuinNight),
            Self::Settlement | Self::City => Some(Self::TownNight),
            _ => None,
        }
    }
}

/// Renders a piece to samples between -1 and 1.
pub fn compose(mood: Mood) -> Vec<f32> {
    match mood {
        Mood::Awakening => awakening(),
        Mood::Wilds => wilds(),
        Mood::Woods => woods(),
        Mood::Fen => fen(),
        Mood::Frost => frost(),
        Mood::Desert => desert(),
        Mood::Coast => coast(),
        Mood::Ash => ash(),
        Mood::War => war(),
        Mood::Ruins => ruins(),
        Mood::Depths => depths(),
        Mood::Settlement => settlement(),
        Mood::City => city(),
        Mood::Hearth => hearth(),
        Mood::Battle => battle(),
        Mood::WildNight => nights::WILDS.play(),
        Mood::WoodNight => nights::WOODS.play(),
        Mood::FenNight => nights::FEN.play(),
        Mood::FrostNight => nights::FROST.play(),
        Mood::DesertNight => nights::DESERT.play(),
        Mood::CoastNight => nights::COAST.play(),
        Mood::AshNight => nights::ASH.play(),
        Mood::WarNight => nights::WAR.play(),
        Mood::RuinNight => nights::RUINS.play(),
        Mood::TownNight => nights::TOWN.play(),
    }
}

/// Somebody who wakes and does not know why: voices without words above a drone, a tritone that is
/// never resolved, a heart that begins again. The times follow the story that is told to it: the
/// hero wakes at 5.5 seconds, sees a fire at 17, and hears the bell of the village at 23.5.
fn awakening() -> Vec<f32> {
    let mut piece = Loop::new(36.0);
    for start in [0.0, 12.0, 24.0] {
        piece.pad(start, 12.0, 26, 0.42);
        piece.pad(start, 12.0, 33, 0.16);
    }
    // D, E flat above it, the tritone, and at the fire a chord that wants to go somewhere.
    for (at, seconds, notes) in [
        (0.0, 5.5, [50, 57, 62]),
        (5.5, 6.5, [51, 56, 63]),
        (12.0, 5.0, [50, 56, 65]),
        (17.0, 6.5, [49, 56, 64]),
        (23.5, 9.0, [50, 57, 65]),
    ] {
        for note in notes {
            piece.choir(at, seconds, note, 0.13);
        }
    }
    // A heart that begins again, hesitantly.
    for (at, volume) in [
        (6.6, 0.25),
        (8.4, 0.32),
        (9.9, 0.38),
        (11.3, 0.42),
        (12.6, 0.42),
        (13.9, 0.40),
        (15.2, 0.36),
        (16.5, 0.26),
    ] {
        piece.drum(at, volume);
        piece.drum(at + 0.26, volume * 0.6);
    }
    // Wings, far away, and the drums of those who march under them.
    for beat in 0..5 {
        piece.bow(17.8 + beat as f32 * 1.33, 1.2, 26, 0.09);
    }
    for beat in 0..9 {
        let volume = 0.42 - beat as f32 * 0.035;
        piece.drum(17.4 + beat as f32 * 1.1, volume);
        piece.drum(17.4 + beat as f32 * 1.1 + 0.37, volume * 0.5);
    }
    for (at, note) in [(1.2, 62), (4.0, 63), (10.8, 68), (15.0, 63)] {
        piece.bell(at, note, 0.15);
    }
    // Tomas rings it until the rope breaks.
    for stroke in 0..7 {
        piece.bell(23.6 + stroke as f32 * 0.9, 69, 0.17);
    }
    for (at, seconds, note) in [(12.4, 2.4, 68), (15.0, 2.6, 67), (30.4, 3.6, 65)] {
        piece.flute(at, seconds, note, 0.05);
    }
    piece.wind(2.2, 3);
    piece.finish(1.2, 0.13)
}

/// Overseas: drums in five that never stop, a horn of low strings, and nothing that answers.
fn war() -> Vec<f32> {
    const BEAT: f32 = 60.0 / 76.0;
    const BAR: f32 = 5.0 * BEAT;
    const ROOTS: [i32; 12] = [31, 31, 32, 31, 31, 34, 32, 31, 27, 27, 32, 31];
    let mut piece = Loop::new(ROOTS.len() as f32 * BAR);
    for (bar, root) in ROOTS.into_iter().enumerate() {
        let start = bar as f32 * BAR;
        piece.pad(start, BAR, root, 0.34);
        piece.pad(start, BAR, root + 7, 0.14);
        piece.choir(start, BAR, root + 24, 0.07);
        for (beat, volume) in [(0.0, 0.8), (1.5, 0.45), (2.0, 0.6), (3.0, 0.7), (4.5, 0.35)] {
            piece.drum(start + beat * BEAT, volume);
        }
    }
    // The horn, in bars and beats.
    for (bar, beat, length, note) in [
        (1, 0.0, 3.0, 43),
        (1, 3.0, 2.0, 44),
        (2, 0.0, 5.0, 46),
        (5, 0.0, 3.0, 50),
        (5, 3.0, 2.0, 46),
        (6, 0.0, 5.0, 44),
        (9, 0.0, 3.0, 51),
        (9, 3.0, 2.0, 50),
        (10, 0.0, 2.5, 44),
        (10, 2.5, 2.5, 41),
        (11, 0.0, 4.0, 43),
    ] {
        let at = (bar as f32 * 5.0 + beat) * BEAT;
        piece.bow(at, length * BEAT, note, 0.20);
        piece.bow(at + 0.03, length * BEAT, note + 12, 0.07);
    }
    for (bar, note) in [(3, 67), (7, 68), (8, 63)] {
        piece.bell(bar as f32 * BAR, note, 0.07);
    }
    piece.wind(1.0, 5);
    piece.finish(0.8, 0.13)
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
    piece.wind(1.6, 5);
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

/// A minor with a raised sixth: a harp that wanders between the trees, answered by a flute.
fn woods() -> Vec<f32> {
    const BAR: f32 = 5.0;
    // A minor, D major, A minor, G, F, C, D major, E minor.
    const CHORDS: [[i32; 4]; 8] = [
        [45, 57, 60, 64],
        [38, 57, 62, 66],
        [45, 57, 60, 64],
        [43, 55, 59, 62],
        [41, 57, 60, 65],
        [36, 55, 60, 64],
        [38, 57, 62, 66],
        [40, 55, 59, 64],
    ];
    let mut piece = Loop::new(BAR * 8.0);
    piece.chords(BAR, &CHORDS, 0.16, 0.08);
    for (bar, chord) in CHORDS.iter().enumerate() {
        for (i, voice) in [0, 1, 2, 3, 2, 3, 1, 2].into_iter().enumerate() {
            let note = chord[voice] + if voice == 0 { 0 } else { 12 };
            piece.pluck((bar as f32 + i as f32 / 8.0) * BAR, note, 0.26, 2.6);
        }
    }
    for (at, length, note) in [
        (2.0, 2.2, 76),
        (2.5, 1.1, 74),
        (2.75, 1.1, 72),
        (3.0, 4.0, 74),
        (4.5, 2.2, 72),
        (5.0, 3.6, 76),
        (6.0, 2.2, 78),
        (6.5, 2.2, 76),
        (7.0, 4.2, 71),
    ] {
        piece.flute(at * BAR, length, note, 0.13);
    }
    piece.finish(0.7, 0.12)
}

/// E flat against D: a drone that never settles, slow drops of sound and a flute without a tune.
fn fen() -> Vec<f32> {
    const BAR: f32 = 8.0;
    const CHORDS: [[i32; 4]; 6] = [
        [26, 38, 45, 53],
        [26, 39, 45, 51],
        [26, 38, 44, 53],
        [25, 37, 44, 52],
        [26, 38, 45, 56],
        [26, 39, 46, 51],
    ];
    let mut piece = Loop::new(BAR * 6.0);
    piece.chords(BAR, &CHORDS, 0.34, 0.17);
    for (at, note) in [
        (0.3, 62),
        (0.9, 63),
        (1.6, 56),
        (2.2, 68),
        (3.1, 61),
        (3.7, 64),
        (4.4, 57),
        (5.2, 63),
        (5.7, 62),
    ] {
        piece.pluck(at * BAR, note, 0.36, 3.5);
    }
    for (at, length, note) in [
        (1.1, 4.5, 63),
        (1.7, 5.0, 62),
        (4.1, 4.0, 68),
        (4.6, 6.0, 63),
    ] {
        piece.flute(at * BAR, length, note, 0.07);
    }
    piece.wind(0.9, 3);
    piece.finish(1.0, 0.12)
}

/// High bells over open fifths, and a lot of wind.
fn frost() -> Vec<f32> {
    const BAR: f32 = 8.0;
    // B minor without its third, G, D, F sharp minor, E minor, G, B.
    const CHORDS: [[i32; 4]; 7] = [
        [35, 54, 59, 66],
        [31, 50, 59, 62],
        [38, 54, 57, 62],
        [30, 54, 57, 61],
        [40, 55, 59, 64],
        [31, 55, 59, 62],
        [35, 54, 59, 66],
    ];
    let mut piece = Loop::new(BAR * 7.0);
    piece.chords(BAR, &CHORDS, 0.18, 0.15);
    for (at, note) in [
        (0.2, 83),
        (0.45, 78),
        (1.1, 86),
        (1.5, 81),
        (2.3, 78),
        (2.6, 85),
        (3.2, 81),
        (4.0, 79),
        (4.3, 83),
        (4.6, 88),
        (5.4, 86),
        (6.2, 83),
        (6.5, 78),
    ] {
        piece.bell(at * BAR, note, 0.10);
    }
    piece.wind(3.0, 6);
    piece.finish(1.0, 0.12)
}

/// A lute in a scale with a wide step in it, and a hand drum that walks along.
fn desert() -> Vec<f32> {
    const BEAT: f32 = 60.0 / 92.0;
    let mut piece = Loop::new(64.0 * BEAT);
    for bar in 0..16 {
        let start = bar as f32 * 4.0 * BEAT;
        for note in [38, 45, 50] {
            piece.pad(start, 4.0 * BEAT, note, 0.10);
        }
        for (beat, volume) in [(0.0, 0.45), (1.5, 0.2), (2.0, 0.32), (3.0, 0.2), (3.5, 0.2)] {
            piece.drum(start + beat * BEAT, volume);
        }
    }
    // Beats and notes, from D: a flat second, a major third, a flat sixth.
    const PHRASE: [(f32, i32); 22] = [
        (0.0, 62),
        (1.0, 63),
        (1.5, 66),
        (2.0, 67),
        (3.0, 66),
        (4.0, 63),
        (5.0, 62),
        (8.0, 69),
        (9.0, 70),
        (9.5, 69),
        (10.0, 67),
        (11.0, 66),
        (12.0, 67),
        (13.0, 63),
        (14.0, 62),
        (16.0, 74),
        (17.0, 72),
        (18.0, 70),
        (19.0, 69),
        (20.0, 70),
        (21.0, 66),
        (22.0, 67),
    ];
    for round in [0.0, 32.0] {
        for (at, note) in PHRASE {
            piece.pluck((round + at) * BEAT, note, 0.5, 2.0);
        }
    }
    for (at, length, note) in [
        (25.0, 3.0, 69),
        (28.0, 1.0, 70),
        (29.0, 3.0, 66),
        (57.0, 2.0, 74),
        (59.0, 1.0, 75),
        (60.0, 3.5, 74),
    ] {
        piece.flute(at * BEAT, length * BEAT, note, 0.16);
    }
    piece.finish(0.5, 0.12)
}

/// Waves, and a slow song in three over them.
fn coast() -> Vec<f32> {
    const BEAT: f32 = 0.9;
    const BAR: f32 = 3.0 * BEAT;
    // G minor, F, E flat, D minor, twice, the second time home.
    const CHORDS: [[i32; 4]; 16] = [
        [43, 55, 58, 62],
        [43, 55, 58, 62],
        [41, 53, 57, 60],
        [41, 53, 57, 60],
        [39, 55, 58, 63],
        [39, 55, 58, 63],
        [38, 53, 57, 62],
        [38, 53, 57, 62],
        [43, 55, 58, 62],
        [46, 53, 58, 62],
        [41, 53, 57, 60],
        [36, 55, 60, 63],
        [39, 55, 58, 63],
        [38, 54, 57, 62],
        [43, 55, 58, 62],
        [43, 55, 58, 62],
    ];
    let mut piece = Loop::new(BAR * 16.0);
    piece.chords(BAR, &CHORDS, 0.14, 0.07);
    for (bar, chord) in CHORDS.iter().enumerate() {
        let start = bar as f32 * BAR;
        piece.pluck(start, chord[0], 0.42, 2.6);
        piece.pluck(start + BEAT, chord[2], 0.24, 1.8);
        piece.pluck(start + 2.0 * BEAT, chord[3], 0.24, 1.8);
    }
    for (bar, beats, note) in [
        (4.0, 2.0, 70),
        (4.67, 1.0, 72),
        (5.0, 3.0, 74),
        (6.0, 2.0, 72),
        (6.67, 1.0, 69),
        (7.0, 3.0, 65),
        (8.0, 2.0, 67),
        (8.67, 1.0, 70),
        (9.0, 3.0, 74),
        (10.0, 2.0, 72),
        (10.67, 1.0, 69),
        (11.0, 3.0, 67),
        (12.0, 2.0, 70),
        (12.67, 1.0, 67),
        (13.0, 3.0, 66),
        (14.0, 5.5, 67),
    ] {
        piece.flute(bar * BAR, beats * BEAT * 0.95, note, 0.13);
    }
    piece.wind(3.4, 6);
    piece.finish(0.6, 0.12)
}

/// A mountain that breathes: low strings a half tone apart, and a drum far away.
fn ash() -> Vec<f32> {
    const BAR: f32 = 6.0;
    const CHORDS: [[i32; 4]; 8] = [
        [28, 40, 47, 52],
        [28, 41, 47, 53],
        [28, 40, 46, 55],
        [27, 39, 46, 51],
        [28, 40, 47, 52],
        [29, 41, 48, 53],
        [28, 40, 46, 55],
        [28, 41, 47, 50],
    ];
    let mut piece = Loop::new(BAR * 8.0);
    piece.chords(BAR, &CHORDS, 0.30, 0.16);
    for bar in 0..8 {
        let start = bar as f32 * BAR;
        piece.drum(start, 0.7);
        piece.drum(start + 0.45, 0.4);
        if bar % 2 == 1 {
            piece.bow(start + 3.0, 1.6, 40, 0.10);
            piece.bow(start + 4.5, 1.2, 41, 0.10);
        }
    }
    for (at, note) in [(0.5, 64), (2.5, 65), (4.5, 59), (6.5, 58)] {
        piece.bell(at * BAR, note, 0.10);
    }
    piece.wind(1.4, 4);
    piece.finish(0.9, 0.12)
}

/// C minor, like a hymn that nobody is left to sing.
fn ruins() -> Vec<f32> {
    const BAR: f32 = 7.0;
    // C minor, A flat, F minor, G, C minor, E flat, D half-diminished, G.
    const CHORDS: [[i32; 4]; 8] = [
        [36, 55, 60, 63],
        [32, 56, 60, 63],
        [29, 56, 60, 65],
        [31, 55, 59, 62],
        [36, 55, 60, 67],
        [39, 55, 58, 67],
        [38, 56, 60, 65],
        [31, 55, 59, 65],
    ];
    let mut piece = Loop::new(BAR * 8.0);
    piece.chords(BAR, &CHORDS, 0.24, 0.20);
    for bar in 0..4 {
        piece.bell(bar as f32 * 2.0 * BAR, 48, 0.22);
    }
    for (at, length, note) in [
        (1.0, 3.4, 72),
        (1.5, 3.4, 75),
        (2.0, 5.5, 72),
        (3.0, 6.0, 71),
        (5.0, 3.4, 70),
        (5.5, 3.4, 67),
        (6.0, 5.5, 68),
        (7.0, 6.0, 67),
    ] {
        piece.flute(at * BAR, length, note, 0.07);
    }
    piece.finish(1.0, 0.12)
}

/// Under the earth: hardly more than a hum, and water dripping somewhere.
fn depths() -> Vec<f32> {
    const BAR: f32 = 10.0;
    const CHORDS: [[i32; 4]; 5] = [
        [24, 36, 43, 48],
        [24, 36, 42, 48],
        [23, 35, 42, 47],
        [24, 36, 43, 51],
        [22, 34, 41, 49],
    ];
    let mut piece = Loop::new(BAR * 5.0);
    piece.chords(BAR, &CHORDS, 0.40, 0.18);
    // Seconds and notes. Drops do not keep time.
    for (at, note) in [
        (1.3, 91),
        (4.9, 86),
        (5.3, 91),
        (11.0, 94),
        (15.8, 87),
        (21.1, 91),
        (21.4, 84),
        (27.7, 93),
        (33.2, 86),
        (38.9, 91),
        (39.6, 88),
        (45.5, 84),
    ] {
        piece.pluck(at, note, 0.5, 0.8);
    }
    for (at, note) in [(8.0, 55), (24.0, 54), (41.0, 51)] {
        piece.bell(at, note, 0.12);
    }
    piece.finish(1.2, 0.11)
}

/// A city has places to be: a brisk lute, a drum at the corner and bells above the roofs.
fn city() -> Vec<f32> {
    const BEAT: f32 = 60.0 / 104.0;
    // D minor, C, B flat, A, D minor, F, G minor, A.
    const CHORDS: [[i32; 4]; 8] = [
        [38, 57, 62, 65],
        [36, 55, 60, 64],
        [34, 58, 62, 65],
        [33, 57, 61, 64],
        [38, 57, 62, 69],
        [41, 57, 60, 65],
        [43, 58, 62, 67],
        [33, 57, 61, 64],
    ];
    let mut piece = Loop::new(64.0 * BEAT);
    for bar in 0..16 {
        let chord = CHORDS[bar % 8];
        let start = bar as f32 * 4.0 * BEAT;
        for note in &chord[1..] {
            piece.pad(start, 4.0 * BEAT, *note, 0.05);
        }
        piece.pluck(start, chord[0] + 12, 0.5, 1.8);
        piece.pluck(start + 2.0 * BEAT, chord[0] + 19, 0.34, 1.6);
        for (i, voice) in [3, 2, 1, 3, 2, 3].into_iter().enumerate() {
            piece.pluck(start + (i + 1) as f32 * 0.5 * BEAT, chord[voice], 0.26, 1.2);
        }
        piece.drum(start, 0.26);
        piece.drum(start + 2.5 * BEAT, 0.15);
    }
    for (at, note) in [(0.0, 69), (32.0, 65)] {
        piece.bell(at * BEAT, note, 0.10);
    }
    for (at, beats, note) in [
        (32.0, 1.5, 74),
        (33.5, 0.5, 76),
        (34.0, 2.0, 77),
        (36.0, 2.0, 76),
        (38.0, 2.0, 72),
        (40.0, 1.5, 74),
        (41.5, 0.5, 72),
        (42.0, 2.0, 70),
        (44.0, 4.0, 69),
        (48.0, 1.5, 74),
        (49.5, 0.5, 76),
        (50.0, 2.0, 77),
        (52.0, 2.0, 81),
        (54.0, 2.0, 77),
        (56.0, 2.0, 79),
        (58.0, 2.0, 74),
        (60.0, 2.0, 76),
        (62.0, 2.0, 73),
    ] {
        piece.flute(at * BEAT, beats * BEAT * 0.95, note, 0.12);
    }
    piece.finish(0.35, 0.12)
}

/// Indoors: one lute, unhurried, close to the fire.
fn hearth() -> Vec<f32> {
    const BEAT: f32 = 60.0 / 66.0;
    // C, G, A minor, F, C, F, G, C.
    const CHORDS: [[i32; 4]; 8] = [
        [48, 55, 60, 64],
        [43, 55, 59, 62],
        [45, 57, 60, 64],
        [41, 57, 60, 65],
        [48, 55, 60, 67],
        [41, 57, 60, 65],
        [43, 55, 59, 65],
        [48, 55, 60, 64],
    ];
    let mut piece = Loop::new(32.0 * BEAT);
    for (bar, chord) in CHORDS.iter().enumerate() {
        let start = bar as f32 * 4.0 * BEAT;
        for note in chord {
            piece.pad(start, 4.0 * BEAT, *note, 0.05);
        }
        for (i, voice) in [0, 1, 2, 3, 2, 1, 2, 1].into_iter().enumerate() {
            piece.pluck(start + i as f32 * 0.5 * BEAT, chord[voice], 0.34, 2.4);
        }
    }
    for (at, note) in [
        (0.0, 76),
        (3.0, 74),
        (4.0, 71),
        (8.0, 72),
        (11.0, 71),
        (12.0, 69),
        (16.0, 79),
        (19.0, 76),
        (20.0, 77),
        (22.0, 74),
        (24.0, 71),
        (26.0, 74),
        (28.0, 72),
    ] {
        piece.pluck(at * BEAT, note, 0.42, 3.0);
    }
    piece.finish(0.3, 0.11)
}

#[cfg(test)]
mod tests {
    use super::super::synth::SAMPLE_RATE;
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

    /// How high a piece sounds: the middle of its spectrum, from how steeply the wave climbs.
    fn height(piece: &[f32]) -> f32 {
        let power = |samples: &mut dyn Iterator<Item = f32>| samples.map(|s| s * s).sum::<f32>();
        let steps = power(&mut piece.windows(2).map(|pair| pair[1] - pair[0]));
        (steps / power(&mut piece.iter().copied())).sqrt()
    }

    #[test]
    fn every_night_sounds_darker_than_the_average_day() {
        let (days, nights): (Vec<_>, Vec<_>) = Mood::ALL
            .into_iter()
            .filter_map(|day| Some((day, day.by_night()?)))
            .map(|(day, night)| (height(&compose(day)), (night, height(&compose(night)))))
            .unzip();
        let average = days.iter().sum::<f32>() / days.len() as f32;
        for (night, height) in nights {
            assert!(
                height < 0.9 * average,
                "{night:?}: {height}, by day {average}"
            );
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
}
