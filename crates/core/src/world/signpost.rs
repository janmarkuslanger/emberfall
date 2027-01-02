//! Signposts: where they stand, and what is written on them.

use std::collections::{HashMap, HashSet};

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
/// How many tiles without a way out are too few for anybody to get lost in.
const HOLLOW: usize = 5000;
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

    /// How many eighths of a circle lie between two of them, whichever way one turns.
    fn turn(self, other: Self) -> i32 {
        let apart = (self as i32 - other as i32).rem_euclid(8);
        apart.min(8 - apart)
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

/// Puts signposts up all over the finished country: where roads meet, along them, and where there
/// are none. Nobody has put any up on the way to a hidden place.
pub(super) fn put_up(map: &mut AreaMap, ways: &Mask) {
    let all: Vec<_> = all_ways().filter(|(.., is_trail)| !is_trail).collect();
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
        let hints: Vec<_> = leaving
            .iter()
            .map(|way| (out(*way, radius + AHEAD), onwards(place, way.3)))
            .collect();
        // Whoever leaves a city comes out of its gate.
        let gate = (info.kind == PlaceKind::City).then(|| {
            let (x, y) = outdoors::approach(place);
            (x + 5, y - 3)
        });
        let edge = leaving.iter().map(|way| out(*way, radius + 4.0));
        gate.into_iter()
            .chain(edge)
            .any(|wish| self.raise(wish, hints.clone()));
    }

    /// Where two ways cross far from any place, a signpost points along both.
    fn at_crossings(&mut self, all: &[Way]) {
        let seed = self.map.seed;
        /// The number of a way, and how much of it lies behind.
        type Spot = (usize, f32);
        let mut trodden: HashMap<(i32, i32), Spot> = HashMap::new();
        let mut crossings: Vec<((i32, i32), [Spot; 2])> = vec![];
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
            if !is_lonely || self.is_crowded(wish, LONELY) || self.map.is_solid(wish.0, wish.1) {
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

    /// Whether nobody gets to a tile, or out of the hollow around it.
    fn is_shut_in(&self, start: (i32, i32)) -> bool {
        let (mut seen, mut open) = (HashSet::new(), vec![start]);
        while let Some((x, y)) = open.pop() {
            if self.map.is_solid(x, y) || !seen.insert((x, y)) {
                continue;
            }
            if seen.len() > HOLLOW {
                return false;
            }
            open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        true
    }

    /// Puts one up as close to a tile as there is room, and tells whether there was any.
    fn raise(&mut self, wish: (i32, i32), hints: Vec<Hint>) -> bool {
        let around = (-SEARCH..=SEARCH).flat_map(|y| (-SEARCH..=SEARCH).map(move |x| (x, y)));
        let mut around: Vec<_> = around.collect();
        around.sort_by_key(|(x, y)| x * x + y * y);
        let mut spots = around.iter().map(|(x, y)| (wish.0 + x, wish.1 + y));
        // Best with nothing to the south that would hide it.
        let spot = spots
            .clone()
            .find(|tile| self.has_room(*tile, 3))
            .or_else(|| spots.find(|tile| self.has_room(*tile, 1)));
        let Some(tile) = spot else { return false };
        let mut boards: Vec<Board> = vec![];
        // Every place once: where it comes next, if it does, and not where a detour leads there too.
        let next = hints.iter().map(|(to, places)| (*to, &places[..1], 8));
        let beyond = hints.iter().map(|(to, places)| (*to, &places[1..], 2));
        for (to, places, detour) in next.chain(beyond) {
            let heading = Heading::between(tile, to);
            for place in places {
                // A road may set out the wrong way, but then it is not the one to mention here.
                if heading.turn(Heading::between(tile, place.info().tile)) > detour {
                    continue;
                }
                let is_named = |board: &Board| board.places.iter().any(|(known, _)| known == place);
                if boards.iter().any(is_named) {
                    continue;
                }
                let away = distance(tile, place.info().tile).round() as u32;
                match boards.iter_mut().find(|board| board.heading == heading) {
                    Some(board) => board.places.push((*place, away)),
                    None => boards.push(Board {
                        heading,
                        places: vec![(*place, away)],
                    }),
                }
            }
        }
        boards.sort_by_key(|board| board.heading);
        for board in &mut boards {
            board.places.sort_by_key(|(_, away)| *away);
        }
        let region = climate::region(self.map.seed, tile.0, tile.1);
        self.map.place(PropKind::Signpost, tile);
        let signpost = Signpost {
            tile,
            region,
            boards,
        };
        self.map.signposts.insert(tile, signpost);
        true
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
            && !self.is_shut_in((x, y))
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
    named
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEEDS: [u64; 2] = [1, 42];

    fn all_of(map: &AreaMap) -> Vec<&Signpost> {
        let mut all: Vec<_> = map.signposts.values().collect();
        all.sort_by_key(|signpost| signpost.tile);
        all
    }

    #[test]
    fn headings_follow_the_compass() {
        use Heading::*;
        for (to, heading) in [
            ((0, 9), North),
            ((9, 9), NorthEast),
            ((9, 0), East),
            ((9, -9), SouthEast),
            ((1, -9), South),
            ((-9, -9), SouthWest),
            ((-9, 1), West),
            ((-9, 9), NorthWest),
        ] {
            assert_eq!(Heading::between((0, 0), to), heading);
        }
    }

    #[test]
    fn signposts_stand_in_every_country_and_along_every_road() {
        for seed in SEEDS {
            let map = AreaMap::generate(seed, AreaId::Outdoors);
            let all = all_of(&map);
            let mut countries: HashMap<&str, usize> = HashMap::new();
            for post in &all {
                *countries.entry(post.region.name()).or_default() += 1;
            }
            assert_eq!(countries.len(), 17, "seed {seed}: {countries:?}");
            let fewest = countries.values().min().unwrap();
            assert!(*fewest >= 5, "seed {seed}: {countries:?}");
            for (from, to) in PlaceId::ROADS {
                let is_signed = (0..=100).any(|share| {
                    let tile = outdoors::wayside(seed, from, to, share);
                    all.iter().any(|post| {
                        let named = post.boards.iter().flat_map(|board| &board.places);
                        let names_an_end = named.clone().any(|(p, _)| [from, to].contains(p));
                        distance(post.tile, tile) < 16.0 && names_an_end
                    })
                });
                assert!(is_signed, "seed {seed}: none from {from:?} to {to:?}");
            }
        }
    }

    #[test]
    fn where_roads_meet_a_signpost_names_every_neighbour() {
        for seed in SEEDS {
            let map = AreaMap::generate(seed, AreaId::Outdoors);
            let all = all_of(&map);
            for place in PlaceId::ALL {
                let roads = PlaceId::ROADS.into_iter();
                let neighbours: Vec<_> = roads
                    .filter_map(|(from, to)| match place {
                        _ if from == place => Some(to),
                        _ if to == place => Some(from),
                        _ => None,
                    })
                    .collect();
                if neighbours.len() < 2 {
                    continue;
                }
                let info = place.info();
                let names_them = |post: &&&Signpost| {
                    let named: HashSet<_> = post
                        .boards
                        .iter()
                        .flat_map(|board| board.places.iter().map(|(place, _)| *place))
                        .collect();
                    neighbours.iter().all(|place| named.contains(place))
                };
                let away = |post: &&Signpost| distance(post.tile, info.tile);
                let close = all
                    .iter()
                    .filter(names_them)
                    .map(away)
                    .min_by(f32::total_cmp);
                assert!(
                    close.is_some_and(|away| away < info.radius as f32 + 20.0),
                    "seed {seed}, {place:?}: {close:?}"
                );
            }
        }
    }

    #[test]
    fn signposts_tell_the_truth() {
        for seed in SEEDS {
            let map = AreaMap::generate(seed, AreaId::Outdoors);
            for post in all_of(&map) {
                let tile = post.tile;
                assert!(!post.boards.is_empty(), "{tile:?} says nothing");
                let headings: HashSet<_> = post.boards.iter().map(|board| board.heading).collect();
                assert_eq!(headings.len(), post.boards.len(), "{post:?}");
                let mut named = HashSet::new();
                for board in &post.boards {
                    for (place, paces) in &board.places {
                        assert!(named.insert(*place), "{place:?} twice: {post:?}");
                        let goal = place.info().tile;
                        assert!((distance(tile, goal) - *paces as f32).abs() <= 0.5);
                        // Roads wind, but no board sends anybody the other way.
                        let turn = board.heading.turn(Heading::between(tile, goal));
                        assert!(turn <= 2, "seed {seed}: {place:?} on {post:?}");
                        assert_eq!(Shore::of(tile), Shore::of(goal), "{place:?}: {post:?}");
                    }
                }
            }
        }
    }
}
