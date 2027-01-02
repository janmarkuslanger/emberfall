//! Boats: where they lie, and the hero at sea.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::adventure::Adventure;
use crate::places::PlaceId;
use crate::world::{AreaId, AreaMap, HARBOURS, Harbour, TILE, distance, tile_at, tile_centre};

/// How close to a harbour the hero has to come for its boat to be back, and how far away it has to
/// lie for somebody to have fetched it, in tiles.
const IN_HARBOUR: f32 = 16.0;
const STRAYED: f32 = 60.0;

/// Every harbour has one boat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Fleet {
    /// Where the hero has left boats that are not in their harbours.
    left: BTreeMap<PlaceId, (f32, f32)>,
    /// The harbour of the boat that the hero sits in.
    aboard: Option<PlaceId>,
}

impl Fleet {
    pub(crate) fn is_valid(&self) -> bool {
        let mut harbours = self.left.keys().chain(&self.aboard);
        let mut places = self.left.values();
        harbours.all(|place| Harbour::of(*place).is_some())
            && places.all(|(x, y)| x.is_finite() && y.is_finite())
    }
}

impl Adventure {
    /// Every boat with its harbour and where it is right now.
    pub fn boats(&self) -> impl Iterator<Item = (PlaceId, (f32, f32))> {
        HARBOURS.iter().map(|harbour| {
            let moored = || tile_centre(harbour.mooring());
            let left = self.fleet.left.get(&harbour.place).copied();
            let position = if self.fleet.aboard == Some(harbour.place) {
                self.position
            } else {
                left.unwrap_or_else(moored)
            };
            (harbour.place, position)
        })
    }

    /// The harbour of the boat that the hero sits in.
    pub fn aboard(&self) -> Option<PlaceId> {
        self.fleet.aboard
    }

    /// Gets into a boat. Returns false, changing nothing, where there is none.
    pub fn board(&mut self, harbour: PlaceId) -> bool {
        let Some((_, position)) = self.boats().find(|(place, _)| *place == harbour) else {
            return false;
        };
        if self.area != AreaId::Outdoors || self.fleet.aboard.is_some() {
            return false;
        }
        self.fleet.aboard = Some(harbour);
        self.position = position;
        true
    }

    /// Leaves the boat for the land beside it, where it stays. Returns false, changing nothing,
    /// where there is no land.
    pub fn go_ashore(&mut self, map: &AreaMap) -> bool {
        let Some(shore) = map.shore_near(self.position) else {
            return false;
        };
        let Some(harbour) = self.fleet.aboard.take() else {
            return false;
        };
        self.fleet.left.insert(harbour, self.position);
        self.position = shore;
        true
    }

    /// Whoever keeps a harbour rows its boat back, if the hero has come home without it.
    pub fn fetch_boats(&mut self) {
        if self.area != AreaId::Outdoors || self.fleet.left.is_empty() {
            return;
        }
        let (aboard, hero) = (self.fleet.aboard, tile_at(self.position.0, self.position.1));
        self.fleet.left.retain(|harbour, (x, y)| {
            let home = harbour.info().tile;
            let is_missed = aboard != Some(*harbour)
                && distance(home, hero) < IN_HARBOUR
                && distance(home, tile_at(*x, *y)) > STRAYED;
            !is_missed
        });
    }

    /// Every boat is back in its harbour, and nobody sits in any of them.
    pub(crate) fn beach(&mut self) {
        self.fleet = Fleet::default();
    }
}

/// How fast a boat is, in world units a second.
pub const BOAT_SPEED: f32 = 11.0 * TILE;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Hero, Race};
    use crate::save::{from_json, to_json};

    fn adventure() -> Adventure {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Archer);
        Adventure::new(1, hero)
    }

    #[test]
    fn a_boat_stays_where_the_hero_leaves_it_and_survives_a_save() {
        let map = AreaMap::generate(1, AreaId::Outdoors);
        let mut adventure = adventure();
        let quay = PlaceId::SaltmereQuay;
        let moored = tile_centre(Harbour::of(quay).unwrap().mooring());
        assert!(!adventure.go_ashore(&map), "not in a boat");
        assert!(!adventure.board(PlaceId::Hearthvale), "not a harbour");
        assert!(adventure.board(quay));
        assert!(!adventure.board(quay), "already in it");
        assert_eq!(
            (adventure.aboard(), adventure.position),
            (Some(quay), moored)
        );

        let out = (moored.0 + 20.0 * TILE, moored.1);
        adventure.position = out;
        assert!(!adventure.go_ashore(&map), "nothing but water around");
        let json = to_json(&adventure).unwrap();
        adventure = from_json(&json).unwrap();
        assert_eq!(adventure.aboard(), Some(quay));
        assert!(adventure.boats().any(|boat| boat == (quay, out)));

        adventure.position = moored;
        assert!(adventure.go_ashore(&map));
        assert_eq!(adventure.aboard(), None);
        let (x, y) = adventure.position;
        assert!(map.fits(x, y, 4.0));
        assert!(adventure.boats().any(|boat| boat == (quay, moored)));
    }

    #[test]
    fn a_lost_boat_is_back_when_the_hero_returns_to_its_harbour() {
        let mut adventure = adventure();
        let quay = PlaceId::SaltmereQuay;
        let harbour = Harbour::of(quay).unwrap();
        let moored = tile_centre(harbour.mooring());
        let far = (moored.0, moored.1 + 90.0 * TILE);
        adventure.fleet.left.insert(quay, far);
        adventure.fetch_boats();
        assert!(adventure.boats().any(|boat| boat == (quay, far)));
        (adventure.area, adventure.position) = (AreaId::Outdoors, tile_centre(quay.info().tile));
        adventure.fetch_boats();
        assert!(adventure.boats().any(|boat| boat == (quay, moored)));
    }

    #[test]
    fn whoever_falls_at_sea_wakes_up_on_land() {
        let mut adventure = adventure();
        assert!(adventure.board(PlaceId::GullsLanding));
        adventure.revive();
        assert_eq!(adventure.aboard(), None);
        assert_ne!(adventure.area, AreaId::Outdoors);
    }
}
