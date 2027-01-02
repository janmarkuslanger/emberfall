//! The plans of all cities, drawn as maps with north at the top. The market square is in the
//! middle of each map, and everything that is listed by its place counts from there.
//!
//! | | |
//! |-|-|
//! | ` ` | the country outside | `#` | the city wall |
//! | `.` | street | `:` | lane |
//! | `_` | square | `=` | bridge or pier |
//! | `,` | yard | `;` | garden |
//! | `~` | water | `%` | slag |
//! | `^` | rock | `/` | steps through the rock |
//! | `@` | a building, see the list | `$` | a stall, see the list |
//! | `+` | belongs to what begins further west or south | `N` | a nook, see the list |
//!
//! Letters stand for what is around the houses, see [`Plan::prop`]. It stands on the same ground as
//! whatever is to the west of it.

mod aldermark;
mod elarion;
mod frosthold;
mod greywater;
mod highspire;
mod ironmoor;
mod qaresh;
mod saltmere;

use super::{Ground, PropKind};
use crate::noise::hash_unit;
use crate::places::PlaceId;
use crate::trade::Trade;

type Spot = (PropKind, (i32, i32));

/// Offsets count from the market square.
pub(super) struct Plan {
    yard: Ground,
    street: Ground,
    lane: Ground,
    square: Ground,
    garden: Ground,
    /// What grows in the yards.
    trees: &'static [PropKind],
    /// Buildings are known by their number in this list, in saves too: add new ones at the end.
    pub buildings: &'static [Spot],
    /// Stalls, by what they sell. Whoever sells it stands to the north.
    pub stalls: &'static [(Trade, (i32, i32))],
    /// The corners where somebody has hidden something, in the order of `crate::nook`.
    pub nooks: &'static [(i32, i32)],
    /// The south-western corner of the yard of the carters, where horses wait.
    pub carters: (i32, i32),
    map: &'static str,
}

pub(super) fn plan(city: PlaceId) -> &'static Plan {
    match city {
        PlaceId::Saltmere => &saltmere::PLAN,
        PlaceId::Frosthold => &frosthold::PLAN,
        PlaceId::Elarion => &elarion::PLAN,
        PlaceId::Greywater => &greywater::PLAN,
        PlaceId::Qaresh => &qaresh::PLAN,
        PlaceId::Ironmoor => &ironmoor::PLAN,
        PlaceId::Highspire => &highspire::PLAN,
        _ => &aldermark::PLAN,
    }
}

/// The map of a city, mark by mark: rows from the north, and columns from the west.
pub(super) struct Sheet {
    marks: Vec<Vec<char>>,
    /// Tiles from the market square to the edge of the map.
    half: (i32, i32),
}

impl Plan {
    pub fn sheet(&self, half: (i32, i32)) -> Sheet {
        // The first row begins after the quotation mark.
        let rows = self.map.lines().skip(1);
        let marks = rows.map(|row| row.chars().collect()).collect();
        Sheet { marks, half }
    }

    /// The ground a mark stands for, if it is not about something on it.
    pub fn ground(&self, mark: char) -> Option<Ground> {
        Some(match mark {
            ',' => self.yard,
            '.' => self.street,
            ':' => self.lane,
            '_' => self.square,
            ';' => self.garden,
            '=' => Ground::Bridge,
            '~' => Ground::Water,
            '%' => Ground::Scree,
            '^' => Ground::Rock,
            '/' => Ground::Flagstone,
            _ => return None,
        })
    }

    /// The ground of a tile of the city, or `None` outside of it.
    pub fn ground_at(&self, sheet: &Sheet, (x, y): (i32, i32)) -> Option<Ground> {
        let mark = sheet.mark((x, y));
        match mark {
            ' ' => return None,
            'B' => return Some(Ground::Water),
            '#' | '@' => return Some(self.yard),
            _ => {}
        }
        let mut west = (0..).map(|step| sheet.mark((x - step, y)));
        west.find_map(|other| match other {
            ' ' | '#' | '@' => Some(self.yard),
            'B' => Some(Ground::Water),
            // Nothing but a boat stands in the water, or in the rock.
            '~' | '^' if other != mark => Some(self.yard),
            _ => self.ground(other),
        })
    }

    /// What stands on a tile, as far as it is not in a list of its own.
    pub fn prop(&self, mark: char, (x, y): (i32, i32)) -> Option<PropKind> {
        Some(match mark {
            't' => {
                let pick = hash_unit(0x7EE, x, y) * self.trees.len() as f32;
                self.trees[pick as usize % self.trees.len()]
            }
            '#' => PropKind::Wall,
            'B' => PropKind::MooredBoat,
            'C' => PropKind::Cactus,
            'L' => PropKind::Washing,
            'O' => PropKind::Fountain,
            'S' => PropKind::Statue,
            'T' => PropKind::Tomb,
            'a' => PropKind::Campfire,
            'b' => PropKind::Barrel,
            'c' => PropKind::Column,
            'd' => PropKind::DeadTree,
            'f' => PropKind::Fence,
            'h' => PropKind::Hedge,
            'i' => PropKind::Bench,
            'k' => PropKind::Cart,
            'l' => PropKind::Lamp,
            'n' => PropKind::Nets,
            'o' => PropKind::Boulder,
            'p' => PropKind::Planter,
            'r' => PropKind::Brazier,
            'u' => PropKind::Woodpile,
            'w' => PropKind::Well,
            'x' => PropKind::Crate,
            'y' => PropKind::Haystack,
            '*' => PropKind::FlowerBed,
            _ => return None,
        })
    }
}

impl Sheet {
    /// The mark of a tile, counted from the market square.
    pub fn mark(&self, (x, y): (i32, i32)) -> char {
        let (column, row) = (x + self.half.0, self.half.1 - y);
        let row = usize::try_from(row)
            .ok()
            .and_then(|row| self.marks.get(row));
        let column = usize::try_from(column).ok();
        // Nobody has written down the empty country at the end of a row.
        let mark = row.zip(column).and_then(|(row, column)| row.get(column));
        mark.copied().unwrap_or(' ')
    }

    /// Whether a tile is water, also past the edge of the map, where a sea goes on.
    pub fn is_sea(&self, (x, y): (i32, i32)) -> bool {
        let (w, h) = self.half;
        matches!(self.mark((x.clamp(-w, w), y.clamp(-h, h))), '~' | 'B')
    }
}
