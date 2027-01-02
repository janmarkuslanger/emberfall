use emberfall_core::noise::hash_unit;
use emberfall_core::weapon::{Element, Tier, WeaponId, WeaponKind};
use emberfall_core::world::PropKind;

use super::canvas::{Canvas, Rgb, shade};
use super::{buildings, furniture};

pub const SNOW: Rgb = [232, 240, 248];
const TRUNK: Rgb = [84, 60, 44];
pub const STONE: Rgb = [104, 106, 118];
pub const WOOD: Rgb = [96, 68, 46];

pub fn prop(kind: PropKind) -> Canvas {
    match kind {
        PropKind::Pine => pine(false),
        PropKind::SnowyPine => pine(true),
        PropKind::Birch => birch(),
        PropKind::Oak => oak(),
        PropKind::AppleTree => apple_tree(true),
        PropKind::AmberTree => broadleaf([176, 112, 36], [112, 92, 74]),
        PropKind::Palm => palm(),
        PropKind::Cactus => cactus(),
        PropKind::Fountain => fountain(),
        PropKind::Statue => statue(),
        PropKind::Boulder => boulder(),
        PropKind::Stall => stall(),
        PropKind::Well => well(),
        PropKind::Lamp => lamp(),
        PropKind::Wall => wall(),
        PropKind::Column => column(),
        PropKind::DeadTree => bare_tree([82, 74, 64]),
        PropKind::CharredTree => bare_tree([40, 36, 38]),
        PropKind::GlowShroom => glow_shroom(),
        PropKind::Vent => vent(),
        PropKind::Tent => tent(),
        PropKind::Campfire => campfire(),
        PropKind::Tomb => tomb(),
        PropKind::StandingStone => standing_stone(),
        PropKind::CaveMouth => cave_mouth(),
        PropKind::Stalagmite => stalagmite(),
        PropKind::FrostBloom => frost_bloom(),
        PropKind::Stump => stump(),
        PropKind::OrcHut => orc_hut(),
        PropKind::WarBanner => war_banner(),
        PropKind::Palisade => palisade(),
        PropKind::Hull => hull(),
        PropKind::Signpost => signpost(true, true, true),
        PropKind::Gate => buildings::gate(),
        _ => buildings::building(kind, None).unwrap_or_else(|| furniture::furniture(kind)),
    }
}

fn pine(snowy: bool) -> Canvas {
    let green: Rgb = if snowy { [48, 72, 76] } else { [28, 56, 44] };
    let mut c = Canvas::new(26, 40);
    c.rect(11, 32, 4, 7, TRUNK);
    for (top, bottom, half) in [(18.0, 34.0, 12.0), (10.0, 25.0, 9.5), (1.0, 16.0, 7.0)] {
        c.triangle(
            (13.0, top),
            (13.0 - half, bottom),
            (13.0 + half, bottom),
            green,
        );
        c.triangle(
            (13.0, top + 2.0),
            (13.0, bottom),
            (13.0 + half, bottom),
            shade(green, 0.78),
        );
        if snowy {
            c.triangle(
                (13.0, top),
                (13.0 - half * 0.55, top + 7.0),
                (13.0 + half * 0.45, top + 6.0),
                SNOW,
            );
        }
    }
    c.outline()
}

fn birch() -> Canvas {
    let leaf: Rgb = [132, 88, 40];
    let mut c = Canvas::new(28, 36);
    c.rect(12, 18, 4, 17, [214, 210, 200]);
    for (x, y) in [(12, 22), (14, 26), (12, 30)] {
        c.rect(x, y, 2, 1, [60, 56, 56]);
    }
    c.ellipse((14.0, 12.0), (11.5, 10.0), shade(leaf, 0.8));
    c.ellipse((12.0, 10.0), (9.0, 8.0), leaf);
    c.ellipse((10.0, 7.5), (4.5, 3.5), shade(leaf, 1.2));
    c.outline()
}

/// Taller than a birch, with a wide crown.
fn broadleaf(leaf: Rgb, bark: Rgb) -> Canvas {
    let mut c = Canvas::new(34, 46);
    c.rect(15, 24, 5, 21, bark);
    c.rect(15, 24, 2, 21, shade(bark, 1.2));
    c.ellipse((17.0, 16.0), (15.0, 13.0), shade(leaf, 0.72));
    c.ellipse((14.0, 13.0), (11.5, 10.0), leaf);
    c.ellipse((23.0, 17.0), (7.0, 6.0), shade(leaf, 0.88));
    c.ellipse((11.0, 9.0), (6.0, 4.5), shade(leaf, 1.25));
    c.outline()
}

/// Low and broad, with a crown made of many clumps of leaves.
fn oak() -> Canvas {
    let (bark, leaf): (Rgb, Rgb) = ([92, 72, 52], [74, 104, 46]);
    let mut c = Canvas::new(46, 46);
    c.rect(20, 28, 6, 17, bark);
    c.rect(20, 28, 2, 17, shade(bark, 1.25));
    c.triangle((16.0, 45.0), (23.0, 37.0), (30.0, 45.0), bark);
    c.line((21, 32), (13, 26), bark);
    c.line((24, 32), (33, 25), bark);
    for (x, y, size) in [(10.0, 22.0, 9.0), (36.0, 22.0, 9.0), (23.0, 21.0, 13.0)] {
        c.ellipse((x, y), (size, size * 0.85), shade(leaf, 0.66));
    }
    for (x, y, size) in [(14.0, 15.0, 9.5), (32.0, 15.0, 9.5), (23.0, 11.0, 10.5)] {
        c.ellipse((x, y), (size, size * 0.85), shade(leaf, 0.9));
    }
    for (x, y, size) in [
        (17.0, 8.0, 5.5),
        (10.0, 15.0, 4.5),
        (27.0, 13.0, 4.5),
        (36.0, 17.0, 3.5),
        (20.0, 19.0, 3.5),
    ] {
        c.ellipse((x, y), (size, size * 0.7), shade(leaf, 1.22));
    }
    c.outline()
}

/// A rowing boat from the side, its bow to the right, or only the planks that face the viewer.
pub fn boat(is_whole: bool) -> Canvas {
    let (planks, inside): (Rgb, Rgb) = ([128, 84, 50], [62, 42, 32]);
    let mut c = Canvas::new(52, 20);
    if is_whole {
        // The far side and the benches.
        c.ellipse((25.0, 9.0), (22.0, 4.5), shade(planks, 0.8));
        c.ellipse((25.0, 9.5), (20.0, 3.2), inside);
        for x in [12, 34] {
            c.rect(x, 7, 3, 5, shade(planks, 1.1));
        }
        c.triangle((44.0, 5.0), (44.0, 12.0), (51.0, 2.5), shade(planks, 0.8));
    }
    for y in 10..18 {
        let depth = (y - 10) as f32;
        let (left, right) = (3.0 + depth * 0.55, 50.0 - depth * 1.35);
        let tone = match y {
            10 => 1.3,
            13 | 16 => 0.72,
            _ => 1.0,
        };
        c.rect(
            left as i32,
            y,
            (right - left) as i32,
            1,
            shade(planks, tone),
        );
    }
    c.line((26, 11), (17, 18), [168, 132, 88]);
    c.line((27, 11), (18, 18), [168, 132, 88]);
    c.outline()
}

/// Small enough to reach the apples, if there are any.
pub fn apple_tree(bears_fruit: bool) -> Canvas {
    let (bark, leaf): (Rgb, Rgb) = ([98, 74, 54], [88, 126, 54]);
    let mut c = Canvas::new(36, 38);
    c.rect(16, 24, 4, 13, bark);
    c.rect(16, 24, 1, 13, shade(bark, 1.3));
    c.line((17, 27), (10, 21), bark);
    c.line((19, 27), (26, 21), bark);
    c.ellipse((18.0, 16.0), (16.0, 11.5), shade(leaf, 0.7));
    for (x, y, size) in [(11.0, 13.0, 8.5), (25.0, 14.0, 8.5), (18.0, 9.0, 8.0)] {
        c.ellipse((x, y), (size, size * 0.85), shade(leaf, 0.92));
    }
    for (x, y, size) in [(14.0, 6.5, 4.5), (8.0, 11.5, 3.5), (23.0, 11.0, 4.0)] {
        c.ellipse((x, y), (size, size * 0.7), shade(leaf, 1.22));
    }
    if bears_fruit {
        for (x, y) in [
            (6, 15),
            (12, 19),
            (11, 9),
            (18, 14),
            (19, 22),
            (25, 18),
            (24, 8),
            (30, 14),
        ] {
            c.rect(x, y, 3, 3, [196, 46, 40]);
            c.set(x, y, [238, 128, 104]);
        }
    }
    c.outline()
}

fn palm() -> Canvas {
    let (bark, leaf): (Rgb, Rgb) = ([118, 88, 58], [70, 104, 52]);
    let mut c = Canvas::new(34, 42);
    for y in 13..41 {
        let bend = ((y - 13) as f32 / 9.0).sin() * 2.0;
        let tone = if y % 4 == 0 { 0.7 } else { 1.0 };
        c.rect(16 + bend as i32, y, 3, 1, shade(bark, tone));
    }
    for (tip, tone) in [
        ((2, 14), 0.8),
        ((32, 15), 0.75),
        ((5, 4), 1.1),
        ((29, 4), 1.0),
        ((10, 22), 0.7),
        ((25, 22), 0.7),
    ] {
        for shift in 0..3 {
            c.line((17, 11 + shift), (tip.0, tip.1 + shift), shade(leaf, tone));
        }
    }
    c.ellipse((17.5, 12.0), (3.0, 2.5), [104, 72, 42]);
    c.outline()
}

fn cactus() -> Canvas {
    let green: Rgb = [74, 102, 66];
    let mut c = Canvas::new(18, 26);
    for (x, y, width, height) in [
        (7, 2, 5, 23),
        (2, 9, 3, 7),
        (2, 14, 6, 3),
        (14, 6, 3, 8),
        (11, 12, 6, 3),
    ] {
        c.rect(x, y, width, height, green);
        c.rect(x, y, 1, height, shade(green, 1.3));
    }
    for y in (4..24).step_by(4) {
        c.set(9, y, [196, 190, 150]);
    }
    c.outline()
}

fn fountain() -> Canvas {
    let mut c = Canvas::new(34, 34);
    c.ellipse((17.0, 23.0), (15.5, 9.0), shade(STONE, 0.8));
    c.ellipse((17.0, 21.5), (15.5, 8.5), shade(STONE, 1.2));
    c.ellipse((17.0, 21.5), (12.5, 6.0), [48, 84, 112]);
    c.rect(15, 8, 4, 14, shade(STONE, 1.1));
    c.ellipse((17.0, 9.0), (7.0, 3.0), shade(STONE, 1.3));
    for x in [11, 13, 20, 22] {
        c.line((x, 9), (x + (x - 17) / 3, 20), [132, 176, 204]);
    }
    c.outline()
}

fn statue() -> Canvas {
    let pale = shade(STONE, 1.25);
    let mut c = Canvas::new(16, 38);
    c.rect(1, 29, 14, 8, shade(STONE, 0.9));
    c.rect(1, 29, 14, 2, pale);
    c.rect(4, 13, 8, 16, STONE);
    c.rect(4, 13, 3, 16, pale);
    c.ellipse((8.0, 9.0), (3.0, 3.5), pale);
    c.rect(12, 8, 1, 21, shade(STONE, 1.4));
    c.outline()
}

fn boulder() -> Canvas {
    let mut c = Canvas::new(20, 17);
    c.ellipse((10.0, 9.5), (8.5, 6.5), shade(STONE, 0.75));
    c.ellipse((9.0, 8.0), (7.0, 5.0), STONE);
    c.ellipse((7.5, 6.0), (3.5, 2.0), shade(STONE, 1.25));
    c.line((11, 8), (14, 12), shade(STONE, 0.6));
    c.outline()
}

fn stall() -> Canvas {
    let mut c = Canvas::new(38, 30);
    c.rect(3, 10, 2, 19, WOOD);
    c.rect(33, 10, 2, 19, WOOD);
    c.rect(2, 19, 34, 8, shade(WOOD, 1.15));
    c.rect(2, 19, 34, 1, shade(WOOD, 1.5));
    for (x, colour) in [
        (6, [176, 60, 50]),
        (11, [206, 170, 80]),
        (16, [90, 130, 80]),
        (21, [110, 130, 170]),
        (26, [176, 110, 60]),
    ] {
        c.rect(x, 16, 4, 3, colour);
    }
    for stripe in 0..6 {
        let cloth = if stripe % 2 == 0 {
            [150, 48, 46]
        } else {
            [206, 196, 172]
        };
        c.rect(1 + stripe * 6, 3, 6, 8, cloth);
        c.rect(1 + stripe * 6, 11, 5, 1, shade(cloth, 0.8));
    }
    c.outline()
}

/// A post with a board for each side that something lies on, and one without a tip for what lies
/// straight ahead or behind.
pub fn signpost(west: bool, east: bool, ahead: bool) -> Canvas {
    // Paler than anything that grows, so that it catches the eye in a forest too.
    const BOARD: Rgb = [196, 162, 108];
    let mut c = Canvas::new(34, 36);
    c.rect(15, 3, 4, 32, WOOD);
    c.rect(15, 3, 1, 32, shade(WOOD, 1.35));
    c.rect(15, 2, 4, 1, shade(WOOD, 1.5));
    c.ellipse((17.0, 34.0), (5.0, 1.5), shade(STONE, 0.9));
    let mut top = 5;
    let board = |c: &mut Canvas, left: i32, top: i32, width: i32| {
        c.rect(left, top, width, 7, BOARD);
        c.rect(left, top, width, 1, shade(BOARD, 1.2));
        c.rect(left, top + 6, width, 1, shade(BOARD, 0.7));
        // Nobody could read letters as small as these.
        for x in (left + 2..left + width - 2).filter(|x| x % 4 != 0) {
            c.set(x, top + 3, shade(BOARD, 0.4));
        }
    };
    if west {
        board(&mut c, 6, top, 15);
        c.triangle(
            (6.5, top as f32),
            (6.5, top as f32 + 7.0),
            (1.5, top as f32 + 3.5),
            BOARD,
        );
        top += 8;
    }
    if east {
        board(&mut c, 13, top, 15);
        c.triangle(
            (27.5, top as f32),
            (27.5, top as f32 + 7.0),
            (32.5, top as f32 + 3.5),
            BOARD,
        );
        top += 8;
    }
    if ahead {
        board(&mut c, 9, top, 16);
    }
    c.outline()
}

fn well() -> Canvas {
    let mut c = Canvas::new(24, 30);
    c.rect(4, 8, 2, 14, WOOD);
    c.rect(18, 8, 2, 14, WOOD);
    c.triangle((12.0, 1.0), (1.0, 10.0), (23.0, 10.0), [70, 82, 108]);
    c.ellipse((12.0, 23.0), (10.0, 6.0), STONE);
    c.ellipse((12.0, 21.0), (7.5, 3.5), [24, 34, 50]);
    c.line((12, 10), (12, 19), [190, 180, 150]);
    c.outline()
}

/// The glass of a lamp and the flame in it.
pub(super) const LAMPLIGHT: [Rgb; 2] = [[255, 206, 110], [255, 244, 200]];

fn lamp() -> Canvas {
    let iron: Rgb = [52, 52, 62];
    let mut c = Canvas::new(11, 34);
    c.rect(5, 10, 1, 22, iron);
    c.rect(3, 31, 5, 2, iron);
    c.rect(3, 3, 5, 7, LAMPLIGHT[0]);
    c.rect(4, 4, 3, 4, LAMPLIGHT[1]);
    c.rect(2, 2, 7, 1, iron);
    c.rect(3, 10, 5, 1, iron);
    c.set(5, 1, iron);
    c.outline()
}

/// Exactly one tile wide and without an outline, so neighbours join up seamlessly.
fn wall() -> Canvas {
    let mut c = Canvas::new(16, 32);
    c.rect(0, 5, 16, 27, STONE);
    c.rect(0, 5, 16, 6, shade(STONE, 1.25));
    for x in [0, 8] {
        c.rect(x, 1, 5, 5, shade(STONE, 1.25));
        c.rect(x, 1, 5, 1, shade(STONE, 1.5));
    }
    for (row, y) in (11..32).step_by(5).enumerate() {
        c.rect(0, y, 16, 1, shade(STONE, 0.65));
        c.rect(
            if row % 2 == 0 { 4 } else { 11 },
            y,
            1,
            5,
            shade(STONE, 0.65),
        );
    }
    c
}

fn column() -> Canvas {
    let mut c = Canvas::new(16, 36);
    c.rect(2, 31, 12, 4, shade(STONE, 0.8));
    c.rect(4, 6, 8, 25, STONE);
    for x in [6, 9] {
        c.rect(x, 7, 1, 24, shade(STONE, 0.7));
    }
    c.rect(10, 6, 2, 25, shade(STONE, 0.75));
    c.triangle((4.0, 7.0), (12.0, 7.0), (6.0, 1.0), STONE);
    c.outline()
}

fn bare_tree(bark: Rgb) -> Canvas {
    let mut c = Canvas::new(28, 36);
    c.triangle((14.0, 8.0), (10.5, 35.0), (17.5, 35.0), bark);
    for (from, to) in [
        ((14, 20), (4, 9)),
        ((8, 13), (8, 5)),
        ((6, 11), (1, 12)),
        ((14, 16), (23, 6)),
        ((19, 10), (26, 11)),
        ((14, 12), (15, 1)),
        ((15, 24), (22, 18)),
    ] {
        c.line(from, to, bark);
        c.line((from.0, from.1 + 1), (to.0, to.1 + 1), shade(bark, 0.75));
    }
    c.outline()
}

fn glow_shroom() -> Canvas {
    let cap: Rgb = [84, 196, 180];
    let mut c = Canvas::new(15, 13);
    c.rect(5, 7, 2, 5, [180, 190, 176]);
    c.rect(10, 9, 1, 3, [180, 190, 176]);
    c.ellipse((6.0, 5.5), (4.5, 3.0), cap);
    c.ellipse((10.5, 8.5), (2.5, 1.8), shade(cap, 0.85));
    c.set(4, 4, [214, 255, 244]);
    c.set(7, 5, [214, 255, 244]);
    c.outline()
}

fn vent() -> Canvas {
    let mut c = Canvas::new(18, 10);
    for (from, to) in [
        ((1, 5), (7, 3)),
        ((7, 3), (10, 6)),
        ((10, 6), (16, 4)),
        ((8, 4), (6, 8)),
    ] {
        c.line(from, to, [255, 136, 40]);
        c.line((from.0, from.1 + 1), (to.0, to.1 + 1), [176, 52, 20]);
    }
    c.outline()
}

/// The altar of a shrine. Its flame goes out once the blessing is taken.
pub fn altar(lit: bool) -> Canvas {
    let mut c = Canvas::new(22, 28);
    c.rect(2, 22, 18, 5, shade(STONE, 0.75));
    c.rect(5, 15, 12, 8, STONE);
    c.rect(3, 12, 16, 4, shade(STONE, 1.2));
    c.line((11, 17), (11, 21), shade(STONE, 0.5));
    c.line((9, 19), (13, 19), shade(STONE, 0.5));
    if lit {
        c.triangle((11.0, 1.0), (7.0, 12.0), (15.0, 12.0), [110, 170, 255]);
        c.triangle((11.0, 5.0), (9.0, 12.0), (13.0, 12.0), [224, 240, 255]);
    }
    c.outline()
}

/// A ring on the ground around the foe that magic is aimed at.
pub fn target_ring() -> Canvas {
    let mut c = Canvas::new(32, 14);
    for y in 0..14 {
        for x in 0..32 {
            let (dx, dy) = ((x as f32 - 15.5) / 16.0, (y as f32 - 6.5) / 7.0);
            let distance = dx.hypot(dy);
            if (0.78..1.0).contains(&distance) && (x / 4) % 4 != 3 {
                c.set_alpha(x, y, [255, 214, 110], 230);
            }
        }
    }
    c
}

fn tent() -> Canvas {
    let hide: Rgb = [150, 120, 84];
    let mut c = Canvas::new(34, 28);
    c.triangle((17.0, 2.0), (1.0, 27.0), (33.0, 27.0), hide);
    c.triangle((17.0, 2.0), (17.0, 27.0), (33.0, 27.0), shade(hide, 0.8));
    c.triangle((17.0, 9.0), (11.0, 27.0), (22.0, 27.0), [40, 30, 28]);
    c.line((17, 0), (17, 4), WOOD);
    c.outline()
}

/// Cut off at the height of a knee, by somebody in a hurry.
fn stump() -> Canvas {
    let (bark, wood): (Rgb, Rgb) = ([78, 60, 46], [156, 124, 84]);
    let mut c = Canvas::new(16, 14);
    c.rect(3, 5, 10, 7, bark);
    c.rect(3, 5, 3, 7, shade(bark, 1.25));
    c.triangle((1.0, 13.0), (4.0, 8.0), (6.0, 13.0), bark);
    c.triangle((10.0, 13.0), (12.0, 8.0), (15.0, 13.0), shade(bark, 0.8));
    c.ellipse((8.0, 5.0), (5.5, 2.8), wood);
    c.ellipse((8.0, 5.0), (3.0, 1.4), shade(wood, 0.8));
    c.triangle((10.0, 4.0), (13.0, 4.5), (12.5, 0.5), shade(wood, 0.9));
    c.outline()
}

const HIDE: Rgb = [134, 100, 72];
const BONE: Rgb = [206, 196, 168];
const BLOODCLOTH: Rgb = [142, 34, 32];

/// Hides over the ribs of something large.
fn orc_hut() -> Canvas {
    let mut c = Canvas::new(50, 40);
    c.ellipse((25.0, 36.0), (23.5, 31.0), HIDE);
    for x in 25..50 {
        for y in 0..40 {
            let (dx, dy) = ((x as f32 - 24.5) / 23.5, (y as f32 - 35.5) / 31.0);
            if dx.hypot(dy) <= 1.0 {
                c.set(x, y, shade(HIDE, 0.78));
            }
        }
    }
    // Patches, and the seams between them.
    for (from, to) in [
        ((8, 24), (19, 11)),
        ((40, 26), (33, 10)),
        ((12, 37), (9, 26)),
    ] {
        c.line(from, to, shade(HIDE, 0.55));
    }
    c.ellipse((25.0, 38.0), (7.0, 14.0), [30, 22, 24]);
    for (from, to) in [((6, 36), (14, 8)), ((44, 36), (36, 8)), ((14, 8), (20, 3))] {
        c.line(from, to, BONE);
        c.line((from.0 + 1, from.1), (to.0 + 1, to.1), shade(BONE, 0.8));
    }
    c.line((36, 8), (30, 3), BONE);
    // A skull over the door keeps visitors polite.
    c.ellipse((25.0, 21.0), (4.0, 3.2), BONE);
    c.rect(23, 23, 4, 2, BONE);
    c.set(23, 21, [30, 22, 24]);
    c.set(26, 21, [30, 22, 24]);
    c.outline()
}

fn war_banner() -> Canvas {
    let mut c = Canvas::new(18, 40);
    c.rect(3, 2, 2, 37, WOOD);
    c.rect(1, 4, 15, 1, shade(WOOD, 1.3));
    c.rect(5, 5, 11, 17, BLOODCLOTH);
    c.rect(13, 5, 3, 17, shade(BLOODCLOTH, 0.75));
    for (x, length) in [(5, 4), (8, 2), (11, 5), (14, 3)] {
        c.rect(x, 22, 2, length, shade(BLOODCLOTH, 0.85));
    }
    // An oar in two pieces.
    c.line((7, 19), (9, 14), BONE);
    c.line((11, 12), (13, 7), BONE);
    c.rect(12, 6, 2, 3, BONE);
    c.ellipse((4.0, 2.0), (2.0, 2.0), BONE);
    c.outline()
}

/// One tile wide, so that several of them make a wall.
fn palisade() -> Canvas {
    let mut c = Canvas::new(16, 34);
    for (i, x) in [0, 5, 11].into_iter().enumerate() {
        let (top, tone) = ([3, 0, 4][i], [1.0, 1.15, 0.85][i]);
        let bark = shade([92, 70, 50], tone);
        c.rect(x, top + 5, 5, 29 - top, bark);
        c.rect(x + 4, top + 5, 1, 29 - top, shade(bark, 0.6));
        c.triangle(
            (x as f32, top as f32 + 6.0),
            (x as f32 + 5.0, top as f32 + 6.0),
            (x as f32 + 2.5, top as f32 - 0.5),
            [176, 146, 104],
        );
    }
    c.rect(0, 16, 16, 2, [120, 100, 76]);
    c.rect(0, 26, 16, 2, [104, 86, 66]);
    c
}

/// Ribs on a keel, with the first planks nailed to them.
fn hull() -> Canvas {
    let planks: Rgb = [132, 92, 58];
    let mut c = Canvas::new(84, 42);
    for x in [10, 74] {
        c.rect(x, 30, 3, 11, shade(WOOD, 0.8));
    }
    for (i, x) in (12..76).step_by(8).enumerate() {
        let top = 8 + (i as i32 * 2 - 7).abs();
        c.rect(x, top, 2, 32 - top, shade(planks, 1.25));
    }
    for y in 20..34 {
        let depth = (y - 20) as f32;
        let (left, right) = (4.0 + depth * 0.9, 80.0 - depth * 1.1);
        let tone = if y % 4 == 0 { 0.66 } else { 1.0 };
        // The last planks are still missing.
        let end = if y < 26 { 58.0 } else { right };
        c.rect(left as i32, y, (end - left) as i32, 1, shade(planks, tone));
    }
    c.rect(12, 34, 58, 2, shade(planks, 0.6));
    c.triangle((72.0, 30.0), (82.0, 3.0), (76.0, 30.0), shade(planks, 0.8));
    c.triangle((12.0, 30.0), (2.0, 8.0), (8.0, 30.0), shade(planks, 0.8));
    c.outline()
}

fn campfire() -> Canvas {
    let mut c = Canvas::new(18, 18);
    c.ellipse((9.0, 14.0), (8.0, 3.0), shade(STONE, 0.7));
    c.line((4, 15), (13, 11), WOOD);
    c.line((4, 11), (13, 15), WOOD);
    c.triangle((9.0, 1.0), (4.5, 13.0), (13.5, 13.0), [226, 92, 30]);
    c.triangle((9.0, 5.0), (6.5, 13.0), (11.5, 13.0), [252, 196, 70]);
    c.outline()
}

fn tomb() -> Canvas {
    let mut c = Canvas::new(18, 24);
    c.ellipse((9.0, 8.0), (6.5, 6.5), STONE);
    c.rect(3, 8, 12, 14, STONE);
    c.rect(11, 8, 4, 14, shade(STONE, 0.75));
    c.rect(2, 20, 14, 3, shade(STONE, 0.65));
    c.line((8, 7), (8, 15), shade(STONE, 0.5));
    c.line((6, 10), (10, 10), shade(STONE, 0.5));
    c.outline()
}

fn standing_stone() -> Canvas {
    let rune: Rgb = [110, 220, 240];
    let mut c = Canvas::new(24, 46);
    c.triangle((11.0, 1.0), (3.0, 45.0), (21.0, 45.0), shade(STONE, 0.85));
    c.rect(6, 12, 11, 33, shade(STONE, 0.85));
    c.rect(13, 12, 4, 33, shade(STONE, 0.65));
    for (a, b) in [
        ((9, 16), (9, 22)),
        ((9, 16), (12, 19)),
        ((9, 27), (12, 30)),
        ((12, 27), (9, 30)),
        ((9, 35), (9, 40)),
        ((9, 37), (12, 35)),
    ] {
        c.line(a, b, rune);
    }
    c.outline()
}

/// A hole in a heap of rock, three tiles wide.
fn cave_mouth() -> Canvas {
    let mut c = Canvas::new(50, 42);
    c.ellipse((25.0, 30.0), (24.0, 28.0), shade(STONE, 0.62));
    c.ellipse((17.0, 22.0), (12.0, 15.0), shade(STONE, 0.8));
    c.ellipse((32.0, 18.0), (11.0, 12.0), shade(STONE, 0.72));
    c.ellipse((25.0, 38.0), (12.0, 19.0), shade(STONE, 0.4));
    c.ellipse((25.0, 40.0), (10.0, 17.0), [9, 8, 13]);
    for (x, length) in [(18, 7), (22, 11), (27, 8), (32, 6)] {
        c.line((x, 22), (x - 1, 22 + length), [58, 74, 50]);
    }
    c.outline()
}

fn stalagmite() -> Canvas {
    let mut c = Canvas::new(16, 24);
    c.triangle((6.0, 2.0), (1.0, 22.0), (12.0, 22.0), shade(STONE, 0.75));
    c.triangle((11.0, 10.0), (8.0, 22.0), (15.0, 22.0), shade(STONE, 0.6));
    c.line((6, 5), (4, 20), shade(STONE, 1.05));
    c.outline()
}

fn frost_bloom() -> Canvas {
    let petal: Rgb = [150, 214, 255];
    let mut c = Canvas::new(13, 15);
    c.line((6, 8), (6, 13), [70, 120, 90]);
    c.line((6, 12), (3, 10), [70, 120, 90]);
    c.ellipse((6.5, 5.0), (4.5, 4.0), petal);
    c.ellipse((6.5, 5.0), (1.6, 1.6), [250, 250, 220]);
    for (x, y) in [(4, 2), (9, 2), (4, 7), (9, 7)] {
        c.set(x, y, shade(petal, 0.7));
    }
    c.outline()
}

pub fn chest(open: bool) -> Canvas {
    let mut c = Canvas::new(20, 18);
    c.rect(2, 8, 16, 9, WOOD);
    c.rect(2, 11, 16, 1, shade(WOOD, 0.6));
    if open {
        c.rect(2, 2, 16, 5, shade(WOOD, 0.6));
        c.rect(3, 7, 14, 2, [30, 22, 22]);
    } else {
        c.rect(2, 4, 16, 5, shade(WOOD, 1.2));
        c.rect(9, 7, 2, 4, [226, 186, 90]);
    }
    for x in [2, 17] {
        c.rect(x, if open { 2 } else { 4 }, 1, 13, [206, 168, 84]);
    }
    c.outline()
}

pub fn element_colour(element: Element) -> Rgb {
    match element {
        Element::Fire => [255, 130, 50],
        Element::Lightning => [150, 170, 255],
        Element::Wind => [170, 240, 210],
    }
}

/// Colours of a weapon: the blade and the grip, or the string and the wood.
fn metals(id: WeaponId) -> (Rgb, Rgb) {
    match id.stats().tier {
        Tier::Worn => ([150, 122, 104], [78, 60, 48]),
        Tier::Common => ([190, 196, 206], LEATHER_GRIP),
        Tier::Fine => ([176, 214, 240], [210, 170, 80]),
        Tier::Legendary => ([255, 222, 150], [150, 52, 60]),
    }
}

/// Distance of a bow's handle from the left edge of its picture.
pub const BOW_GRIP: f32 = 6.0;
pub const DRAWN_BOW_GRIP: f32 = 10.0;

/// A bow that bends to the right around its handle, with the string up to `pull` pixels behind it.
fn bow(id: WeaponId, c: &mut Canvas, handle: i32, pull: i32) {
    let (_, wood) = metals(id);
    let tip = handle - 4;
    for end in [1, 17] {
        c.line((tip, end), (tip - pull, 9), [214, 212, 200]);
    }
    // Both limbs, from the tip to the handle.
    for half in [-1, 1] {
        for (x, off) in [
            (0, 8),
            (1, 8),
            (1, 7),
            (2, 6),
            (3, 5),
            (3, 4),
            (4, 3),
            (4, 2),
        ] {
            let shine = if off > 6 { 1.35 } else { 1.0 };
            c.set(tip + x, 9 + half * off, shade(wood, shine));
        }
    }
    c.rect(handle, 8, 1, 3, shade(wood, 0.6));
}

/// A bow at the moment before the shot, pointing right.
pub fn drawn_bow(id: WeaponId) -> Canvas {
    let mut c = Canvas::new(17, 19);
    let handle = DRAWN_BOW_GRIP as i32;
    bow(id, &mut c, handle, 4);
    c.rect(handle - 8, 9, 12, 1, WOOD);
    c.rect(handle + 4, 8, 1, 3, [210, 214, 222]);
    c.set(handle + 5, 9, [210, 214, 222]);
    c.outline()
}

/// The equipped weapon, pointing right with the grip at the left edge. Twin swords are drawn
/// once per hand.
pub fn weapon(id: WeaponId) -> Canvas {
    let weapon = id.stats();
    let (blade, grip) = metals(id);
    // Pommel, grip and guard, then a blade that is bright above its ridge and runs to a point.
    let sword = |length: i32, thickness: i32| {
        let mut c = Canvas::new(length + 9, 9);
        let guard = shade(grip, 1.35);
        c.rect(1, 3, 1, 3, guard);
        c.rect(2, 4, 3, 1, grip);
        c.rect(5, 2, 1, 5, guard);
        let top = 4 - thickness / 2;
        c.rect(6, top, length - 2, thickness, blade);
        c.rect(6, top + thickness - 1, length - 3, 1, shade(blade, 0.68));
        c.set(length + 4, 4, blade);
        c.rect(6, top, length / 2, 1, shade(blade, 1.2));
        c.set(length + 5, 4, blade);
        c
    };
    match weapon.kind {
        WeaponKind::OneHanded => sword(13, 2),
        WeaponKind::TwoHanded => sword(19, 3),
        // A long, slender blade with a round guard.
        WeaponKind::TwinBlades => {
            let mut c = Canvas::new(23, 9);
            c.rect(1, 4, 4, 1, grip);
            c.set(2, 4, shade(grip, 1.5));
            c.rect(5, 3, 1, 3, shade(grip, 1.35));
            c.rect(6, 4, 13, 1, blade);
            c.rect(6, 5, 9, 1, shade(blade, 0.68));
            c.line((18, 4), (20, 3), shade(blade, 1.2));
            c
        }
        WeaponKind::Bow => {
            let mut c = Canvas::new(9, 19);
            bow(id, &mut c, BOW_GRIP as i32, 0);
            c
        }
        WeaponKind::Magic(element) => {
            let glow = element_colour(element);
            // A short, thin wand that ends in a pointed shard of crystal.
            let mut c = Canvas::new(13, 5);
            c.rect(1, 2, 7, 1, grip);
            c.rect(7, 1, 2, 3, glow);
            c.rect(9, 2, 2, 1, glow);
            c.set(8, 2, [255, 255, 255]);
            c
        }
    }
    .outline()
}

const LEATHER_GRIP: Rgb = [104, 70, 46];

pub fn arrow() -> Canvas {
    let mut c = Canvas::new(14, 5);
    c.rect(1, 2, 10, 1, WOOD);
    c.rect(10, 1, 2, 3, [210, 214, 222]);
    c.rect(1, 1, 2, 3, [220, 220, 220]);
    c
}

/// A noose with its rope trailing behind, flying right.
pub fn rope() -> Canvas {
    const HEMP: Rgb = [206, 172, 112];
    let mut c = Canvas::new(26, 11);
    c.ellipse((18.0, 5.5), (6.5, 4.0), HEMP);
    for y in 0..11 {
        for x in 0..26 {
            let (dx, dy) = ((x as f32 + 0.5 - 18.0) / 5.0, (y as f32 + 0.5 - 5.5) / 2.6);
            if dx.hypot(dy) <= 1.0 {
                c.set_alpha(x, y, HEMP, 0);
            }
        }
    }
    c.line((11, 5), (7, 6), HEMP);
    c.line((7, 6), (3, 4), HEMP);
    c.line((3, 4), (1, 5), HEMP);
    c.outline()
}

/// A glowing ball with a fading tail, flying right.
pub fn bolt(element: Element) -> Canvas {
    let colour = element_colour(element);
    let (width, height) = match element {
        Element::Fire => (18, 11),
        Element::Lightning => (20, 7),
        Element::Wind => (18, 25),
    };
    let mut c = Canvas::new(width, height);
    let middle = (height - 1) as f32 / 2.0;
    for y in 0..height {
        for x in 0..width {
            let along = x as f32 / width as f32;
            let off = (y as f32 - middle).abs() / (middle + 0.5);
            let strength = match element {
                // A crescent: bright where the distance from the left focus is right.
                Element::Wind => {
                    let bend = along + off * off * 0.55;
                    1.0 - (bend - 0.8).abs() * 4.0
                }
                Element::Lightning => {
                    let zigzag = ((x % 6) as f32 / 3.0 - 1.0) * 0.5;
                    let side = (y as f32 - middle) / (middle + 0.5);
                    1.0 - (side - zigzag).abs() * 2.2
                }
                Element::Fire => along * 1.5 - off,
            };
            if strength > 0.1 {
                let core = (strength - 0.5).max(0.0);
                let lit = colour.map(|ch| (ch as f32 + core * 200.0).min(255.0) as u8);
                c.set_alpha(x, y, lit, (strength.min(1.0) * 255.0) as u8);
            }
        }
    }
    c
}

/// A white crescent that sweeps to the right, tinted and scaled per swing.
pub fn slash() -> Canvas {
    let mut c = Canvas::new(32, 48);
    for y in 0..48 {
        for x in 0..32 {
            let (dx, dy) = (x as f32 + 2.0, y as f32 - 23.5);
            let (radius, angle) = (dx.hypot(dy), dy.atan2(dx).abs());
            let edge = 30.0;
            let width = 11.0 * (1.0 - angle / 1.25);
            if radius < edge && radius > edge - width {
                let alpha = 170.0 * (1.0 - (edge - radius) / width);
                c.set_alpha(x, y, [255, 255, 255], alpha as u8);
            }
        }
    }
    c
}

pub fn burst() -> Canvas {
    let mut c = Canvas::new(48, 48);
    for y in 0..48 {
        for x in 0..48 {
            let distance = (x as f32 - 23.5).hypot(y as f32 - 23.5) / 24.0;
            let ragged = distance + 0.18 * hash_unit(3, x / 3, y / 3);
            if ragged < 1.0 {
                let alpha = 240.0 * (1.0 - ragged * 0.7);
                c.set_alpha(x, y, [255, 255, 255], alpha as u8);
            }
        }
    }
    c
}

pub fn shadow() -> Canvas {
    let mut c = Canvas::new(16, 6);
    c.ellipse((8.0, 3.0), (8.0, 3.0), [8, 8, 16]);
    for y in 0..6 {
        for x in 0..16 {
            let (dx, dy) = ((x as f32 - 7.5) / 8.0, (y as f32 - 2.5) / 3.0);
            if dx * dx + dy * dy <= 1.0 {
                c.set_alpha(x, y, [8, 8, 16], 90);
            }
        }
    }
    c
}
