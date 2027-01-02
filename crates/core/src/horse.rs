//! Horses of one's own: what they cost, how fast they are, and where they wait for the hero.

use serde::{Deserialize, Serialize};

use crate::adventure::Adventure;
use crate::world::{AreaId, AreaMap, Ground, TILE, distance, tile_at, tile_centre};

/// What a stable asks for finding a horse and bringing it, wherever it is.
const FETCHING: u32 = 15;
/// When there is somebody at the stables.
pub const STABLE_HOURS: (u32, u32) = (6, 22);
/// A horse that close to a stable does not have to be fetched, in tiles.
const AT_HAND: f32 = 12.0;

/// What the stables of the cities sell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Breed {
    Cob,
    Palfrey,
    Courser,
}

impl Breed {
    pub const ALL: [Self; 3] = [Self::Cob, Self::Palfrey, Self::Courser];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cob => "Brown cob",
            Self::Palfrey => "Grey palfrey",
            Self::Courser => "Black courser",
        }
    }

    /// What the people at the stables have to say about it.
    pub fn about(self) -> &'static str {
        match self {
            Self::Cob => {
                "Has pulled a plough for six years and would like to see where the road goes."
            }
            Self::Palfrey => "Belonged to a bishop. It walks as if it still did, only faster.",
            Self::Courser => "Nobody here has fallen off it twice. Nobody has tried twice.",
        }
    }

    pub fn price(self) -> u32 {
        match self {
            Self::Cob => 180,
            Self::Palfrey => 450,
            Self::Courser => 1000,
        }
    }

    /// How fast it is, as far as one can say that of a horse that stands still.
    pub fn pace(self) -> &'static str {
        match self {
            Self::Cob => "steady",
            Self::Palfrey => "swift",
            Self::Courser => "swift as an arrow",
        }
    }

    /// How many times faster than on foot one gets ahead on its back.
    fn haste(self) -> f32 {
        match self {
            Self::Cob => 1.7,
            Self::Palfrey => 1.95,
            Self::Courser => 2.2,
        }
    }
}

/// The horse that belongs to the hero.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Horse {
    pub breed: Breed,
    /// The map it was left on, and where on it. While it is ridden, it is where the hero is.
    area: AreaId,
    position: (f32, f32),
    is_ridden: bool,
}

/// How much slower a horse is where it has to look where it steps.
fn footing(ground: Ground) -> f32 {
    match ground {
        Ground::Forest | Ground::Gloom | Ground::Amber | Ground::Mire | Ground::Felled => 0.78,
        _ => 1.0,
    }
}

impl AreaId {
    /// Horses neither climb stairs nor go under the earth.
    pub fn has_room_for_horses(self) -> bool {
        matches!(self, Self::Outdoors | Self::City(_))
    }
}

impl Adventure {
    /// The horse of the hero, the map it is on and where on it.
    pub fn horse(&self) -> Option<(Breed, AreaId, (f32, f32))> {
        let horse = self.horse?;
        Some(if horse.is_ridden {
            (horse.breed, self.area, self.position)
        } else {
            (horse.breed, horse.area, horse.position)
        })
    }

    pub fn is_riding(&self) -> bool {
        self.horse.is_some_and(|horse| horse.is_ridden)
    }

    /// What a horse costs the hero. Their old one is taken in for half of what it has cost.
    pub fn price_of_horse(&self, breed: Breed) -> u32 {
        let old = self.horse.map_or(0, |horse| horse.breed.price() / 2);
        self.hero.haggled(breed.price()).saturating_sub(old)
    }

    /// Buys a horse that waits at a stable, on the map the hero is on. Returns false, changing
    /// nothing, when the hero cannot afford it or has one just like it.
    pub fn buy_horse(&mut self, breed: Breed, at: (f32, f32)) -> bool {
        let has_one = self.horse.is_some_and(|horse| horse.breed == breed);
        let rest = self.hero.gold.checked_sub(self.price_of_horse(breed));
        let Some(rest) = rest.filter(|_| !has_one && self.area.has_room_for_horses()) else {
            return false;
        };
        self.hero.gold = rest;
        self.horse = Some(Horse {
            breed,
            area: self.area,
            position: at,
            is_ridden: false,
        });
        true
    }

    /// What it costs to have the horse brought to a stable. `None` if there is nothing to fetch.
    pub fn price_of_fetching(&self, at: (f32, f32)) -> Option<u32> {
        let (_, area, place) = self.horse()?;
        let is_here =
            area == self.area && distance(tile_at(place.0, place.1), tile_at(at.0, at.1)) < AT_HAND;
        (!is_here && !self.is_riding()).then(|| self.hero.haggled(FETCHING))
    }

    /// Has the horse brought to a stable, from wherever it was left. Returns false, changing
    /// nothing, when there is nothing to fetch or the hero cannot pay.
    pub fn fetch_horse(&mut self, at: (f32, f32)) -> bool {
        let price = self.price_of_fetching(at);
        let rest = price.and_then(|price| self.hero.gold.checked_sub(price));
        let (Some(rest), Some(horse)) = (rest, &mut self.horse) else {
            return false;
        };
        (horse.area, horse.position) = (self.area, at);
        self.hero.gold = rest;
        true
    }

    /// Gets on the horse. Returns false, changing nothing, where it is not.
    pub fn mount(&mut self) -> bool {
        let is_at_sea = self.aboard().is_some();
        let Some(horse) = &mut self.horse else {
            return false;
        };
        if horse.is_ridden || horse.area != self.area || is_at_sea {
            return false;
        }
        horse.is_ridden = true;
        self.position = horse.position;
        true
    }

    /// Gets off the horse, which stays where it is. Returns false if the hero sits on none.
    pub fn dismount(&mut self) -> bool {
        let Some(horse) = self.horse.as_mut().filter(|horse| horse.is_ridden) else {
            return false;
        };
        horse.is_ridden = false;
        (horse.area, horse.position) = (self.area, self.position);
        true
    }

    /// How fast the hero rides over some ground, in world units per second. `None` on foot.
    pub fn riding_speed(&self, ground: Ground) -> Option<f32> {
        let horse = self.horse.filter(|horse| horse.is_ridden)?;
        Some(self.hero.walk_speed() * horse.breed.haste() * footing(ground))
    }

    /// Lets the horse step aside if it stands in something on this map: cities are rebuilt.
    pub fn free_horse(&mut self, map: &AreaMap) {
        if let Some(horse) = &mut self.horse
            && horse.area == map.id()
            && !map.fits(horse.position.0, horse.position.1, TILE / 4.0)
        {
            let (x, y) = horse.position;
            horse.position = tile_centre(map.free_near(tile_at(x, y)));
        }
    }

    pub(crate) fn has_valid_horse(&self) -> bool {
        let Some(horse) = self.horse else {
            return true;
        };
        let (_, area, (x, y)) = self
            .horse()
            .unwrap_or((horse.breed, horse.area, horse.position));
        let is_somewhere = area.is_valid() && area.has_room_for_horses();
        is_somewhere
            && x.is_finite()
            && y.is_finite()
            && !(horse.is_ridden && self.aboard().is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Hero, Race};
    use crate::places::PlaceId;
    use crate::save::{SaveError, from_json, to_json};
    use crate::world::{BuildingId, Portal, PropKind};

    const YARD: (f32, f32) = (1000.0, 1000.0);

    fn rider(breed: Breed) -> Adventure {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Archer);
        let mut adventure = Adventure::new(1, hero);
        adventure.area = AreaId::City(PlaceId::Saltmere);
        adventure.hero.gold = 5000;
        assert!(adventure.buy_horse(breed, YARD));
        adventure
    }

    fn through(to: AreaId) -> Portal {
        Portal {
            tile: (0, 0),
            to,
            arrival: (30, 40),
        }
    }

    #[test]
    fn a_horse_costs_gold_and_the_old_one_is_taken_in() {
        let mut adventure = rider(Breed::Cob);
        assert_eq!(adventure.hero.gold, 5000 - Breed::Cob.price());
        assert!(!adventure.buy_horse(Breed::Cob, YARD), "has one like it");
        let price = Breed::Palfrey.price() - Breed::Cob.price() / 2;
        assert_eq!(adventure.price_of_horse(Breed::Palfrey), price);
        adventure.hero.gold = price - 1;
        assert!(!adventure.buy_horse(Breed::Palfrey, YARD), "too dear");
        assert_eq!(adventure.horse(), Some((Breed::Cob, adventure.area, YARD)));
        adventure.hero.gold = price;
        assert!(adventure.buy_horse(Breed::Palfrey, YARD));
        assert_eq!(adventure.hero.gold, 0);
        assert_eq!(adventure.horse().unwrap().0, Breed::Palfrey);
    }

    #[test]
    fn a_horse_stays_where_it_was_left_and_survives_a_save() {
        let mut adventure = rider(Breed::Palfrey);
        let city = adventure.area;
        assert!(adventure.mount() && !adventure.mount());
        assert_eq!(adventure.position, YARD);
        adventure.position = (1234.0, 900.0);
        let mut adventure = from_json(&to_json(&adventure).unwrap()).unwrap();
        assert!(adventure.is_riding());
        assert!(adventure.dismount() && !adventure.dismount());
        adventure.position = (20.0, 20.0);
        let adventure = from_json(&to_json(&adventure).unwrap()).unwrap();
        let left = Some((Breed::Palfrey, city, (1234.0, 900.0)));
        assert_eq!(adventure.horse(), left);
        assert!(!adventure.is_riding());
    }

    #[test]
    fn a_horse_goes_through_gates_but_waits_in_front_of_houses_and_caves() {
        let tavern = BuildingId::find(PlaceId::Saltmere, PropKind::Tavern).unwrap();
        for indoors in [AreaId::Interior(tavern), AreaId::Cave(PlaceId::WolfDen)] {
            let mut adventure = rider(Breed::Cob);
            adventure.mount();
            adventure.walk_through(through(AreaId::Outdoors));
            assert!(adventure.is_riding());
            let gate = adventure.position;
            adventure.walk_through(through(indoors));
            assert!(!adventure.is_riding());
            assert!(!adventure.mount(), "it is outside");
            let waits = Some((Breed::Cob, AreaId::Outdoors, gate));
            assert_eq!(adventure.horse(), waits);
        }
    }

    #[test]
    fn nobody_rides_in_a_boat_or_into_a_cell_or_after_a_fall() {
        let mut adventure = rider(Breed::Cob);
        adventure.area = AreaId::Outdoors;
        adventure.horse.as_mut().unwrap().area = AreaId::Outdoors;
        adventure.mount();
        let beach = adventure.position;
        assert!(adventure.board(PlaceId::SaltmereQuay));
        assert!(!adventure.is_riding() && !adventure.mount());
        assert_eq!(adventure.horse().unwrap().2, beach);

        let mut adventure = rider(Breed::Cob);
        adventure.mount();
        adventure.revive();
        assert!(!adventure.is_riding());
        assert_eq!(adventure.horse().unwrap().2, YARD);

        let mut adventure = rider(Breed::Cob);
        adventure.mount();
        adventure.imprison(PlaceId::Saltmere);
        assert!(!adventure.is_riding());
        assert_eq!(adventure.horse().unwrap().2, YARD);
    }

    #[test]
    fn a_lost_horse_is_brought_to_any_stable_for_a_little_gold() {
        let mut adventure = rider(Breed::Cob);
        assert_eq!(adventure.price_of_fetching(YARD), None, "it is here");
        adventure.area = AreaId::City(PlaceId::Qaresh);
        let price = adventure.price_of_fetching(YARD).unwrap();
        adventure.hero.gold = price - 1;
        assert!(!adventure.fetch_horse(YARD));
        adventure.hero.gold = price;
        assert!(adventure.fetch_horse(YARD));
        assert_eq!(adventure.hero.gold, 0);
        assert_eq!(adventure.horse(), Some((Breed::Cob, adventure.area, YARD)));
        assert!(!adventure.fetch_horse(YARD));
    }

    #[test]
    fn riding_is_clearly_faster_than_walking_and_woods_slow_it_down() {
        let mut last = 0.0;
        for breed in Breed::ALL {
            let mut adventure = rider(breed);
            assert_eq!(adventure.riding_speed(Ground::Road), None, "on foot");
            adventure.mount();
            let walk = adventure.hero.walk_speed();
            let road = adventure.riding_speed(Ground::Road).unwrap();
            let wood = adventure.riding_speed(Ground::Forest).unwrap();
            assert!(road > 1.6 * walk && wood > 1.25 * walk && wood < road);
            assert!(road > last, "{breed:?} is worth its price");
            last = road;
        }
    }

    #[test]
    fn a_horse_that_has_been_built_over_steps_aside() {
        let mut adventure = rider(Breed::Cob);
        let map = AreaMap::generate(1, adventure.area);
        let (_, _, wall) = BuildingId::all_in(PlaceId::Saltmere)[0];
        adventure.horse.as_mut().unwrap().position = tile_centre((wall.0 + 1, wall.1 + 1));
        adventure.free_horse(&map);
        let (x, y) = adventure.horse().unwrap().2;
        assert!(map.fits(x, y, TILE / 4.0));
        adventure.free_horse(&map);
        assert_eq!(adventure.horse().unwrap().2, (x, y));
    }

    #[test]
    fn saves_from_before_there_were_horses_load_and_broken_ones_do_not() {
        let adventure = rider(Breed::Cob);
        let mut old: serde_json::Value =
            serde_json::from_str(&to_json(&adventure).unwrap()).unwrap();
        assert!(
            old["adventure"]
                .as_object_mut()
                .unwrap()
                .remove("horse")
                .is_some()
        );
        assert_eq!(from_json(&old.to_string()).unwrap().horse(), None);

        let breakages: [fn(&mut Horse); 2] = [
            |horse| horse.area = AreaId::Cave(PlaceId::WolfDen),
            |horse| horse.position.0 = f32::INFINITY,
        ];
        for breakage in breakages {
            let mut adventure = rider(Breed::Cob);
            breakage(adventure.horse.as_mut().unwrap());
            assert!(!adventure.has_valid_horse());
        }
        let mut adventure = rider(Breed::Cob);
        adventure.horse.as_mut().unwrap().area = AreaId::Cave(PlaceId::WolfDen);
        let json = to_json(&adventure).unwrap();
        assert!(matches!(from_json(&json), Err(SaveError::Inconsistent(_))));
    }
}
