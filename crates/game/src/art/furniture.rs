//! What stands in rooms, yards and on quays.

use emberfall_core::world::PropKind;

use super::canvas::{Canvas, Rgb, shade};
use super::scenery::{STONE, WOOD};

const STRAW: Rgb = [178, 146, 72];
const IRON: Rgb = [64, 66, 78];
const FLAME: Rgb = [255, 150, 50];

pub fn furniture(kind: PropKind) -> Canvas {
    match kind {
        PropKind::Hearth => hearth(),
        PropKind::Shelf => shelf(),
        PropKind::Bed => bed(),
        PropKind::Table => table(),
        PropKind::Stool => stool(),
        PropKind::Counter => counter(),
        PropKind::Anvil => anvil(),
        PropKind::Forge => forge(),
        PropKind::WeaponRack => weapon_rack(),
        PropKind::Candles => candles(),
        PropKind::Rug => rug(),
        PropKind::Throne => throne(),
        PropKind::Doormat => doormat(),
        PropKind::Barrel => barrel(),
        PropKind::Fence => fence(),
        PropKind::Haystack => haystack(),
        PropKind::Bars => bars(),
        _ => crate_box(),
    }
}

fn hearth() -> Canvas {
    let mut c = Canvas::new(32, 34);
    c.rect(2, 4, 28, 29, STONE);
    c.rect(0, 2, 32, 4, shade(STONE, 1.25));
    for y in [11, 18, 25] {
        c.rect(2, y, 28, 1, shade(STONE, 0.7));
    }
    c.rect(7, 14, 18, 19, [24, 18, 20]);
    c.triangle((16.0, 15.0), (9.0, 32.0), (23.0, 32.0), FLAME);
    c.triangle((16.0, 21.0), (12.0, 32.0), (20.0, 32.0), [255, 226, 130]);
    c.rect(8, 31, 16, 2, shade(WOOD, 0.6));
    c.outline()
}

fn shelf() -> Canvas {
    let mut c = Canvas::new(16, 30);
    c.rect(1, 1, 14, 28, shade(WOOD, 0.75));
    for (row, y) in [3, 11, 19].into_iter().enumerate() {
        c.rect(2, y, 12, 7, shade(WOOD, 0.4));
        for (i, colour) in [[140, 60, 54], [70, 96, 120], [170, 140, 80], [84, 110, 76]]
            .into_iter()
            .enumerate()
        {
            let x = 3 + (i as i32 * 3 + row as i32 * 2) % 11;
            c.rect(x, y + 2, 2, 5, colour);
        }
    }
    c.outline()
}

/// The cell behind them can be seen.
fn bars() -> Canvas {
    let mut c = Canvas::new(16, 30);
    for x in [1, 5, 9, 13] {
        c.rect(x, 1, 2, 28, shade(IRON, 0.8));
        c.rect(x, 1, 1, 28, shade(IRON, 1.5));
    }
    for y in [3, 23] {
        c.rect(0, y, 16, 2, IRON);
        c.rect(0, y + 2, 16, 1, shade(IRON, 0.5));
    }
    c
}

fn bed() -> Canvas {
    let mut c = Canvas::new(16, 32);
    c.rect(1, 2, 14, 29, shade(WOOD, 0.8));
    c.rect(2, 4, 12, 24, [206, 198, 180]);
    c.rect(3, 5, 10, 6, [232, 226, 212]);
    c.rect(2, 12, 12, 16, [110, 52, 56]);
    c.rect(2, 12, 12, 2, [144, 74, 72]);
    c.outline()
}

fn table() -> Canvas {
    let mut c = Canvas::new(32, 20);
    c.rect(3, 10, 3, 9, shade(WOOD, 0.6));
    c.rect(26, 10, 3, 9, shade(WOOD, 0.6));
    c.rect(1, 3, 30, 10, shade(WOOD, 1.25));
    c.rect(1, 12, 30, 2, shade(WOOD, 0.8));
    c.rect(7, 5, 4, 4, [196, 176, 130]);
    c.rect(20, 4, 3, 5, [120, 124, 138]);
    c.outline()
}

fn stool() -> Canvas {
    let mut c = Canvas::new(12, 12);
    c.rect(2, 5, 2, 6, shade(WOOD, 0.6));
    c.rect(8, 5, 2, 6, shade(WOOD, 0.6));
    c.ellipse((6.0, 4.0), (5.0, 3.0), shade(WOOD, 1.15));
    c.outline()
}

/// Exactly one tile wide and without an outline, so neighbours join up.
fn counter() -> Canvas {
    let mut c = Canvas::new(16, 20);
    c.rect(0, 1, 16, 7, shade(WOOD, 1.35));
    c.rect(0, 8, 16, 11, shade(WOOD, 0.85));
    c.rect(0, 8, 16, 1, shade(WOOD, 0.55));
    c.rect(7, 9, 1, 10, shade(WOOD, 0.65));
    c.rect(0, 19, 16, 1, [16, 15, 22]);
    c
}

fn anvil() -> Canvas {
    let mut c = Canvas::new(16, 16);
    c.rect(4, 10, 8, 5, shade(WOOD, 0.8));
    c.rect(6, 6, 4, 5, IRON);
    c.rect(2, 3, 12, 4, shade(IRON, 1.5));
    c.rect(0, 3, 3, 2, shade(IRON, 1.3));
    c.outline()
}

fn forge() -> Canvas {
    let mut c = Canvas::new(32, 30);
    c.rect(1, 12, 30, 17, shade(STONE, 0.8));
    c.rect(9, 1, 14, 12, shade(STONE, 0.65));
    c.rect(4, 13, 24, 6, [60, 26, 22]);
    for (x, colour) in [
        (5, FLAME),
        (11, [255, 210, 110]),
        (17, FLAME),
        (23, [230, 90, 40]),
    ] {
        c.rect(x, 14, 4, 4, colour);
    }
    c.rect(1, 22, 30, 1, shade(STONE, 0.55));
    c.outline()
}

fn weapon_rack() -> Canvas {
    let mut c = Canvas::new(16, 26);
    c.rect(1, 8, 14, 2, shade(WOOD, 0.8));
    c.rect(1, 20, 14, 2, shade(WOOD, 0.8));
    for (x, blade) in [
        (3, [190, 198, 212]),
        (7, [150, 156, 172]),
        (11, [190, 198, 212]),
    ] {
        c.rect(x, 2, 2, 15, blade);
        c.rect(x - 1, 17, 4, 1, [200, 160, 80]);
        c.rect(x, 18, 2, 4, shade(WOOD, 0.5));
    }
    c.outline()
}

fn candles() -> Canvas {
    let mut c = Canvas::new(13, 28);
    c.rect(6, 12, 1, 14, IRON);
    c.rect(3, 25, 7, 2, IRON);
    c.rect(1, 11, 11, 1, IRON);
    for x in [1, 6, 11] {
        c.rect(x, 6, 1, 5, [226, 216, 190]);
        c.rect(x, 3, 1, 3, [255, 206, 110]);
    }
    c.outline()
}

fn rug() -> Canvas {
    let mut c = Canvas::new(32, 26);
    c.rect(0, 0, 32, 26, [96, 38, 42]);
    c.rect(2, 2, 28, 22, [136, 100, 60]);
    c.rect(4, 4, 24, 18, [110, 46, 48]);
    c.ellipse((16.0, 13.0), (7.0, 5.0), [150, 114, 70]);
    c
}

fn throne() -> Canvas {
    let gold: Rgb = [206, 164, 76];
    let mut c = Canvas::new(16, 32);
    c.rect(2, 3, 12, 27, shade(WOOD, 0.7));
    c.rect(4, 6, 8, 14, [134, 40, 46]);
    c.rect(3, 19, 10, 5, [158, 52, 56]);
    c.rect(2, 3, 12, 2, gold);
    c.rect(1, 16, 2, 8, gold);
    c.rect(13, 16, 2, 8, gold);
    c.set(3, 1, gold);
    c.set(12, 1, gold);
    c.outline()
}

fn doormat() -> Canvas {
    let mut c = Canvas::new(16, 12);
    c.rect(1, 1, 14, 10, [150, 126, 84]);
    c.rect(2, 3, 12, 1, [110, 88, 58]);
    c.rect(2, 7, 12, 1, [110, 88, 58]);
    c
}

fn barrel() -> Canvas {
    let mut c = Canvas::new(14, 19);
    c.ellipse((7.0, 10.0), (6.0, 8.0), WOOD);
    c.rect(2, 4, 10, 12, WOOD);
    c.ellipse((7.0, 4.0), (5.0, 2.5), shade(WOOD, 1.35));
    for y in [7, 13] {
        c.rect(1, y, 12, 1, IRON);
    }
    c.outline()
}

fn crate_box() -> Canvas {
    let mut c = Canvas::new(17, 19);
    c.rect(1, 1, 15, 6, shade(WOOD, 1.45));
    c.rect(1, 7, 15, 11, shade(WOOD, 1.05));
    c.rect(1, 7, 15, 1, shade(WOOD, 0.6));
    c.line((2, 17), (14, 8), shade(WOOD, 0.65));
    for x in [1, 15] {
        c.rect(x, 7, 1, 11, shade(WOOD, 0.65));
    }
    c.outline()
}

fn fence() -> Canvas {
    let mut c = Canvas::new(16, 16);
    for x in [2, 11] {
        c.rect(x, 2, 3, 13, shade(WOOD, 1.1));
    }
    for y in [5, 10] {
        c.rect(0, y, 16, 2, shade(WOOD, 0.9));
    }
    c
}

fn haystack() -> Canvas {
    let mut c = Canvas::new(18, 18);
    c.ellipse((9.0, 11.0), (8.0, 6.5), shade(STRAW, 0.8));
    c.ellipse((8.0, 8.0), (6.0, 5.5), STRAW);
    for (x, y) in [(5, 6), (9, 4), (12, 9), (6, 12), (10, 13)] {
        c.line((x, y), (x + 2, y + 3), shade(STRAW, 1.3));
    }
    c.outline()
}
