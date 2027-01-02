//! Picking pockets and locks. What comes of being seen is a matter of the law.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::adventure::{Adventure, Spoil};
use crate::daytime::DAY_LENGTH;
use crate::law::Crime;
use crate::noise::Rng;
use crate::people::PersonId;
use crate::places::PlaceId;
use crate::quest::Spot;
use crate::skill::SkillId;
use crate::weapon::Tier;
use crate::world::PropKind;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Thefts {
    /// Whose pockets are empty for good.
    robbed: BTreeSet<PersonId>,
    /// Who keeps a hand on their purse until the next day.
    wary: BTreeSet<PersonId>,
    /// Places whose strongbox is empty.
    #[serde(default)]
    cracked: BTreeSet<PlaceId>,
}

/// Locked boxes, no more than one in each place.
pub const STRONGBOXES: [Spot; 13] = [
    Spot::Room(PlaceId::Hearthvale, PropKind::House, 0, (4, 6)),
    Spot::Room(PlaceId::Aldermark, PropKind::Shop, 0, (5, 7)),
    Spot::Room(PlaceId::Saltmere, PropKind::Warehouse, 0, (5, 7)),
    Spot::Room(PlaceId::Frosthold, PropKind::Tavern, 0, (7, 10)),
    Spot::Room(PlaceId::Elarion, PropKind::Tower, 0, (3, 6)),
    Spot::Room(PlaceId::Greywater, PropKind::Warehouse, 0, (5, 7)),
    Spot::Room(PlaceId::Qaresh, PropKind::GreatHall, 0, (8, 12)),
    Spot::Room(PlaceId::Ironmoor, PropKind::Barracks, 0, (7, 8)),
    Spot::Room(PlaceId::Highspire, PropKind::Temple, 0, (5, 10)),
    Spot::Room(PlaceId::Silverbough, PropKind::House, 0, (4, 6)),
    Spot::Room(PlaceId::Reedham, PropKind::House, 0, (4, 6)),
    Spot::Room(PlaceId::Windhollow, PropKind::House, 0, (4, 6)),
    Spot::Room(PlaceId::Cloudrest, PropKind::House, 0, (4, 6)),
];

/// Whether somebody can be stolen from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pocket {
    /// With the chance of success.
    Open(f32),
    Guarded,
    Empty,
}

impl Adventure {
    /// What the hero thinks of somebody's pocket, or `None` when they would not even look.
    pub fn pocket_of(&self, person: PersonId) -> Option<Pocket> {
        if !self.hero.knows(SkillId::Theft) || person.info().is_child {
            return None;
        }
        let asleep = if self.is_asleep(person) { 0.25 } else { 0.0 };
        // The same person can be met in several places.
        let person = person.identity();
        Some(if self.thefts.robbed.contains(&person) {
            Pocket::Empty
        } else if self.thefts.wary.contains(&person) {
            Pocket::Guarded
        } else {
            let nimble = 0.015 * (self.hero.attributes.speed - 10) as f32;
            Pocket::Open((0.4 + nimble).clamp(0.25, 0.85) + asleep)
        })
    }

    /// Whether somebody has nothing left in their pockets because of the hero.
    pub(crate) fn has_robbed(&self, person: PersonId) -> bool {
        self.thefts.robbed.contains(&person.identity())
    }

    /// Tries to steal. Returns what was taken, or `None` when nothing came of it. Whoever is awake
    /// then calls for the watch.
    pub fn steal(&mut self, person: PersonId, dice: &mut Rng) -> Option<Vec<Spoil>> {
        let Some(Pocket::Open(chance)) = self.pocket_of(person) else {
            return None;
        };
        if !dice.chance(chance) {
            self.thefts.wary.insert(person.identity());
            if !self.is_asleep(person) {
                self.commit(Crime::Pickpocketing, person.info().home);
            }
            return None;
        }
        Some(self.empty_pockets(person, dice))
    }

    /// Takes everything that somebody carries, for good.
    pub(crate) fn empty_pockets(&mut self, person: PersonId, dice: &mut Rng) -> Vec<Spoil> {
        self.thefts.robbed.insert(person.identity());
        let info = person.info();
        let wealth = if info.potions || !info.wares.is_empty() {
            2
        } else {
            1
        };
        let gold = dice.range(5.0, 18.0) as u32 + 2 * self.hero.level;
        let mut spoils = vec![Spoil::Gold(gold * wealth)];
        if dice.chance(0.12) {
            spoils.push(Spoil::Ore(1));
        } else if dice.chance(0.12) {
            spoils.push(Spoil::HealthPotions(1));
        }
        for spoil in &spoils {
            self.take(*spoil);
        }
        spoils
    }

    pub fn is_cracked(&self, place: PlaceId) -> bool {
        self.thefts.cracked.contains(&place)
    }

    /// Empties the strongbox of a place. Returns `None`, changing nothing, when the hero cannot
    /// pick locks or has been there before.
    pub fn crack(&mut self, place: PlaceId) -> Option<Vec<Spoil>> {
        let has_box = STRONGBOXES.iter().any(|spot| spot.place() == place);
        if !has_box || !self.hero.knows(SkillId::Lockpicking) || self.is_cracked(place) {
            return None;
        }
        self.thefts.cracked.insert(place);
        let weapon = self.hero.suitable_weapon(Tier::Fine, place as usize);
        let spoils = vec![
            Spoil::Gold(80 + 10 * self.hero.level),
            Spoil::Ore(2),
            Spoil::Weapon(weapon),
        ];
        for spoil in &spoils {
            self.take(*spoil);
        }
        Some(spoils)
    }

    /// Lets time go by. Overnight, people forget who stood too close to them, the watch forgets a
    /// part of what the hero owes, and a stubborn hero finds new strength.
    pub fn pass_time(&mut self, seconds: f32) {
        self.graveyard.age(seconds);
        self.clock += seconds;
        let days = (self.clock / DAY_LENGTH) as u32;
        self.record.pass(seconds, days);
        if days > 0 {
            self.clock %= DAY_LENGTH;
            self.thefts.wary.clear();
            self.hero.has_stood_firm = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daytime::HOUR;
    use crate::hero::{Class, Gender, Hero, Race};
    use crate::quest::{QuestId, Task};
    use crate::world::{AreaId, AreaMap};

    fn thief() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Archer);
        let mut adventure = Adventure::new(1, hero);
        adventure.hero.skills.insert(SkillId::Theft, 1);
        adventure
    }

    #[test]
    fn only_a_thief_can_steal_and_never_from_children() {
        let mut dice = Rng::new(1);
        let mut adventure = thief();
        let child = PersonId::ALL.into_iter().find(|p| p.info().is_child);
        assert_eq!(adventure.pocket_of(child.unwrap()), None);
        adventure.hero.skills.clear();
        let gold = adventure.hero.gold;
        for _ in 0..50 {
            assert_eq!(adventure.steal(PersonId::Maren, &mut dice), None);
        }
        assert_eq!(adventure.hero.gold, gold);
    }

    #[test]
    fn a_theft_pays_once_and_a_failed_one_can_be_tried_again_the_next_day() {
        let (mut successes, mut failures) = (0, 0);
        for seed in 0..60 {
            let mut dice = Rng::new(seed);
            let mut adventure = thief();
            let before = adventure.hero.clone();
            if adventure.steal(PersonId::Maren, &mut dice).is_some() {
                successes += 1;
                assert!(adventure.hero.gold > before.gold);
                adventure.pass_time(DAY_LENGTH);
                assert_eq!(adventure.pocket_of(PersonId::Maren), Some(Pocket::Empty));
                assert_eq!(adventure.steal(PersonId::Maren, &mut dice), None);
            } else {
                failures += 1;
                // Nothing is lost at once, but Maren has called for the watch.
                assert_eq!(adventure.hero, before);
                let owed: Vec<_> = adventure.bounties().collect();
                assert_eq!(owed, [(PlaceId::Aldermark, 25)]);
                assert_eq!(adventure.pocket_of(PersonId::Maren), Some(Pocket::Guarded));
                assert_eq!(adventure.steal(PersonId::Maren, &mut dice), None);
                adventure.pass_time(DAY_LENGTH);
                let pocket = adventure.pocket_of(PersonId::Maren);
                assert!(matches!(pocket, Some(Pocket::Open(_))));
            }
        }
        assert!(successes > 10 && failures > 10, "{successes} {failures}");
    }

    #[test]
    fn it_is_easier_to_steal_from_somebody_who_is_asleep() {
        let mut adventure = thief();
        let mut chance_at = |hour: f32| {
            adventure.clock = hour * HOUR;
            match adventure.pocket_of(PersonId::Maren) {
                Some(Pocket::Open(chance)) => chance,
                pocket => panic!("{pocket:?}"),
            }
        };
        assert!(chance_at(3.0) > chance_at(12.0) + 0.2);
    }

    #[test]
    fn nobody_calls_for_the_watch_in_their_sleep() {
        let mut dice = Rng::new(5);
        for _ in 0..50 {
            let mut adventure = thief();
            adventure.clock = 3.0 * HOUR;
            adventure.steal(PersonId::Maren, &mut dice);
            assert_eq!(adventure.bounties().count(), 0);
        }
    }

    #[test]
    fn whoever_is_met_elsewhere_has_the_same_pockets() {
        let mut adventure = thief();
        let mut dice = Rng::new(2);
        while adventure.pocket_of(PersonId::Hark) != Some(Pocket::Empty) {
            adventure.steal(PersonId::Hark, &mut dice);
            adventure.pass_time(DAY_LENGTH);
        }
        assert_eq!(
            adventure.pocket_of(PersonId::HarkAtFalls),
            Some(Pocket::Empty)
        );
    }

    #[test]
    fn a_strongbox_opens_once_and_only_for_those_who_can_pick_locks() {
        let mut adventure = thief();
        assert_eq!(adventure.crack(PlaceId::Reedham), None);
        adventure.hero.skills.insert(SkillId::Lockpicking, 1);
        assert_eq!(adventure.crack(PlaceId::WolfDen), None);
        let gold = adventure.hero.gold;
        assert!(adventure.crack(PlaceId::Reedham).is_some());
        assert!(adventure.hero.gold > gold);
        assert_eq!(adventure.crack(PlaceId::Reedham), None);
    }

    #[test]
    fn strongboxes_stand_free_and_apart_from_people_and_clues() {
        let mut places = BTreeSet::new();
        for spot in STRONGBOXES {
            assert!(places.insert(spot.place()), "{spot:?} is the second");
            let (area, tile) = (spot.area(), spot.tile());
            assert!(matches!(area, AreaId::Interior(_)), "{spot:?}");
            assert_eq!(AreaMap::generate(1, area).free_near(tile), tile, "{spot:?}");
            let tasks = QuestId::ALL
                .into_iter()
                .flat_map(|quest| quest.info().stages)
                .flat_map(|stage| stage.tasks)
                .filter_map(Task::goal)
                .map(|goal| (goal.area, goal.tile));
            let people = PersonId::ALL
                .into_iter()
                .map(|who| (who.area(), who.tile()));
            for (there, other) in tasks.chain(people) {
                let apart = (other.0 - tile.0).abs() + (other.1 - tile.1).abs();
                assert!(there != area || apart > 2, "{spot:?} {other:?}");
            }
        }
    }
}
