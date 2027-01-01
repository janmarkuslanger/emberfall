//! What can be learned. A skill is unlocked by a teacher and, if it has several ranks, deepened
//! with further points. A new skill is an entry in the table below and its effect on the hero.

use crate::adventure::Adventure;
use crate::catalogue::catalogue;
use crate::hero::Hero;
use crate::people::PersonId;
use PersonId::*;

pub struct Skill {
    pub name: &'static str,
    /// What each rank does.
    pub ranks: &'static [&'static str],
    /// Gold for the first lesson.
    pub price: u32,
    pub teachers: &'static [PersonId],
    /// What the teacher says at the end of the lesson.
    pub lesson: &'static str,
}

catalogue! {
    SkillId: Skill {
        Theft => Skill {
            name: "Theft",
            ranks: &["You can try to pick the pocket of anybody you talk to"],
            price: 60,
            teachers: &[Hollis, Tamsin],
            lesson: "Look them in the eye and be interested. Nobody feels a hand while somebody is listening to them.",
        },
        Haggling => Skill {
            name: "Haggling",
            ranks: &[
                "Wares cost 8 % less, and your old weapons bring more",
                "Wares cost 16 % less, and your old weapons bring more",
                "Wares cost 24 % less, and your old weapons bring more",
            ],
            price: 120,
            teachers: &[Kaveh],
            lesson: "Put it down. Sigh. Walk to the door, slowly. I have paid off my house with that walk.",
        },
        Scavenging => Skill {
            name: "Scavenging",
            ranks: &[
                "The fallen carry 20 % more gold and more often something else",
                "The fallen carry 40 % more gold and more often something else",
                "The fallen carry 60 % more gold and more often something else",
            ],
            price: 100,
            teachers: &[Maerion],
            lesson: "Everything that lives hides something. Turn it over, always, and look below the belt.",
        },
        Alchemy => Skill {
            name: "Alchemy",
            ranks: &[
                "Potions restore 25 % more",
                "Potions restore 50 % more",
                "Potions restore 75 % more",
            ],
            price: 100,
            teachers: &[Hedra],
            lesson: "Shake it, warm it in your hand, and drink it in three sips. People gulp. It is a waste.",
        },
        Meditation => Skill {
            name: "Meditation",
            ranks: &[
                "Mana returns 20 % faster",
                "Mana returns 40 % faster",
                "Mana returns 60 % faster",
            ],
            price: 120,
            teachers: &[Vaelis],
            lesson: "You are still holding on to something. Put it down. You can pick it up again afterwards.",
        },
        IronSkin => Skill {
            name: "Iron Skin",
            ranks: &[
                "You take 6 % less damage",
                "You take 12 % less damage",
                "You take 18 % less damage",
            ],
            price: 140,
            teachers: &[Egidius],
            lesson: "Forty years of rocks on my back. You do not get harder. You learn how to stand when they come.",
        },
        KeenEye => Skill {
            name: "Keen Eye",
            ranks: &[
                "One blow in twenty does double damage",
                "One blow in ten does double damage",
                "Three blows in twenty do double damage",
            ],
            price: 140,
            teachers: &[Gisbert],
            lesson: "Everybody guards what they are afraid for. So they show you where it is. Thank them, and strike there.",
        },
        QuickStep => Skill {
            name: "Quick Step",
            ranks: &[
                "You can dash again 20 % sooner",
                "You can dash again 40 % sooner",
            ],
            price: 100,
            teachers: &[Falko],
            lesson: "Do not jump back. Everybody jumps back. Go past them, they never expect that.",
        },
        Bloodthirst => Skill {
            name: "Bloodthirst",
            ranks: &[
                "Each foe you slay gives you back 3 health",
                "Each foe you slay gives you back 6 health",
                "Each foe you slay gives you back 9 health",
            ],
            price: 140,
            teachers: &[Hallgrim],
            lesson: "I do not like to teach this. Afterwards, breathe in. You will feel it. I have never found out what it is.",
        },
        Pathfinding => Skill {
            name: "Pathfinding",
            ranks: &[
                "You uncover more of the map as you walk",
                "You uncover far more of the map as you walk",
            ],
            price: 80,
            teachers: &[Laleh],
            lesson: "Look at the birds, and where the goats have gone. They have all been there before you.",
        },
        Discipline => Skill {
            name: "Discipline",
            ranks: &[
                "Your attributes grow 20 % faster with use",
                "Your attributes grow 40 % faster with use",
            ],
            price: 150,
            teachers: &[Ignace],
            lesson: "Write down every evening what you did badly. Do not write why. Nobody wants to read that.",
        },
    }
}

impl SkillId {
    pub fn taught_by(person: PersonId) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|skill| skill.info().teachers.contains(&person))
    }

    pub fn max_rank(self) -> u32 {
        self.info().ranks.len() as u32
    }
}

impl Hero {
    /// How well the hero masters a skill; 0 is not at all.
    pub fn rank(&self, skill: SkillId) -> u32 {
        // Only an edited save could say more.
        let rank = self.skills.get(&skill).copied().unwrap_or(0);
        rank.min(skill.max_rank())
    }

    pub fn knows(&self, skill: SkillId) -> bool {
        self.rank(skill) > 0
    }

    /// Spends a point on a skill that has been learned already. Returns false, changing nothing,
    /// when that is not possible.
    pub fn deepen(&mut self, skill: SkillId) -> bool {
        let can = self.skill_points > 0 && self.knows(skill) && self.rank(skill) < skill.max_rank();
        if can {
            self.skill_points -= 1;
            *self.skills.entry(skill).or_default() += 1;
        }
        can
    }

    /// Something per rank of a skill.
    fn per_rank(&self, skill: SkillId, each: f32) -> f32 {
        self.rank(skill) as f32 * each
    }

    /// The price of something for this hero.
    pub fn haggled(&self, price: u32) -> u32 {
        (price as f32 * (1.0 - self.per_rank(SkillId::Haggling, 0.08))).ceil() as u32
    }

    /// What a trader pays for a weapon. Always less than buying it again.
    pub fn resale(&self, weapon: crate::weapon::WeaponId) -> u32 {
        let share = 1.0 + self.per_rank(SkillId::Haggling, 0.2);
        (weapon.resale() as f32 * share) as u32
    }

    /// How many times as much the fallen carry.
    pub fn scavenged(&self) -> f32 {
        1.0 + self.per_rank(SkillId::Scavenging, 0.2)
    }

    pub(crate) fn potion_strength(&self) -> f32 {
        1.0 + self.per_rank(SkillId::Alchemy, 0.25)
    }

    pub(crate) fn calm(&self) -> f32 {
        1.0 + self.per_rank(SkillId::Meditation, 0.2)
    }

    /// The share of damage that gets through to the hero.
    pub(crate) fn exposure(&self) -> f32 {
        1.0 - self.per_rank(SkillId::IronSkin, 0.06)
    }

    /// Chance of a blow that does double damage.
    pub fn critical_chance(&self) -> f32 {
        self.per_rank(SkillId::KeenEye, 0.05)
    }

    /// How many times as long the hero has to wait for the next dash.
    pub fn dash_delay(&self) -> f32 {
        1.0 - self.per_rank(SkillId::QuickStep, 0.2)
    }

    /// Health that a slain foe gives back.
    pub fn bloodthirst(&self) -> f32 {
        self.per_rank(SkillId::Bloodthirst, 3.0)
    }

    pub(crate) fn discipline(&self) -> f32 {
        1.0 + self.per_rank(SkillId::Discipline, 0.2)
    }
}

impl Adventure {
    /// Learns what a person teaches, for a skill point and gold. Returns `None`, changing nothing,
    /// when that is not possible.
    pub fn learn(&mut self, teacher: PersonId) -> Option<SkillId> {
        let skill = SkillId::taught_by(teacher)?;
        let hero = &mut self.hero;
        if hero.knows(skill) || hero.skill_points == 0 || hero.gold < skill.info().price {
            return None;
        }
        hero.gold -= skill.info().price;
        hero.skill_points -= 1;
        hero.skills.insert(skill, 1);
        Some(skill)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Race};
    use crate::people::Presence;
    use crate::places::{PlaceId, PlaceKind};
    use crate::weapon::WeaponId;

    fn adventure() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Mage);
        Adventure::new(1, hero)
    }

    #[test]
    fn every_city_has_one_or_two_teachers_and_they_never_leave() {
        let teachers: Vec<_> = SkillId::ALL
            .into_iter()
            .flat_map(|skill| skill.info().teachers)
            .collect();
        for teacher in &teachers {
            assert_eq!(teacher.info().presence, Presence::Always, "{teacher:?}");
            assert_eq!(teachers.iter().filter(|other| *other == teacher).count(), 1);
        }
        for city in PlaceId::ALL {
            let here = teachers.iter().filter(|who| who.info().home == city);
            let is_city = city.info().kind == PlaceKind::City;
            assert_eq!((1..=2).contains(&here.count()), is_city, "{city:?}");
        }
    }

    #[test]
    fn a_skill_takes_a_teacher_a_point_and_gold() {
        let mut adventure = adventure();
        let price = SkillId::Haggling.info().price;
        adventure.hero.gold = price;
        assert!(!adventure.hero.deepen(SkillId::Haggling));
        assert_eq!(adventure.learn(Kaveh), None, "without a point");
        adventure.hero.skill_points = 4;
        assert!(
            !adventure.hero.deepen(SkillId::Haggling),
            "without a teacher"
        );
        adventure.hero.gold = price - 1;
        assert_eq!(adventure.learn(Kaveh), None, "without gold");
        adventure.hero.gold = price;
        assert_eq!(adventure.learn(Maren), None, "not a teacher");
        assert_eq!(adventure.learn(Kaveh), Some(SkillId::Haggling));
        assert_eq!((adventure.hero.gold, adventure.hero.skill_points), (0, 3));

        adventure.hero.gold = price;
        assert_eq!(adventure.learn(Kaveh), None, "already learned");
        assert!(adventure.hero.deepen(SkillId::Haggling));
        assert!(adventure.hero.deepen(SkillId::Haggling));
        assert!(!adventure.hero.deepen(SkillId::Haggling), "the last rank");
        assert_eq!(adventure.hero.skill_points, 1);
    }

    #[test]
    fn every_skill_has_an_effect_that_grows_with_its_rank() {
        for skill in SkillId::ALL {
            let effect = |rank| {
                let mut hero = adventure().hero;
                hero.skills.insert(skill, rank);
                match skill {
                    SkillId::Theft => hero.knows(skill) as u32 as f32,
                    SkillId::Haggling => -(hero.haggled(1000) as f32),
                    SkillId::Scavenging => hero.scavenged(),
                    SkillId::Alchemy => hero.potion_strength(),
                    SkillId::Meditation => hero.mana_recovery(),
                    SkillId::IronSkin => -hero.exposure(),
                    SkillId::KeenEye => hero.critical_chance(),
                    SkillId::QuickStep => -hero.dash_delay(),
                    SkillId::Bloodthirst => hero.bloodthirst(),
                    SkillId::Pathfinding => hero.rank(skill) as f32,
                    SkillId::Discipline => hero.discipline(),
                }
            };
            for rank in 1..=skill.max_rank() {
                assert!(effect(rank) > effect(rank - 1), "{skill:?} {rank}");
            }
            assert_eq!(effect(99), effect(skill.max_rank()), "{skill:?}");
        }
    }

    #[test]
    fn nobody_gets_rich_by_buying_and_selling() {
        let mut hero = adventure().hero;
        hero.skills.insert(SkillId::Haggling, 3);
        for weapon in WeaponId::ALL {
            let price = weapon.stats().price;
            assert!(
                hero.resale(weapon) < hero.haggled(price).max(1),
                "{weapon:?}"
            );
        }
    }
}
