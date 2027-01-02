//! Attributes grow with use: whoever walks gets faster, whoever lands blows gets stronger.

use serde::{Deserialize, Serialize};

use crate::hero::{Attribute, Hero};
use crate::skill::SkillId;
use crate::weapon::WeaponKind;

/// How much harder each step is than the one before, as a share of the first.
const RESISTANCE: f32 = 0.5;

/// How far the hero has come with one attribute.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Practice {
    /// Effort since the last step.
    effort: f32,
    /// Steps gained by practice. Lessons and blessings do not count.
    steps: u32,
}

impl Attribute {
    /// What makes it grow.
    pub fn exercise(self) -> &'static str {
        match self {
            Self::Health => "being wounded",
            Self::Mana => "spells that hit",
            Self::Strength => "blows and arrows",
            Self::Speed => "walking",
            Self::Spirit => "mana returning",
        }
    }

    /// Effort for the first step: damage suffered, mana spent, seconds of fighting, distance
    /// covered, mana recovered.
    fn first_step(self) -> f32 {
        match self {
            Self::Health => 120.0,
            Self::Mana => 120.0,
            Self::Strength => 7.5,
            Self::Speed => 25_000.0,
            Self::Spirit => 300.0,
        }
    }
}

impl Hero {
    fn needed(&self, attribute: Attribute) -> f32 {
        let steps = self.practice[attribute as usize].steps;
        attribute.first_step() * (1.0 + RESISTANCE * steps as f32)
    }

    /// How close an attribute is to its next step, from 0 to 1.
    pub fn practised(&self, attribute: Attribute) -> f32 {
        self.practice[attribute as usize].effort / self.needed(attribute)
    }

    fn practise(&mut self, attribute: Attribute, effort: f32) {
        self.practice[attribute as usize].effort += effort * self.discipline();
        while self.practised(attribute) >= 1.0 {
            let needed = self.needed(attribute);
            let practice = &mut self.practice[attribute as usize];
            practice.effort -= needed;
            practice.steps += 1;
            self.improve(attribute, 1);
            self.grown.push(attribute);
        }
    }

    /// Attributes that have grown since the last call.
    pub fn take_growth(&mut self) -> Vec<Attribute> {
        std::mem::take(&mut self.grown)
    }

    pub fn walked(&mut self, distance: f32) {
        self.practise(Attribute::Speed, distance);
    }

    /// A blow, arrow or spell of the equipped weapon has hit a foe.
    pub fn landed_hit(&mut self) {
        let weapon = self.weapon();
        match weapon.kind {
            WeaponKind::Magic(_) => self.practise(Attribute::Mana, weapon.mana),
            // Two blades strike twice in the same time.
            WeaponKind::TwinBlades => self.practise(Attribute::Strength, weapon.interval / 2.0),
            _ => self.practise(Attribute::Strength, weapon.interval),
        }
    }

    /// Takes damage and returns how much of it got through.
    pub fn suffer(&mut self, damage: f32) -> f32 {
        let damage = damage * self.exposure() * self.unsheltered();
        self.health -= damage;
        if self.is_dead() && self.knows(SkillId::Stubbornness) && !self.has_stood_firm {
            self.has_stood_firm = true;
            self.health = 1.0;
        }
        if !self.is_dead() {
            self.practise(Attribute::Health, damage);
        }
        damage
    }

    /// Forgets everything that has not become a step yet.
    pub(crate) fn get_rusty(&mut self) {
        for practice in &mut self.practice {
            practice.effort = 0.0;
        }
    }

    pub(crate) fn recovered(&mut self, mana: f32) {
        self.practise(Attribute::Spirit, mana);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Race};

    fn hero(class: Class) -> Hero {
        Hero::new("Test".into(), Gender::Male, Race::Human, class)
    }

    /// How often something has to be done until an attribute has grown a number of times.
    fn effort(hero: &mut Hero, steps: usize, mut act: impl FnMut(&mut Hero)) -> usize {
        let mut grown = 0;
        for count in 1..1_000_000 {
            act(hero);
            grown += hero.take_growth().len();
            if grown >= steps {
                return count;
            }
        }
        panic!("nothing grows");
    }

    #[test]
    fn what_is_used_grows_and_nothing_else() {
        let mut walker = hero(Class::Archer);
        let before = walker.attributes;
        effort(&mut walker, 1, |hero| hero.walked(100.0));
        assert_eq!(walker.attributes.speed, before.speed + 1);
        assert_eq!(walker.attributes.strength, before.strength);

        let mut fighter = hero(Class::Samurai);
        effort(&mut fighter, 1, Hero::landed_hit);
        assert!(fighter.attributes.strength > hero(Class::Samurai).attributes.strength);

        let mut mage = hero(Class::Mage);
        effort(&mut mage, 1, Hero::landed_hit);
        assert!(mage.max_mana() > hero(Class::Mage).max_mana());
        assert_eq!(
            mage.attributes.strength,
            hero(Class::Mage).attributes.strength
        );

        let mut victim = hero(Class::Swordsman);
        effort(&mut victim, 1, |hero| {
            hero.suffer(10.0);
            hero.heal(10.0);
        });
        assert!(victim.max_health() > hero(Class::Swordsman).max_health());

        let mut caster = hero(Class::Mage);
        effort(&mut caster, 1, |hero| {
            hero.mana = 0.0;
            hero.regenerate(1.0);
        });
        assert!(caster.attributes.spirit > hero(Class::Mage).attributes.spirit);
    }

    #[test]
    fn every_step_takes_longer_and_discipline_helps() {
        let walk = |hero: &mut Hero| hero.walked(100.0);
        let mut plain = hero(Class::Archer);
        let first = effort(&mut plain, 1, walk);
        let second = effort(&mut plain, 1, walk);
        assert!(second > first);
        let mut disciplined = hero(Class::Archer);
        disciplined.skills.insert(SkillId::Discipline, 2);
        assert!(effort(&mut disciplined, 1, walk) < first);
    }

    #[test]
    fn a_full_pool_and_a_deadly_blow_teach_nothing() {
        let mut idle = hero(Class::Mage);
        idle.regenerate(1.0e6);
        idle.suffer(1.0e6);
        assert!(idle.take_growth().is_empty());
    }

    #[test]
    fn a_stubborn_hero_stands_firm_once() {
        let mut hero = hero(Class::Mage);
        hero.skills.insert(SkillId::Stubbornness, 1);
        hero.suffer(1.0e6);
        assert!(!hero.is_dead());
        hero.suffer(1.0e6);
        assert!(hero.is_dead());
    }
}
