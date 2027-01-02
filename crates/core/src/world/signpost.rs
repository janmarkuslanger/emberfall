//! Signposts: where they stand, and what is written on them.

use std::collections::HashMap;

use super::outdoors::{Mask, all_ways, along};
use super::*;
use crate::noise::hash_unit;

/// Tiles between two of them along a way.
const APART: f32 = 90.0;
/// How far along a way a board looks, in tiles. Ways wind, and what counts is where they go next.
const AHEAD: f32 = 25.0;
/// How many tiles two of them are apart at least.
const CROWD: f32 = 32.0;
/// Edge length of the squares of open country that get one each, where no way is near.
const WILDS: i32 = 110;
/// How many tiles from any place and any other signpost those stand at least.
const LONELY: f32 = 60.0;
/// How far from the wished spot one can end up, in tiles.
const SEARCH: i32 = 7;

/// One of the eight directions that people have a name for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Heading {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Heading {
    pub const ALL: [Self; 8] = [
        Self::North,
        Self::NorthEast,
        Self::East,
        Self::SouthEast,
        Self::South,
        Self::SouthWest,
        Self::West,
        Self::NorthWest,
    ];

    /// The way to look from one tile to see another.
    pub fn between(from: (i32, i32), to: (i32, i32)) -> Self {
        let clockwise = ((to.0 - from.0) as f32).atan2((to.1 - from.1) as f32);
        let eighths = (clockwise / std::f32::consts::FRAC_PI_4).round() as i32;
        Self::ALL[eighths.rem_euclid(8) as usize]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::North => "North",
            Self::NorthEast => "North-east",
            Self::East => "East",
            Self::SouthEast => "South-east",
            Self::South => "South",
            Self::SouthWest => "South-west",
            Self::West => "West",
            Self::NorthWest => "North-west",
        }
    }

    /// 1 if it leads eastwards, -1 if it leads westwards, and 0 if it does neither.
    pub fn east(self) -> i32 {
        match self {
            Self::NorthEast | Self::East | Self::SouthEast => 1,
            Self::SouthWest | Self::West | Self::NorthWest => -1,
            Self::North | Self::South => 0,
        }
    }
}

/// A board, and what lies where it points.
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub heading: Heading,
    /// The next place first, with the distance of each in tiles.
    pub places: Vec<(PlaceId, u32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Signpost {
    pub tile: (i32, i32),
    /// The part of the country it stands in.
    pub region: Region,
    /// Clockwise from the north, and no two with the same heading.
    pub boards: Vec<Board>,
}

/// A road or a trail, as [`all_ways`] lists them.
type Way = (u64, PlaceId, PlaceId, bool);

/// What a board is going to say: a tile to point to, and the places that lie there.
type Hint = ((i32, i32), Vec<PlaceId>);

/// Puts signposts up all over the finished country: where ways meet, along them, and where there
/// are none.
pub(super) fn put_up(map: &mut AreaMap, ways: &Mask) {
    let all: Vec<_> = all_ways().collect();
    let mut crew = Crew { map, ways };
    for place in PlaceId::ALL {
        crew.at_place(place, &all);
    }
    crew.at_crossings(&all);
    for way in &all {
        crew.along_way(*way);
    }
    crew.in_the_wilds();
}

/// Those who put them up, and where.
struct Crew<'a> {
    map: &'a mut AreaMap,
    ways: &'a Mask,
}

impl Crew<'_> {
    /// Where several ways leave a place, one signpost at its edge lists them all.
    fn at_place(&mut self, place: PlaceId, all: &[Way]) {
        let info = place.info();
        let leaving: Vec<_> = all
            .iter()
            .filter_map(|(salt, from, to, _)| match place {
                _ if *from == place => Some((*salt, *from, *to, *to)),
                _ if *to == place => Some((*salt, *from, *to, *from)),
                _ => None,
            })
            .collect();
        if leaving.len() < 2 {
            return;
        }
        let seed = self.map.seed;
        // The tile that a way reaches after some tiles, counted from the place.
        let out = |(salt, from, to, other): (u64, PlaceId, PlaceId, PlaceId), tiles: f32| {
            let share = (tiles / distance(from.info().tile, to.info().tile)).min(1.0);
            let share = if other == to { share } else { 1.0 - share };
            along(seed, salt, from, to, share)
        };
        let radius = info.radius as f32;
        let wish = match info.kind {
            // Whoever leaves a city comes out of its gate.
            PlaceKind::City => {
                let (x, y) = outdoors::approach(place);
                (x + 5, y - 3)
            }
            _ => out(leaving[0], radius + 4.0),
        };
        let hints = leaving
            .iter()
            .map(|way| (out(*way, radius + AHEAD), onwards(place, way.3)))
            .collect();
        self.raise(wish, hints);
    }

    /// Where two ways cross far from any place, a signpost points along both.
    fn at_crossings(&mut self, all: &[Way]) {
        let seed = self.map.seed;
        let mut trodden: HashMap<(i32, i32), (usize, f32)> = HashMap::new();
        let mut crossings: Vec<((i32, i32), [(usize, f32); 2])> = vec![];
        for (number, (salt, from, to, _)) in all.iter().enumerate() {
            let length = distance(from.info().tile, to.info().tile);
            for step in 0..=(length * 2.0) as i32 {
                let share = step as f32 / (length * 2.0);
                let tile = along(seed, *salt, *from, *to, share);
                let known = *trodden.entry(tile).or_insert((number, share));
                let is_new = crossings
                    .iter()
                    .all(|(other, _)| distance(*other, tile) > CROWD);
                let (_, other_from, other_to, _) = all[known.0];
                let is_far_out = [*from, *to, other_from, other_to].iter().all(|place| {
                    let place = place.info();
                    distance(place.tile, tile) > place.radius as f32 + AHEAD
                });
                if known.0 != number && is_new && is_far_out {
                    crossings.push((tile, [known, (number, share)]));
                }
            }
        }
        for (tile, both) in crossings {
            let hints = both
                .into_iter()
                .flat_map(|(number, share)| both_ends(seed, all[number], share, AHEAD))
                .collect();
            self.raise(tile, hints);
        }
    }

    fn along_way(&mut self, way: Way) {
        let (salt, from, to, _) = way;
        let seed = self.map.seed;
        let length = distance(from.info().tile, to.info().tile);
        let count = (length / APART).round().max(1.0);
        for number in 0..count as i32 {
            let share = (number as f32 + 0.5) / count;
            let wish = along(seed, salt, from, to, share);
            if self.is_crowded(wish, CROWD) {
                continue;
            }
            // In a bend, both ends can seem to lie in the same direction. Then it looks further.
            let hints = (1..=4).map(|farther| both_ends(seed, way, share, AHEAD * farther as f32));
            let is_clear = |hints: &[Hint; 2]| {
                let [one, other] = [0, 1].map(|i| Heading::between(wish, hints[i].0));
                one != other
            };
            if let Some(hints) = hints.into_iter().find(is_clear) {
                self.raise(wish, hints.into());
            }
        }
    }

    /// Somebody has thought of those who have lost their way as well.
    fn in_the_wilds(&mut self) {
        let (across, up) = (WIDTH / WILDS, HEIGHT / WILDS);
        for (i, j) in (0..up).flat_map(|j| (0..across).map(move |i| (i, j))) {
            let within = |salt: u64| (hash_unit(self.map.seed ^ salt, i, j) * WILDS as f32) as i32;
            let wish = (i * WILDS + within(0x516), j * WILDS + within(0x517));
            let is_lonely = PlaceId::ALL.into_iter().all(|place| {
                let place = place.info();
                distance(place.tile, wish) > place.radius as f32 + LONELY
            });
            if !is_lonely || self.map.is_solid(wish.0, wish.1) || self.is_crowded(wish, LONELY) {
                continue;
            }
            let hints = known_around(wish)
                .into_iter()
                .map(|place| (place.info().tile, vec![place]))
                .collect();
            self.raise(wish, hints);
        }
    }

    fn is_crowded(&self, tile: (i32, i32), apart: f32) -> bool {
        let mut others = self.map.signposts.keys();
        others.any(|other| distance(*other, tile) < apart)
    }

    /// Puts one up as close to a tile as there is room, if there is any.
    fn raise(&mut self, wish: (i32, i32), hints: Vec<Hint>) {
        let around = (-SEARCH..=SEARCH).flat_map(|y| (-SEARCH..=SEARCH).map(move |x| (x, y)));
        let mut around: Vec<_> = around.collect();
        around.sort_by_key(|(x, y)| x * x + y * y);
        let mut spots = around.iter().map(|(x, y)| (wish.0 + x, wish.1 + y));
        // Best with nothing to the south that would hide it.
        let spot = spots
            .clone()
            .find(|tile| self.has_room(*tile, 3))
            .or_else(|| spots.find(|tile| self.has_room(*tile, 1)));
        let Some(tile) = spot else { return };
        let mut boards: Vec<Board> = vec![];
        for (to, places) in hints {
            let heading = Heading::between(tile, to);
            let places = places.into_iter().map(|place| {
                let away = distance(tile, place.info().tile);
                (place, away.round() as u32)
            });
            match boards.iter_mut().find(|board| board.heading == heading) {
                Some(board) => board.places.extend(places),
                None => boards.push(Board {
                    heading,
                    places: places.collect(),
                }),
            }
        }
        boards.sort_by_key(|board| board.heading);
        for board in &mut boards {
            board.places.sort_by_key(|(_, away)| *away);
            board.places.dedup();
        }
        let region = climate::region(self.map.seed, tile.0, tile.1);
        self.map.place(PropKind::Signpost, tile);
        self.map.signposts.insert(
            tile,
            Signpost {
                tile,
                region,
                boards,
            },
        );
    }

    /// Whether one can stand on a tile without being in the way of anybody.
    fn has_room(&self, (x, y): (i32, i32), view: i32) -> bool {
        let is_outside = PlaceId::ALL.into_iter().all(|place| {
            let place = place.info();
            place.kind == PlaceKind::City
                || distance(place.tile, (x, y)) > place.radius as f32 + 1.0
        });
        is_outside
            && !self.ways.has((x, y))
            && self.map.ground(x, y) != Ground::Bridge
            && (-view..=1).all(|dy| (-1..=1).all(|dx| !self.map.is_solid(x + dx, y + dy)))
            && self
                .map
                .portals
                .iter()
                .all(|portal| distance(portal.tile, (x, y)) > 2.0)
    }
}

/// What lies at either end of a way, seen from somewhere on it, looking some tiles ahead.
fn both_ends(seed: u64, (salt, from, to, _): Way, share: f32, ahead: f32) -> [Hint; 2] {
    let ahead = ahead / distance(from.info().tile, to.info().tile);
    let tile = |share: f32| along(seed, salt, from, to, share.clamp(0.0, 1.0));
    [
        (tile(share - ahead), onwards(to, from)),
        (tile(share + ahead), onwards(from, to)),
    ]
}

/// Where a way from one place to the next leads: there, and to the closest place beyond that
/// everybody has heard of.
fn onwards(from: PlaceId, to: PlaceId) -> Vec<PlaceId> {
    let is_known = |place: PlaceId| {
        let kind = place.info().kind;
        matches!(kind, PlaceKind::City | PlaceKind::Stronghold)
    };
    let mut reached = vec![(to, 0.0)];
    let mut next = 0;
    // The closest first, without turning back.
    while let Some((place, so_far)) = reached.get(next).copied() {
        if is_known(place) {
            return if place == to {
                vec![to]
            } else {
                vec![to, place]
            };
        }
        next += 1;
        for (a, b) in PlaceId::ROADS {
            let other = match place {
                _ if a == place => b,
                _ if b == place => a,
                _ => continue,
            };
            let length = so_far + distance(a.info().tile, b.info().tile);
            if other == from {
                continue;
            }
            match reached.iter().position(|(known, _)| *known == other) {
                Some(i) if i >= next => reached[i].1 = reached[i].1.min(length),
                Some(_) => {}
                None => reached.push((other, length)),
            }
        }
        reached[next..].sort_by(|a, b| a.1.total_cmp(&b.1));
    }
    vec![to]
}

/// The places that somebody would name who is asked for the way far from any: the two closest that
/// people live in, and the closest city.
fn known_around(tile: (i32, i32)) -> Vec<PlaceId> {
    let shore = Shore::of(tile);
    let mut places: Vec<_> = PlaceId::ALL
        .into_iter()
        .filter(|place| Shore::of(place.info().tile) == shore)
        .collect();
    places.sort_by(|a, b| {
        let away = |place: &PlaceId| distance(place.info().tile, tile);
        away(a).total_cmp(&away(b))
    });
    let is_settled = |place: &PlaceId| match place.info().kind {
        // Over there, hardly anybody else has settled.
        PlaceKind::Warcamp | PlaceKind::Stronghold => shore == Shore::Orcland,
        kind => kind.is_settled(),
    };
    let mut named: Vec<_> = places.iter().copied().filter(is_settled).take(2).collect();
    let mut cities = places.iter().copied();
    named.extend(cities.find(|place| place.info().kind == PlaceKind::City));
    if named.is_empty() {
        named.extend(places.iter().copied().take(2));
    }
    named.dedup();
    named
}
