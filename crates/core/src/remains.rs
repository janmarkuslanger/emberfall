//! What is left of the fallen. Nothing of it comes to the hero by itself: they search the body and
//! take what they want.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::adventure::{Adventure, Spoil};
use crate::daytime::DAY_LENGTH;
use crate::foe::FoeKind;
use crate::hero::Hero;
use crate::noise::Rng;
use crate::people::PersonId;
use crate::quest::QuestId;
use crate::weapon::Tier;
use crate::world::AreaId;

/// Chance that the hide of a bear is still good for something.
const HIDE_CHANCE: f32 = 0.5;
/// Seconds until the wilds have taken back a body.
const DECAY: f32 = DAY_LENGTH;
/// Bodies that lie around at the same time. The oldest make room first.
const MOST: usize = 60;

/// What a beast leaves behind. Whoever buys weapons buys these as well.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Trophy {
    WolfPelt,
    SpiderSilk,
    VenomGland,
    ScorpionSting,
    BearClaw,
    TrollTusk,
    WyrmScale,
    OrcTusk,
}

impl Trophy {
    pub const ALL: [Self; 8] = [
        Self::WolfPelt,
        Self::SpiderSilk,
        Self::VenomGland,
        Self::ScorpionSting,
        Self::BearClaw,
        Self::TrollTusk,
        Self::WyrmScale,
        Self::OrcTusk,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::WolfPelt => "Wolf pelt",
            Self::SpiderSilk => "Roll of spider silk",
            Self::VenomGland => "Venom gland",
            Self::ScorpionSting => "Scorpion sting",
            Self::BearClaw => "Bear claw",
            Self::TrollTusk => "Troll tusk",
            Self::WyrmScale => "Wyrm scale",
            Self::OrcTusk => "Orc tusk",
        }
    }

    /// Some of them, such as "1 wolf pelt" or "3 wolf pelts".
    pub fn several(self, count: u32) -> String {
        let name = self.name().to_lowercase();
        match self {
            _ if count == 1 => format!("1 {name}"),
            Self::SpiderSilk => format!("{count} rolls of spider silk"),
            _ => format!("{count} {name}s"),
        }
    }

    /// What a trader pays for one.
    pub fn price(self) -> u32 {
        match self {
            Self::WolfPelt => 3,
            Self::SpiderSilk => 3,
            Self::VenomGland => 8,
            Self::ScorpionSting => 6,
            Self::BearClaw => 8,
            Self::TrollTusk => 60,
            Self::WyrmScale => 90,
            Self::OrcTusk => 7,
        }
    }

    /// What a foe leaves for certain, and what it may leave besides, with the chance of that.
    fn of(foe: FoeKind) -> &'static [(Self, f32)] {
        match foe {
            FoeKind::Wolf => &[(Self::WolfPelt, 1.0)],
            FoeKind::Spider => &[(Self::SpiderSilk, 1.0), (Self::VenomGland, 0.2)],
            FoeKind::Scorpion => &[(Self::ScorpionSting, 1.0), (Self::VenomGland, 0.2)],
            FoeKind::Bear => &[(Self::BearClaw, 1.0)],
            FoeKind::FrostTroll => &[(Self::TrollTusk, 1.0)],
            FoeKind::Dragon => &[(Self::WyrmScale, 1.0)],
            FoeKind::Orc | FoeKind::OrcArcher | FoeKind::OrcShaman => &[(Self::OrcTusk, 0.5)],
            FoeKind::OrcBerserker | FoeKind::Warlord => &[(Self::OrcTusk, 1.0)],
            _ => &[],
        }
    }
}

/// Somebody or something that has fallen, where it fell, and what is still on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Remains {
    pub id: u32,
    pub foe: FoeKind,
    /// Who it was, if the hero knew them.
    pub person: Option<PersonId>,
    pub area: AreaId,
    pub position: (f32, f32),
    pub spoils: Vec<Spoil>,
    /// Something written that leads to a quest, as long as that has not begun.
    pub letter: Option<QuestId>,
    /// Whether the hero has looked and left something behind.
    pub is_searched: bool,
    /// Seconds since the fall.
    age: f32,
}

impl Remains {
    pub fn name(&self) -> &'static str {
        match self.person {
            Some(person) => person.info().name,
            None => self.foe.stats().name,
        }
    }

    /// What nobody would forgive the wilds for taking.
    fn is_precious(&self) -> bool {
        !self.spoils.is_empty() && (self.foe.is_unique() || self.person.is_some())
    }
}

/// Every body that still lies around.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Graveyard {
    bodies: Vec<Remains>,
    buried: u32,
}

impl Graveyard {
    pub(crate) fn age(&mut self, seconds: f32) {
        self.bodies.retain_mut(|body| {
            body.age += seconds;
            body.age < DECAY || body.is_precious()
        });
    }

    fn add(&mut self, body: Remains) {
        if self.bodies.len() >= MOST {
            let oldest = self.bodies.iter().position(|body| !body.is_precious());
            self.bodies.remove(oldest.unwrap_or(0));
        }
        self.bodies.push(body);
    }

    fn get_mut(&mut self, id: u32) -> Option<&mut Remains> {
        self.bodies.iter_mut().find(|body| body.id == id)
    }

    /// Whether every body lies somewhere, which an edited save file cannot be trusted with.
    pub(crate) fn is_valid(&self) -> bool {
        self.bodies.iter().all(|body| {
            let (x, y) = body.position;
            body.area.is_valid() && x.is_finite() && y.is_finite()
        })
    }
}

impl Hero {
    /// What a trader pays for everything of a kind that the hero has collected.
    pub fn worth_of(&self, trophy: Trophy) -> u32 {
        self.trophies.get(&trophy).copied().unwrap_or(0) * trophy.price()
    }

    /// Returns false, changing nothing, without anything to sell.
    pub fn sell_trophies(&mut self, trophy: Trophy) -> bool {
        self.gold += self.worth_of(trophy);
        self.trophies.remove(&trophy).is_some()
    }
}

impl Adventure {
    /// What a fallen foe has on it. Foes of perilous lands carry better things.
    pub fn spoils_of(&self, foe: FoeKind, peril: f32, dice: &mut Rng) -> Vec<Spoil> {
        let stats = foe.stats();
        let more = self.hero.scavenged();
        let mut spoils = vec![];
        let gold = (stats.gold as f32 * more) as u32;
        if gold > 0 {
            spoils.push(Spoil::Gold(gold));
        }
        for (trophy, chance) in Trophy::of(foe) {
            // What is certain can only become more.
            let count = if *chance < 1.0 {
                dice.chance(chance * more) as u32
            } else {
                1 + dice.chance(more - 1.0) as u32
            };
            if count > 0 {
                spoils.push(Spoil::Trophies(*trophy, count));
            }
        }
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
        spoils
    }

    /// Leaves a fallen foe where it fell, with everything it carried. Returns its number.
    pub fn lay_down(
        &mut self,
        foe: FoeKind,
        person: Option<PersonId>,
        position: (f32, f32),
        peril: f32,
        dice: &mut Rng,
    ) -> u32 {
        let spoils = self.spoils_of(foe, peril, dice);
        let letter = self.letter_on(foe, position);
        let id = self.graveyard.buried;
        self.graveyard.buried = id.wrapping_add(1);
        self.graveyard.add(Remains {
            id,
            foe,
            person,
            area: self.area,
            position,
            spoils,
            letter,
            is_searched: false,
            age: 0.0,
        });
        id
    }

    /// The quest that begins with something this foe carries. Only one body has it at a time.
    fn letter_on(&self, foe: FoeKind, position: (f32, f32)) -> Option<QuestId> {
        QuestId::ALL.into_iter().find(|quest| {
            let find = quest.info().find;
            find.is_some_and(|find| find.is_carried_by(foe, self.area, position))
                && self.journal.is_available(*quest, self.hero.level)
                && self.remains().all(|body| body.letter != Some(*quest))
        })
    }

    pub fn remains(&self) -> impl Iterator<Item = &Remains> {
        self.graveyard.bodies.iter()
    }

    pub fn body(&self, id: u32) -> Option<&Remains> {
        self.remains().find(|body| body.id == id)
    }

    /// The quest that begins with what a body carries, unless it has begun already.
    pub fn letter_of(&self, body: &Remains) -> Option<QuestId> {
        let level = self.hero.level;
        body.letter
            .filter(|quest| self.journal.is_available(*quest, level))
    }

    /// Whether there is still something on a body.
    pub fn is_worth_searching(&self, body: &Remains) -> bool {
        !body.spoils.is_empty() || self.letter_of(body).is_some()
    }

    /// Remembers that the hero has looked at everything on a body.
    pub fn search(&mut self, id: u32) {
        if let Some(body) = self.graveyard.get_mut(id) {
            body.is_searched = true;
        }
    }

    /// Takes one thing from a body and leaves the rest. Returns `None` when it is not there.
    pub fn loot(&mut self, id: u32, number: usize) -> Option<Spoil> {
        let body = self.graveyard.get_mut(id)?;
        if number >= body.spoils.len() {
            return None;
        }
        let spoil = body.spoils.remove(number);
        self.take(spoil);
        Some(spoil)
    }

    /// Takes everything but what is written, which has to be read first.
    pub fn loot_all(&mut self, id: u32) -> Vec<Spoil> {
        let body = self.graveyard.get_mut(id);
        let spoils = body.map(|body| std::mem::take(&mut body.spoils));
        let spoils = spoils.unwrap_or_default();
        spoils.iter().for_each(|spoil| self.take(*spoil));
        spoils
    }
}

/// Trophies by kind, as the hero carries them.
pub type Trophies = BTreeMap<Trophy, u32>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Race};
    use crate::places::PlaceId;
    use crate::quest::{Find, Source};
    use crate::save::{from_json, to_json};
    use crate::weapon::WeaponId;
    use crate::world::{settlement_area, settlement_centre, tile_centre};

    fn adventure(class: Class) -> Adventure {
        Adventure::new(1, Hero::new("Test".into(), Gender::Male, Race::Elf, class))
    }

    fn slay(adventure: &mut Adventure, foe: FoeKind, dice: &mut Rng) -> u32 {
        adventure.lay_down(foe, None, (100.0, 200.0), 1.0, dice)
    }

    #[test]
    fn trophies_are_counted_the_way_people_say_it() {
        assert_eq!(Trophy::WolfPelt.several(1), "1 wolf pelt");
        assert_eq!(Trophy::WolfPelt.several(3), "3 wolf pelts");
        assert_eq!(Trophy::SpiderSilk.several(1), "1 roll of spider silk");
        assert_eq!(Trophy::SpiderSilk.several(2), "2 rolls of spider silk");
    }

    #[test]
    fn nothing_comes_to_the_hero_by_itself() {
        let mut dice = Rng::new(3);
        for foe in FoeKind::ALL {
            let mut adventure = adventure(Class::Archer);
            let before = adventure.hero.clone();
            for _ in 0..40 {
                slay(&mut adventure, foe, &mut dice);
            }
            assert_eq!(adventure.hero, before, "{foe:?}");
        }
    }

    #[test]
    fn there_is_something_on_everyone_and_every_beast() {
        let mut dice = Rng::new(9);
        // People from a town are only knocked out, and nobody searches their remains.
        for foe in FoeKind::ALL.into_iter().filter(|foe| !foe.is_townsfolk()) {
            let adventure = adventure(Class::Mage);
            for _ in 0..30 {
                assert!(!adventure.spoils_of(foe, 1.0, &mut dice).is_empty());
            }
        }
    }

    #[test]
    fn one_thing_can_be_taken_and_the_rest_left() {
        let mut adventure = adventure(Class::Swordsman);
        let mut dice = Rng::new(1);
        let id = slay(&mut adventure, FoeKind::BanditChief, &mut dice);
        let all = adventure.body(id).unwrap().spoils.clone();
        let ore = all.iter().position(|spoil| *spoil == Spoil::Ore(3));
        let (gold, had) = (adventure.hero.gold, adventure.hero.ore);
        assert_eq!(adventure.loot(id, ore.unwrap()), Some(Spoil::Ore(3)));
        assert_eq!((adventure.hero.gold, adventure.hero.ore), (gold, had + 3));
        let rest = &adventure.body(id).unwrap().spoils;
        assert_eq!(rest.len(), all.len() - 1);
        assert!(rest.contains(&Spoil::Gold(90)));
        assert_eq!(adventure.loot(id, 99), None);

        adventure.loot_all(id);
        assert_eq!(adventure.hero.gold, gold + 90);
        let body = adventure.body(id).unwrap();
        assert!(!adventure.is_worth_searching(body));
        assert!(adventure.loot_all(id).is_empty(), "it is only there once");
        assert_eq!(adventure.hero.gold, gold + 90);
    }

    #[test]
    fn beasts_carry_no_weapons_and_perilous_lands_better_ones() {
        let found = |foe, peril| {
            let mut dice = Rng::new(3);
            let mut weapons = vec![];
            for _ in 0..4000 {
                let spoils = adventure(Class::Swordsman).spoils_of(foe, peril, &mut dice);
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
            for _ in 0..60 {
                let id = slay(&mut adventure, foe, &mut dice);
                adventure.loot_all(id);
            }
            assert_eq!(adventure.hero.hides > 0, foe == FoeKind::Bear, "{foe:?}");
        }
    }

    #[test]
    fn trophies_can_be_sold_once() {
        let mut adventure = adventure(Class::Archer);
        let mut dice = Rng::new(5);
        for _ in 0..3 {
            let id = slay(&mut adventure, FoeKind::Wolf, &mut dice);
            adventure.loot_all(id);
        }
        let hero = &mut adventure.hero;
        let gold = hero.gold;
        assert_eq!(hero.worth_of(Trophy::WolfPelt), 9);
        assert!(hero.sell_trophies(Trophy::WolfPelt));
        assert_eq!(hero.gold, gold + 9);
        assert!(!hero.sell_trophies(Trophy::WolfPelt));
        assert!(!hero.sell_trophies(Trophy::WyrmScale));
        assert_eq!(hero.gold, gold + 9);
    }

    #[test]
    fn bodies_are_gone_after_a_day_unless_something_precious_is_on_them() {
        let mut adventure = adventure(Class::Mage);
        let mut dice = Rng::new(5);
        let wolf = slay(&mut adventure, FoeKind::Wolf, &mut dice);
        let wyrm = slay(&mut adventure, FoeKind::Dragon, &mut dice);
        adventure.pass_time(DECAY / 2.0);
        assert!(adventure.body(wolf).is_some());
        adventure.pass_time(DECAY / 2.0);
        assert!(adventure.body(wolf).is_none());
        // Even if the hero slays half the country before coming back for it.
        for _ in 0..3 * MOST {
            slay(&mut adventure, FoeKind::Spider, &mut dice);
        }
        assert_eq!(adventure.remains().count(), MOST);
        assert!(adventure.body(wyrm).is_some());
        adventure.loot_all(wyrm);
        adventure.pass_time(1.0);
        assert!(adventure.body(wyrm).is_none());
    }

    #[test]
    fn bodies_are_saved_with_what_is_left_on_them() {
        let mut adventure = adventure(Class::Mage);
        let mut dice = Rng::new(5);
        let id = slay(&mut adventure, FoeKind::BarrowKing, &mut dice);
        adventure.loot(id, 0);
        adventure.search(id);
        let loaded = from_json(&to_json(&adventure).unwrap()).unwrap();
        assert_eq!(loaded, adventure);

        // A file from before there were any.
        let text = to_json(&adventure).unwrap();
        let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
        let old = file["adventure"].as_object_mut().unwrap();
        assert!(old.remove("graveyard").is_some());
        let hero = file["adventure"]["hero"].as_object_mut().unwrap();
        assert!(hero.remove("trophies").is_some());
        let loaded = from_json(&file.to_string()).unwrap();
        assert_eq!(loaded.remains().count(), 0);
        assert!(loaded.hero.trophies.is_empty());
    }

    #[test]
    fn a_weapon_on_a_body_is_only_received_when_it_is_taken() {
        let mut adventure = adventure(Class::Swordsman);
        let mut dice = Rng::new(2);
        let (id, number, weapon) = loop {
            let id = slay(&mut adventure, FoeKind::Bandit, &mut dice);
            let spoils = adventure.body(id).unwrap().spoils.iter();
            let found = spoils.enumerate().find_map(|(i, spoil)| match spoil {
                Spoil::Weapon(weapon) => Some((i, *weapon)),
                _ => None,
            });
            if let Some((number, weapon)) = found {
                break (id, number, weapon);
            }
        };
        let has =
            |adventure: &Adventure, weapon: WeaponId| adventure.hero.weapons.contains(&weapon);
        assert!(!has(&adventure, weapon));
        adventure.loot(id, number);
        assert!(has(&adventure, weapon));
    }

    /// Every quest that begins with something a foe carries, with that foe and its home.
    fn carried() -> Vec<(QuestId, Find, FoeKind, PlaceId)> {
        let quests = QuestId::ALL.into_iter();
        quests
            .filter_map(|quest| {
                let find = quest.info().find?;
                match find.source {
                    Source::Carried(foe, place) => Some((quest, find, foe, place)),
                    Source::Lies(_) | Source::Wayside(..) => None,
                }
            })
            .collect()
    }

    #[test]
    fn a_letter_is_on_one_body_at_a_time_until_its_quest_has_begun() {
        assert!(!carried().is_empty());
        for (quest, find, foe, home) in carried() {
            let mut adventure = adventure(Class::Archer);
            let mut dice = Rng::new(7);
            adventure.hero.level = 99;
            for earlier in quest.info().requires {
                adventure.journal.skip(*earlier);
            }
            adventure.area = settlement_area(home);
            let at = tile_centre(settlement_centre(home));
            let mut fall = |adventure: &mut Adventure, foe, at| {
                let id = adventure.lay_down(foe, None, at, 1.0, &mut dice);
                let body = adventure.body(id).unwrap();
                (id, adventure.letter_of(body))
            };
            let far = (at.0 + 3000.0, at.1);
            assert_eq!(fall(&mut adventure, foe, far).1, None, "{quest:?}");
            let (body, letter) = fall(&mut adventure, foe, at);
            assert_eq!(letter, Some(quest));
            assert_eq!(fall(&mut adventure, foe, at).1, None, "{quest:?}");
            // Taking everything else leaves the letter, and the hero can still change their mind.
            adventure.loot_all(body);
            let there = adventure.body(body).unwrap();
            assert!(adventure.is_worth_searching(there));
            assert!(adventure.accept(quest));
            assert!(find.item.is_none_or(|item| {
                let mut items = adventure.journal.items();
                items.any(|other| other == item)
            }));
            let there = adventure.body(body).unwrap();
            assert!(!adventure.is_worth_searching(there));
            assert_eq!(fall(&mut adventure, foe, at).1, None, "{quest:?}");
        }
    }
}
