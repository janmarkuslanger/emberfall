//! What stands around in cities: the stalls with what is sold there, and what people leave in front
//! of their houses.

use emberfall_core::noise::hash_unit;
use emberfall_core::trade::Trade;
use emberfall_core::world::PropKind;

use super::buildings::{Finish, stamp};
use super::canvas::{Canvas, Rgb, shade};
use super::scenery::{SNOW, STONE, WOOD};

const LEAF: Rgb = [66, 98, 52];
const BARK: Rgb = [120, 82, 52];
const IRON: Rgb = [62, 62, 72];
const STEEL: Rgb = [186, 194, 208];
const GOLD: Rgb = [232, 190, 84];
const PALE: Rgb = [224, 214, 190];

/// Things in the street that look different where the climate does, or `None` for anything else.
pub fn street(kind: PropKind, finish: Option<Finish>) -> Option<Canvas> {
    Some(match kind {
        PropKind::Bench => bench(),
        PropKind::Planter => planter(finish),
        PropKind::FlowerBed => flower_bed(),
        PropKind::Woodpile => woodpile(finish),
        PropKind::Cart => cart(),
        PropKind::Brazier => brazier(),
        PropKind::Nets => nets(),
        PropKind::Washing => washing(),
        PropKind::Nook => nook(),
        _ => return None,
    })
}

/// Sides of a tile on which something goes on: in the west, the east, the north and the south.
pub type Joints = [bool; 4];

/// A tile of a hedge that grows together with its neighbours.
pub fn hedge(finish: Option<Finish>, joints: Joints) -> Canvas {
    if finish == Some(Finish::Sandstone) {
        return low_wall(joints);
    }
    let leaf = match finish {
        Some(Finish::Elven) => [148, 104, 40],
        Some(Finish::Mossy) => [92, 92, 56],
        Some(Finish::Snowed | Finish::Alpine) => [56, 76, 66],
        _ => LEAF,
    };
    let [west, east, north, south] = joints;
    let is_snowed = matches!(finish, Some(Finish::Snowed | Finish::Alpine));
    const DARK: Rgb = [16, 15, 22];
    let mut c = Canvas::new(16, 23);
    // The crown reaches over the tile in the north, and the front shows where the hedge ends.
    let top = if north { 0 } else { 3 };
    let front = if south { 23 } else { 14 };
    for y in top..23 {
        for x in 0..16 {
            // Ends are round.
            let corner = |at_end: bool, from: i32| at_end && from < 3;
            let (left, right) = (x, 15 - x);
            let edge = if corner(!west, left) {
                3 - left
            } else if corner(!east, right) {
                3 - right
            } else {
                0
            };
            let depth = y - top - if north { 0 } else { edge };
            if depth < 0 || (!south && y > 22 - edge / 2) {
                continue;
            }
            let pick = hash_unit(29, x / 2, y / 2);
            let is_rim = (!north && depth == 0)
                || (!west && left == 0)
                || (!east && right == 0)
                || (!south && y == 22 - edge / 2);
            let colour = if is_rim {
                DARK
            } else if is_snowed && y < front && (pick > 0.1 || depth < 3) {
                shade(SNOW, if pick > 0.6 { 1.0 } else { 0.92 })
            } else if y < front {
                shade(leaf, 0.9 + 0.35 * pick)
            } else {
                shade(leaf, 0.55 + 0.3 * pick)
            };
            c.set(x, y, colour);
        }
    }
    c
}

/// What keeps the sand out of a garden.
fn low_wall([west, east, north, south]: Joints) -> Canvas {
    let clay: Rgb = [176, 140, 96];
    let mut c = Canvas::new(16, 22);
    let top = if north { 0 } else { 6 };
    c.rect(0, top, 16, 22 - top, shade(clay, 1.12));
    for (x, y) in [(3, 8), (10, 11), (6, 3)] {
        c.rect(x, y.max(top), 3, 1, shade(clay, 0.98));
    }
    if !north {
        c.rect(0, top, 16, 1, shade(clay, 1.35));
    }
    if !south {
        c.rect(0, 12, 16, 10, shade(clay, 0.8));
        c.rect(0, 12, 16, 1, shade(clay, 0.6));
        c.rect(0, 21, 16, 1, shade(clay, 0.5));
        for (x, y) in [(2, 15), (10, 17), (5, 19)] {
            c.rect(x, y, 4, 1, shade(clay, 0.68));
        }
    }
    for (is_open, x) in [(west, 0), (east, 15)] {
        if !is_open {
            c.rect(x, top, 1, 22 - top, shade(clay, 0.55));
        }
    }
    c
}

fn bench() -> Canvas {
    let mut c = Canvas::new(20, 15);
    c.rect(1, 2, 18, 3, shade(WOOD, 1.3));
    c.rect(1, 8, 18, 3, shade(WOOD, 1.5));
    c.rect(1, 10, 18, 1, shade(WOOD, 0.9));
    for x in [2, 16] {
        c.rect(x, 2, 2, 12, shade(WOOD, 0.8));
    }
    c.outline()
}

fn planter(finish: Option<Finish>) -> Canvas {
    let mut c = Canvas::new(16, 20);
    let clay: Rgb = match finish {
        Some(Finish::Sandstone) => [178, 96, 62],
        _ => [130, 88, 54],
    };
    c.rect(3, 11, 10, 8, clay);
    c.rect(2, 11, 12, 2, shade(clay, 1.3));
    c.rect(10, 13, 3, 6, shade(clay, 0.75));
    let leaf = if matches!(finish, Some(Finish::Snowed | Finish::Alpine)) {
        [60, 84, 72]
    } else {
        LEAF
    };
    c.ellipse((8.0, 7.0), (6.5, 5.0), shade(leaf, 0.85));
    c.ellipse((6.5, 5.5), (4.0, 3.0), shade(leaf, 1.25));
    for (x, y, bloom) in [
        (4, 5, [214, 78, 78]),
        (8, 3, [238, 200, 96]),
        (11, 6, [206, 112, 170]),
        (6, 8, [238, 200, 96]),
        (9, 8, [214, 78, 78]),
    ] {
        c.rect(x, y, 2, 2, bloom);
    }
    c.outline()
}

fn flower_bed() -> Canvas {
    let mut c = Canvas::new(16, 14);
    for i in 0..13 {
        let x = 1 + (hash_unit(37, i, 0) * 13.0) as i32;
        let y = 2 + (hash_unit(37, i, 1) * 10.0) as i32;
        let bloom = [
            [226, 220, 226],
            [214, 96, 130],
            [232, 196, 92],
            [140, 120, 206],
        ];
        c.rect(x, y + 1, 1, 2, LEAF);
        c.rect(x, y, 2, 1, bloom[i as usize % bloom.len()]);
    }
    c
}

fn woodpile(finish: Option<Finish>) -> Canvas {
    let mut c = Canvas::new(20, 18);
    for (row, y) in [14, 10, 6].into_iter().enumerate() {
        let row = row as i32;
        for i in 0..4 - row {
            let x = 3 + 2 * row + 4 * i;
            c.ellipse((x as f32 + 1.0, y as f32), (2.4, 2.4), shade(BARK, 0.7));
            c.ellipse((x as f32 + 1.0, y as f32), (1.6, 1.6), [196, 154, 102]);
            c.set(x + 1, y, [150, 108, 68]);
        }
    }
    if matches!(finish, Some(Finish::Snowed | Finish::Alpine)) {
        c.ellipse((10.0, 4.0), (5.5, 2.0), SNOW);
    }
    c.outline()
}

/// Loaded, and waiting for somebody to pull it.
fn cart() -> Canvas {
    let mut c = Canvas::new(30, 26);
    for (x, y, load) in [
        (9.0, 9.0, [196, 176, 130]),
        (17.0, 9.5, [176, 154, 112]),
        (13.0, 6.0, [206, 186, 140]),
    ] {
        c.ellipse((x, y), (5.0, 4.5), load);
        c.ellipse((x - 1.5, y - 1.5), (2.0, 1.6), shade(load, 1.2));
    }
    c.rect(3, 11, 20, 7, shade(WOOD, 1.25));
    c.rect(3, 11, 20, 1, shade(WOOD, 1.7));
    c.rect(3, 14, 20, 1, shade(WOOD, 0.85));
    c.line((23, 14), (28, 19), shade(WOOD, 1.1));
    c.line((23, 15), (28, 20), shade(WOOD, 0.8));
    c.ellipse((10.0, 19.0), (5.5, 5.5), shade(WOOD, 0.6));
    c.ellipse((10.0, 19.0), (4.0, 4.0), shade(WOOD, 1.4));
    c.line((6, 19), (14, 19), shade(WOOD, 0.6));
    c.line((10, 15), (10, 23), shade(WOOD, 0.6));
    c.rect(9, 18, 2, 2, IRON);
    c.outline()
}

fn brazier() -> Canvas {
    let mut c = Canvas::new(16, 28);
    for (from, to) in [((5, 16), (2, 26)), ((10, 16), (13, 26)), ((8, 17), (8, 26))] {
        c.line(from, to, IRON);
    }
    c.triangle((8.0, 1.0), (3.5, 12.0), (12.5, 12.0), [236, 120, 44]);
    c.triangle((8.0, 5.0), (5.5, 12.0), (10.5, 12.0), [255, 214, 116]);
    c.ellipse((8.0, 13.5), (6.5, 3.5), IRON);
    c.rect(2, 11, 12, 2, shade(IRON, 1.5));
    for x in [4, 8, 10] {
        c.rect(x, 11, 2, 1, [255, 168, 72]);
    }
    c.outline()
}

fn nets() -> Canvas {
    let mut c = Canvas::new(22, 28);
    let rope: Rgb = [172, 158, 122];
    for x in [1, 19] {
        c.rect(x, 2, 2, 25, shade(WOOD, 1.1));
    }
    c.rect(1, 3, 20, 2, shade(WOOD, 1.3));
    for y in 5..21 {
        let sag = ((y - 5) as f32 / 5.0) as i32;
        for x in 3 + sag..19 - sag / 2 {
            if (x + y) % 4 == 0 || (x - y).rem_euclid(4) == 0 {
                c.set(x, y, rope);
            }
        }
    }
    for (x, y) in [(6, 9), (13, 13), (9, 17)] {
        c.rect(x, y, 3, 2, [190, 92, 60]);
    }
    c.outline()
}

/// From one wall to the next, over the heads of the people.
fn washing() -> Canvas {
    let mut c = Canvas::new(52, 46);
    for x in [1, 49] {
        c.rect(x, 2, 2, 43, shade(WOOD, 0.9));
    }
    for x in 3..49 {
        let sag = (1.0 - ((x - 26) as f32 / 23.0).powi(2)) * 4.0;
        c.set(x, 4 + sag as i32, PALE);
    }
    let (white, blue, red): (Rgb, Rgb, Rgb) = ([222, 222, 224], [88, 112, 150], [158, 72, 64]);
    // A shirt, a pair of trousers, a sheet and one sock.
    c.rect(7, 7, 9, 10, white);
    c.rect(5, 7, 13, 4, white);
    c.rect(10, 7, 3, 1, shade(white, 0.6));
    c.rect(20, 8, 8, 4, blue);
    c.rect(20, 12, 3, 9, blue);
    c.rect(25, 12, 3, 9, blue);
    c.rect(31, 8, 11, 12, red);
    c.rect(31, 11, 11, 1, shade(red, 1.4));
    c.rect(31, 16, 11, 1, shade(red, 1.4));
    c.rect(44, 6, 2, 5, white);
    c.rect(44, 9, 4, 2, white);
    c.outline()
}

/// A niche in an old wall, with something in it.
fn nook() -> Canvas {
    let mut c = Canvas::new(18, 28);
    c.rect(2, 7, 14, 20, shade(STONE, 0.95));
    c.ellipse((9.0, 8.0), (7.0, 6.5), shade(STONE, 0.95));
    for y in (11..27).step_by(5) {
        c.rect(2, y, 14, 1, shade(STONE, 0.65));
    }
    c.ellipse((9.0, 11.0), (4.0, 4.5), [34, 30, 38]);
    c.rect(5, 11, 8, 8, [34, 30, 38]);
    c.rect(5, 18, 8, 2, shade(STONE, 1.35));
    // A candle, a flower and something that shines.
    c.rect(6, 14, 1, 4, PALE);
    c.rect(6, 12, 1, 2, [255, 206, 110]);
    c.rect(10, 15, 2, 3, GOLD);
    c.set(10, 15, [255, 244, 200]);
    c.rect(8, 16, 1, 2, [206, 92, 110]);
    for (x, y) in [
        (2, 9),
        (3, 12),
        (2, 16),
        (14, 20),
        (13, 23),
        (15, 18),
        (3, 6),
    ] {
        c.rect(x, y, 2, 3, LEAF);
    }
    c.outline()
}

/// The stripes of the cloth over a stall.
fn awning(trade: Trade) -> [Rgb; 2] {
    let other = PALE;
    match trade {
        // The cheapest cloth there is.
        Trade::Pedlar => [[128, 108, 82], [116, 96, 72]],
        Trade::Antiques => [[92, 72, 100], [150, 128, 92]],
        Trade::Arms => [[92, 40, 42], [70, 70, 82]],
        Trade::Birds => [[72, 132, 150], [226, 202, 110]],
        Trade::Books => [[60, 66, 110], [160, 140, 104]],
        Trade::Bread => [[196, 142, 70], other],
        Trade::Carpets => [[138, 42, 50], [206, 156, 72]],
        Trade::Cheese => [[226, 184, 72], other],
        Trade::Cloth => [[142, 66, 122], other],
        Trade::Fish => [[58, 104, 148], other],
        Trade::Flowers => [[202, 104, 140], [232, 218, 214]],
        Trade::Fruit => [[88, 140, 66], other],
        Trade::Furs => [[104, 76, 56], [148, 120, 92]],
        Trade::Glass => [[104, 170, 170], [214, 230, 226]],
        Trade::Herbs => [[72, 104, 62], [124, 142, 88]],
        Trade::Honey => [[220, 156, 48], [76, 56, 42]],
        Trade::Jewels => [[78, 46, 108], GOLD],
        Trade::Lanterns => [[56, 58, 84], [236, 176, 84]],
        Trade::Lutes => [[150, 84, 52], [222, 186, 120]],
        Trade::Maps => [[176, 156, 112], [110, 126, 128]],
        Trade::Meat => [[168, 50, 48], other],
        Trade::Peat => [[70, 58, 46], [102, 90, 64]],
        Trade::Potions => [[92, 62, 142], [120, 186, 150]],
        Trade::Pots => [[170, 92, 58], [214, 176, 132]],
        Trade::Ropes => [[88, 108, 116], [196, 172, 126]],
        Trade::Shells => [[110, 168, 172], [238, 196, 184]],
        Trade::Shoes => [[110, 72, 46], [196, 154, 102]],
        Trade::Spices => [[206, 108, 40], [226, 188, 84]],
        Trade::Sweets => [[224, 122, 150], [240, 232, 226]],
        Trade::Tools => [[86, 92, 102], [164, 96, 52]],
    }
}

/// The colour that the sellers of something wear.
pub fn colour_of(trade: Trade) -> Rgb {
    shade(awning(trade)[0], 0.85)
}

/// How high the boards of a stall are above the top of its picture. The seller is seen between
/// them and the cloth.
const COUNTER: i32 = 47;

/// A stall with everything on it that is sold there, or one that is closed for the night.
pub fn stall(trade: Trade, is_open: bool) -> Canvas {
    let mut c = Canvas::new(38, 64);
    let cloth = awning(trade);
    for x in [3, 33] {
        c.rect(x, 10, 2, 53, shade(WOOD, 0.9));
    }
    for stripe in 0..6 {
        let colour = cloth[stripe as usize % 2];
        let x = 1 + stripe * 6;
        c.rect(x, 3, 6, 9, colour);
        c.rect(x, 3, 6, 2, shade(colour, 1.2));
        c.rect(x, 12, 6, 2, shade(colour, 0.8));
        c.rect(x + 1, 14, 4, 1, shade(colour, 0.8));
    }
    if trade == Trade::Pedlar {
        // Patched more than once.
        c.rect(8, 5, 5, 5, [146, 92, 70]);
        c.rect(25, 7, 4, 4, [96, 112, 104]);
    }
    // The front of the counter.
    c.rect(2, COUNTER, 34, 15, shade(WOOD, 1.15));
    c.rect(2, COUNTER, 34, 2, shade(WOOD, 1.6));
    for x in (2..36).step_by(7) {
        c.rect(x, COUNTER + 2, 1, 13, shade(WOOD, 0.8));
    }
    c.rect(2, COUNTER + 14, 34, 1, shade(WOOD, 0.6));
    if is_open {
        lay_out(&mut c, trade);
    } else {
        cover_up(&mut c, shade(cloth[0], 0.8));
    }
    c.outline()
}

/// Nobody carries everything home. What stays is under a cloth, and the cloth is under stones.
fn cover_up(c: &mut Canvas, cloth: Rgb) {
    let top = COUNTER - 6;
    c.rect(3, top + 2, 32, 9, cloth);
    for (x, width) in [(5, 9), (16, 7), (25, 8)] {
        c.rect(x, top, width, 2, cloth);
        c.rect(x, top, width, 1, shade(cloth, 1.3));
    }
    for (i, x) in (3..35).step_by(4).enumerate() {
        c.rect(x, top + 3, 1, 8, shade(cloth, 0.75));
        c.rect(x, top + 11, 4, 1 + i as i32 % 2, shade(cloth, 0.9));
    }
    for x in [8, 28] {
        c.rect(x, top - 1, 4, 3, STONE);
        c.rect(x, top - 1, 4, 1, shade(STONE, 1.3));
    }
}

/// Something round on the counter, or on something else that is round.
fn ball(c: &mut Canvas, (x, y): (i32, i32), colour: Rgb) {
    c.rect(x, y, 4, 4, colour);
    c.rect(x, y, 2, 1, shade(colour, 1.35));
    c.rect(x + 3, y + 1, 1, 3, shade(colour, 0.7));
}

fn heap(c: &mut Canvas, x: i32, colour: Rgb) {
    for (dx, dy) in [(0, 4), (4, 4), (2, 7)] {
        ball(c, (x + dx, COUNTER - dy), colour);
    }
}

/// An open sack with something in it that comes by the handful.
fn sack(c: &mut Canvas, x: i32, colour: Rgb) {
    let middle = x as f32 + 4.0;
    c.ellipse((middle, COUNTER as f32 - 5.0), (3.5, 3.5), colour);
    c.ellipse(
        (middle, COUNTER as f32 - 6.0),
        (1.5, 1.5),
        shade(colour, 1.3),
    );
    c.rect(x, COUNTER - 5, 8, 5, [176, 152, 110]);
    c.rect(x, COUNTER - 5, 8, 1, [206, 184, 142]);
}

fn bottle(c: &mut Canvas, x: i32, colour: Rgb) {
    c.rect(x, COUNTER - 5, 5, 5, colour);
    c.rect(x + 1, COUNTER - 5, 1, 4, shade(colour, 1.5));
    c.rect(x + 1, COUNTER - 8, 3, 3, shade(colour, 0.8));
    c.rect(x + 1, COUNTER - 9, 3, 1, [150, 112, 72]);
}

/// Something that hangs from the cloth, or on the front of the counter.
fn hang(c: &mut Canvas, x: i32, y: i32, (width, height): (i32, i32), colour: Rgb) {
    c.rect(x, y, width, height, colour);
    c.rect(x, y, 1, height, shade(colour, 1.25));
    c.rect(x + width - 1, y, 1, height, shade(colour, 0.75));
}

fn lay_out(c: &mut Canvas, trade: Trade) {
    let (top, front) = (COUNTER, COUNTER + 3);
    let clay: Rgb = [178, 98, 60];
    match trade {
        Trade::Pedlar => {
            // One of everything.
            ball(c, (6, top - 4), [176, 60, 50]);
            bottle(c, 12, [84, 126, 96]);
            hang(c, 19, top - 6, (5, 6), [92, 64, 44]);
            c.rect(23, top - 2, 3, 2, [92, 64, 44]);
            hang(c, 28, top - 5, (4, 5), [110, 130, 170]);
            hang(c, 7, 15, (1, 7), STEEL);
            hang(c, 28, 15, (4, 5), [200, 180, 140]);
            stamp(
                c,
                (14, front),
                &["r.y.b.g.w.", "..........", "b.g.r.w.y."],
                &[
                    ('r', [196, 72, 60]),
                    ('y', GOLD),
                    ('b', [96, 120, 176]),
                    ('g', [96, 144, 88]),
                    ('w', PALE),
                ],
            );
        }
        Trade::Antiques => {
            bottle(c, 6, [110, 150, 140]);
            // A bust without a nose.
            c.ellipse((18.0, top as f32 - 8.0), (3.0, 3.5), [200, 196, 186]);
            c.rect(15, top - 5, 6, 5, [176, 172, 162]);
            hang(c, 24, top - 9, (8, 9), GOLD);
            c.rect(25, top - 8, 6, 7, [70, 96, 92]);
            hang(c, 9, front, (18, 8), [126, 60, 52]);
            c.rect(11, front + 3, 14, 2, GOLD);
        }
        Trade::Arms => {
            // Blades against the counter, and a shield on it.
            for (x, grip) in [(6, GOLD), (11, [150, 96, 60]), (27, GOLD), (32, STEEL)] {
                c.rect(x, top - 13, 2, 12, STEEL);
                c.rect(x, top - 13, 1, 12, [232, 238, 246]);
                c.rect(x - 1, top - 2, 4, 1, grip);
                c.rect(x, top - 1, 2, 3, grip);
            }
            c.ellipse((19.5, top as f32 - 4.0), (5.0, 5.5), [140, 46, 48]);
            c.ellipse((19.5, top as f32 - 4.0), (2.0, 2.0), GOLD);
            for x in [8, 17, 26] {
                c.rect(x, front + 4, 7, 2, STEEL);
                c.rect(x + 5, front + 3, 1, 4, GOLD);
            }
        }
        Trade::Birds => {
            for (x, bird) in [
                (5, [232, 190, 70]),
                (15, [90, 150, 196]),
                (25, [196, 84, 70]),
            ] {
                let cage: Rgb = [196, 170, 110];
                c.rect(x + 2, top - 5, 4, 3, bird);
                c.rect(x + 5, top - 6, 2, 2, bird);
                for bar in (x..x + 9).step_by(2) {
                    c.rect(bar, top - 9, 1, 9, cage);
                }
                c.rect(x, top - 1, 9, 1, cage);
                c.rect(x + 1, top - 10, 7, 1, cage);
            }
            hang(c, 15, front + 2, (8, 6), [206, 184, 142]);
        }
        Trade::Books => {
            let covers: [Rgb; 5] = [
                [142, 52, 50],
                [60, 88, 130],
                [84, 116, 70],
                [150, 112, 54],
                [98, 62, 112],
            ];
            for i in 0..9 {
                let high = 7 + i * 5 % 3;
                hang(
                    c,
                    5 + 3 * i,
                    top - high,
                    (3, high),
                    covers[i as usize % covers.len()],
                );
                c.rect(5 + 3 * i, top - high + 2, 3, 1, GOLD);
            }
            c.rect(11, front + 1, 7, 9, PALE);
            c.rect(19, front + 1, 7, 9, PALE);
            for y in (front + 3..front + 9).step_by(2) {
                c.rect(12, y, 5, 1, [120, 110, 96]);
                c.rect(20, y, 5, 1, [120, 110, 96]);
            }
        }
        Trade::Bread => {
            let crust: Rgb = [200, 138, 70];
            for (x, y) in [(5, 4), (15, 4), (25, 4), (10, 8), (20, 8)] {
                c.rect(x, top - y, 9, 4, crust);
                c.rect(x + 1, top - y, 7, 1, shade(crust, 1.3));
                for cut in [x + 2, x + 5] {
                    c.rect(cut, top - y + 1, 1, 2, [240, 204, 146]);
                }
            }
            // A pretzel for a sign.
            stamp(
                c,
                (14, front),
                &[
                    "..bb.bb..",
                    ".b..b..b.",
                    "b..b.b..b",
                    "b.b...b.b",
                    ".b.....b.",
                    "b.b...b.b",
                    "...bbb...",
                ],
                &[('b', [226, 164, 86])],
            );
        }
        Trade::Carpets => {
            for (i, rug) in [[150, 46, 48], [52, 92, 120], [176, 124, 48]]
                .into_iter()
                .enumerate()
            {
                let x = 4 + 10 * i as i32;
                hang(c, x, top - 2, (9, 15), rug);
                c.rect(x + 1, top + 1, 7, 1, GOLD);
                c.rect(x + 1, top + 9, 7, 1, GOLD);
                c.rect(x + 3, top + 4, 3, 3, PALE);
                c.rect(x + 4, top + 5, 1, 1, rug);
                for fringe in (x..x + 9).step_by(2) {
                    c.rect(fringe, top + 13, 1, 1, PALE);
                }
            }
            for (x, roll) in [(6, [126, 54, 96]), (16, [84, 116, 78]), (25, [160, 84, 48])] {
                c.ellipse((x as f32 + 3.0, top as f32 - 4.5), (3.0, 3.0), roll);
                c.ellipse((x as f32 + 3.0, top as f32 - 4.5), (1.2, 1.2), PALE);
            }
        }
        Trade::Cheese => {
            let rind: Rgb = [236, 190, 74];
            c.ellipse((11.0, top as f32 - 4.0), (6.5, 4.5), rind);
            c.ellipse((11.0, top as f32 - 6.0), (6.0, 2.5), shade(rind, 1.2));
            c.triangle(
                (18.0, top as f32),
                (30.0, top as f32),
                (30.0, top as f32 - 9.0),
                shade(rind, 1.1),
            );
            for (x, y) in [(26, 3), (28, 6), (23, 2), (9, 3), (13, 2)] {
                c.rect(x, top - y, 2, 1, shade(rind, 0.6));
            }
            c.ellipse((18.5, front as f32 + 5.0), (6.0, 5.0), rind);
            c.triangle(
                (18.5, front as f32 + 5.0),
                (26.0, front as f32),
                (26.0, front as f32 + 6.0),
                shade(WOOD, 1.15),
            );
        }
        Trade::Cloth => {
            let bolts: [Rgb; 4] = [
                [150, 58, 62],
                [70, 104, 156],
                [214, 184, 104],
                [92, 136, 96],
            ];
            for (i, colour) in bolts.into_iter().enumerate() {
                let x = 5 + 7 * i as i32;
                hang(c, x, top - 7, (6, 7), colour);
                c.rect(x, top - 7, 6, 2, shade(colour, 1.3));
            }
            hang(c, 7, front - 1, (8, 11), [142, 66, 122]);
            hang(c, 22, front - 1, (8, 9), [84, 146, 150]);
            c.rect(8, front + 6, 6, 1, PALE);
        }
        Trade::Fish => {
            let scales: Rgb = [156, 180, 196];
            c.rect(4, top - 2, 30, 2, [214, 228, 236]);
            for (x, y) in [(5, 5), (17, 5), (11, 8), (22, 8)] {
                c.ellipse(
                    (x as f32 + 4.0, top as f32 - y as f32 + 1.5),
                    (4.0, 2.0),
                    scales,
                );
                c.rect(x + 1, top - y + 1, 6, 1, shade(scales, 1.25));
                c.triangle(
                    (x as f32 + 7.0, top as f32 - y as f32 + 1.5),
                    (x as f32 + 11.0, top as f32 - y as f32 - 1.0),
                    (x as f32 + 11.0, top as f32 - y as f32 + 4.0),
                    shade(scales, 0.8),
                );
                c.set(x + 1, top - y, [30, 30, 40]);
            }
            // A fish for a sign.
            let (x, y) = (18.0, front as f32 + 5.0);
            c.ellipse((x - 1.0, y), (7.0, 3.6), [226, 120, 84]);
            c.triangle(
                (x + 4.0, y),
                (x + 10.0, y - 4.0),
                (x + 10.0, y + 4.0),
                [196, 92, 66],
            );
            c.rect(13, front + 3, 2, 2, [30, 30, 40]);
        }
        Trade::Flowers => {
            for (x, bloom) in [
                (4, [214, 72, 72]),
                (12, [240, 204, 96]),
                (20, [214, 116, 176]),
                (28, [150, 130, 220]),
            ] {
                c.rect(x, top - 4, 6, 4, [110, 126, 140]);
                c.rect(x, top - 7, 6, 3, LEAF);
                for (dx, dy) in [(0, 9), (3, 10), (1, 7), (4, 8)] {
                    c.rect(x + dx, top - dy, 2, 2, bloom);
                }
            }
            for x in (4..33).step_by(4) {
                c.rect(
                    x,
                    front + 1,
                    2,
                    2,
                    [[214, 72, 72], [240, 204, 96]][x as usize / 4 % 2],
                );
                c.rect(x + 2, front + 2, 2, 1, LEAF);
            }
        }
        Trade::Fruit => {
            for (x, fruit) in [
                (4, [196, 52, 44]),
                (14, [226, 146, 48]),
                (24, [128, 168, 62]),
            ] {
                heap(c, x, fruit);
                c.rect(x, front, 9, 7, [150, 112, 68]);
                c.rect(x, front, 9, 1, [190, 150, 98]);
                for dx in [1, 5] {
                    ball(c, (x + dx - 1, front - 3), shade(fruit, 0.9));
                }
            }
        }
        Trade::Furs => {
            for (x, pelt) in [
                (4, [120, 82, 54]),
                (14, [176, 104, 58]),
                (24, [150, 150, 158]),
            ] {
                hang(c, x, top - 3, (9, 13), pelt);
                c.rect(x + 2, top + 10, 5, 2, shade(pelt, 0.9));
                c.rect(x + 4, top + 12, 1, 2, shade(pelt, 0.7));
                for i in 0..10 {
                    let at = |salt| hash_unit(salt, i, x);
                    let (dx, dy) = ((at(3) * 8.0) as i32, (at(4) * 12.0) as i32);
                    c.rect(x + dx, top - 2 + dy, 1, 2, shade(pelt, 1.25));
                }
            }
            hang(c, 7, 15, (3, 9), [176, 104, 58]);
            c.rect(7, 22, 3, 3, PALE);
        }
        Trade::Glass => {
            for (x, glass) in [
                (5, [120, 200, 196]),
                (12, [206, 140, 90]),
                (19, [140, 170, 226]),
                (26, [170, 214, 130]),
            ] {
                c.ellipse((x as f32 + 2.5, top as f32 - 7.0), (2.8, 3.2), glass);
                c.rect(x + 1, top - 9, 1, 3, [244, 252, 252]);
                c.rect(x + 2, top - 4, 1, 3, shade(glass, 1.2));
                c.rect(x, top - 1, 5, 1, shade(glass, 1.2));
            }
            for (x, glass) in [
                (8, [206, 90, 96]),
                (17, [240, 200, 110]),
                (26, [110, 150, 220]),
            ] {
                c.rect(x, 15, 1, 4, PALE);
                c.ellipse((x as f32 + 0.5, 21.0), (2.5, 2.5), glass);
            }
        }
        Trade::Herbs => {
            for (x, herb) in [
                (5, [110, 140, 74]),
                (15, [142, 112, 156]),
                (25, [84, 120, 84]),
            ] {
                sack(c, x, herb);
            }
            for (x, herb) in [
                (7, [96, 128, 66]),
                (15, [150, 116, 160]),
                (22, [150, 140, 70]),
                (29, [84, 116, 72]),
            ] {
                c.rect(x, 15, 1, 3, PALE);
                c.triangle(
                    (x as f32 + 0.5, 16.0),
                    (x as f32 - 2.5, 25.0),
                    (x as f32 + 3.5, 25.0),
                    herb,
                );
            }
        }
        Trade::Honey => {
            for x in [5, 13, 21, 28] {
                c.rect(x, top - 7, 6, 7, [232, 158, 44]);
                c.rect(x + 1, top - 6, 1, 5, [255, 214, 120]);
                c.rect(x, top - 9, 6, 2, PALE);
            }
            // A hive, with everybody at home.
            for (row, half) in [3, 5, 6, 6, 5].into_iter().enumerate() {
                let tone = if row % 2 == 0 { 1.0 } else { 0.85 };
                c.rect(
                    18 - half,
                    front + 2 * row as i32,
                    2 * half,
                    2,
                    shade([214, 170, 92], tone),
                );
            }
            c.rect(17, front + 6, 3, 3, [60, 40, 30]);
            for (x, y) in [(8, 1), (28, 4), (26, 8), (10, 7)] {
                c.rect(x, front + y, 2, 1, [250, 206, 70]);
                c.set(x + 1, front + y, [40, 32, 30]);
            }
        }
        Trade::Jewels => {
            c.rect(4, top - 2, 30, 4, [58, 34, 82]);
            for (x, gem) in [
                (6, [220, 62, 84]),
                (12, [96, 200, 150]),
                (18, [240, 220, 140]),
                (24, [110, 150, 240]),
                (30, [226, 226, 240]),
            ] {
                c.rect(x, top - 4, 3, 3, gem);
                c.set(x, top - 4, [255, 255, 255]);
                c.rect(x, top - 1, 3, 1, GOLD);
            }
            c.triangle(
                (18.0, front as f32 + 9.0),
                (12.0, front as f32 + 3.0),
                (24.0, front as f32 + 3.0),
                [96, 176, 226],
            );
            c.rect(13, front + 1, 11, 2, [170, 224, 250]);
            c.rect(15, front + 2, 2, 2, [255, 255, 255]);
        }
        Trade::Lanterns => {
            for x in [6, 16, 26] {
                lantern(c, x, top - 9);
            }
            for x in [9, 22] {
                c.rect(x + 2, 15, 1, 2, IRON);
                lantern(c, x, 17);
            }
            hang(c, 15, front + 1, (8, 8), IRON);
            c.rect(17, front + 3, 4, 4, [255, 206, 110]);
        }
        Trade::Lutes => {
            for (x, wood) in [
                (5, [196, 130, 70]),
                (15, [160, 92, 50]),
                (25, [214, 164, 96]),
            ] {
                c.ellipse((x as f32 + 3.5, top as f32 - 3.5), (4.0, 4.5), wood);
                c.rect(x + 3, top - 15, 2, 10, shade(wood, 0.65));
                c.rect(x + 2, top - 16, 4, 2, shade(wood, 0.5));
                c.rect(x + 3, top - 5, 2, 2, [50, 34, 28]);
                c.rect(x + 3, top - 14, 1, 12, PALE);
            }
            for x in [9, 20] {
                c.rect(x, front + 4, 9, 2, [206, 170, 110]);
                for hole in (x + 2..x + 8).step_by(2) {
                    c.set(hole, front + 4, [60, 44, 34]);
                }
            }
        }
        Trade::Maps => {
            for (x, y) in [(5, 4), (15, 4), (25, 4), (10, 8), (20, 8)] {
                c.rect(x, top - y, 9, 4, [226, 206, 158]);
                c.rect(x + 4, top - y, 1, 4, [158, 60, 50]);
                c.ellipse(
                    (x as f32 + 1.0, top as f32 - y as f32 + 2.0),
                    (1.3, 2.0),
                    [176, 152, 104],
                );
            }
            hang(c, 8, front - 1, (20, 11), [226, 206, 158]);
            c.ellipse((15.0, front as f32 + 4.0), (4.0, 3.0), [134, 154, 104]);
            c.ellipse((23.0, front as f32 + 6.0), (3.0, 2.0), [134, 154, 104]);
            for (x, y) in [(13, 3), (16, 5), (19, 5), (22, 6)] {
                c.set(x, front + y, [170, 50, 46]);
            }
        }
        Trade::Meat => {
            // Hams from the beam, sausages in a chain.
            for x in [8, 27] {
                c.rect(x + 1, 15, 1, 2, PALE);
                c.ellipse((x as f32 + 1.5, 20.0), (3.0, 4.0), [176, 76, 62]);
                c.rect(x + 1, 24, 2, 3, PALE);
            }
            for (x, y) in [(5, 3), (11, 4), (17, 3), (23, 4), (28, 3)] {
                c.rect(x, top - y, 6, 3, [158, 66, 52]);
                c.rect(x + 1, top - y, 4, 1, [206, 110, 88]);
            }
            c.rect(12, top - 9, 11, 5, [206, 84, 78]);
            c.rect(12, top - 9, 11, 1, PALE);
            c.rect(16, top - 7, 3, 2, PALE);
            // A cleaver on the front.
            c.rect(12, front + 2, 9, 6, STEEL);
            c.rect(12, front + 7, 9, 1, [236, 240, 248]);
            c.rect(21, front + 3, 6, 2, [110, 72, 44]);
        }
        Trade::Peat => {
            let sod: Rgb = [84, 62, 46];
            for (row, count) in [(0, 5), (1, 4), (2, 2)] {
                for i in 0..count {
                    let x = 5 + 3 * row + 6 * i;
                    c.rect(x, top - 4 - 4 * row, 5, 3, sod);
                    c.rect(x, top - 4 - 4 * row, 5, 1, shade(sod, 1.5));
                }
            }
            for x in [7, 16, 25] {
                c.rect(x, front + 2, 7, 4, shade(sod, 0.85));
                c.rect(x, front + 2, 7, 1, [112, 128, 66]);
            }
        }
        Trade::Potions => {
            for (x, brew) in [
                (5, [206, 54, 60]),
                (12, [70, 110, 226]),
                (19, [96, 190, 100]),
                (26, [196, 110, 214]),
            ] {
                bottle(c, x, brew);
            }
            for (x, brew) in [(8, [240, 190, 80]), (27, [110, 210, 210])] {
                c.rect(x + 1, 15, 1, 3, PALE);
                c.ellipse((x as f32 + 1.5, 20.0), (2.5, 2.5), brew);
            }
            // A flask for a sign.
            c.rect(17, front, 3, 4, [206, 222, 226]);
            c.ellipse((18.5, front as f32 + 6.5), (4.5, 4.0), [206, 222, 226]);
            c.ellipse((18.5, front as f32 + 7.5), (3.5, 2.6), [206, 54, 60]);
        }
        Trade::Pots => {
            for (x, width, high) in [(5, 7, 8), (14, 9, 6), (25, 7, 9)] {
                let (middle, down) = (x as f32 + width as f32 / 2.0, top as f32);
                let half = high as f32 / 2.0;
                c.ellipse((middle, down - half), (width as f32 / 2.0, half), clay);
                c.rect(x + 1, top - high, width - 2, 2, shade(clay, 1.3));
                c.rect(x + 1, top - high / 2, width - 2, 1, PALE);
            }
            for (x, glaze) in [
                (8, [70, 110, 146]),
                (17, [206, 180, 130]),
                (26, [92, 128, 92]),
            ] {
                c.ellipse((x as f32 + 2.0, front as f32 + 5.5), (3.5, 4.0), glaze);
                c.rect(x, front, 4, 2, shade(glaze, 1.3));
            }
        }
        Trade::Ropes => {
            let rope: Rgb = [206, 176, 122];
            for (x, y) in [
                (10.0, 4.0),
                (19.0, 4.0),
                (28.0, 4.0),
                (14.5, 8.0),
                (23.5, 8.0),
            ] {
                let y = top as f32 - y;
                c.ellipse((x, y), (4.5, 3.8), shade(rope, 0.7));
                c.ellipse((x, y), (3.6, 3.0), rope);
                c.ellipse((x, y), (1.6, 1.2), [70, 50, 38]);
            }
            for x in [8, 18, 28] {
                for y in front..front + 11 {
                    c.rect(
                        x + y % 2,
                        y,
                        2,
                        1,
                        shade(rope, if y % 2 == 0 { 1.0 } else { 0.75 }),
                    );
                }
            }
        }
        Trade::Shells => {
            for (x, shell) in [
                (5, [240, 196, 180]),
                (14, [236, 226, 210]),
                (23, [214, 160, 176]),
            ] {
                let (middle, down) = (x as f32 + 4.0, top as f32);
                c.ellipse((middle, down - 3.0), (4.5, 5.0), shell);
                c.rect(x, top, 9, 2, shade(WOOD, 1.6));
                for rib in [x + 2, x + 4, x + 6] {
                    c.rect(rib, top - 7, 1, 7, shade(shell, 0.75));
                }
            }
            for i in 0..9 {
                let pearl = if i % 2 == 0 {
                    [244, 240, 236]
                } else {
                    [150, 200, 200]
                };
                c.rect(4 + 3 * i, front + 2 + (4 - (i - 4).abs()), 2, 2, pearl);
            }
        }
        Trade::Shoes => {
            for (x, leather) in [(5, [134, 84, 50]), (15, [74, 58, 54]), (25, [160, 62, 52])] {
                c.rect(x, top - 8, 4, 8, leather);
                c.rect(x, top - 3, 8, 3, leather);
                c.rect(x, top - 8, 4, 1, shade(leather, 1.5));
                c.rect(x, top - 1, 8, 1, shade(leather, 0.5));
            }
            // A boot for a sign.
            c.rect(14, front, 5, 10, [176, 116, 66]);
            c.rect(14, front + 6, 11, 4, [176, 116, 66]);
            c.rect(14, front + 9, 11, 1, [70, 48, 36]);
            c.rect(14, front, 5, 2, PALE);
        }
        Trade::Spices => {
            for (x, spice) in [
                (3, [206, 72, 36]),
                (11, [236, 180, 50]),
                (19, [140, 84, 50]),
                (27, [150, 160, 74]),
            ] {
                let middle = x as f32 + 4.0;
                c.triangle(
                    (middle, top as f32 - 13.0),
                    (middle - 4.0, top as f32 - 5.0),
                    (middle + 4.0, top as f32 - 5.0),
                    spice,
                );
                c.rect(x, top - 5, 7, 5, [176, 152, 110]);
                c.rect(x, top - 5, 7, 1, [214, 192, 150]);
            }
            for x in (6..32).step_by(5) {
                c.rect(x, front + 2, 2, 5, [196, 52, 40]);
                c.rect(x, front + 1, 2, 1, LEAF);
            }
        }
        Trade::Sweets => {
            for (x, glaze) in [
                (5, [240, 150, 176]),
                (15, [250, 236, 214]),
                (25, [196, 130, 80]),
            ] {
                c.ellipse(
                    (x as f32 + 4.0, top as f32 - 4.0),
                    (4.5, 3.5),
                    [206, 156, 96],
                );
                c.ellipse((x as f32 + 4.0, top as f32 - 5.5), (4.0, 2.2), glaze);
                c.rect(x + 3, top - 9, 2, 2, [206, 46, 60]);
            }
            for (x, candy) in [
                (8, [226, 70, 90]),
                (18, [110, 190, 210]),
                (28, [240, 200, 80]),
            ] {
                c.ellipse((x as f32 + 0.5, front as f32 + 4.0), (3.2, 3.2), candy);
                c.ellipse(
                    (x as f32 + 0.5, front as f32 + 4.0),
                    (1.4, 1.4),
                    [250, 244, 236],
                );
                c.rect(x, front + 7, 1, 4, PALE);
            }
        }
        Trade::Tools => {
            // A saw, a hammer and a shovel, and a box of nails.
            for x in [7, 17, 27] {
                c.rect(x, 15, 1, 3, IRON);
            }
            hang(c, 5, 18, (2, 10), [150, 104, 62]);
            c.rect(3, 18, 7, 4, IRON);
            c.rect(16, 18, 2, 7, [150, 104, 62]);
            c.rect(14, 24, 6, 5, STEEL);
            c.rect(26, 18, 4, 3, [150, 104, 62]);
            c.triangle((26.0, 21.0), (31.0, 21.0), (27.0, 31.0), STEEL);
            c.rect(6, top - 4, 11, 4, [150, 112, 68]);
            for x in (7..16).step_by(2) {
                c.rect(x, top - 6, 1, 3, STEEL);
            }
            c.rect(21, top - 3, 10, 3, IRON);
            c.rect(23, top - 5, 6, 2, IRON);
            for x in [10, 21] {
                // Horseshoes.
                c.rect(x, front + 1, 2, 8, STEEL);
                c.rect(x + 5, front + 1, 2, 8, STEEL);
                c.rect(x, front + 1, 7, 2, STEEL);
            }
        }
    }
}

fn lantern(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x, y, 6, 9, IRON);
    c.rect(x + 1, y + 2, 4, 5, [255, 206, 110]);
    c.rect(x + 2, y + 3, 2, 3, [255, 244, 200]);
    c.rect(x + 1, y - 1, 4, 1, IRON);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_stall_can_be_told_from_the_others() {
        let stalls = Trade::ALL.map(|trade| stall(trade, true).into_figure().data.unwrap());
        assert_eq!(HashSet::from(stalls).len(), Trade::ALL.len());
        let cloths: HashSet<_> = Trade::ALL.map(awning).into();
        assert_eq!(cloths.len(), Trade::ALL.len());
    }
}
