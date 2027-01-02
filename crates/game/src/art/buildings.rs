//! Houses, halls and the city gate. All are drawn from the south, with the door in the middle.

use emberfall_core::noise::hash_unit;
use emberfall_core::places::PlaceId;
use emberfall_core::world::{PropKind, Region};

use super::canvas::{Canvas, Rgb, shade};
use super::creatures::HORSES;
use super::scenery::{LAMPLIGHT, SNOW, STONE, WOOD};

const PLASTER: Rgb = [172, 156, 130];
const SLATE: Rgb = [70, 82, 108];
const DARK_WOOD: Rgb = [58, 40, 30];
const WINDOW: Rgb = [250, 196, 96];
/// A window without a light behind it.
const GLASS: Rgb = [66, 78, 96];
const BRASS: Rgb = [214, 176, 88];
const LEAF: Rgb = [70, 104, 52];

/// How people build in parts of the country that have their own ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Finish {
    Snowed,
    Elven,
    Sandstone,
    Slate,
    Mossy,
    /// Painted boards, and the salt that takes the paint off again.
    Seaside,
    /// Grey stone and steep roofs on the side of a mountain.
    Alpine,
}

/// What walls are made of.
#[derive(Clone, Copy, PartialEq)]
enum Walls {
    Timbered,
    Boards,
    Logs,
    Smooth,
    Brick,
    Stone,
}

/// The outline of a roof.
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Pointed,
    /// Curved like a leaf, and wide at the eaves.
    Swept,
    /// Round and heavy, as reed falls.
    Thatched,
    /// One can sit on it in the evening.
    Flat,
}

impl Finish {
    /// How people build in a region.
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

    /// Some cities have ways that the villages around them do not share.
    pub fn of_city(city: PlaceId) -> Option<Self> {
        match city {
            PlaceId::Saltmere => Some(Self::Seaside),
            PlaceId::Highspire => Some(Self::Alpine),
            _ => None,
        }
    }

    fn walls(finish: Option<Self>, kind: PropKind) -> Walls {
        match finish {
            Some(Self::Elven | Self::Sandstone) => Walls::Smooth,
            Some(Self::Alpine) => Walls::Stone,
            _ if kind.family() == PropKind::House => Walls::Logs,
            _ if matches!(
                kind,
                PropKind::Smithy | PropKind::Barracks | PropKind::Tower | PropKind::GreatHall
            ) =>
            {
                Walls::Stone
            }
            _ if matches!(
                kind,
                PropKind::Barn | PropKind::Warehouse | PropKind::Stables
            ) =>
            {
                Walls::Boards
            }
            Some(Self::Snowed) if kind.is_home() => Walls::Logs,
            Some(Self::Slate) => Walls::Brick,
            Some(Self::Mossy | Self::Seaside) => Walls::Boards,
            Some(Self::Snowed) | None => Walls::Timbered,
        }
    }

    fn shape(finish: Option<Self>) -> Shape {
        match finish {
            Some(Self::Elven) => Shape::Swept,
            Some(Self::Sandstone) => Shape::Flat,
            Some(Self::Mossy) => Shape::Thatched,
            _ => Shape::Pointed,
        }
    }

    /// What people paint or plaster their walls with.
    fn paints(finish: Option<Self>) -> [Rgb; 4] {
        match finish {
            None => [PLASTER, [186, 160, 112], [160, 140, 128], [156, 158, 132]],
            Some(Self::Snowed) => [[112, 78, 54], [98, 72, 58], [126, 92, 62], [104, 62, 50]],
            Some(Self::Elven) => [
                [206, 200, 182],
                [196, 196, 184],
                [214, 202, 172],
                [190, 200, 182],
            ],
            Some(Self::Sandstone) => [
                [192, 156, 108],
                [206, 176, 130],
                [180, 138, 96],
                [200, 184, 156],
            ],
            Some(Self::Slate) => [[122, 84, 72], [108, 92, 86], [134, 98, 78], [98, 80, 80]],
            Some(Self::Mossy) => [[104, 88, 66], [92, 90, 74], [116, 92, 62], [84, 78, 66]],
            Some(Self::Seaside) => [
                [180, 190, 190],
                [112, 148, 160],
                [188, 168, 118],
                [168, 110, 98],
            ],
            Some(Self::Alpine) => [
                [126, 128, 138],
                [140, 136, 132],
                [112, 118, 132],
                [134, 126, 118],
            ],
        }
    }

    /// What they cover their houses with.
    fn roofs(finish: Option<Self>) -> [Rgb; 3] {
        match finish {
            None => [SLATE, [132, 70, 52], [104, 78, 60]],
            Some(Self::Snowed) => [[74, 58, 50], [66, 62, 70], [86, 60, 46]],
            Some(Self::Elven) => [[66, 112, 96], [88, 122, 84], [132, 104, 58]],
            Some(Self::Sandstone) => [[172, 134, 92], [186, 152, 110], [160, 120, 84]],
            Some(Self::Slate) => [[62, 60, 68], [74, 66, 66], [56, 62, 74]],
            Some(Self::Mossy) => [[116, 104, 60], [92, 98, 54], [104, 88, 58]],
            Some(Self::Seaside) => [[62, 96, 112], [126, 64, 52], [84, 88, 96]],
            Some(Self::Alpine) => [[58, 74, 116], [82, 64, 104], [64, 82, 92]],
        }
    }

    /// The colours of important buildings, as people paint them around here.
    fn apply(self, style: Style) -> Style {
        let (walls, roof) = match self {
            Self::Snowed => (style.walls, mix(style.roof, [74, 60, 54])),
            Self::Elven => ([202, 196, 178], mix(style.roof, [66, 104, 84])),
            Self::Sandstone => ([190, 154, 106], mix(style.roof, [156, 98, 62])),
            Self::Slate => (
                mix(style.walls, [112, 92, 84]),
                mix(style.roof, [66, 62, 66]),
            ),
            Self::Mossy => (
                mix(style.walls, [90, 78, 60]),
                mix(style.roof, [96, 96, 54]),
            ),
            Self::Seaside => (mix(style.walls, [176, 182, 180]), style.roof),
            Self::Alpine => (mix(style.walls, [128, 130, 140]), style.roof),
        };
        Style {
            walls,
            roof,
            ..style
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
}

/// The same building, or lamp, with no light in it.
pub fn unlit(canvas: Canvas) -> Canvas {
    let [glass, flame] = LAMPLIGHT;
    canvas.recoloured(&[WINDOW, glass, flame], GLASS)
}

/// In how many ways every kind of house is built.
pub const LOOKS: u32 = 12;

/// A building of a kind, or `None` for anything else. Houses differ by their look.
pub fn building(kind: PropKind, finish: Option<Finish>, look: u32) -> Option<Canvas> {
    let plain = Style {
        walls: PLASTER,
        roof: SLATE,
        wall_height: 30,
        windows: true,
        door: 6,
    };
    let style = match kind {
        home if home.is_home() => {
            let (paints, roofs) = (Finish::paints(finish), Finish::roofs(finish));
            let is_log_house = home.family() == PropKind::House
                && !matches!(finish, Some(Finish::Elven | Finish::Sandstone));
            let walls = if is_log_house && finish != Some(Finish::Seaside) {
                shade(WOOD, 0.95 + 0.1 * (look % 4) as f32)
            } else {
                paints[look as usize % paints.len()]
            };
            Style {
                walls,
                // Not every blue house has the same roof.
                roof: roofs[(look / 4 + look) as usize % roofs.len()],
                wall_height: match home {
                    PropKind::NarrowHouse | PropKind::Manor => 44,
                    _ => 30,
                },
                ..plain
            }
        }
        PropKind::Barn => Style {
            walls: [108, 56, 44],
            roof: [74, 58, 46],
            windows: false,
            door: 11,
            ..plain
        },
        PropKind::Shop => Style {
            roof: [66, 104, 92],
            ..plain
        },
        PropKind::Smithy => Style {
            walls: STONE,
            roof: [72, 62, 62],
            door: 8,
            ..plain
        },
        PropKind::Tavern => Style {
            walls: [150, 118, 82],
            roof: [126, 62, 46],
            ..plain
        },
        PropKind::Barracks => Style {
            walls: STONE,
            roof: [78, 54, 56],
            door: 8,
            ..plain
        },
        PropKind::Stables => Style {
            walls: [146, 104, 66],
            roof: [112, 76, 48],
            windows: false,
            door: 9,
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
        Some(finish) if !kind.is_home() => finish.apply(style),
        _ => style,
    };
    Some(draw(kind, finish, &style, look))
}

/// Where the parts of a building are on its picture.
struct Frame {
    width: i32,
    height: i32,
    /// Where the roof ends and the south wall begins.
    eaves: i32,
    middle: i32,
}

fn draw(kind: PropKind, finish: Option<Finish>, style: &Style, look: u32) -> Canvas {
    let (across, deep) = kind.footprint();
    let width = across * 16 + 10;
    // The roof hides all of the ground the building stands on.
    let roof_height = (deep * 16 + 18 - 30).max(30);
    let height = roof_height + style.wall_height;
    let frame = Frame {
        width,
        height,
        eaves: roof_height + 2,
        middle: width / 2,
    };
    let mut c = Canvas::new(width, height);
    build_walls(&mut c, &frame, Finish::walls(finish, kind), style.walls);
    if finish == Some(Finish::Mossy) {
        // Nobody trusts the ground there.
        c.rect(5, height - 5, width - 10, 3, [34, 32, 28]);
        for x in (6..width - 8).step_by(9) {
            c.rect(x, height - 5, 3, 3, DARK_WOOD);
        }
    }

    let is_round = kind == PropKind::Tower;
    // Small houses have a gable, wide ones a ridge.
    let ridge = match (across, kind) {
        (_, PropKind::Longhouse) => 30,
        (..=4, _) => 0,
        _ => frame.middle - 14,
    };
    let shape = match Finish::shape(finish) {
        // A lantern has to stay dry.
        Shape::Flat if is_round => Shape::Swept,
        shape => shape,
    };
    cover(&mut c, &frame, shape, finish, style.roof, ridge);
    hang_door(&mut c, &frame, kind, finish, style, look);
    if style.windows {
        set_windows(&mut c, &frame, kind, finish, style, look);
    }
    if kind.is_home() {
        furnish(&mut c, &frame, kind, finish, style, look, ridge);
    } else {
        mark(&mut c, &frame, kind, finish, style);
    }
    c.outline()
}

fn build_walls(c: &mut Canvas, frame: &Frame, walls: Walls, colour: Rgb) {
    let (left, top) = (5, frame.eaves - 4);
    let (width, height) = (frame.width - 10, frame.height - frame.eaves + 2);
    c.rect(left, top, width, height, colour);
    let (right, bottom) = (left + width, top + height);
    let beam = shade(WOOD, 0.6);
    match walls {
        Walls::Timbered => {
            for x in (left..right).step_by(18) {
                c.rect(x, top, 2, height, beam);
            }
            c.rect(left, top + height / 2 + 3, width, 2, beam);
            c.rect(left, bottom - 2, width, 2, beam);
            for x in (left + 2..right - 16).step_by(36) {
                c.line((x, bottom - 3), (x + 9, top + height / 2 + 5), beam);
            }
        }
        Walls::Boards => {
            for x in (left..right).step_by(4) {
                c.rect(x, top, 1, height, shade(colour, 0.8));
            }
            for (x, y) in (left..right).step_by(7).zip((3..).step_by(5)) {
                c.rect(x, top + y % height, 3, 1, shade(colour, 0.9));
            }
        }
        Walls::Logs => {
            for y in (top..bottom).step_by(5) {
                c.rect(left, y, width, 1, shade(colour, 0.7));
                c.rect(left, y + 1, width, 1, shade(colour, 1.15));
            }
        }
        Walls::Smooth => {
            for y in top..bottom {
                for x in left..right {
                    let patch = hash_unit(7, x / 5, y / 4);
                    c.set(x, y, shade(colour, 0.95 + 0.07 * patch));
                }
            }
        }
        Walls::Brick | Walls::Stone => {
            let (long, high) = if walls == Walls::Brick {
                (6, 3)
            } else {
                (11, 5)
            };
            for (row, y) in (top..bottom).step_by(high as usize).enumerate() {
                let shift = if row % 2 == 0 { 0 } else { long / 2 };
                for (i, x) in (left - shift..right).step_by(long as usize).enumerate() {
                    let tone = 0.9 + 0.18 * hash_unit(5, i as i32, row as i32);
                    let from = x.max(left);
                    let to = (x + long - 1).min(right);
                    c.rect(from, y, to - from, high - 1, shade(colour, tone));
                }
                c.rect(left, y + high - 1, width, 1, shade(colour, 0.72));
            }
        }
    }
    let post = match walls {
        Walls::Smooth => shade(colour, 0.8),
        Walls::Timbered | Walls::Logs | Walls::Boards => shade(colour, 0.5),
        _ => shade(colour, 0.65),
    };
    for x in [left, right - 3] {
        c.rect(x, top, 3, height, post);
    }
}

/// Half the width of the roof in a row between the ridge, at 0, and the eaves, at 1.
fn breadth(shape: Shape, frame: &Frame, ridge: i32, down: f32) -> i32 {
    let bend = match shape {
        Shape::Pointed => down,
        Shape::Swept => down.powf(1.9),
        Shape::Thatched => down.powf(0.55),
        Shape::Flat => 1.0,
    };
    ridge + ((frame.middle - ridge) as f32 * bend) as i32
}

fn cover(
    c: &mut Canvas,
    frame: &Frame,
    shape: Shape,
    finish: Option<Finish>,
    roof: Rgb,
    ridge: i32,
) {
    let Frame { eaves, middle, .. } = *frame;
    if shape == Shape::Flat {
        // A terrace behind a parapet, with the ends of the beams below it.
        let (left, width) = (2, frame.width - 4);
        c.rect(left, 8, width, eaves - 8, shade(roof, 1.12));
        for y in 11..eaves - 3 {
            for x in left + 3..left + width - 3 {
                let patch = hash_unit(3, x / 6, y / 5);
                c.set(x, y, shade(roof, 0.84 + 0.07 * patch));
            }
        }
        c.rect(left + 3, 11, width - 6, 2, shade(roof, 0.62));
        c.rect(left, eaves - 3, width, 1, shade(roof, 1.3));
        for x in (left + 4..left + width - 4).step_by(8) {
            c.rect(x, eaves + 1, 3, 3, DARK_WOOD);
        }
        return;
    }
    for y in 1..=eaves {
        let down = (y - 1) as f32 / (eaves - 1) as f32;
        let half = breadth(shape, frame, ridge, down);
        for x in middle - half..middle + half {
            let side = if x >= middle { 0.86 } else { 1.0 };
            let edge = x < middle - half + 2 || x >= middle + half - 2 || y <= 2;
            let tone = match finish {
                _ if edge => 0.6,
                Some(Finish::Mossy) => {
                    // Reed, in thick layers.
                    let layer = (y + (x / 3 % 3)) % 10;
                    let straw = hash_unit(11, x, y / 6);
                    if layer == 0 { 0.66 } else { 0.84 + 0.3 * straw }
                }
                Some(Finish::Elven) => {
                    let row = y / 4;
                    let scale = (x + 3 * (row % 2)).rem_euclid(6);
                    if y % 4 == 3 && !(2..=3).contains(&scale) || scale == 0 {
                        0.76
                    } else {
                        1.0
                    }
                }
                _ => {
                    let course = (y - 1) / 6;
                    let tile = (x + 3 * (course % 2)).rem_euclid(7);
                    match ((y - 1) % 6, tile) {
                        (5, _) => 0.74,
                        (3.., 0) => 0.84,
                        _ => 0.94 + 0.1 * hash_unit(13, (x + 3 * (course % 2)) / 7, course),
                    }
                }
            };
            let moss = finish == Some(Finish::Mossy) && hash_unit(17, x / 5, y / 4) > 0.8;
            let colour = if moss { LEAF } else { roof };
            c.set(x, y, shade(colour, side * tone));
        }
    }
    // Snow stays on everything, and slides down from what is steep.
    let depth = match finish {
        Some(Finish::Snowed) => 0.74,
        Some(Finish::Alpine) => 0.34,
        _ => return,
    };
    for y in 1..=eaves {
        let down = (y - 1) as f32 / (eaves - 1) as f32;
        let half = breadth(shape, frame, ridge, down);
        for x in middle - half..middle + half {
            let wave = (x as f32 / 5.0).sin() * 0.05 + (x as f32 / 2.3).sin() * 0.025;
            let side = if x >= middle { 0.86 } else { 0.96 };
            if down < depth + wave {
                let at_the_rim = down > depth + wave - 0.06;
                c.set(
                    x,
                    y,
                    shade(SNOW, if at_the_rim { side * 0.84 } else { side }),
                );
            }
        }
    }
    if finish == Some(Finish::Snowed) {
        for x in (3..frame.width - 3).step_by(5) {
            let long = 2 + (hash_unit(19, x, 0) * 4.0) as i32;
            c.rect(x, eaves + 1, 1, long, [206, 226, 240]);
        }
    }
}

fn hang_door(
    c: &mut Canvas,
    frame: &Frame,
    kind: PropKind,
    finish: Option<Finish>,
    style: &Style,
    look: u32,
) {
    let (middle, floor) = (frame.middle, frame.height - 2);
    let high = (style.wall_height - 10).min(24);
    let colour = match (kind.is_home(), look % 5) {
        (true, 1) => [64, 84, 96],
        (true, 2) => [104, 46, 40],
        (true, 3) => [62, 82, 56],
        _ => DARK_WOOD,
    };
    let half = style.door;
    let frame_colour = shade(style.walls, 0.55);
    c.rect(
        middle - half - 1,
        floor - high - 1,
        2 * half + 2,
        high + 1,
        frame_colour,
    );
    c.rect(middle - half, floor - high, 2 * half, high, colour);
    if matches!(finish, Some(Finish::Elven | Finish::Sandstone)) {
        // A round arch.
        for (step, row) in [(3, 0), (2, 1), (1, 2), (1, 3)] {
            for x in [middle - half, middle + half - step] {
                c.rect(x, floor - high + row, step, 1, frame_colour);
            }
        }
    }
    for x in (middle - half + 3..middle + half).step_by(4) {
        c.rect(x, floor - high + 2, 1, high - 2, shade(colour, 0.75));
    }
    if half > 7 {
        c.rect(middle, floor - high, 1, high, shade(colour, 0.5));
    }
    c.rect(middle + 3, floor - high / 2, 1, 2, BRASS);
    c.rect(middle - half, floor, 2 * half, 1, shade(STONE, 1.2));
}

fn set_windows(
    c: &mut Canvas,
    frame: &Frame,
    kind: PropKind,
    finish: Option<Finish>,
    style: &Style,
    look: u32,
) {
    let rows = if style.wall_height > 42 { 2 } else { 1 };
    let between = if style.wall_height > 50 { 26 } else { 18 };
    let shutters = [[72, 96, 84], [122, 60, 48], [70, 84, 116], [132, 108, 62]];
    let shutter = shutters[(look / 3) as usize % shutters.len()];
    let has_shutters =
        kind.is_home() && !look.is_multiple_of(3) && finish != Some(Finish::Sandstone);
    let has_flowers = kind.is_home() && look % 4 == 1;
    for row in 0..rows {
        let y = frame.eaves + 5 + row * between;
        for x in (12..frame.width - 18).step_by(18) {
            // Above the door there is room on tall walls only.
            let over_door = (x + 5 - frame.middle).abs() < style.door + 8;
            if over_door && (rows == 1 || row == 1) {
                continue;
            }
            if finish == Some(Finish::Sandstone) {
                // Small, against the heat.
                c.rect(x + 1, y, 7, 10, DARK_WOOD);
                c.rect(x + 2, y + 1, 5, 8, WINDOW);
                c.rect(x + 4, y + 1, 1, 8, DARK_WOOD);
                c.rect(x + 2, y + 4, 5, 1, DARK_WOOD);
                continue;
            }
            c.rect(x, y, 10, 10, DARK_WOOD);
            c.rect(x + 1, y + 1, 8, 8, WINDOW);
            c.rect(x + 4, y + 1, 1, 8, DARK_WOOD);
            c.rect(x + 1, y + 4, 8, 1, DARK_WOOD);
            if finish == Some(Finish::Elven) {
                for corner in [x, x + 9] {
                    c.rect(corner, y, 1, 2, style.walls);
                }
            }
            if has_shutters {
                for side in [x - 3, x + 10] {
                    c.rect(side, y, 3, 10, shutter);
                    c.rect(side, y + 3, 3, 1, shade(shutter, 0.7));
                    c.rect(side, y + 6, 3, 1, shade(shutter, 0.7));
                }
            }
            if has_flowers {
                c.rect(x - 1, y + 10, 12, 2, WOOD);
                for (i, x) in (x - 1..x + 11).step_by(2).enumerate() {
                    let bloom = [[206, 72, 72], [232, 196, 92], [206, 110, 160]][i % 3];
                    c.set(x, y + 9, bloom);
                    c.set(x + 1, y + 9, LEAF);
                }
            }
        }
    }
}

/// What makes one house different from the next.
fn furnish(
    c: &mut Canvas,
    frame: &Frame,
    kind: PropKind,
    finish: Option<Finish>,
    style: &Style,
    look: u32,
    ridge: i32,
) {
    let Frame {
        width,
        eaves,
        middle,
        ..
    } = *frame;
    let is_flat = finish == Some(Finish::Sandstone);
    if is_flat {
        // What people leave on a roof where it never rains.
        match look % 4 {
            0 => {
                let rug = [[142, 52, 50], [58, 92, 112], [150, 112, 50]][look as usize / 4 % 3];
                c.rect(8, 16, 16, 9, rug);
                c.rect(9, 18, 14, 1, shade(rug, 1.5));
                c.rect(9, 22, 14, 1, shade(rug, 1.5));
            }
            1 => {
                let (x, y) = (width as f32 - 17.0, 12.0);
                c.ellipse((x, y), (11.0, 10.0), shade(style.walls, 1.15));
                c.ellipse((x - 3.0, y - 3.0), (5.0, 4.0), shade(style.walls, 1.3));
                c.rect(x as i32 - 11, 12, 22, 6, shade(style.walls, 1.0));
                c.rect(x as i32, 0, 1, 3, BRASS);
            }
            2 => {
                for x in [9, 15] {
                    c.ellipse((x as f32, 19.0), (2.6, 3.0), [160, 88, 56]);
                    c.rect(x - 1, 13, 3, 4, LEAF);
                }
            }
            _ => {
                // Shade, and somewhere to sit in it.
                let cloth = [[196, 186, 160], [160, 70, 56], [88, 118, 122]][look as usize / 4 % 3];
                c.rect(width - 30, 10, 22, 11, cloth);
                for x in (width - 30..width - 8).step_by(6) {
                    c.rect(x, 10, 3, 11, shade(cloth, 0.8));
                }
                c.rect(width - 30, 21, 1, 6, WOOD);
                c.rect(width - 9, 21, 1, 6, WOOD);
            }
        }
    } else {
        // A chimney, on one side or on the other.
        let x = if look.is_multiple_of(2) {
            width * 3 / 10
        } else {
            width * 7 / 10 - 7
        };
        let away = (x + 3 - middle).abs() - ridge;
        let down = if ridge >= (x + 3 - middle).abs() {
            0
        } else {
            away * eaves / (middle - ridge).max(1)
        };
        let brick = match finish {
            Some(Finish::Slate) => [128, 74, 60],
            Some(Finish::Mossy) => [96, 84, 70],
            _ => shade(STONE, 0.95),
        };
        let tall = if finish == Some(Finish::Slate) { 12 } else { 7 };
        let top = (down - tall).max(1);
        c.rect(x, top, 7, down + 7 - top, brick);
        c.rect(x + 4, top, 3, down + 7 - top, shade(brick, 0.8));
        c.rect(x - 1, top, 9, 2, shade(brick, 1.25));
        if finish == Some(Finish::Snowed) {
            c.rect(x - 1, top - 1, 9, 2, SNOW);
        }
    }
    let wants_dormer = matches!(
        kind,
        PropKind::Manor | PropKind::RowHouse | PropKind::Longhouse
    ) || (look / 2).is_multiple_of(3);
    if wants_dormer && !is_flat {
        let places: &[i32] = match kind {
            PropKind::Manor | PropKind::RowHouse => &[-22, 22],
            PropKind::Longhouse => &[0],
            _ => &[0],
        };
        for place in places {
            dormer(c, middle + place, eaves - 7, finish, style);
        }
    }
    match kind {
        PropKind::CornerHouse => turret(c, frame, finish, style),
        PropKind::RowHouse => {
            // The doors of the neighbours.
            let floor = frame.height - 2;
            for x in [middle - 27, middle + 17] {
                c.rect(x, floor - 21, 11, 21, shade(DARK_WOOD, 1.0));
                c.rect(x + 1, floor - 20, 9, 20, [84, 58, 40]);
                c.rect(x + 8, floor - 10, 1, 2, BRASS);
            }
        }
        PropKind::Manor => {
            // Two columns and a little roof over the door.
            let floor = frame.height - 2;
            let pale = shade(style.walls, 1.25);
            for x in [middle - 13, middle + 10] {
                c.rect(x, floor - 26, 3, 26, pale);
            }
            c.triangle(
                (middle as f32, floor as f32 - 37.0),
                (middle as f32 - 17.0, floor as f32 - 26.0),
                (middle as f32 + 17.0, floor as f32 - 26.0),
                shade(style.roof, 0.9),
            );
            c.rect(middle - 16, floor - 27, 32, 2, pale);
        }
        _ if look % 6 == 2 => {
            // Ivy, which the neighbours have warned about.
            let leaf = match finish {
                Some(Finish::Snowed | Finish::Alpine | Finish::Sandstone) => return,
                Some(Finish::Elven) => [150, 92, 44],
                _ => LEAF,
            };
            for y in eaves - 6..frame.height - 2 {
                for x in 5..19 {
                    let thick = 0.35 + 0.05 * (x - 5) as f32;
                    let pick = hash_unit(23, x, y);
                    if pick > thick {
                        c.set(x, y, shade(leaf, 0.7 + 0.5 * pick));
                    }
                }
            }
        }
        _ => {}
    }
}

/// A window in the roof with a little roof of its own.
fn dormer(c: &mut Canvas, x: i32, foot: i32, finish: Option<Finish>, style: &Style) {
    c.rect(x - 6, foot - 11, 12, 12, style.walls);
    c.rect(x - 4, foot - 9, 8, 8, DARK_WOOD);
    c.rect(x - 3, foot - 8, 6, 6, WINDOW);
    c.rect(x, foot - 8, 1, 6, DARK_WOOD);
    let roof = match finish {
        Some(Finish::Snowed) => shade(SNOW, 0.95),
        _ => shade(style.roof, 0.75),
    };
    let (x, top) = (x as f32, foot as f32 - 18.0);
    c.triangle((x, top), (x - 9.0, top + 8.0), (x + 9.0, top + 8.0), roof);
}

/// A round corner with a pointed hat.
fn turret(c: &mut Canvas, frame: &Frame, finish: Option<Finish>, style: &Style) {
    let (left, right) = (frame.width - 25, frame.width - 4);
    let top = 24;
    for x in left..right {
        // Light falls on it from the west.
        let across = (x - left) as f32 / (right - left) as f32;
        let tone = 1.12 - 0.4 * (across - 0.3).abs() - 0.2 * across;
        c.rect(x, top, 1, frame.height - 2 - top, shade(style.walls, tone));
    }
    for y in [top + 16, top + 36] {
        c.rect(left + 6, y, 9, 11, DARK_WOOD);
        c.rect(left + 7, y + 1, 7, 9, WINDOW);
        c.rect(left + 10, y + 1, 1, 9, DARK_WOOD);
    }
    let (x, tip) = ((left + right) as f32 / 2.0, 1.0);
    if finish == Some(Finish::Sandstone) {
        c.ellipse((x, top as f32), (11.0, 11.0), shade(style.roof, 1.2));
        c.ellipse(
            (x - 3.0, top as f32 - 4.0),
            (5.0, 4.0),
            shade(style.roof, 1.4),
        );
        c.rect(left, top, right - left, 4, shade(style.walls, 1.2));
        c.rect(x as i32, 9, 1, 5, BRASS);
        return;
    }
    let (from, to) = ((x - 13.0, top as f32 + 3.0), (x + 13.0, top as f32 + 3.0));
    c.triangle((x, tip), from, to, style.roof);
    c.triangle((x, tip), (x, to.1), to, shade(style.roof, 0.78));
    if matches!(finish, Some(Finish::Snowed | Finish::Alpine)) {
        c.triangle((x, tip), (x - 7.0, 15.0), (x + 7.0, 15.0), SNOW);
    }
}

/// Draws a picture of letters, each of which stands for a colour.
pub(super) fn stamp(c: &mut Canvas, (x, y): (i32, i32), rows: &[&str], colours: &[(char, Rgb)]) {
    for (row, marks) in (y..).zip(rows) {
        for (column, mark) in (x..).zip(marks.chars()) {
            if let Some((_, colour)) = colours.iter().find(|(known, _)| *known == mark) {
                c.set(column, row, *colour);
            }
        }
    }
}

/// A board that hangs out into the street, with a picture on it for those who cannot read.
fn hang_sign(
    c: &mut Canvas,
    (x, y): (i32, i32),
    board: Rgb,
    rows: &[&str],
    colours: &[(char, Rgb)],
) {
    c.rect(x - 1, y - 3, 17, 2, [52, 50, 58]);
    for chain in [x + 2, x + 12] {
        c.rect(chain, y - 1, 1, 2, [120, 120, 130]);
    }
    c.rect(x, y, 15, 15, shade(board, 0.55));
    c.rect(x + 1, y + 1, 13, 13, board);
    stamp(c, (x + 2, y + 2), rows, colours);
}

/// What shows from afar what a building is for.
fn mark(c: &mut Canvas, frame: &Frame, kind: PropKind, finish: Option<Finish>, style: &Style) {
    let Frame {
        width,
        height,
        eaves,
        middle,
    } = *frame;
    let steel: Rgb = [196, 204, 218];
    let sign = (middle + style.door + 4, eaves + 3);
    match kind {
        PropKind::Shop => {
            hang_sign(
                c,
                sign,
                [66, 92, 78],
                &[
                    "....gg.....",
                    "...g..g....",
                    "....gg.....",
                    "...bbbb....",
                    "..bbbbbb...",
                    ".bbbbbbbb..",
                    ".bbbggbbb..",
                    ".bbbggbbb..",
                    ".bbbbbbbb..",
                    "..bbbbbb...",
                ],
                &[('g', [240, 204, 96]), ('b', [176, 128, 76])],
            );
            // Goods in the window, under a striped cloth.
            for (i, x) in (8..middle - style.door - 3).step_by(4).enumerate() {
                let cloth = if i % 2 == 0 {
                    [66, 122, 104]
                } else {
                    [222, 214, 190]
                };
                c.rect(x, eaves + 1, 4, 5, cloth);
                c.rect(x, eaves + 6, 3, 1, shade(cloth, 0.8));
            }
        }
        PropKind::Smithy => {
            hang_sign(
                c,
                sign,
                [78, 58, 46],
                &[
                    "...........",
                    "....ss.....",
                    "...ssss....",
                    "...........",
                    ".sssssssss.",
                    "..ssssssss.",
                    "....ssss...",
                    "....ssss...",
                    "...ssssss..",
                    "..ssssssss.",
                ],
                &[('s', steel)],
            );
            // The chimney of a forge is as wide as others are tall, and it glows.
            let brick = shade(STONE, 0.75);
            c.rect(width - 27, 2, 15, eaves - 10, brick);
            for y in (5..eaves - 9).step_by(4) {
                c.rect(width - 27, y, 15, 1, shade(brick, 0.75));
            }
            c.rect(width - 29, 1, 19, 3, shade(STONE, 1.15));
            c.rect(width - 24, 2, 9, 1, [255, 140, 60]);
            c.rect(9, height - 16, 13, 14, [40, 32, 34]);
            c.rect(11, height - 12, 9, 10, [226, 96, 36]);
            c.rect(13, height - 8, 5, 6, [255, 196, 92]);
        }
        PropKind::Tavern => {
            hang_sign(
                c,
                sign,
                [128, 72, 44],
                &[
                    "..wwwwww...",
                    ".wwwwwwww..",
                    ".wwwwwwww..",
                    "..yyyyyyss.",
                    "..yyyyyy.s.",
                    "..yyyyyy.s.",
                    "..yyyyyyss.",
                    "..yyyyyy...",
                    "..yyyyyy...",
                    "..ssssss...",
                ],
                &[('w', [250, 246, 232]), ('y', [232, 170, 62]), ('s', steel)],
            );
            // A barrel on the other side, and a lantern that is never out.
            let x = middle - style.door - 15;
            c.ellipse(
                (x as f32 + 5.0, height as f32 - 8.0),
                (5.5, 6.5),
                [128, 84, 48],
            );
            for y in [height - 11, height - 6] {
                c.rect(x, y, 11, 1, [70, 70, 80]);
            }
            c.rect(middle - 2, eaves + 1, 4, 5, LAMPLIGHT[0]);
            c.rect(middle - 1, eaves + 2, 2, 3, LAMPLIGHT[1]);
        }
        PropKind::Barracks => {
            // Battlements, and the red of the watch.
            for x in (4..width - 8).step_by(10) {
                c.rect(x, eaves - 8, 6, 8, shade(style.walls, 1.15));
                c.rect(x, eaves - 8, 6, 1, shade(style.walls, 1.4));
            }
            c.rect(3, eaves - 2, width - 6, 3, shade(style.walls, 0.8));
            for x in [middle - 30, middle + 20] {
                banner(c, (x, eaves + 1, 11, 23), [158, 40, 42]);
                stamp(
                    c,
                    (x + 2, eaves + 6),
                    &[
                        "sssssss", "sssgsss", "ssgggss", "sssgsss", ".sssss.", "..sss..", "...s...",
                    ],
                    &[('s', steel), ('g', [158, 40, 42])],
                );
            }
        }
        PropKind::Temple => {
            let (x, y) = (middle as f32, eaves as f32 - 14.0);
            c.ellipse((x, y), (9.0, 9.0), shade(BRASS, 0.8));
            c.ellipse((x, y), (7.5, 7.5), [70, 96, 150]);
            c.ellipse((x, y), (4.0, 4.0), WINDOW);
            for (dx, dy) in [
                (-6, 0),
                (6, 0),
                (0, -6),
                (0, 6),
                (-4, -4),
                (4, 4),
                (-4, 4),
                (4, -4),
            ] {
                c.line((middle, y as i32), (middle + dx, y as i32 + dy), WINDOW);
            }
            let pale = shade(style.walls, 1.2);
            for x in [8, 24, width - 30, width - 14] {
                c.rect(x, eaves, 6, height - eaves - 2, pale);
                c.rect(x + 4, eaves, 2, height - eaves - 2, shade(pale, 0.8));
                c.rect(x - 1, eaves, 8, 3, shade(pale, 1.1));
                c.rect(x - 1, height - 5, 8, 3, shade(pale, 0.9));
            }
            if finish == Some(Finish::Sandstone) {
                // The great dome of the south.
                let dome = [92, 140, 142];
                c.ellipse((x, 26.0), (24.0, 21.0), shade(dome, 0.8));
                c.ellipse((x - 2.0, 24.0), (20.0, 18.0), dome);
                c.ellipse((x - 8.0, 16.0), (7.0, 6.0), shade(dome, 1.25));
                c.rect(middle - 27, 33, 54, 15, shade(style.roof, 0.9));
                c.rect(middle - 27, 33, 54, 4, shade(style.walls, 1.1));
                c.rect(middle - 1, 0, 2, 6, BRASS);
            }
        }
        PropKind::Warehouse => {
            // A hoist over the door, with a crate on its way up.
            c.rect(middle - 2, eaves - 20, 4, 14, shade(DARK_WOOD, 1.3));
            c.rect(middle - 9, eaves - 18, 18, 14, DARK_WOOD);
            c.rect(middle - 7, eaves - 16, 14, 12, shade(DARK_WOOD, 0.5));
            c.rect(middle - 1, eaves - 24, 3, 7, WOOD);
            c.rect(middle, eaves - 17, 1, 8, [200, 176, 124]);
            c.rect(middle - 4, eaves - 9, 9, 8, [150, 112, 68]);
            c.rect(middle - 4, eaves - 6, 9, 1, [104, 76, 46]);
            for (x, y) in [(9, 10), (19, 10), (14, 19), (width - 21, 10)] {
                c.rect(x, height - 2 - y, 10, 9, [150, 112, 68]);
                c.rect(x, height - 2 - y, 10, 1, [186, 146, 96]);
                c.line(
                    (x, height - 3 - y + 9),
                    (x + 9, height - 2 - y),
                    [104, 76, 46],
                );
            }
        }
        PropKind::Tower => {
            // The light at the top.
            let y = eaves - 2;
            c.rect(3, y, width - 6, 4, shade(style.walls, 1.3));
            c.rect(middle - 9, y + 5, 18, 12, DARK_WOOD);
            c.rect(middle - 8, y + 6, 16, 10, LAMPLIGHT[0]);
            c.rect(middle - 4, y + 8, 8, 7, LAMPLIGHT[1]);
            for x in [middle - 3, middle + 2] {
                c.rect(x, y + 5, 1, 12, DARK_WOOD);
            }
            c.rect(3, y + 18, width - 6, 3, shade(style.walls, 0.8));
        }
        PropKind::GreatHall => {
            let pale = shade(style.walls, 1.25);
            for x in [middle - 20, middle + 15] {
                c.rect(x, eaves, 5, height - eaves - 2, pale);
                c.rect(x + 3, eaves, 2, height - eaves - 2, shade(pale, 0.8));
            }
            for x in [12, 30, width - 42, width - 24] {
                banner(c, (x, eaves + 1, 12, 30), [132, 42, 44]);
                stamp(
                    c,
                    (x + 2, eaves + 7),
                    &[
                        "g..g..g.", "gg.g.gg.", "ggggggg.", "ggggggg.", "........", "ggggggg.",
                    ],
                    &[('g', [236, 196, 96])],
                );
            }
            // Flags on the roof, and a shield over the door.
            for x in [16, width - 18] {
                let foot = eaves * 2 / 3;
                c.rect(x, 2, 1, foot, [92, 72, 50]);
                c.rect(x + 1, 3, 10, 7, [150, 46, 46]);
                c.rect(x + 1, 5, 10, 2, [222, 180, 84]);
            }
            let (x, y) = (middle as f32, eaves as f32 - 12.0);
            c.ellipse((x, y), (10.0, 10.0), shade(BRASS, 0.7));
            c.ellipse((x, y), (8.5, 8.5), [132, 42, 44]);
            stamp(
                c,
                (middle - 5, eaves - 16),
                &[
                    "g...g...g.",
                    "gg.ggg.gg.",
                    "ggggggggg.",
                    "ggggggggg.",
                    "ggggggggg.",
                ],
                &[('g', [236, 196, 96])],
            );
            c.rect(middle - 16, height - 3, 32, 2, shade(STONE, 1.4));
        }
        PropKind::Stables => {
            // Half doors, over which somebody looks out to see who is coming.
            for (i, x) in [7, 27, width - 46, width - 26].into_iter().enumerate() {
                c.rect(x, eaves + 3, 19, height - eaves - 5, DARK_WOOD);
                c.rect(x + 2, eaves + 5, 15, 10, shade(DARK_WOOD, 0.45));
                let board = shade(style.walls, 1.2);
                c.rect(x + 2, eaves + 15, 15, height - eaves - 18, board);
                c.line(
                    (x + 2, height - 4),
                    (x + 16, eaves + 16),
                    shade(board, 0.65),
                );
                c.rect(x + 2, eaves + 15, 15, 1, shade(board, 1.25));
                if i != 1 {
                    let (coat, mane) = HORSES[i % HORSES.len()];
                    horse_head(c, (x + 4, eaves + 4), coat, mane);
                }
            }
            // A golden horseshoe on a green shield, high up where everybody sees it.
            let (x, y) = (middle as f32, eaves as f32 - 15.0);
            c.ellipse((x, y), (13.0, 12.0), shade(BRASS, 0.7));
            c.ellipse((x, y), (11.5, 10.5), [46, 82, 62]);
            stamp(
                c,
                (middle - 6, eaves - 23),
                &[
                    "..ggggggg..",
                    ".ggggggggg.",
                    "ggg.....ggg",
                    "gg.......gg",
                    "gg.......gg",
                    "gg.......gg",
                    "ggg.....ggg",
                    ".gg.....gg.",
                    ".gg.....gg.",
                    "ggg.....ggg",
                    "ggg.....ggg",
                    "ggg.....ggg",
                ],
                &[('g', [240, 204, 96])],
            );
            // Hay, where the pigeons are.
            for x in [20, width - 38] {
                c.rect(x, eaves - 20, 18, 14, DARK_WOOD);
                c.rect(x + 2, eaves - 18, 14, 12, shade(DARK_WOOD, 0.5));
                c.rect(x + 2, eaves - 12, 14, 6, [214, 178, 90]);
                for hay in (x + 3..x + 15).step_by(3) {
                    c.rect(hay, eaves - 14, 1, 10, [236, 204, 118]);
                }
            }
        }
        PropKind::Barn => {
            c.rect(middle - 8, eaves - 18, 16, 12, DARK_WOOD);
            c.rect(middle - 6, eaves - 12, 12, 6, [206, 170, 84]);
            for (from, to) in [
                ((middle - 10, height - 22), (middle - 1, height - 3)),
                ((middle + 9, height - 22), (middle, height - 3)),
            ] {
                c.line(from, to, [150, 120, 92]);
            }
        }
        _ => {}
    }
}

/// The head of a horse that looks out of its box and a little to the east.
fn horse_head(c: &mut Canvas, (x, y): (i32, i32), coat: Rgb, mane: Rgb) {
    let dark = shade(coat, 0.72);
    stamp(
        c,
        (x, y),
        &[
            "..c..c.....",
            "..cm.cc....",
            "..mmcccc...",
            ".mmccecccc.",
            ".mmcccccccd",
            "mmmccccccdd",
            "mmcccccddd.",
            "mccccc.....",
            "mcccccc....",
            "ccccccc....",
            "ccccccc....",
        ],
        &[('c', coat), ('m', mane), ('e', [22, 18, 20]), ('d', dark)],
    );
}

/// Cloth on a wall that ends in a point, given by its corner, width and height.
pub(super) fn banner(c: &mut Canvas, (x, y, width, height): (i32, i32, i32, i32), cloth: Rgb) {
    let tip = width / 2;
    c.rect(x - 1, y - 1, width + 2, 2, BRASS);
    c.rect(x, y + 1, width, height - tip - 1, cloth);
    c.rect(
        x + width - 2,
        y + 1,
        2,
        height - tip - 1,
        shade(cloth, 0.75),
    );
    for row in 0..tip {
        c.rect(
            x + row,
            y + height - tip + row,
            width - 2 * row,
            1,
            shade(cloth, 0.9),
        );
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const FINISHES: [Option<Finish>; 8] = [
        None,
        Some(Finish::Snowed),
        Some(Finish::Elven),
        Some(Finish::Sandstone),
        Some(Finish::Slate),
        Some(Finish::Mossy),
        Some(Finish::Seaside),
        Some(Finish::Alpine),
    ];

    fn picture(kind: PropKind, finish: Option<Finish>, look: u32) -> Vec<u8> {
        let canvas = building(kind, finish, look).unwrap();
        canvas.into_figure().data.unwrap()
    }

    #[test]
    fn every_kind_of_building_looks_different_in_every_part_of_the_country() {
        let kinds = PropKind::ALL.into_iter().filter(|kind| kind.is_building());
        for kind in kinds {
            let looks: HashSet<_> = FINISHES.map(|finish| picture(kind, finish, 0)).into();
            assert_eq!(looks.len(), FINISHES.len(), "{kind:?}");
        }
    }

    #[test]
    fn neighbours_do_not_live_in_the_same_house() {
        let homes = PropKind::ALL.into_iter().filter(|kind| kind.is_home());
        for (kind, finish) in homes.flat_map(|kind| FINISHES.map(|finish| (kind, finish))) {
            let looks: HashSet<_> = (0..LOOKS).map(|look| picture(kind, finish, look)).collect();
            let count = looks.len() as u32;
            assert!(count > LOOKS / 2, "{kind:?} {finish:?}: {count}");
        }
    }

    #[test]
    fn no_light_is_left_in_an_unlit_building() {
        for kind in [PropKind::Manor, PropKind::Tavern, PropKind::Tower] {
            let dark = unlit(building(kind, None, 1).unwrap());
            let data = dark.into_figure().data.unwrap();
            let lights = [WINDOW, LAMPLIGHT[0], LAMPLIGHT[1]];
            let is_lit = |pixel: &[u8]| lights.contains(&[pixel[0], pixel[1], pixel[2]]);
            assert!(!data.chunks(4).any(is_lit), "{kind:?}");
        }
    }
}
