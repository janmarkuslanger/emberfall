//! Houses, halls and the city gate. All are drawn from the south, with the door in the middle.

use emberfall_core::world::{PropKind, Region};

use super::canvas::{Canvas, Rgb, shade};
use super::scenery::{LAMPLIGHT, SNOW, STONE, WOOD};

const PLASTER: Rgb = [172, 156, 130];
const SLATE: Rgb = [70, 82, 108];
const DARK_WOOD: Rgb = [58, 40, 30];
const WINDOW: Rgb = [250, 196, 96];
/// A window without a light behind it.
const GLASS: Rgb = [66, 78, 96];

/// How people build in parts of the country that have their own ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Finish {
    Snowed,
    Elven,
    Sandstone,
    Slate,
    Mossy,
}

impl Finish {
    pub const ALL: [Self; 5] = [
        Self::Snowed,
        Self::Elven,
        Self::Sandstone,
        Self::Slate,
        Self::Mossy,
    ];

    pub fn of(region: Region) -> Option<Self> {
        Some(match region {
            Region::FrozenNorth
            | Region::PaleWaste
            | Region::ShatteredPeaks
            | Region::HowlingRidge => Self::Snowed,
            Region::Amberwood => Self::Elven,
            Region::Sunscar => Self::Sandstone,
            Region::Windplains => Self::Slate,
            Region::DrownedCoast | Region::BlackFen => Self::Mossy,
            _ => return None,
        })
    }

    fn apply(self, style: Style) -> Style {
        match self {
            Self::Snowed => Style {
                roof: shade(SNOW, 0.9),
                ..style
            },
            Self::Elven => Style {
                walls: [196, 190, 172],
                roof: mix(style.roof, [66, 104, 84]),
                ..style
            },
            Self::Sandstone => Style {
                walls: [188, 152, 104],
                roof: mix(style.roof, [156, 98, 62]),
                ..style
            },
            Self::Slate => Style {
                walls: mix(style.walls, [112, 100, 92]),
                roof: mix(style.roof, [66, 62, 66]),
                ..style
            },
            Self::Mossy => Style {
                walls: mix(style.walls, [84, 74, 58]),
                roof: mix(style.roof, [70, 82, 48]),
                ..style
            },
        }
    }
}

/// Mostly the second colour, with enough of the first to keep buildings apart.
fn mix(own: Rgb, local: Rgb) -> Rgb {
    std::array::from_fn(|i| ((own[i] as u16 + 2 * local[i] as u16) / 3) as u8)
}

struct Style {
    walls: Rgb,
    roof: Rgb,
    /// Height of the south wall in pixels.
    wall_height: i32,
    windows: bool,
    /// Half the width of the door.
    door: i32,
    sign: Option<Rgb>,
}

/// `None` for anything that is not a building.
/// The same building, or lamp, with no light in it.
pub fn unlit(canvas: Canvas) -> Canvas {
    let [glass, flame] = LAMPLIGHT;
    canvas.recoloured(&[WINDOW, glass, flame], GLASS)
}

pub fn building(kind: PropKind, finish: Option<Finish>) -> Option<Canvas> {
    let plain = Style {
        walls: PLASTER,
        roof: SLATE,
        wall_height: 30,
        windows: true,
        door: 6,
        sign: None,
    };
    let style = match kind {
        PropKind::House => Style {
            walls: WOOD,
            roof: [88, 66, 44],
            ..plain
        },
        PropKind::TownHouse => plain,
        PropKind::Barn => Style {
            walls: [108, 56, 44],
            roof: [74, 58, 46],
            windows: false,
            door: 11,
            ..plain
        },
        PropKind::Shop => Style {
            roof: [66, 104, 92],
            sign: Some([232, 190, 84]),
            ..plain
        },
        PropKind::Smithy => Style {
            walls: STONE,
            roof: [72, 62, 62],
            door: 8,
            sign: Some([190, 198, 212]),
            ..plain
        },
        PropKind::Tavern => Style {
            walls: [150, 118, 82],
            roof: [126, 62, 46],
            sign: Some([214, 130, 60]),
            ..plain
        },
        PropKind::Barracks => Style {
            walls: STONE,
            roof: [78, 54, 56],
            door: 8,
            sign: Some([190, 60, 56]),
            ..plain
        },
        PropKind::GuildHall => Style {
            walls: [150, 128, 104],
            roof: [70, 74, 92],
            wall_height: 40,
            door: 9,
            ..plain
        },
        PropKind::Temple => Style {
            walls: [186, 182, 176],
            roof: [96, 84, 124],
            wall_height: 36,
            door: 9,
            ..plain
        },
        PropKind::Tower => Style {
            walls: shade(STONE, 1.1),
            roof: [84, 64, 128],
            wall_height: 66,
            ..plain
        },
        PropKind::Warehouse => Style {
            walls: [110, 86, 62],
            roof: [80, 84, 92],
            windows: false,
            door: 11,
            ..plain
        },
        PropKind::GreatHall => Style {
            walls: shade(STONE, 1.15),
            roof: [62, 70, 96],
            wall_height: 40,
            door: 10,
            ..plain
        },
        _ => return None,
    };
    let style = match finish {
        Some(finish) => finish.apply(style),
        None => style,
    };
    Some(draw(kind, &style))
}

fn draw(kind: PropKind, style: &Style) -> Canvas {
    let (across, deep) = kind.footprint();
    let width = across * 16 + 10;
    // The roof hides all of the ground the building stands on.
    let roof_height = (deep * 16 + 18 - 30).max(30);
    let height = roof_height + style.wall_height;
    let (eaves, middle) = (roof_height + 2, width / 2);
    let mut c = Canvas::new(width, height);

    c.rect(5, eaves - 4, width - 10, height - eaves + 2, style.walls);
    for y in (eaves..height - 2).step_by(5) {
        c.rect(5, y, width - 10, 1, shade(style.walls, 0.8));
    }
    let post = if style.walls == WOOD || style.walls == PLASTER {
        shade(WOOD, 0.6)
    } else {
        shade(style.walls, 0.65)
    };
    for x in [5, width - 8] {
        c.rect(x, eaves - 4, 3, height - eaves + 2, post);
    }

    // Small houses have a gable, wide ones a ridge.
    let ridge = if across > 4 { middle - 14 } else { 0 };
    for y in 1..=eaves {
        let half = ridge + (middle - ridge) * (y - 1) / (eaves - 1);
        let course = (y - 1) % 6 == 5;
        for x in middle - half..middle + half {
            let side = if x >= middle { 0.86 } else { 1.0 };
            let edge = x < middle - half + 2 || x >= middle + half - 2 || y <= 2;
            let tone = match (edge, course) {
                (true, _) => 0.6,
                (_, true) => 0.76,
                _ => 1.0,
            };
            c.set(x, y, shade(style.roof, side * tone));
        }
    }

    let floor = height - 2;
    let door_height = (style.wall_height - 10).min(24);
    c.rect(
        middle - style.door,
        floor - door_height,
        2 * style.door,
        door_height,
        DARK_WOOD,
    );
    if style.door > 7 {
        c.rect(
            middle,
            floor - door_height,
            1,
            door_height,
            shade(DARK_WOOD, 0.5),
        );
    }
    c.rect(middle + 3, floor - door_height / 2, 1, 2, [210, 176, 90]);

    if style.windows {
        let rows = if style.wall_height > 50 { 2 } else { 1 };
        for row in 0..rows {
            let y = eaves + 7 + row * 26;
            for x in (12..width - 18).step_by(18) {
                // Above the door there is room on tall walls only.
                let over_door = (x + 5 - middle).abs() < style.door + 8;
                if over_door && (rows == 1 || row == 1) {
                    continue;
                }
                c.rect(x, y, 10, 9, DARK_WOOD);
                c.rect(x + 1, y + 1, 8, 7, WINDOW);
                c.rect(x + 4, y + 1, 1, 7, DARK_WOOD);
            }
        }
    }
    if let Some(colour) = style.sign {
        let x = middle + style.door + 3;
        c.rect(x, eaves + 1, 9, 9, shade(WOOD, 0.5));
        c.rect(x + 1, eaves + 2, 7, 7, shade(WOOD, 1.3));
        c.rect(x + 3, eaves + 3, 3, 5, colour);
        c.rect(x + 2, eaves + 4, 5, 3, colour);
    }
    match kind {
        PropKind::GreatHall => {
            for x in [middle - 24, middle + 16] {
                c.rect(x, eaves + 2, 8, 22, [132, 42, 44]);
                c.rect(x + 2, eaves + 7, 4, 6, [222, 180, 84]);
            }
        }
        PropKind::Temple => {
            c.ellipse(
                (middle as f32, eaves as f32 - 12.0),
                (6.0, 6.0),
                [222, 190, 110],
            );
            c.ellipse(
                (middle as f32, eaves as f32 - 12.0),
                (3.0, 3.0),
                [120, 180, 230],
            );
        }
        PropKind::Smithy => {
            c.rect(width - 22, 4, 9, 16, shade(STONE, 0.7));
            c.rect(width - 22, 4, 9, 2, shade(STONE, 1.1));
        }
        _ => {}
    }
    c.outline()
}

/// Joins up with the city wall on both sides.
pub fn gate() -> Canvas {
    let mut c = Canvas::new(48, 44);
    c.rect(0, 8, 48, 36, STONE);
    for x in (0..48).step_by(8) {
        c.rect(x, 4, 5, 5, shade(STONE, 1.25));
    }
    c.rect(0, 8, 48, 3, shade(STONE, 1.25));
    for (row, y) in (14..44).step_by(5).enumerate() {
        c.rect(0, y, 48, 1, shade(STONE, 0.65));
        for x in (if row % 2 == 0 { 4 } else { 11 }..48).step_by(15) {
            c.rect(x, y, 1, 5, shade(STONE, 0.65));
        }
    }
    c.ellipse((24.0, 26.0), (13.0, 10.0), DARK_WOOD);
    c.rect(11, 26, 26, 18, DARK_WOOD);
    for x in (13..37).step_by(5) {
        c.rect(x, 18, 1, 26, shade(DARK_WOOD, 0.55));
    }
    c.rect(23, 16, 2, 28, shade(DARK_WOOD, 0.35));
    for y in [24, 36] {
        c.rect(11, y, 26, 2, [70, 72, 82]);
    }
    c
}
