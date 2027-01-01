//! Picking pockets. It works or it does not, and nobody calls the watch.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::adventure::{Adventure, DAY_LENGTH, Spoil};
use crate::noise::Rng;
use crate::people::PersonId;
use crate::skill::SkillId;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Thefts {
    /// Whose pockets are empty for good.
    robbed: BTreeSet<PersonId>,
    /// Who keeps a hand on their purse until the next day.
    wary: BTreeSet<PersonId>,
}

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
        // The same person can be met in several places.
        let person = person.identity();
        Some(if self.thefts.robbed.contains(&person) {
            Pocket::Empty
        } else if self.thefts.wary.contains(&person) {
            Pocket::Guarded
        } else {
            let nimble = 0.015 * (self.hero.attributes.speed - 10) as f32;
            Pocket::Open((0.4 + nimble).clamp(0.25, 0.85))
        })
    }

    /// Tries to steal. Returns what was taken, or `None` when nothing came of it.
    pub fn steal(&mut self, person: PersonId, dice: &mut Rng) -> Option<Vec<Spoil>> {
        let Some(Pocket::Open(chance)) = self.pocket_of(person) else {
            return None;
        };
        if !dice.chance(chance) {
            self.thefts.wary.insert(person.identity());
            return None;
        }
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
        Some(spoils)
    }

    /// Lets time go by. Overnight, people forget who stood too close to them.
    pub fn pass_time(&mut self, seconds: f32) {
        self.clock += seconds;
        if self.clock >= DAY_LENGTH {
            self.clock %= DAY_LENGTH;
            self.thefts.wary.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Hero, Race};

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
                // There is no price for failing but the time.
                assert_eq!(adventure.hero, before);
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
}
