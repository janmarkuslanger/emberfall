//! Travelling by waylight: one step from anywhere to a city that the hero knows.

use crate::adventure::Adventure;
use crate::items::ItemId;
use crate::places::{PlaceId, PlaceKind};
use crate::world::{AreaId, Portal, refuge, settlement_area, tile_at};

impl Adventure {
    /// Whether the hero is allowed to travel by waylight.
    pub fn has_waylight_permit(&self) -> bool {
        self.journal
            .items()
            .any(|item| item == ItemId::WaylightPermit)
    }

    /// Whether the hero has ever been inside the walls of a city.
    pub fn has_entered(&self, city: PlaceId) -> bool {
        self.entered.contains(&city)
    }

    /// Every city that the hero can travel to by waylight from here.
    pub fn waylights(&self) -> Vec<PlaceId> {
        let cities = PlaceId::ALL.into_iter();
        cities
            .filter(|city| self.way_by_light(*city).is_some())
            .collect()
    }

    /// The way to a city by waylight. `None` without a permit, from a boat or a cell, and to a city that the
    /// hero is in or has never entered.
    pub fn way_by_light(&self, city: PlaceId) -> Option<Portal> {
        let is_possible = self.has_waylight_permit()
            && self.aboard().is_none()
            && self.prisoner_of().is_none()
            && self.has_entered(city)
            && self.area.place() != Some(city);
        let (to, (x, y)) = refuge(city);
        let arrival = tile_at(x, y);
        is_possible.then_some(Portal {
            tile: arrival,
            to,
            arrival,
        })
    }

    /// Remembers the city that the hero is in, if it is one.
    pub(crate) fn remember_city(&mut self) {
        if let AreaId::City(city) = self.area {
            self.entered.insert(city);
        }
    }

    /// Before version 9, nobody kept count of the cities that the hero had entered. Whoever had
    /// found one stood before its gate, so that has to do.
    pub(crate) fn recall_cities(&mut self) {
        let here = self.area.place();
        let known = PlaceId::ALL.into_iter().filter(|place| {
            place.info().kind == PlaceKind::City
                && (self.journal.is_discovered(*place) || here == Some(*place))
        });
        let known: Vec<_> = known.collect();
        self.entered.extend(known);
    }

    /// Whether everything that the hero has entered is a city.
    pub(crate) fn knows_only_cities(&self) -> bool {
        let mut entered = self.entered.iter();
        entered.all(|city| settlement_area(*city) == AreaId::City(*city))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Hero, Race};
    use crate::quest::{Deed, QuestId};
    use crate::save::{from_json, to_json};
    use crate::world::AreaMap;

    const QUESTS: [QuestId; 3] = [
        QuestId::TheOfficeOfWays,
        QuestId::BackForSupper,
        QuestId::PermitNumberOne,
    ];

    fn adventure() -> Adventure {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Mage);
        let mut adventure = Adventure::new(1, hero);
        adventure.hero.level = 9;
        adventure
    }

    /// Goes through the gate of a city and out again.
    fn visit(adventure: &mut Adventure, city: PlaceId) {
        let country = AreaMap::generate(1, AreaId::Outdoors);
        let gate = country.portals().iter();
        let gate = *gate.clone().find(|p| p.to == AreaId::City(city)).unwrap();
        adventure.walk_through(gate);
        adventure.walk_through(Portal {
            tile: gate.arrival,
            to: AreaId::Outdoors,
            arrival: gate.tile,
        });
    }

    fn finish(adventure: &mut Adventure, quest: QuestId) {
        assert!(adventure.accept(quest), "{quest:?}");
        while let Some((number, task)) = adventure.journal.open_tasks(quest).next() {
            assert!(!adventure.has_waylight_permit(), "{quest:?}");
            let reply = (!task.replies().is_empty()).then_some(0);
            adventure.complete(quest, number, reply);
        }
    }

    fn finish_all(adventure: &mut Adventure) {
        for quest in QUESTS {
            finish(adventure, quest);
        }
    }

    #[test]
    fn nobody_travels_by_waylight_before_the_last_of_the_three_quests_is_done() {
        let mut adventure = adventure();
        visit(&mut adventure, PlaceId::Saltmere);
        for quest in QUESTS {
            assert!(adventure.waylights().is_empty(), "before {quest:?}");
            finish(&mut adventure, quest);
        }
        assert_eq!(adventure.waylights(), [PlaceId::Saltmere]);
    }

    #[test]
    fn only_cities_that_the_hero_has_entered_can_be_reached() {
        let mut adventure = adventure();
        finish_all(&mut adventure);
        // To stand before the gate is not enough, and villages have no waylight.
        adventure.record(Deed::Discovered(PlaceId::Elarion));
        adventure.record(Deed::Discovered(PlaceId::Hearthvale));
        assert!(adventure.waylights().is_empty());

        visit(&mut adventure, PlaceId::Elarion);
        visit(&mut adventure, PlaceId::Aldermark);
        let known = [PlaceId::Aldermark, PlaceId::Elarion];
        assert_eq!(adventure.waylights(), known);
        assert!(adventure.way_by_light(PlaceId::Qaresh).is_none());

        let way = adventure.way_by_light(PlaceId::Elarion).unwrap();
        adventure.walk_through(way);
        assert_eq!(
            (adventure.area, adventure.position),
            refuge(PlaceId::Elarion)
        );
        assert_eq!(adventure.waylights(), [PlaceId::Aldermark]);
    }

    #[test]
    fn there_is_no_waylight_at_sea() {
        let mut adventure = adventure();
        finish_all(&mut adventure);
        visit(&mut adventure, PlaceId::Saltmere);
        assert!(adventure.board(PlaceId::SaltmereQuay));
        assert!(adventure.waylights().is_empty());
    }

    #[test]
    fn the_cities_a_hero_has_entered_are_saved_and_recalled_from_older_files() {
        let mut adventure = adventure();
        visit(&mut adventure, PlaceId::Frosthold);
        adventure.record(Deed::Discovered(PlaceId::Saltmere));
        adventure.record(Deed::Discovered(PlaceId::WolfDen));
        let text = to_json(&adventure).unwrap();
        let loaded = from_json(&text).unwrap();
        assert!(loaded.has_entered(PlaceId::Frosthold));
        assert!(!loaded.has_entered(PlaceId::Saltmere));

        let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
        file["version"] = 8.into();
        file["adventure"].as_object_mut().unwrap().remove("entered");
        file["adventure"]["area"] = serde_json::json!({ "City": "Aldermark" });
        let loaded = from_json(&file.to_string()).unwrap();
        for (place, is_known) in [
            (PlaceId::Aldermark, true),
            (PlaceId::Saltmere, true),
            (PlaceId::Frosthold, false),
            (PlaceId::WolfDen, false),
        ] {
            assert_eq!(loaded.has_entered(place), is_known, "{place:?}");
        }
    }
}
