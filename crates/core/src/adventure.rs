use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::boat::Fleet;
use crate::daytime::DAY_LENGTH;
use crate::foe::FoeKind;
use crate::hero::{Attribute, BLESSING_POINTS, Hero};
use crate::horse::Horse;
use crate::law::Record;
use crate::nook::Nooks;
use crate::people::{HEALTH_POTION_PRICE, MANA_POTION_PRICE, PersonId, small_talk};
use crate::places::PlaceId;
use crate::quest::{Deed, Event, Journal, QuestId, Source};
use crate::remains::{Graveyard, Trophy};
use crate::skill::SkillId;
use crate::survey::Survey;
use crate::theft::Thefts;
use crate::weapon::WeaponId;
use crate::world::{
    AreaId, Portal, distance, nearest_village, outdoors_position, refuge, tile_at, tile_centre,
};

/// How many tiles away people still hear of something.
const NEWS_TRAVELS: f32 = 700.0;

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
    /// The fallen that still lie around.
    #[serde(default)]
    pub(crate) graveyard: Graveyard,
    #[serde(default)]
    pub(crate) fleet: Fleet,
    /// The cities that the hero has been inside of.
    #[serde(default)]
    pub(crate) entered: BTreeSet<PlaceId>,
    /// What the hero has done and was seen doing.
    #[serde(default)]
    pub(crate) record: Record,
    #[serde(default)]
    pub(crate) nooks: Nooks,
    #[serde(default)]
    pub(crate) horse: Option<Horse>,
}

/// What the hero takes from a chest or a fallen foe.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Spoil {
    Gold(u32),
    HealthPotions(u32),
    ManaPotions(u32),
    Ore(u32),
    /// Bear hides.
    Hides(u32),
    Trophies(Trophy, u32),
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
            graveyard: Graveyard::default(),
            fleet: Fleet::default(),
            entered: BTreeSet::new(),
            record: Record::default(),
            nooks: Nooks::default(),
            horse: None,
        }
    }

    /// Whether the orcs are still sending boats over. The hero meets them on the mainland until
    /// nobody over there gives orders any more.
    pub fn is_at_war(&self) -> bool {
        self.journal.is_done(QuestId::TheNightItFlewOver)
            && !self.journal.is_done(QuestId::TheOarbreaker)
    }

    /// How many times stronger than usual raiders are. Whoever has made a name for themselves is not
    /// sent the youngest.
    pub fn raid_peril(&self) -> f32 {
        1.0 + 0.05 * (self.hero.level - 1) as f32
    }

    /// Who comes up the beach when a raid finds the hero. `roll` is between 0 and 1.
    pub fn raiders(&self, roll: f32) -> &'static [FoeKind] {
        use FoeKind::{Orc, OrcArcher, OrcBerserker, OrcShaman};
        const BANDS: [[&[FoeKind]; 2]; 5] = [
            [&[Orc], &[OrcArcher]],
            [&[Orc, Orc], &[Orc, OrcArcher]],
            [&[Orc, Orc, OrcArcher], &[Orc, Orc, OrcShaman]],
            [
                &[Orc, Orc, OrcBerserker, OrcArcher],
                &[Orc, OrcBerserker, OrcArcher, OrcShaman],
            ],
            [
                &[Orc, OrcBerserker, OrcBerserker, OrcArcher, OrcShaman],
                &[Orc, Orc, Orc, OrcBerserker, OrcBerserker],
            ],
        ];
        let band = match self.hero.level {
            ..4 => 0,
            4..8 => 1,
            8..13 => 2,
            13..19 => 3,
            _ => 4,
        };
        BANDS[band][usize::from(roll >= 0.5)]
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
        self.hero.take_standing(&self.journal);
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
            Spoil::Trophies(trophy, count) => *hero.trophies.entry(trophy).or_default() += count,
            Spoil::Weapon(weapon) => hero.receive_weapon(weapon),
        }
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

    /// What somebody without a name has to say. `pick` chooses among it. Some have heard of what
    /// lies around in the country and begins a quest.
    pub fn hearsay(&self, pick: usize) -> String {
        let rumour = pick.is_multiple_of(3).then(|| self.rumour()).flatten();
        rumour.unwrap_or_else(|| small_talk(self.area, pick, self.daytime()).into())
    }

    pub(crate) fn rumour(&self) -> Option<String> {
        let (x, y) = self.outdoors_position();
        let away = |place: PlaceId| distance(place.info().tile, tile_at(x, y));
        let finds = self.journal.finds(self.hero.level).map(|(_, find)| find);
        let nearest = finds
            .filter(|find| away(find.place()) < NEWS_TRAVELS)
            .min_by(|a, b| away(a.place()).total_cmp(&away(b.place())))?;
        Some(match nearest.source {
            Source::Lies(spot) => format!(
                "Have you been to {}? Something is lying around there. I did not go any closer.",
                spot.place().info().name
            ),
            Source::Wayside(from, to, _) => format!(
                "Somebody set out from {} for {} and never got there. Nobody has gone to look.",
                from.info().name,
                to.info().name
            ),
            Source::Carried(_, place) => format!(
                "If you have to fight at {}, take a good look at whatever falls there.",
                place.info().name
            ),
        })
    }

    /// Moves the hero to the nearest settlement.
    pub fn seek_refuge(&mut self) {
        self.dismount();
        self.beach();
        self.leave_cell();
        (self.area, self.position) = refuge(nearest_village(self.outdoors_position()));
        self.remember_city();
    }

    /// Goes to another area, on horseback if the hero sits on one and it has room for it.
    pub fn walk_through(&mut self, portal: Portal) {
        if !portal.to.has_room_for_horses() {
            self.dismount();
        }
        self.area = portal.to;
        self.position = tile_centre(portal.arrival);
        self.remember_city();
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
    use crate::weapon::Tier;

    fn adventure(class: Class) -> Adventure {
        Adventure::new(1, Hero::new("Test".into(), Gender::Male, Race::Elf, class))
    }

    #[test]
    fn raids_begin_with_the_first_night_and_end_with_the_warlord() {
        let mut adventure = adventure(Class::Archer);
        assert!(!adventure.is_at_war());
        adventure.skip_prologue();
        assert!(adventure.is_at_war());
        adventure.journal.skip(QuestId::TheBlackWyrm);
        assert!(adventure.is_at_war());
        adventure.journal.skip(QuestId::TheOarbreaker);
        assert!(!adventure.is_at_war());
    }

    #[test]
    fn raids_grow_with_the_hero() {
        let mut adventure = adventure(Class::Archer);
        for roll in [0.0, 0.99] {
            let mut before = 0.0;
            for level in [1, 4, 8, 13, 19, 40] {
                adventure.hero.level = level;
                let raiders = adventure.raiders(roll);
                assert!(raiders.iter().all(|foe| !foe.is_unique()));
                let strength: f32 = raiders.iter().map(|foe| foe.stats().health).sum();
                assert!(strength >= before, "level {level}");
                before = strength;
            }
        }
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

    #[test]
    fn strangers_have_heard_of_what_lies_around_nearby() {
        let mut adventure = adventure(Class::Mage);
        adventure.area = AreaId::City(PlaceId::Highspire);
        // Nothing for somebody without experience.
        assert_eq!(
            adventure.hearsay(0),
            small_talk(adventure.area, 0, adventure.daytime())
        );
        adventure.hero.level = 30;
        let rumour = adventure.hearsay(0);
        assert_ne!(rumour, small_talk(adventure.area, 0, adventure.daytime()));
        assert_eq!(
            adventure.hearsay(1),
            small_talk(adventure.area, 1, adventure.daytime())
        );
        // Once found, it is no longer news.
        let finds: Vec<_> = adventure
            .journal
            .finds(30)
            .map(|(quest, _)| quest)
            .collect();
        for quest in finds {
            assert!(adventure.accept(quest));
        }
        assert_eq!(
            adventure.hearsay(0),
            small_talk(adventure.area, 0, adventure.daytime())
        );
    }
}
