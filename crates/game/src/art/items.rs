//! Drawings of things: what lies in the bag and what can be examined in the world.

use emberfall_core::items::Icon;
use emberfall_core::quest::Clue;
use emberfall_core::remains::Trophy;

use super::canvas::{Canvas, Rgb, shade};

const PAPER: Rgb = [226, 210, 172];
const INK: Rgb = [96, 74, 62];
const WAX: Rgb = [168, 44, 44];
const WOOD: Rgb = [124, 84, 52];
const GOLD: Rgb = [232, 188, 84];
const BONE: Rgb = [214, 208, 190];

/// A 16 by 16 picture for a slot of the bag.
pub fn icon(icon: Icon) -> Canvas {
    let mut c = Canvas::new(16, 16);
    match icon {
        Icon::Letter => {
            c.rect(2, 4, 12, 9, PAPER);
            c.line((2, 4), (8, 9), shade(PAPER, 0.7));
            c.line((13, 4), (8, 9), shade(PAPER, 0.7));
            c.ellipse((8.0, 9.5), (2.0, 2.0), WAX);
        }
        Icon::Book => {
            c.rect(3, 2, 10, 12, [104, 52, 48]);
            c.rect(12, 3, 1, 10, PAPER);
            c.rect(3, 2, 2, 12, [74, 36, 34]);
            c.rect(6, 5, 5, 2, GOLD);
        }
        Icon::Map => {
            c.rect(2, 3, 12, 10, PAPER);
            c.rect(6, 3, 1, 10, shade(PAPER, 0.82));
            c.rect(10, 3, 1, 10, shade(PAPER, 0.82));
            for (x, y) in [(3, 11), (5, 9), (7, 9), (8, 7)] {
                c.set(x, y, INK);
            }
            c.line((10, 4), (12, 6), WAX);
            c.line((12, 4), (10, 6), WAX);
        }
        Icon::Coin => {
            c.ellipse((8.0, 8.0), (5.5, 5.5), shade(GOLD, 0.75));
            c.ellipse((7.5, 7.5), (4.5, 4.5), GOLD);
            c.rect(7, 5, 2, 5, shade(GOLD, 0.6));
        }
        Icon::Jewel => {
            c.ellipse((8.0, 10.0), (5.0, 4.5), GOLD);
            c.ellipse((8.0, 10.0), (3.0, 2.6), [40, 36, 40]);
            c.ellipse((8.0, 4.0), (2.5, 2.5), [120, 190, 230]);
            c.set(7, 3, [230, 246, 255]);
        }
        Icon::Bottle => flask(&mut c, [150, 96, 48]),
        Icon::Sack => {
            c.ellipse((8.0, 10.0), (5.5, 4.8), [158, 128, 84]);
            c.rect(6, 3, 4, 3, [158, 128, 84]);
            c.rect(5, 5, 6, 1, [96, 66, 40]);
        }
        Icon::Cloth => {
            c.rect(5, 3, 6, 9, [178, 48, 48]);
            c.rect(3, 6, 3, 4, [178, 48, 48]);
            c.rect(5, 12, 6, 2, [224, 210, 196]);
        }
        Icon::Herb => {
            c.line((8, 14), (8, 7), [80, 130, 84]);
            c.line((8, 11), (5, 9), [80, 130, 84]);
            c.ellipse((8.0, 5.0), (3.5, 3.0), [96, 110, 214]);
            c.set(8, 7, [214, 220, 255]);
        }
        Icon::Ore => {
            c.triangle((8.0, 2.0), (2.0, 13.0), (14.0, 13.0), [150, 166, 190]);
            c.triangle((8.0, 2.0), (8.0, 13.0), (14.0, 13.0), [106, 120, 146]);
            c.line((6, 8), (4, 11), [226, 240, 255]);
        }
        Icon::Light => {
            c.ellipse((8.0, 8.0), (5.5, 5.5), [176, 120, 50]);
            c.ellipse((8.0, 8.0), (3.8, 3.8), [250, 196, 96]);
            c.ellipse((8.0, 8.0), (1.8, 1.8), [255, 246, 214]);
        }
        Icon::Tablet => {
            c.rect(3, 2, 10, 12, [126, 130, 140]);
            for y in [5, 7, 9, 11] {
                c.rect(5, y, 6, 1, [74, 78, 90]);
            }
        }
        Icon::Whistle => {
            c.ellipse((6.0, 9.0), (4.0, 4.0), [170, 176, 188]);
            c.rect(6, 5, 8, 3, [170, 176, 188]);
            c.set(6, 9, [40, 42, 50]);
        }
        Icon::Ash => {
            c.rect(3, 7, 10, 7, [96, 92, 98]);
            c.ellipse((8.0, 7.0), (4.5, 2.5), [150, 146, 150]);
            c.set(7, 6, [255, 150, 70]);
            c.set(10, 7, [255, 150, 70]);
        }
    }
    c.outline()
}

fn flask(c: &mut Canvas, liquid: Rgb) {
    c.rect(7, 2, 3, 4, [190, 206, 214]);
    c.rect(7, 1, 3, 2, WOOD);
    c.ellipse((8.5, 10.0), (4.5, 4.2), [190, 206, 214]);
    c.ellipse((8.5, 10.5), (3.6, 3.3), liquid);
    c.set(6, 9, [255, 255, 255]);
}

/// A small heap of gold.
pub fn coins() -> Canvas {
    let mut c = Canvas::new(16, 16);
    for (x, y) in [(5.0, 11.5), (11.0, 11.5), (8.0, 8.0), (8.5, 12.5)] {
        c.ellipse((x, y + 1.0), (3.4, 2.2), shade(GOLD, 0.62));
        c.ellipse((x, y), (3.4, 2.2), GOLD);
        c.ellipse((x - 0.5, y - 0.3), (1.6, 0.9), shade(GOLD, 1.25));
    }
    c.outline()
}

/// A lump of rock with embers in it that never go out.
pub fn ember_ore() -> Canvas {
    let rock = [92, 84, 92];
    let mut c = Canvas::new(16, 16);
    c.ellipse((7.0, 9.5), (5.5, 4.5), rock);
    c.ellipse((10.5, 7.5), (3.8, 4.2), shade(rock, 0.8));
    c.ellipse((5.5, 7.5), (2.5, 2.0), shade(rock, 1.25));
    c.line((4, 11), (7, 9), [255, 150, 60]);
    c.line((7, 9), (9, 12), [255, 120, 44]);
    c.line((10, 5), (12, 9), [255, 150, 60]);
    c.set(7, 9, [255, 226, 150]);
    c.set(11, 7, [255, 226, 150]);
    c.outline()
}

/// The hide of a bear, rolled out.
pub fn hide() -> Canvas {
    let fur = [122, 82, 54];
    let mut c = Canvas::new(16, 16);
    c.ellipse((8.0, 8.5), (5.5, 5.0), fur);
    for (x, y) in [(1, 3), (12, 3), (1, 11), (12, 11)] {
        c.rect(x, y, 3, 3, shade(fur, 0.8));
    }
    c.ellipse((8.0, 3.0), (2.4, 2.0), fur);
    c.set(6, 1, shade(fur, 0.7));
    c.set(9, 1, shade(fur, 0.7));
    c.ellipse((8.0, 9.0), (3.0, 2.8), shade(fur, 1.3));
    c.outline()
}

pub fn apple() -> Canvas {
    let mut c = Canvas::new(16, 16);
    c.ellipse((6.2, 9.0), (4.0, 4.8), WAX);
    c.ellipse((9.8, 9.0), (4.0, 4.8), WAX);
    c.ellipse((5.5, 7.5), (1.3, 1.8), [228, 112, 92]);
    c.line((8, 5), (9, 2), WOOD);
    c.ellipse((11.5, 2.8), (2.2, 1.3), [104, 152, 72]);
    c.outline()
}

/// What rises from somebody who has been given something good.
pub fn heart() -> Canvas {
    let mut c = Canvas::new(9, 9);
    c.ellipse((3.0, 3.4), (1.9, 1.9), [226, 78, 92]);
    c.ellipse((6.0, 3.4), (1.9, 1.9), [226, 78, 92]);
    c.triangle((1.2, 4.0), (7.8, 4.0), (4.5, 8.2), [226, 78, 92]);
    c.outline()
}

pub fn potion(liquid: Rgb) -> Canvas {
    let mut c = Canvas::new(16, 16);
    flask(&mut c, liquid);
    c.outline()
}

/// The board of a sign, for a picture of 9 by 9.
fn board() -> Canvas {
    let mut c = Canvas::new(15, 15);
    c.rect(1, 1, 13, 13, [88, 60, 40]);
    c.rect(2, 2, 11, 11, [206, 184, 140]);
    c
}

/// Two crossed swords, over those who sell weapons.
pub fn weapon_sign() -> Canvas {
    let mut c = board();
    for (from, to, pommel) in [((3, 3), (11, 11), (11, 11)), ((11, 3), (3, 11), (3, 11))] {
        c.line(from, to, [92, 100, 120]);
        c.set(pommel.0, pommel.1, [170, 96, 44]);
    }
    for (x, y) in [(8, 10), (10, 8), (4, 8), (6, 10)] {
        c.set(x, y, [170, 96, 44]);
    }
    c.outline()
}

/// A red flask, over those who only sell potions.
pub fn potion_sign() -> Canvas {
    let mut c = board();
    c.rect(6, 3, 3, 3, [112, 132, 140]);
    c.ellipse((7.5, 8.5), (3.6, 3.4), [112, 132, 140]);
    c.ellipse((7.5, 9.0), (2.7, 2.4), [206, 44, 52]);
    c.outline()
}

/// A 16 by 16 picture of what a beast leaves behind.
pub fn trophy(trophy: Trophy) -> Canvas {
    let mut c = Canvas::new(16, 16);
    match trophy {
        Trophy::WolfPelt => {
            let fur = [122, 126, 138];
            c.ellipse((8.0, 8.5), (4.5, 5.0), fur);
            for (x, y) in [(2, 3), (11, 3), (2, 11), (11, 11)] {
                c.rect(x, y, 3, 2, shade(fur, 0.8));
            }
            c.rect(7, 1, 2, 3, fur);
            c.rect(7, 12, 2, 3, shade(fur, 0.8));
            c.line((8, 5), (8, 11), shade(fur, 1.3));
        }
        Trophy::SpiderSilk => {
            c.ellipse((8.0, 8.0), (4.5, 5.5), [216, 220, 232]);
            for y in [4, 7, 10] {
                c.line((4, y + 1), (11, y), [150, 156, 178]);
            }
            c.rect(7, 1, 2, 2, WOOD);
            c.rect(7, 13, 2, 2, WOOD);
        }
        Trophy::VenomGland => {
            c.ellipse((8.0, 9.5), (4.5, 4.5), [112, 152, 62]);
            c.ellipse((6.5, 8.0), (1.5, 1.5), [188, 222, 120]);
            c.line((8, 5), (10, 2), [150, 88, 96]);
        }
        Trophy::ScorpionSting => {
            c.ellipse((6.0, 10.5), (3.5, 3.0), [168, 106, 56]);
            c.triangle((7.0, 7.5), (9.5, 11.0), (14.0, 2.0), [88, 40, 42]);
        }
        Trophy::BearClaw => {
            for x in [3, 7, 11] {
                c.rect(x, 3, 2, 4, [92, 66, 48]);
                c.triangle(
                    (x as f32, 7.0),
                    (x as f32 + 2.5, 7.0),
                    (x as f32 - 0.5, 14.0),
                    BONE,
                );
            }
        }
        Trophy::TrollTusk => {
            c.triangle((3.0, 14.0), (9.0, 13.0), (13.0, 1.0), BONE);
            c.triangle((3.0, 14.0), (6.0, 13.5), (13.0, 1.0), shade(BONE, 0.8));
        }
        Trophy::OrcTusk => {
            c.triangle((5.0, 14.0), (11.0, 14.0), (10.0, 3.0), BONE);
            c.triangle((8.0, 14.0), (11.0, 14.0), (10.0, 3.0), shade(BONE, 0.78));
            c.rect(4, 12, 8, 2, [142, 34, 32]);
        }
        Trophy::WyrmScale => {
            c.triangle((2.5, 4.0), (13.5, 4.0), (8.0, 15.0), [110, 44, 56]);
            c.ellipse((8.0, 5.0), (5.5, 3.5), [110, 44, 56]);
            c.line((8, 3), (8, 12), [176, 92, 92]);
            c.line((5, 4), (7, 9), [146, 66, 74]);
        }
    }
    c.outline()
}

/// Something to examine, as it lies on the ground.
pub fn clue(clue: Clue) -> Canvas {
    let mut c = match clue {
        Clue::Body => Canvas::new(28, 14),
        _ => Canvas::new(16, 13),
    };
    match clue {
        Clue::Papers => {
            c.rect(2, 4, 8, 7, shade(PAPER, 0.8));
            c.rect(5, 2, 8, 8, PAPER);
            for y in [4, 6, 8] {
                c.rect(6, y, 6, 1, INK);
            }
        }
        Clue::Body => {
            c.ellipse((15.0, 9.5), (10.0, 3.5), [96, 24, 26]);
            c.rect(9, 5, 10, 5, [88, 84, 74]);
            c.rect(18, 6, 7, 2, [58, 50, 46]);
            c.rect(18, 9, 7, 2, [58, 50, 46]);
            c.rect(11, 3, 5, 2, [88, 84, 74]);
            c.ellipse((6.0, 7.0), (3.0, 3.0), [206, 170, 146]);
            c.rect(3, 5, 2, 4, [110, 96, 84]);
        }
        Clue::Bones => {
            c.ellipse((5.0, 5.0), (3.2, 3.0), BONE);
            c.set(4, 5, [30, 26, 30]);
            c.set(6, 5, [30, 26, 30]);
            c.line((5, 10), (13, 7), BONE);
            c.line((6, 7), (13, 10), shade(BONE, 0.85));
        }
        Clue::Blood => {
            c.ellipse((7.0, 7.0), (5.0, 3.0), [110, 22, 26]);
            c.ellipse((12.0, 4.0), (1.8, 1.2), [110, 22, 26]);
            c.set(3, 3, [110, 22, 26]);
            return c;
        }
        Clue::Tracks => {
            for (x, y) in [(3, 8), (7, 4), (10, 9), (13, 3)] {
                c.rect(x, y, 2, 3, [44, 38, 40]);
                c.set(x, y - 1, [44, 38, 40]);
            }
            return c;
        }
        Clue::Sack => {
            c.ellipse((8.0, 7.5), (5.5, 4.0), [150, 120, 80]);
            c.rect(6, 2, 4, 3, [150, 120, 80]);
            c.rect(5, 4, 6, 1, [90, 62, 40]);
        }
        Clue::Box => {
            c.rect(2, 4, 12, 7, WOOD);
            c.rect(2, 4, 12, 2, shade(WOOD, 1.25));
            c.rect(7, 5, 2, 3, GOLD);
        }
        Clue::Glint => {
            c.line((8, 1), (8, 11), [255, 236, 170]);
            c.line((3, 6), (13, 6), [255, 236, 170]);
            c.ellipse((8.5, 6.5), (2.4, 2.4), [255, 250, 226]);
            return c;
        }
        Clue::Plant => {
            for x in [4, 8, 12] {
                c.line((8, 11), (x, 5), [84, 128, 84]);
                c.ellipse((x as f32 + 0.5, 4.5), (1.8, 1.8), [146, 152, 236]);
            }
        }
        Clue::Ashes => {
            c.ellipse((8.0, 8.5), (6.5, 3.0), [74, 70, 76]);
            c.ellipse((8.0, 7.5), (4.0, 1.8), [112, 106, 110]);
            c.set(6, 7, [255, 140, 60]);
            c.set(10, 8, [255, 140, 60]);
        }
    }
    c.outline()
}
