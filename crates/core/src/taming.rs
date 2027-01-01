//! Taming beasts with a rope. It works or it does not; the weaker the beast, the better.

use crate::adventure::Adventure;
use crate::foe::FoeKind;
use crate::hero::Hero;
use crate::noise::Rng;
use crate::skill::SkillId;

/// Chance with a beast in full health that the hero only just knows how to tame, what it gains
/// while the beast loses its strength, and what every further rank adds.
const CHANCE: f32 = 0.2;
const CHANCE_BY_WEAKNESS: f32 = 0.65;
const CHANCE_PER_RANK: f32 = 0.1;
const BEST_CHANCE: f32 = 0.95;

impl FoeKind {
    /// The rank in taming that it takes, or `None` for whoever does not follow anybody.
    pub fn wildness(self) -> Option<u32> {
        match self {
            Self::Wolf => Some(1),
            Self::Spider | Self::Scorpion => Some(2),
            Self::Bear => Some(3),
            _ => None,
        }
    }

    /// How hard it hits for the hero, as a share of what an armed companion does.
    pub fn mettle(self) -> f32 {
        match self {
            Self::Bear => 1.0,
            Self::Scorpion => 0.8,
            Self::Spider => 0.7,
            _ => 0.6,
        }
    }
}

impl Hero {
    /// Chance that a beast with a share of its health left follows the hero once the rope holds it.
    /// `None` when the hero does not know how to tame it.
    pub fn taming_chance(&self, beast: FoeKind, health: f32) -> Option<f32> {
        let beyond = self.rank(SkillId::Taming).checked_sub(beast.wildness()?)?;
        let weakness = 1.0 - health.clamp(0.0, 1.0);
        let chance = CHANCE + CHANCE_BY_WEAKNESS * weakness + CHANCE_PER_RANK * beyond as f32;
        Some(chance.min(BEST_CHANCE))
    }
}

impl Adventure {
    /// Tries to win over a beast that the rope holds. It then takes the place of the one before.
    pub fn tame(&mut self, beast: FoeKind, health: f32, dice: &mut Rng) -> bool {
        let chance = self.hero.taming_chance(beast, health);
        let follows = chance.is_some_and(|chance| dice.chance(chance));
        if follows {
            self.pet = Some(beast);
        }
        follows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Race};

    fn adventure(rank: u32) -> Adventure {
        let mut hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Archer);
        hero.skills.insert(SkillId::Taming, rank);
        Adventure::new(1, hero)
    }

    #[test]
    fn a_rope_is_of_no_use_to_whoever_has_not_learned_it() {
        let mut adventure = adventure(0);
        let mut dice = Rng::new(1);
        assert!((0..100).all(|_| !adventure.tame(FoeKind::Wolf, 0.1, &mut dice)));
        assert_eq!(adventure.pet, None);
    }

    #[test]
    fn taming_works_or_not_and_better_with_weak_beasts() {
        let successes = |health: f32| {
            let mut dice = Rng::new(7);
            let tries = (0..400).filter(|_| adventure(1).tame(FoeKind::Wolf, health, &mut dice));
            tries.count()
        };
        let (fresh, weak) = (successes(1.0), successes(0.1));
        assert!((40..130).contains(&fresh), "{fresh}");
        assert!((260..380).contains(&weak), "{weak}");
    }

    #[test]
    fn wilder_beasts_take_a_higher_rank_and_people_never_follow() {
        for foe in FoeKind::ALL {
            for rank in 0..=SkillId::Taming.max_rank() {
                let can = adventure(rank).hero.taming_chance(foe, 0.5).is_some();
                let wanted = foe.wildness().is_some_and(|wildness| rank >= wildness);
                assert_eq!(can, wanted, "{foe:?} {rank}");
            }
        }
    }

    #[test]
    fn the_next_beast_takes_the_place_of_the_last() {
        let mut adventure = adventure(3);
        let mut dice = Rng::new(3);
        for beast in [FoeKind::Wolf, FoeKind::Bear] {
            while !adventure.tame(beast, 0.0, &mut dice) {}
            assert_eq!(adventure.pet, Some(beast));
        }
    }
}
