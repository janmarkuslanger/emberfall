use serde::{Deserialize, Serialize};

use crate::hero::{Attribute, BLESSING_POINTS, Hero};
use crate::people::{HEALTH_POTION_PRICE, MANA_POTION_PRICE, PersonId};
use crate::places::{PlaceId, Treasure};
use crate::quest::{Deed, Event, Journal, QuestId};
use crate::survey::Survey;
use crate::weapon::WeaponId;
use crate::world::{AreaId, Portal, nearest_village, outdoors_position, refuge, tile_centre};

/// Length of a full day in seconds of play.
pub const DAY_LENGTH: f32 = 600.0;

/// Everything about a playthrough that outlives the current scene. This is what gets saved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Adventure {
    pub seed: u64,
    pub hero: Hero,
    pub journal: Journal,
    /// The map the hero is on, and where on it.
    pub area: AreaId,
    pub position: (f32, f32),
    /// Seconds into the current day; 0 is midnight.
    pub clock: f32,
    /// The quest whose destination is shown while travelling.
    pub tracked: Option<QuestId>,
    /// What the map shows.
    #[serde(default)]
    pub survey: Survey,
}

/// What something the hero did changed about their quests.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub events: Vec<Event>,
    /// Levels gained by rewards.
    pub levels: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ware {
    HealthPotion,
    ManaPotion,
    Weapon(WeaponId),
}

impl Ware {
    pub fn price(self) -> u32 {
        match self {
            Self::HealthPotion => HEALTH_POTION_PRICE,
            Self::ManaPotion => MANA_POTION_PRICE,
            Self::Weapon(weapon) => weapon.stats().price,
        }
    }
}

impl Adventure {
    pub fn new(seed: u64, hero: Hero) -> Self {
        let (area, position) = refuge(PlaceId::Hearthvale);
        let mut survey = Survey::default();
        survey.uncover(PlaceId::Hearthvale.info().tile);
        Self {
            survey,
            seed,
            hero,
            journal: Journal::default(),
            area,
            position,
            clock: DAY_LENGTH * 0.35,
            tracked: None,
        }
    }

    pub fn accept(&mut self, quest: QuestId) -> bool {
        let accepted = self.journal.accept(quest, self.hero.level);
        if accepted {
            self.tracked = Some(quest);
            // What was done before counts as well.
            self.catch_up();
        }
        accepted
    }

    pub fn record(&mut self, deed: Deed) -> Progress {
        let events = self.journal.record(deed);
        self.settle(events)
    }

    /// Finishes a task that is done by talking, searching or fighting at a spot. `reply` is the
    /// number of the chosen answer.
    pub fn complete(&mut self, quest: QuestId, task: usize, reply: Option<usize>) -> Progress {
        let events = self.journal.complete(quest, task, reply);
        self.settle(events)
    }

    /// Moves quests on that are further than their saved state says.
    pub(crate) fn catch_up(&mut self) {
        let events = self.journal.advance();
        self.settle(events);
    }

    /// Pays for finished quests and moves the marker to another active one.
    fn settle(&mut self, events: Vec<Event>) -> Progress {
        let mut levels = 0;
        for event in &events {
            let Event::Finished(quest) = *event else {
                continue;
            };
            let Some(reward) = self.journal.ending(quest) else {
                continue;
            };
            self.hero.gold += reward.gold;
            if let Some(weapon) = reward.weapon {
                self.hero.receive_weapon(weapon);
            }
            levels += self.hero.gain_xp(reward.xp);
            if self.tracked == Some(quest) {
                self.tracked = self.journal.active().next();
            }
        }
        Progress { events, levels }
    }

    /// Takes the contents of a place's chest. Returns `None` when there is none or it is empty.
    pub fn open_chest(&mut self, place: PlaceId) -> Option<(Treasure, Progress)> {
        if self.journal.is_opened(place) {
            return None;
        }
        let treasure = place.treasure()?;
        self.hero.gold += treasure.gold;
        self.hero.health_potions += treasure.health_potions;
        self.hero.mana_potions += treasure.mana_potions;
        if treasure.heirloom {
            self.hero.receive_weapon(self.hero.class.heirloom());
        }
        Some((treasure, self.record(Deed::Opened(place))))
    }

    /// Takes the blessing of a shrine. Returns `None` when there is none left to take.
    pub fn pray(&mut self, place: PlaceId) -> Option<Attribute> {
        let attribute = place.blessing()?;
        if self.journal.is_opened(place) {
            return None;
        }
        self.record(Deed::Opened(place));
        self.hero.improve(attribute, BLESSING_POINTS);
        Some(attribute)
    }

    /// Takes a lesson. Returns false, changing nothing, without a trainer or enough gold.
    pub fn train(&mut self, trainer: PersonId) -> bool {
        let Some(attribute) = trainer.info().teaches else {
            return false;
        };
        let Some(rest) = self.hero.gold.checked_sub(self.hero.lesson_price()) else {
            return false;
        };
        self.hero.gold = rest;
        self.hero.lessons += 1;
        self.hero.improve(attribute, 1);
        true
    }

    /// Everything a person would sell to this hero right now.
    pub fn wares_of(&self, person: PersonId) -> Vec<Ware> {
        let info = person.info();
        let weapons = info.wares;
        if weapons.is_empty() && !info.potions {
            return vec![];
        }
        let weapons = weapons.iter().copied().filter(|weapon| {
            weapon.usable_by(self.hero.class) && !self.hero.weapons.contains(weapon)
        });
        [Ware::HealthPotion, Ware::ManaPotion]
            .into_iter()
            .chain(weapons.map(Ware::Weapon))
            .collect()
    }

    /// Returns false, changing nothing, when the hero cannot afford it.
    pub fn buy(&mut self, ware: Ware) -> bool {
        let Some(rest) = self.hero.gold.checked_sub(ware.price()) else {
            return false;
        };
        self.hero.gold = rest;
        match ware {
            Ware::HealthPotion => self.hero.health_potions += 1,
            Ware::ManaPotion => self.hero.mana_potions += 1,
            Ware::Weapon(weapon) => self.hero.receive_weapon(weapon),
        }
        true
    }

    /// Brings a fallen hero back to the nearest village for a tenth of their gold.
    pub fn revive(&mut self) {
        self.hero.gold -= self.hero.gold / 10;
        self.hero.health = self.hero.max_health();
        self.hero.mana = self.hero.max_mana();
        self.seek_refuge();
    }

    /// Moves the hero to the nearest settlement.
    pub fn seek_refuge(&mut self) {
        (self.area, self.position) = refuge(nearest_village(self.outdoors_position()));
    }

    pub fn walk_through(&mut self, portal: Portal) {
        self.area = portal.to;
        self.position = tile_centre(portal.arrival);
    }

    /// Where the hero is on the map of the outdoors, even inside a city or building.
    pub fn outdoors_position(&self) -> (f32, f32) {
        outdoors_position(self.area, self.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Race};

    fn adventure(class: Class) -> Adventure {
        Adventure::new(1, Hero::new("Test".into(), Gender::Male, Race::Elf, class))
    }

    #[test]
    fn a_chest_pays_once_and_holds_the_class_heirloom() {
        for class in Class::ALL {
            let mut adventure = adventure(class);
            assert!(adventure.open_chest(PlaceId::KingsBarrow).is_some());
            assert!(adventure.hero.weapons.contains(&class.heirloom()));
            let gold = adventure.hero.gold;
            assert!(adventure.open_chest(PlaceId::KingsBarrow).is_none());
            assert_eq!(adventure.hero.gold, gold);
        }
        assert!(
            adventure(Class::Mage)
                .open_chest(PlaceId::Hearthvale)
                .is_none()
        );
    }

    #[test]
    fn a_shrine_blesses_once_and_every_attribute_has_one() {
        for attribute in Attribute::ALL {
            let shrine = PlaceId::ALL
                .into_iter()
                .find(|place| place.blessing() == Some(attribute))
                .expect("a shrine for every attribute");
            let mut adventure = adventure(Class::Mage);
            let before = adventure.hero.attribute(attribute);
            assert_eq!(adventure.pray(shrine), Some(attribute));
            assert_eq!(adventure.pray(shrine), None);
            let gained = adventure.hero.attribute(attribute) - before;
            assert_eq!(gained, attribute.step() * BLESSING_POINTS);
        }
    }

    #[test]
    fn lessons_cost_more_each_time_and_every_attribute_has_a_trainer() {
        for attribute in Attribute::ALL {
            let trainer = PersonId::ALL
                .into_iter()
                .find(|person| person.info().teaches == Some(attribute))
                .expect("a trainer for every attribute");
            let mut adventure = adventure(Class::Mage);
            let (before, price) = (
                adventure.hero.attribute(attribute),
                adventure.hero.lesson_price(),
            );
            adventure.hero.gold = price;
            assert!(adventure.train(trainer));
            assert_eq!(adventure.hero.gold, 0);
            assert_eq!(
                adventure.hero.attribute(attribute),
                before + attribute.step()
            );
            assert!(adventure.hero.lesson_price() > price);
            assert!(!adventure.train(trainer));
        }
        assert!(!adventure(Class::Mage).train(PersonId::Maren));
    }

    #[test]
    fn buying_requires_the_full_price() {
        let mut adventure = adventure(Class::Archer);
        adventure.hero.gold = HEALTH_POTION_PRICE;
        assert!(adventure.buy(Ware::HealthPotion));
        assert_eq!(adventure.hero.gold, 0);
        assert!(!adventure.buy(Ware::HealthPotion));
        assert_eq!(adventure.hero.health_potions, 3);
    }

    #[test]
    fn traders_only_offer_usable_weapons_the_hero_lacks() {
        for class in Class::ALL {
            let adventure = adventure(class);
            for person in PersonId::ALL {
                for ware in adventure.wares_of(person) {
                    if let Ware::Weapon(weapon) = ware {
                        assert!(weapon.usable_by(class));
                        assert!(!adventure.hero.weapons.contains(&weapon));
                    }
                }
            }
            assert!(adventure.wares_of(PersonId::Maren).is_empty());
        }
    }

    #[test]
    fn falling_costs_a_tenth_and_returns_to_the_nearest_village() {
        let mut adventure = adventure(Class::Mage);
        adventure.hero.gold = 105;
        adventure.hero.health = 0.0;
        adventure.position = crate::world::tile_centre(PlaceId::WyrmsPeak.info().tile);
        adventure.revive();
        assert_eq!(adventure.hero.gold, 95);
        assert!(!adventure.hero.is_dead());
        assert_eq!(
            (adventure.area, adventure.position),
            refuge(PlaceId::Frosthold)
        );
    }

    #[test]
    fn the_marker_follows_the_active_quests() {
        let mut adventure = adventure(Class::Samurai);
        adventure.accept(QuestId::FrostBlooms);
        adventure.accept(QuestId::LetterToTheNorth);
        assert_eq!(adventure.tracked, Some(QuestId::LetterToTheNorth));
        assert!(
            !adventure
                .complete(QuestId::LetterToTheNorth, 0, None)
                .events
                .is_empty()
        );
        assert_eq!(adventure.tracked, Some(QuestId::FrostBlooms));
    }
}
