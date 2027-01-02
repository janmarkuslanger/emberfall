//! What can be learned. A skill is unlocked by a teacher and, if it has several ranks, deepened
//! with further points. A new skill is an entry in the table below and its effect on the hero.

use crate::adventure::Adventure;
use crate::catalogue::catalogue;
use crate::hero::{Class, Hero};
use crate::people::PersonId;
use crate::weapon::{WeaponId, WeaponKind};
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
    /// Who can learn it, if not everybody.
    pub class: Option<Class>,
}

catalogue! {
    SkillId: Skill {
        Theft => Skill {
            name: "Theft",
            ranks: &["You can try to pick the pocket of anybody you talk to"],
            price: 60,
            teachers: &[Hollis, Tamsin],
            lesson: "Look them in the eye and be interested. Nobody feels a hand while somebody is listening to them.",
            class: None,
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
            class: None,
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
            class: None,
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
            class: None,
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
            class: None,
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
            class: None,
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
            class: None,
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
            class: None,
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
            class: None,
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
            class: None,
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
            class: None,
        },
        Lockpicking => Skill {
            name: "Lockpicking",
            ranks: &[
                "You can open strongboxes and locked doors",
            ],
            price: 90,
            teachers: &[Wunibald],
            lesson: "No master would take me, so I had to find my own way in. Listen to the lock. It wants to be open, they all do.",
            class: None,
        },
        Sneaking => Skill {
            name: "Sneaking",
            ranks: &[
                "Foes notice you from 15 % less far away",
                "Foes notice you from 30 % less far away",
                "Foes notice you from 45 % less far away",
            ],
            price: 100,
            teachers: &[Kettil],
            lesson: "Heel last. Breathe when the wind breathes. And if it looks at you, be a tree that has always been there.",
            class: None,
        },
        Ambush => Skill {
            name: "Ambush",
            ranks: &[
                "Blows against a foe that has not noticed you do 50 % more damage",
                "Blows against a foe that has not noticed you do 100 % more damage",
                "Blows against a foe that has not noticed you do 150 % more damage",
            ],
            price: 140,
            teachers: &[Rhosyn],
            lesson: "The first arrow is the only honest one. After that, both of you are just frightened.",
            class: None,
        },
        Persuasion => Skill {
            name: "Persuasion",
            ranks: &[
                "Quests pay 15 % more gold",
                "Quests pay 30 % more gold",
                "Quests pay 45 % more gold",
            ],
            price: 120,
            teachers: &[MotherQuill],
            lesson: "Name your price, and then be quiet, dear. Whoever speaks first pays the difference.",
            class: None,
        },
        Stubbornness => Skill {
            name: "Stubbornness",
            ranks: &[
                "Once a day, a deadly blow leaves you standing",
            ],
            price: 150,
            teachers: &[Aki],
            lesson: "I have died four times, by my count. Each time I had something to do in the morning. Always have something to do in the morning.",
            class: None,
        },
        Leadership => Skill {
            name: "Leadership",
            ranks: &[
                "Companions hit 25 % harder",
                "Companions hit 50 % harder",
                "Companions hit 75 % harder",
            ],
            price: 100,
            teachers: &[Naran],
            lesson: "Ride in front, and never look back to see if they follow. They notice when you look back.",
            class: None,
        },
        Wayfaring => Skill {
            name: "Wayfaring",
            ranks: &[
                "You walk 4 % faster",
                "You walk 8 % faster",
                "You walk 12 % faster",
            ],
            price: 80,
            teachers: &[Tala],
            lesson: "Do not walk to the mountain. Walk to the next stone, and then be surprised.",
            class: None,
        },
        Taming => Skill {
            name: "Taming",
            ranks: &[
                "You can throw a rope to tame wolves, best when they are weak",
                "You can tame spiders and scorpions, and wolves more easily",
                "You can tame bears, and everything else more easily",
            ],
            price: 80,
            teachers: &[Eirik],
            lesson: "Here, take my spare rope. Throw it, and then do nothing. Everybody pulls. If it wants to leave, it leaves. If it stays, feed it first and yourself second.",
            class: None,
        },
        Toughness => Skill {
            name: "Toughness",
            ranks: &[
                "Wounds close twice as fast",
                "Wounds close three times as fast",
                "Wounds close four times as fast",
            ],
            price: 90,
            teachers: &[Sorrel],
            lesson: "Moss on it, and sleep. People want it to burn, or they do not believe that it helps.",
            class: None,
        },
        Parrying => Skill {
            name: "Parrying",
            ranks: &[
                "A blade in your hand turns aside 8 blows in a hundred",
                "A blade in your hand turns aside 16 blows in a hundred",
                "A blade in your hand turns aside 24 blows in a hundred",
            ],
            price: 130,
            teachers: &[Wendel],
            lesson: "I was a squire for nine years. I was never allowed to strike. So I know everything about not being hit.",
            class: Some(Class::Swordsman),
        },
        PiercingArrows => Skill {
            name: "Piercing Arrows",
            ranks: &[
                "Your arrows fly on through one foe",
                "Your arrows fly on through two foes",
            ],
            price: 130,
            teachers: &[Ossur],
            lesson: "A whale does not care about the point. It cares about the weight behind it. Draw until your shoulder complains.",
            class: Some(Class::Archer),
        },
        Focus => Skill {
            name: "Focus",
            ranks: &[
                "Spells cost 10 % less mana",
                "Spells cost 20 % less mana",
                "Spells cost 30 % less mana",
            ],
            price: 130,
            teachers: &[Melchior],
            lesson: "You shout at the fire. Why? It is right there. I have whispered to stars, and they are much further away.",
            class: Some(Class::Mage),
        },
        Flurry => Skill {
            name: "Flurry",
            ranks: &[
                "You attack 6 % sooner again",
                "You attack 12 % sooner again",
                "You attack 18 % sooner again",
            ],
            price: 130,
            teachers: &[Gudrid],
            lesson: "Forty knots a minute, and I am seventy. The hand must be at the next one before the eye has left this one.",
            class: Some(Class::Samurai),
        },
    }
}

impl SkillId {
    pub fn taught_by(person: PersonId) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|skill| skill.info().teachers.contains(&person))
    }

    /// Whether a class can learn it at all.
    pub fn suits(self, class: Class) -> bool {
        self.info().class.is_none_or(|only| only == class)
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
    pub fn resale(&self, weapon: WeaponId) -> u32 {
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

    /// The share of its sight within which a foe notices the hero.
    pub fn conspicuousness(&self) -> f32 {
        (1.0 - self.per_rank(SkillId::Sneaking, 0.15)) * self.hush()
    }

    /// How many times as much damage a blow does to a foe that suspects nothing.
    pub fn surprise(&self) -> f32 {
        1.0 + self.per_rank(SkillId::Ambush, 0.5)
    }

    /// Gold on top of what somebody has offered for a quest.
    pub fn bonus_on(&self, gold: u32) -> u32 {
        (gold as f32 * self.per_rank(SkillId::Persuasion, 0.15)).round() as u32
    }

    /// How many times as hard companions hit.
    pub fn leadership(&self) -> f32 {
        1.0 + self.per_rank(SkillId::Leadership, 0.25)
    }

    pub(crate) fn stride(&self) -> f32 {
        1.0 + self.per_rank(SkillId::Wayfaring, 0.04)
    }

    pub(crate) fn toughness(&self) -> f32 {
        1.0 + self.per_rank(SkillId::Toughness, 1.0)
    }

    /// Chance that a blow does nothing at all.
    pub fn parry_chance(&self) -> f32 {
        match self.weapon().kind {
            WeaponKind::Bow | WeaponKind::Magic(_) => 0.0,
            _ => self.per_rank(SkillId::Parrying, 0.08),
        }
    }

    /// How many foes an arrow passes through before it stops in one.
    pub fn piercing(&self) -> usize {
        self.rank(SkillId::PiercingArrows) as usize
    }

    /// The share of a spell's mana that the hero has to pay.
    pub(crate) fn focus(&self) -> f32 {
        1.0 - self.per_rank(SkillId::Focus, 0.1)
    }

    /// How many times as long the hero has to wait between attacks.
    pub(crate) fn flurry(&self) -> f32 {
        1.0 - self.per_rank(SkillId::Flurry, 0.06)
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
        if !skill.suits(hero.class)
            || hero.knows(skill)
            || hero.skill_points == 0
            || hero.gold < skill.info().price
        {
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
            if city.info().kind == PlaceKind::City {
                assert!((1..=2).contains(&here.count()), "{city:?}");
            }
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
                let mut hero = match skill.info().class {
                    Some(class) => Hero::new("Test".into(), Gender::Male, Race::Human, class),
                    None => adventure().hero,
                };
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
                    SkillId::Lockpicking | SkillId::Stubbornness => hero.rank(skill) as f32,
                    SkillId::Sneaking => -hero.conspicuousness(),
                    SkillId::Ambush => hero.surprise(),
                    SkillId::Persuasion => hero.bonus_on(100) as f32,
                    SkillId::Leadership => hero.leadership(),
                    SkillId::Wayfaring => hero.walk_speed(),
                    SkillId::Toughness => {
                        hero.health = 1.0;
                        hero.regenerate(1.0);
                        hero.health
                    }
                    SkillId::Taming => {
                        let chance = hero.taming_chance(crate::foe::FoeKind::Wolf, 1.0);
                        chance.unwrap_or(0.0)
                    }
                    SkillId::Parrying => hero.parry_chance(),
                    SkillId::PiercingArrows => hero.piercing() as f32,
                    SkillId::Focus => {
                        hero.pay_attack();
                        hero.mana
                    }
                    SkillId::Flurry => -hero.attack_interval(),
                }
            };
            for rank in 1..=skill.max_rank() {
                assert!(effect(rank) > effect(rank - 1), "{skill:?} {rank}");
            }
            assert_eq!(effect(99), effect(skill.max_rank()), "{skill:?}");
        }
    }

    #[test]
    fn a_class_skill_is_for_its_class_and_nobody_can_learn_everything() {
        let mut adventure = adventure();
        (adventure.hero.gold, adventure.hero.skill_points) = (1000, 9);
        assert_eq!(adventure.learn(Wendel), None);
        assert_eq!(adventure.learn(Melchior), Some(SkillId::Focus));
        for class in Class::ALL {
            let skills = SkillId::ALL.into_iter().filter(|skill| skill.suits(class));
            let points: u32 = skills.map(SkillId::max_rank).sum();
            // About level 42 is reached with every quest.
            assert!(points > 45, "{class:?} {points}");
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
