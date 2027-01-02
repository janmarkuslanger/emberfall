//! Close-ups of whoever is speaking, from the chest up.

use emberfall_core::hero::Gender;

use super::canvas::{Canvas, Rgb, shade};
use super::people::{Headgear, Look};

pub const WIDTH: i32 = 44;
pub const HEIGHT: i32 = 52;

/// The middle of the face.
const FACE: (f32, f32) = (22.0, 27.0);
const GOLD: Rgb = [222, 180, 84];
const STEEL: Rgb = [150, 160, 176];
const TUSK: Rgb = [224, 214, 186];
const IRON: Rgb = [74, 72, 80];

/// What a face is doing at a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expression {
    Listening,
    Speaking,
    Blinking,
}

impl Expression {
    pub const ALL: [Self; 3] = [Self::Listening, Self::Speaking, Self::Blinking];
}

pub fn portrait(look: &Look, expression: Expression) -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    behind(&mut c, look);
    body(&mut c, look);
    head(&mut c, look, expression);
    hair(&mut c, look);
    headgear(&mut c, look);
    c.outline()
}

/// Long hair and the back of a hood.
fn behind(c: &mut Canvas, look: &Look) {
    let dark = shade(look.hair, 0.72);
    if look.gender == Gender::Female {
        c.ellipse((22.0, 27.0), (13.5, 14.0), dark);
        c.rect(9, 27, 26, 16, dark);
    } else {
        c.ellipse((22.0, 24.0), (11.5, 11.5), dark);
    }
    if look.headgear == Headgear::Hood {
        c.ellipse((22.0, 26.0), (15.0, 17.0), shade(look.cloth, 0.8));
        c.rect(8, 30, 28, 14, shade(look.cloth, 0.8));
        c.ellipse((22.0, 28.0), (11.5, 13.5), shade(look.cloth, 0.45));
    }
}

fn body(c: &mut Canvas, look: &Look) {
    c.ellipse((22.0, 54.0), (19.0, 14.0), look.cloth);
    // Less light falls on the side that is turned away.
    for y in 40..HEIGHT {
        let edge = 22.0
            + 19.0
                * (1.0 - ((y as f32 + 0.5 - 54.0) / 14.0).powi(2))
                    .max(0.0)
                    .sqrt();
        c.rect(31, y, edge as i32 - 31, 1, shade(look.cloth, 0.72));
    }
    if look.robe {
        c.triangle((15.0, 40.0), (29.0, 40.0), (22.0, 53.0), look.trim);
        c.triangle(
            (17.0, 40.0),
            (27.0, 40.0),
            (22.0, 49.0),
            shade(look.skin, 0.84),
        );
    } else {
        c.rect(14, 41, 16, 3, look.trim);
        c.rect(21, 44, 2, 8, shade(look.cloth, 0.55));
        for y in [46, 50] {
            c.set(20, y, look.trim);
        }
    }
    c.rect(18, 36, 8, 6, shade(look.skin, 0.78));
    if let Some(fur) = look.fur {
        c.ellipse((22.0, 46.0), (20.0, 5.0), fur);
        for x in (4..40).step_by(4) {
            c.set(x, 42, fur);
            c.set(x + 1, 45, shade(fur, 1.35));
        }
    }
}

fn head(c: &mut Canvas, look: &Look, expression: Expression) {
    let (x, y) = FACE;
    let (skin, shadow) = (look.skin, shade(look.skin, 0.86));
    if look.orc {
        // Short and broad.
        c.triangle((13.0, 24.0), (13.0, 33.0), (5.0, 25.0), skin);
        c.triangle((31.0, 24.0), (31.0, 33.0), (39.0, 25.0), shadow);
    } else if look.elf {
        c.triangle((13.0, 24.0), (13.0, 31.0), (4.0, 20.0), skin);
        c.triangle((31.0, 24.0), (31.0, 31.0), (40.0, 20.0), shadow);
    } else {
        c.ellipse((12.5, 28.0), (2.0, 3.0), skin);
        c.ellipse((31.5, 28.0), (2.0, 3.0), shadow);
    }
    c.ellipse((x, y), (9.5, 11.5), shadow);
    c.ellipse((x - 1.5, y - 0.5), (8.0, 11.0), skin);

    for left in [16, 25] {
        c.rect(left, 23, 4, 1, shade(look.hair, 0.6));
        if expression == Expression::Blinking {
            c.rect(left, 27, 4, 1, shade(skin, 0.5));
            continue;
        }
        c.rect(left, 26, 4, 3, [236, 234, 226]);
        c.rect(left, 25, 4, 1, shade(skin, 0.45));
        c.rect(left + 1, 26, 2, 3, look.eyes);
        c.set(left + 1, 26, shade(look.eyes, 1.9));
    }
    c.rect(22, 28, 1, 4, shade(skin, 0.74));
    c.rect(21, 32, 2, 1, shade(skin, 0.68));

    if look.beard {
        c.ellipse((22.0, 37.0), (8.0, 5.0), look.hair);
        c.rect(13, 30, 2, 6, look.hair);
        c.rect(29, 30, 2, 6, look.hair);
        c.rect(17, 33, 10, 1, shade(look.hair, 1.15));
    }
    let lip = shade([skin[0], skin[1] / 2 + 20, skin[2] / 2 + 20], 0.8);
    if expression == Expression::Speaking {
        c.rect(19, 34, 6, 3, [62, 24, 28]);
        c.rect(20, 34, 4, 1, [226, 220, 208]);
        c.rect(19, 37, 6, 1, lip);
    } else {
        c.rect(19, 35, 6, 1, lip);
    }
    if look.orc {
        // A heavy brow, and tusks that grow from the lower jaw.
        c.rect(14, 22, 16, 2, shade(skin, 0.72));
        for x in [17, 25] {
            c.rect(x, 32, 2, 4, TUSK);
            c.set(x, 31, TUSK);
        }
    }
}

/// What falls over the forehead and the cheeks.
fn hair(c: &mut Canvas, look: &Look) {
    let (hair, light) = (look.hair, shade(look.hair, 1.25));
    let female = look.gender == Gender::Female;
    for x in 12..32 {
        let side = ((x as f32 + 0.5 - 22.0) / 10.5).powi(2);
        let top = 27.0 - 13.5 * (1.0 - side).max(0.0).sqrt();
        // Strands of different length, parted on one side.
        let fringe = 19 + (x * 7 % 3) + if !(17..=28).contains(&x) { 3 } else { 0 };
        let top = top as i32;
        c.rect(x, top, 1, (fringe - top).max(0), hair);
        if x % 4 == 1 {
            c.rect(x, top + 1, 1, 3, light);
        }
    }
    if female {
        for (x, width) in [(10, 4), (30, 4)] {
            c.rect(x, 21, width, 21, hair);
            c.rect(x + 1, 24, 1, 15, light);
        }
    }
}

fn headgear(c: &mut Canvas, look: &Look) {
    let cloth = look.cloth;
    match look.headgear {
        Headgear::None => {}
        Headgear::Hood => {
            for x in 9..35 {
                let side = ((x as f32 + 0.5 - 22.0) / 13.5).powi(2);
                let arch = (1.0 - side).max(0.0).sqrt();
                let (top, rim) = (26.0 - 17.0 * arch, 27.0 - 11.0 * arch);
                c.rect(x, top as i32, 1, (rim - top) as i32, cloth);
                c.set(x, rim as i32, shade(cloth, 1.3));
            }
        }
        Headgear::WizardHat => {
            c.triangle((12.0, 17.0), (32.0, 17.0), (28.0, 0.0), cloth);
            c.triangle((24.0, 17.0), (32.0, 17.0), (28.0, 0.0), shade(cloth, 0.75));
            c.rect(12, 14, 20, 3, look.trim);
            c.ellipse((22.0, 18.0), (18.0, 2.6), shade(cloth, 0.85));
            c.rect(8, 17, 24, 1, shade(cloth, 1.25));
        }
        Headgear::Helm => {
            for y in 11..22 {
                let arch = (1.0 - ((y as f32 + 0.5 - 23.0) / 12.5).powi(2))
                    .max(0.0)
                    .sqrt();
                let half = (12.0 * arch) as i32;
                c.rect(22 - half, y, half * 2, 1, STEEL);
                c.rect(22 + half / 2, y, half - half / 2, 1, shade(STEEL, 0.78));
            }
            c.rect(10, 20, 24, 2, shade(STEEL, 0.6));
            c.rect(21, 20, 2, 9, shade(STEEL, 0.85));
            c.rect(15, 13, 2, 5, shade(STEEL, 1.35));
        }
        Headgear::Horns => {
            for y in 11..21 {
                let arch = (1.0 - ((y as f32 + 0.5 - 21.0) / 10.5).powi(2))
                    .max(0.0)
                    .sqrt();
                let half = (12.0 * arch) as i32;
                c.rect(22 - half, y, half * 2, 1, IRON);
                c.rect(22 + half / 2, y, half - half / 2, 1, shade(IRON, 0.75));
            }
            c.rect(10, 19, 24, 2, shade(IRON, 1.3));
            c.triangle((11.0, 12.0), (11.0, 19.0), (2.0, 2.0), TUSK);
            c.triangle((33.0, 12.0), (33.0, 19.0), (42.0, 2.0), shade(TUSK, 0.85));
        }
        Headgear::Kabuto => {
            for (x, colour) in [(7, cloth), (31, shade(cloth, 0.75))] {
                c.rect(x, 20, 6, 12, colour);
                for y in [23, 27, 31] {
                    c.rect(x, y, 6, 1, shade(colour, 0.6));
                }
            }
            for y in 11..21 {
                let arch = (1.0 - ((y as f32 + 0.5 - 20.0) / 9.0).powi(2))
                    .max(0.0)
                    .sqrt();
                let half = (12.5 * arch) as i32;
                c.rect(22 - half, y, half * 2, 1, look.trim);
            }
            c.rect(10, 20, 24, 2, shade(cloth, 1.1));
            for lift in 0..2 {
                c.line((20, 18 - lift), (9, 4 - lift), GOLD);
                c.line((23, 18 - lift), (34, 4 - lift), GOLD);
            }
        }
        Headgear::Crown => {
            c.rect(12, 16, 20, 4, GOLD);
            c.rect(12, 19, 20, 1, shade(GOLD, 0.7));
            for x in [12, 18, 24, 30] {
                c.rect(x, 12, 2, 4, GOLD);
            }
            c.rect(21, 17, 2, 2, [170, 44, 52]);
        }
    }
}
