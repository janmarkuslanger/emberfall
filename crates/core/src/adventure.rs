use serde::{Deserialize, Serialize};

use crate::foe::FoeKind;
use crate::hero::{Attribute, BLESSING_POINTS, Hero};
use crate::noise::Rng;
use crate::people::{HEALTH_POTION_PRICE, MANA_POTION_PRICE, PersonId};
use crate::places::PlaceId;
use crate::quest::{Deed, Event, Journal, QuestId};
use crate::skill::SkillId;
use crate::survey::Survey;
use crate::theft::Thefts;
use crate::weapon::{Tier, WeaponId};
use crate::world::{AreaId, Portal, nearest_village, outdoors_position, refuge, tile_centre};

/// Length of a full day in seconds of play.
pub const DAY_LENGTH: f32 = 600.0;

/// Chance that the hide of a bear is still good for something.
const HIDE_CHANCE: f32 = 0.5;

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
    #[serde(default)]
    pub(crate) thefts: Thefts,
    /// The beast that follows the hero.
    #[serde(default)]
    pub pet: Option<FoeKind>,
}

/// What the hero takes from a chest or a fallen foe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spoil {
    Gold(u32),
    HealthPotions(u32),
    ManaPotions(u32),
    Ore(u32),
    /// Bear hides.
    Hides(u32),
    Weapon(WeaponId),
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
        survey.uncover(PlaceId::Hearthvale.info().tile, 0);
        Self {
            survey,
            seed,
            hero,
            journal: Journal::default(),
            area,
            position,
            clock: DAY_LENGTH * 0.35,
            tracked: None,
            thefts: Thefts::default(),
            pet: None,
        }
    }

    /// Goes on as if the first quest, which introduces the game, were done.
    pub fn skip_prologue(&mut self) {
        self.journal.skip(QuestId::TheNightItFlewOver);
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
            self.hero.gold += reward.gold + self.hero.bonus_on(reward.gold);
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

    pub(crate) fn take(&mut self, spoil: Spoil) {
        let hero = &mut self.hero;
        match spoil {
            Spoil::Gold(gold) => hero.gold += gold,
            Spoil::HealthPotions(count) => hero.health_potions += count,
            Spoil::ManaPotions(count) => hero.mana_potions += count,
            Spoil::Ore(ore) => hero.ore += ore,
            Spoil::Hides(hides) => hero.hides += hides,
            Spoil::Weapon(weapon) => hero.receive_weapon(weapon),
        }
    }

    /// Searches a fallen foe and returns what it had besides gold. Foes of perilous lands carry
    /// better things.
    pub fn plunder(&mut self, foe: FoeKind, peril: f32, dice: &mut Rng) -> Vec<Spoil> {
        let stats = foe.stats();
        let more = self.hero.scavenged();
        self.take(Spoil::Gold((stats.gold as f32 * more) as u32));
        let mut spoils = vec![];
        if dice.chance(0.09 * more) {
            spoils.push(if dice.chance(0.6) {
                Spoil::HealthPotions(1)
            } else {
                Spoil::ManaPotions(1)
            });
        }
        if foe.is_unique() {
            spoils.push(Spoil::Ore(3));
        } else if dice.chance(0.07 * peril * more) {
            spoils.push(Spoil::Ore(1));
        }
        if foe == FoeKind::Bear && dice.chance(HIDE_CHANCE * more) {
            spoils.push(Spoil::Hides(1));
        }
        // Beasts carry no weapons, and no purse either.
        if stats.gold > 0 && dice.chance(0.05 * more) {
            let tier = if dice.chance(0.5 * (peril - 1.0)) {
                Tier::Fine
            } else {
                Tier::Common
            };
            let pick = dice.range(0.0, 100.0) as usize;
            spoils.push(Spoil::Weapon(self.hero.suitable_weapon(tier, pick)));
        }
        for spoil in &spoils {
            self.take(*spoil);
        }
        spoils
    }

    /// Takes the contents of a place's chest. Returns `None` when there is none or it is empty.
    pub fn open_chest(&mut self, place: PlaceId) -> Option<(Vec<Spoil>, Progress)> {
        if self.journal.is_opened(place) {
            return None;
        }
        let treasure = place.treasure()?;
        let heirloom = treasure.heirloom.then(|| self.hero.class.heirloom());
        let found = treasure
            .weapon
            .map(|tier| self.hero.suitable_weapon(tier, place as usize));
        let mut spoils = vec![
            Spoil::Gold(treasure.gold),
            Spoil::HealthPotions(treasure.health_potions),
            Spoil::ManaPotions(treasure.mana_potions),
            Spoil::Ore(treasure.ore),
        ];
        spoils.retain(|spoil| !matches!(spoil, Spoil::HealthPotions(0) | Spoil::ManaPotions(0)));
        spoils.extend(heirloom.into_iter().chain(found).map(Spoil::Weapon));
        for spoil in &spoils {
            self.take(*spoil);
        }
        Some((spoils, self.record(Deed::Opened(place))))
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

    /// What a ware costs this hero.
    pub fn price_of(&self, ware: Ware) -> u32 {
        self.hero.haggled(ware.price())
    }

    /// Uncovers the map around a tile.
    pub fn look_around(&mut self, tile: (i32, i32)) {
        let farther = self.hero.rank(SkillId::Pathfinding) as i32;
        if !self.survey.covers(tile, farther) {
            self.survey.uncover(tile, farther);
        }
    }

    /// Returns false, changing nothing, when the hero cannot afford it.
    pub fn buy(&mut self, ware: Ware) -> bool {
        let Some(rest) = self.hero.gold.checked_sub(self.price_of(ware)) else {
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
        assert_eq!(adventure.hero.health_potions, 2);
    }

    #[test]
    fn the_worst_places_hold_a_legendary_weapon_for_everyone() {
        for class in Class::ALL {
            let mut adventure = adventure(class);
            let (spoils, _) = adventure.open_chest(PlaceId::BlueDepths).unwrap();
            let weapon = spoils.iter().find_map(|spoil| match spoil {
                Spoil::Weapon(weapon) => Some(*weapon),
                _ => None,
            });
            let weapon = weapon.expect("a weapon");
            assert_eq!(weapon.stats().tier, Tier::Legendary);
            assert!(class.favours(weapon.stats().kind));
            assert!(adventure.hero.weapons.contains(&weapon));
            assert!(adventure.hero.ore > 0);
        }
    }

    #[test]
    fn beasts_carry_no_weapons_and_perilous_lands_better_ones() {
        let found = |foe, peril| {
            let mut dice = Rng::new(3);
            let mut weapons = vec![];
            for _ in 0..4000 {
                let spoils = adventure(Class::Swordsman).plunder(foe, peril, &mut dice);
                weapons.extend(spoils.into_iter().filter_map(|spoil| match spoil {
                    Spoil::Weapon(weapon) => Some(weapon.stats().tier),
                    _ => None,
                }));
            }
            weapons
        };
        assert!(found(FoeKind::Wolf, 1.8).is_empty());
        let near = found(FoeKind::Bandit, 1.0);
        assert!(!near.is_empty() && near.iter().all(|tier| *tier == Tier::Common));
        assert!(found(FoeKind::Bandit, 1.8).contains(&Tier::Fine));
    }

    #[test]
    fn only_bears_leave_hides() {
        let mut dice = Rng::new(5);
        for foe in FoeKind::ALL {
            let mut adventure = adventure(Class::Archer);
            (0..60).for_each(|_| drop(adventure.plunder(foe, 1.0, &mut dice)));
            assert_eq!(adventure.hero.hides > 0, foe == FoeKind::Bear, "{foe:?}");
        }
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
        adventure.skip_prologue();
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
