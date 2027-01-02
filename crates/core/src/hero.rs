use serde::{Deserialize, Serialize};

use std::collections::BTreeMap;

use crate::belt::Belt;
use crate::coat::Coat;
use crate::guild::GuildId;
use crate::practice::Practice;
use crate::remains::Trophies;
use crate::skill::SkillId;
use crate::weapon::{Tier, Weapon, WeaponId, WeaponKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Race {
    Human,
    Elf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Class {
    Mage,
    Archer,
    Swordsman,
    Samurai,
}

impl Gender {
    pub const ALL: [Self; 2] = [Self::Male, Self::Female];

    pub fn label(self) -> &'static str {
        match self {
            Self::Male => "Man",
            Self::Female => "Woman",
        }
    }
}

impl Race {
    pub const ALL: [Self; 2] = [Self::Human, Self::Elf];

    pub fn label(self) -> &'static str {
        match self {
            Self::Human => "Human",
            Self::Elf => "Elf",
        }
    }

    fn bonus(self) -> Attributes {
        match self {
            Self::Human => Attributes::new(20, 0, 2, 0, 0),
            Self::Elf => Attributes::new(0, 20, 0, 2, 2),
        }
    }
}

impl Class {
    pub const ALL: [Self; 4] = [Self::Mage, Self::Archer, Self::Swordsman, Self::Samurai];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mage => "Mage",
            Self::Archer => "Archer",
            Self::Swordsman => "Swordsman",
            Self::Samurai => "Samurai",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::Mage => "Commands fire, lightning and wind. Deep mana, frail body.",
            Self::Archer => "Strikes from afar with the bow. Quick on their feet.",
            Self::Swordsman => "Master of one- and two-handed swords. Tough and strong.",
            Self::Samurai => "Wields two swords at once. Fast, balanced, relentless.",
        }
    }

    fn bonus(self) -> Attributes {
        match self {
            Self::Mage => Attributes::new(-10, 60, -2, 0, 5),
            Self::Archer => Attributes::new(0, 0, 1, 4, 0),
            Self::Swordsman => Attributes::new(40, -10, 4, 0, 0),
            Self::Samurai => Attributes::new(15, 0, 2, 2, 1),
        }
    }

    /// Classes hit harder with the weapons they trained with.
    pub fn favours(self, kind: WeaponKind) -> bool {
        match self {
            Self::Mage => matches!(kind, WeaponKind::Magic(_)),
            Self::Archer => kind == WeaponKind::Bow,
            Self::Swordsman => matches!(kind, WeaponKind::OneHanded | WeaponKind::TwoHanded),
            Self::Samurai => kind == WeaponKind::TwinBlades,
        }
    }

    fn starting_weapon(self) -> WeaponId {
        match self {
            Self::Mage => WeaponId::CrackedStaff,
            Self::Archer => WeaponId::CrookedBow,
            Self::Swordsman => WeaponId::RustySword,
            Self::Samurai => WeaponId::ChippedKatanas,
        }
    }

    /// The fine weapon this class finds in the barrow.
    pub fn heirloom(self) -> WeaponId {
        match self {
            Self::Mage => WeaponId::InfernoStaff,
            Self::Archer => WeaponId::FrostwoodBow,
            Self::Swordsman => WeaponId::DragonboneGreatsword,
            Self::Samurai => WeaponId::MoonlitKatanas,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attributes {
    pub health: i32,
    pub mana: i32,
    pub strength: i32,
    pub speed: i32,
    /// Governs how soon and how fast mana returns.
    pub spirit: i32,
}

impl Attributes {
    const BASE: Self = Self::new(80, 50, 10, 10, 10);

    const fn new(health: i32, mana: i32, strength: i32, speed: i32, spirit: i32) -> Self {
        Self {
            health,
            mana,
            strength,
            speed,
            spirit,
        }
    }

    fn plus(self, other: Self) -> Self {
        Self::new(
            self.health + other.health,
            self.mana + other.mana,
            self.strength + other.strength,
            self.speed + other.speed,
            self.spirit + other.spirit,
        )
    }

    pub fn starting(race: Race, class: Class) -> Self {
        Self::BASE.plus(race.bonus()).plus(class.bonus())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attribute {
    Health,
    Mana,
    Strength,
    Speed,
    Spirit,
}

impl Attribute {
    pub const ALL: [Self; 5] = [
        Self::Health,
        Self::Mana,
        Self::Strength,
        Self::Speed,
        Self::Spirit,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Health => "Health",
            Self::Mana => "Mana",
            Self::Strength => "Strength",
            Self::Speed => "Speed",
            Self::Spirit => "Spirit",
        }
    }

    pub fn effect(self) -> &'static str {
        match self {
            Self::Health => "how much you can endure",
            Self::Mana => "mana pool and spell damage",
            Self::Strength => "sword and bow damage",
            Self::Speed => "walking, attack rate, bows",
            Self::Spirit => "mana returns sooner and faster",
        }
    }

    /// How much one step adds.
    pub fn step(self) -> i32 {
        match self {
            Self::Health | Self::Mana => 10,
            Self::Strength | Self::Speed | Self::Spirit => 1,
        }
    }
}

pub const POTION_RESTORES: f32 = 60.0;
pub const APPLE_RESTORES: f32 = 5.0;
/// Steps a shrine raises an attribute by.
pub const BLESSING_POINTS: i32 = 2;
/// Share of the normal mana recovery while still catching breath after a spell.
const BREATHLESS_RECOVERY: f32 = 0.35;
/// Health that returns per second by itself. Too little to rely on in a fight.
const HEALTH_RECOVERY: f32 = 0.4;
/// How often a weapon can be improved, and how much damage each time adds.
pub const MAX_UPGRADE: u32 = 5;
const UPGRADE_DAMAGE: f32 = 0.12;
pub const MAX_NAME_LENGTH: usize = 16;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hero {
    pub name: String,
    pub gender: Gender,
    pub race: Race,
    pub class: Class,
    pub attributes: Attributes,
    pub level: u32,
    pub xp: u32,
    /// Points for learning and deepening skills, one for each level.
    #[serde(alias = "unspent_points")]
    pub skill_points: u32,
    /// The rank reached in each skill.
    #[serde(default)]
    pub skills: BTreeMap<SkillId, u32>,
    /// How far each attribute has come by using it, in the order of `Attribute::ALL`.
    #[serde(default)]
    pub(crate) practice: [Practice; 5],
    pub gold: u32,
    pub health: f32,
    pub mana: f32,
    pub weapons: Vec<WeaponId>,
    pub equipped: WeaponId,
    /// What is at hand besides that.
    #[serde(default)]
    pub belt: Belt,
    /// How often each weapon has been improved.
    #[serde(default)]
    pub upgrades: BTreeMap<WeaponId, u32>,
    /// Ember ore, which smiths need to improve weapons.
    #[serde(default)]
    pub ore: u32,
    /// Bear hides, which smiths make into a coat.
    #[serde(default)]
    pub hides: u32,
    /// What beasts have left behind, for a trader.
    #[serde(default)]
    pub trophies: Trophies,
    #[serde(default)]
    pub coat: Option<Coat>,
    /// Picked from trees, for the hero or for a horse.
    #[serde(default)]
    pub apples: u32,
    pub health_potions: u32,
    pub mana_potions: u32,
    /// Lessons taken from trainers; each one makes the next more expensive.
    pub lessons: u32,
    /// Seconds until mana recovers at full speed again.
    #[serde(skip)]
    breathless: f32,
    /// Whether a deadly blow has been survived today.
    #[serde(default)]
    pub has_stood_firm: bool,
    /// The rank in each guild the hero has joined, as the journal has it.
    #[serde(skip)]
    pub(crate) standing: BTreeMap<GuildId, u32>,
    /// Attributes that have grown and not been announced yet.
    #[serde(skip)]
    pub(crate) grown: Vec<Attribute>,
}

impl Hero {
    pub fn new(name: String, gender: Gender, race: Race, class: Class) -> Self {
        let attributes = Attributes::starting(race, class);
        let weapon = class.starting_weapon();
        Self {
            name,
            gender,
            race,
            class,
            attributes,
            level: 1,
            xp: 0,
            skill_points: 0,
            skills: BTreeMap::new(),
            practice: Default::default(),
            gold: 10,
            health: attributes.health as f32,
            mana: attributes.mana as f32,
            equipped: weapon,
            weapons: vec![weapon],
            belt: Belt::default(),
            upgrades: BTreeMap::new(),
            ore: 0,
            hides: 0,
            trophies: Trophies::new(),
            coat: None,
            apples: 0,
            health_potions: 1,
            mana_potions: 0,
            lessons: 0,
            breathless: 0.0,
            has_stood_firm: false,
            standing: BTreeMap::new(),
            grown: vec![],
        }
    }

    pub fn max_health(&self) -> f32 {
        self.attributes.health as f32
    }

    pub fn max_mana(&self) -> f32 {
        self.attributes.mana as f32
    }

    pub fn is_dead(&self) -> bool {
        self.health <= 0.0
    }

    /// Walking speed in world units per second.
    pub fn walk_speed(&self) -> f32 {
        (70.0 + 3.0 * self.attributes.speed as f32) * self.stride() * self.haste()
    }

    pub fn weapon(&self) -> Weapon {
        self.equipped.stats()
    }

    /// Damage of one strike: strength drives blades, strength and speed drive bows, mana drives
    /// magic, and a class does a quarter more with the weapons it favours.
    pub fn strike_damage(&self, weapon: WeaponId) -> f32 {
        let upgrades = 1.0 + UPGRADE_DAMAGE * self.upgrade_of(weapon) as f32;
        let weapon = weapon.stats();
        let strength = (self.attributes.strength - 10) as f32;
        let speed = (self.attributes.speed - 10) as f32;
        let bonus = match weapon.kind {
            WeaponKind::OneHanded | WeaponKind::TwoHanded | WeaponKind::TwinBlades => {
                0.04 * strength
            }
            WeaponKind::Bow => 0.02 * strength + 0.03 * speed,
            WeaponKind::Magic(_) => 0.005 * (self.attributes.mana - 50) as f32,
        };
        let training = if self.class.favours(weapon.kind) {
            1.25
        } else {
            1.0
        };
        weapon.damage * upgrades * (1.0 + bonus) * training
    }

    /// Seconds between attacks with the equipped weapon.
    pub fn attack_interval(&self) -> f32 {
        self.flurry() * self.weapon().interval / (1.0 + 0.02 * (self.attributes.speed - 10) as f32)
    }

    /// Pays the mana for one attack. Returns false, spending nothing, when there is too little.
    pub fn pay_attack(&mut self) -> bool {
        let cost = self.weapon().mana * self.focus();
        if self.mana < cost {
            return false;
        }
        self.mana -= cost;
        if cost > 0.0 {
            self.breathless = self.recovery_delay();
        }
        true
    }

    /// Seconds after a spell until mana recovers at full speed.
    fn recovery_delay(&self) -> f32 {
        1.5 / (1.0 + 0.08 * (self.attributes.spirit - 10).max(0) as f32)
    }

    /// Mana recovered per second once the hero has caught their breath.
    pub fn mana_recovery(&self) -> f32 {
        let share = 0.05 + 0.01 * (self.attributes.spirit - 10) as f32;
        self.max_mana() * share.max(0.02) * self.calm()
    }

    pub fn regenerate(&mut self, seconds: f32) {
        let breathless = self.breathless.min(seconds);
        self.breathless -= breathless;
        let effective = breathless * BREATHLESS_RECOVERY + (seconds - breathless);
        let recovered = (self.mana_recovery() * effective).min(self.max_mana() - self.mana);
        self.mana += recovered;
        self.health =
            (self.health + seconds * HEALTH_RECOVERY * self.toughness()).min(self.max_health());
        self.recovered(recovered);
    }

    pub fn heal(&mut self, amount: f32) {
        self.health = (self.health + amount).min(self.max_health());
    }

    /// Returns false when there is no apple or nothing to heal.
    pub fn eat_apple(&mut self) -> bool {
        if self.health >= self.max_health() || !self.give_apple() {
            return false;
        }
        self.heal(APPLE_RESTORES);
        true
    }

    /// Hands an apple to somebody. Returns false when there is none.
    pub fn give_apple(&mut self) -> bool {
        let Some(rest) = self.apples.checked_sub(1) else {
            return false;
        };
        self.apples = rest;
        true
    }

    /// Returns false when there is no potion or nothing to heal.
    pub fn drink_health(&mut self) -> bool {
        if self.health_potions == 0 || self.health >= self.max_health() {
            return false;
        }
        self.health_potions -= 1;
        self.heal(POTION_RESTORES * self.potion_strength());
        true
    }

    /// Returns false when there is no potion or nothing to restore.
    pub fn drink_mana(&mut self) -> bool {
        if self.mana_potions == 0 || self.mana >= self.max_mana() {
            return false;
        }
        self.mana_potions -= 1;
        self.mana = (self.mana + POTION_RESTORES * self.potion_strength()).min(self.max_mana());
        true
    }

    pub fn xp_for_next_level(&self) -> u32 {
        50 + 30 * self.level + 8 * self.level * self.level / 5
    }

    /// Adds experience and returns the number of levels gained. A level refreshes the hero.
    pub fn gain_xp(&mut self, amount: u32) -> u32 {
        self.xp += amount;
        let before = self.level;
        while self.xp >= self.xp_for_next_level() {
            self.xp -= self.xp_for_next_level();
            self.level += 1;
            self.skill_points += 1;
        }
        if self.level > before {
            self.health = self.max_health();
            self.mana = self.max_mana();
        }
        self.level - before
    }

    pub fn attribute(&self, attribute: Attribute) -> i32 {
        match attribute {
            Attribute::Health => self.attributes.health,
            Attribute::Mana => self.attributes.mana,
            Attribute::Strength => self.attributes.strength,
            Attribute::Speed => self.attributes.speed,
            Attribute::Spirit => self.attributes.spirit,
        }
    }

    /// Price of the next lesson with a trainer.
    pub fn lesson_price(&self) -> u32 {
        80 + 60 * self.lessons
    }

    /// Permanently raises an attribute by a number of steps, whatever they were earned with.
    pub fn improve(&mut self, attribute: Attribute, steps: i32) {
        let step = attribute.step() * steps;
        match attribute {
            Attribute::Health => {
                self.attributes.health += step;
                self.health += step as f32;
            }
            Attribute::Mana => {
                self.attributes.mana += step;
                self.mana += step as f32;
            }
            Attribute::Strength => self.attributes.strength += step,
            Attribute::Speed => self.attributes.speed += step,
            Attribute::Spirit => self.attributes.spirit += step,
        }
    }

    /// Adds a weapon to the pack; a duplicate is turned into half its price in gold.
    pub fn receive_weapon(&mut self, weapon: WeaponId) {
        if self.weapons.contains(&weapon) {
            self.gold += weapon.stats().price / 2;
        } else {
            self.weapons.push(weapon);
        }
    }

    pub fn upgrade_of(&self, weapon: WeaponId) -> u32 {
        // Only an edited save could say more.
        let upgrades = self.upgrades.get(&weapon).copied().unwrap_or(0);
        upgrades.min(MAX_UPGRADE)
    }

    /// The name of a weapon with how often it has been improved.
    pub fn label_of(&self, weapon: WeaponId) -> String {
        let name = weapon.stats().name;
        match self.upgrade_of(weapon) {
            0 => name.into(),
            upgrades => format!("{name} +{upgrades}"),
        }
    }

    /// Gold and ore for improving a weapon once more, or `None` when it cannot get any better.
    pub fn upgrade_price(&self, weapon: WeaponId) -> Option<(u32, u32)> {
        let next = self.upgrade_of(weapon) + 1;
        let base = match weapon.stats().tier {
            Tier::Worn => 15,
            Tier::Common => 25,
            Tier::Fine => 50,
            Tier::Legendary => 90,
        };
        (next <= MAX_UPGRADE).then_some((base * next, next))
    }

    /// Returns false, changing nothing, without the weapon, the gold or the ore.
    pub fn improve_weapon(&mut self, weapon: WeaponId) -> bool {
        let Some((gold, ore)) = self.upgrade_price(weapon) else {
            return false;
        };
        if !self.weapons.contains(&weapon) || self.gold < gold || self.ore < ore {
            return false;
        }
        self.gold -= gold;
        self.ore -= ore;
        *self.upgrades.entry(weapon).or_default() += 1;
        true
    }

    /// Returns false, changing nothing, for the weapon in hand or one that is not owned.
    pub fn sell_weapon(&mut self, weapon: WeaponId) -> bool {
        let owned = self.weapons.iter().position(|other| *other == weapon);
        let Some(place) = owned.filter(|_| weapon != self.equipped) else {
            return false;
        };
        self.weapons.remove(place);
        self.upgrades.remove(&weapon);
        self.gold += self.resale(weapon);
        self.tidy_belt();
        true
    }

    /// A weapon of a tier that suits the hero, if possible one they do not have yet.
    pub fn suitable_weapon(&self, tier: Tier, pick: usize) -> WeaponId {
        let fitting = || {
            WeaponId::ALL
                .into_iter()
                .filter(|weapon| weapon.stats().tier == tier)
                .filter(|weapon| self.class.favours(weapon.stats().kind))
        };
        let new: Vec<_> = fitting()
            .filter(|weapon| !self.weapons.contains(weapon))
            .collect();
        let choice = if new.is_empty() {
            fitting().collect()
        } else {
            new
        };
        choice
            .get(pick % choice.len().max(1))
            .copied()
            .unwrap_or(self.equipped)
    }

    /// Returns false when the weapon is not owned or the class cannot use it.
    pub fn equip(&mut self, weapon: WeaponId) -> bool {
        let allowed = self.weapons.contains(&weapon) && weapon.usable_by(self.class);
        if allowed {
            self.draw_weapon(weapon);
        }
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hero(race: Race, class: Class) -> Hero {
        Hero::new("Test".into(), Gender::Female, race, class)
    }

    #[test]
    fn each_class_leads_in_its_own_attribute() {
        for race in Race::ALL {
            let best = |attribute: Attribute| {
                Class::ALL
                    .into_iter()
                    .max_by_key(|class| hero(race, *class).attribute(attribute))
            };
            assert_eq!(best(Attribute::Mana), Some(Class::Mage));
            assert_eq!(best(Attribute::Spirit), Some(Class::Mage));
            assert_eq!(best(Attribute::Speed), Some(Class::Archer));
            assert_eq!(best(Attribute::Strength), Some(Class::Swordsman));
            assert_eq!(best(Attribute::Health), Some(Class::Swordsman));
        }
    }

    #[test]
    fn every_class_starts_with_a_favoured_weapon_it_can_use() {
        for class in Class::ALL {
            let hero = hero(Race::Human, class);
            assert!(class.favours(hero.weapon().kind));
            assert!(hero.weapons.iter().all(|weapon| weapon.usable_by(class)));
            assert!(class.favours(class.heirloom().stats().kind));
        }
    }

    #[test]
    fn everyone_sets_out_with_a_single_worn_weapon() {
        for class in Class::ALL {
            let hero = hero(Race::Human, class);
            assert_eq!(hero.weapons.len(), 1);
            assert_eq!(hero.weapon().tier, Tier::Worn);
        }
    }

    #[test]
    fn every_class_can_find_something_better_in_every_tier() {
        for class in Class::ALL {
            let mut hero = hero(Race::Elf, class);
            for tier in [Tier::Common, Tier::Fine, Tier::Legendary] {
                let before = hero.strike_damage(hero.equipped) / hero.weapon().interval;
                let found = hero.suitable_weapon(tier, 7);
                assert_eq!(found.stats().tier, tier);
                hero.receive_weapon(found);
                assert!(hero.equip(found));
                let after = hero.strike_damage(found) / hero.weapon().interval;
                assert!(
                    tier == Tier::Common || after > before,
                    "{class:?}: {found:?}"
                );
                let next = hero.suitable_weapon(tier, 7);
                assert!(next != found || class != Class::Mage, "something new first");
            }
        }
    }

    #[test]
    fn improving_a_weapon_costs_gold_and_ore_and_has_an_end() {
        let mut hero = hero(Race::Human, Class::Archer);
        let bow = hero.equipped;
        let first = hero.strike_damage(bow);
        hero.gold = 1000;
        assert!(!hero.improve_weapon(bow), "without ore");
        hero.ore = 100;
        assert!(!hero.improve_weapon(WeaponId::FrostwoodBow), "not owned");
        assert_eq!((hero.gold, hero.ore), (1000, 100));
        let times = (0..20).filter(|_| hero.improve_weapon(bow)).count();
        assert_eq!(times as u32, MAX_UPGRADE);
        assert_eq!(hero.ore, 100 - (1 + 2 + 3 + 4 + 5));
        assert_eq!(hero.label_of(bow), "Crooked Bow +5");
        assert!(hero.strike_damage(bow) > 1.5 * first);
    }

    #[test]
    fn only_a_weapon_that_is_not_in_hand_can_be_sold() {
        let mut hero = hero(Race::Human, Class::Swordsman);
        assert!(!hero.sell_weapon(WeaponId::RustySword));
        hero.receive_weapon(WeaponId::SteelSword);
        let gold = hero.gold;
        assert!(hero.sell_weapon(WeaponId::SteelSword));
        assert_eq!(hero.gold, gold + WeaponId::SteelSword.resale());
        assert!(!hero.sell_weapon(WeaponId::SteelSword));
    }

    #[test]
    fn only_a_samurai_can_wield_two_swords() {
        for class in Class::ALL {
            let mut hero = hero(Race::Elf, class);
            hero.receive_weapon(WeaponId::MoonlitKatanas);
            assert_eq!(
                hero.equip(WeaponId::MoonlitKatanas),
                class == Class::Samurai
            );
        }
    }

    #[test]
    fn attributes_drive_the_matching_weapons() {
        let gain = |attribute, weapon| {
            let mut hero = hero(Race::Human, Class::Swordsman);
            let before = hero.strike_damage(weapon);
            hero.improve(attribute, 1);
            hero.strike_damage(weapon) - before
        };
        assert!(gain(Attribute::Strength, WeaponId::IronSword) > 0.0);
        assert!(gain(Attribute::Speed, WeaponId::HuntingBow) > 0.0);
        assert!(gain(Attribute::Mana, WeaponId::EmberStaff) > 0.0);
        assert_eq!(gain(Attribute::Mana, WeaponId::IronSword), 0.0);
    }

    #[test]
    fn spells_cannot_be_cast_without_mana() {
        let mut mage = hero(Race::Elf, Class::Mage);
        mage.mana = mage.weapon().mana - 0.5;
        let before = mage.mana;
        assert!(!mage.pay_attack());
        assert_eq!(mage.mana, before);
        mage.mana = mage.weapon().mana;
        assert!(mage.pay_attack());
        assert_eq!(mage.mana, 0.0);
    }

    #[test]
    fn mana_returns_on_its_own_sooner_and_faster_with_more_spirit() {
        let recovered = |spirit, seconds| {
            let mut mage = hero(Race::Human, Class::Mage);
            mage.attributes.spirit = spirit;
            mage.mana = mage.weapon().mana;
            assert!(mage.pay_attack());
            mage.regenerate(seconds);
            mage.mana
        };
        assert!(recovered(10, 1.0) > 0.0, "some mana returns right away");
        assert!(
            recovered(10, 3.0) > 3.0 * recovered(10, 1.0),
            "a rest pays off"
        );
        assert!(recovered(20, 1.0) > recovered(10, 1.0));
        assert_eq!(
            recovered(20, 1000.0),
            hero(Race::Human, Class::Mage).max_mana()
        );
    }

    #[test]
    fn recovery_does_not_depend_on_the_frame_rate() {
        let mut coarse = hero(Race::Elf, Class::Mage);
        coarse.mana = 20.0;
        coarse.pay_attack();
        let mut fine = coarse.clone();
        coarse.regenerate(2.0);
        (0..200).for_each(|_| fine.regenerate(0.01));
        assert!((coarse.mana - fine.mana).abs() < 0.05);
    }

    #[test]
    fn a_large_reward_can_grant_several_levels() {
        let mut hero = hero(Race::Human, Class::Archer);
        hero.health = 1.0;
        assert_eq!(hero.gain_xp(81 + 116 + 5), 2);
        assert_eq!((hero.level, hero.xp), (3, 5));
        assert_eq!(hero.skill_points, 2);
        assert_eq!(hero.health, hero.max_health());
    }

    #[test]
    fn potions_are_kept_when_useless_and_never_overheal() {
        let mut hero = hero(Race::Human, Class::Archer);
        assert!(!hero.drink_health());
        assert_eq!(hero.health_potions, 1);
        hero.health -= 5.0;
        assert!(hero.drink_health());
        assert_eq!(hero.health, hero.max_health());
        assert_eq!(hero.health_potions, 0);
    }

    #[test]
    fn apples_are_eaten_when_hurt_and_can_be_given_away() {
        let mut hero = hero(Race::Human, Class::Archer);
        hero.health -= 2.0 * APPLE_RESTORES;
        assert!(!hero.eat_apple(), "there is none");
        hero.apples = 3;
        assert!(hero.eat_apple() && hero.eat_apple());
        assert_eq!(hero.health, hero.max_health());
        assert!(!hero.eat_apple(), "not hungry");
        assert!(hero.give_apple());
        assert!(!hero.give_apple());
    }

    #[test]
    fn every_level_takes_longer_than_the_one_before() {
        let mut hero = hero(Race::Human, Class::Mage);
        let mut steps = vec![];
        for _ in 0..30 {
            let needed = hero.xp_for_next_level();
            steps.push(needed);
            assert_eq!(hero.gain_xp(needed), 1);
        }
        let growth: Vec<_> = steps.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert!(growth.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn a_hero_from_before_there_were_skills_still_loads() {
        let hero = hero(Race::Elf, Class::Archer);
        let mut old = serde_json::to_value(&hero).unwrap();
        let fields = old.as_object_mut().unwrap();
        fields.remove("skills");
        fields.remove("practice");
        fields.remove("skill_points");
        fields.insert("unspent_points".into(), 3.into());
        let loaded: Hero = serde_json::from_value(old).unwrap();
        assert_eq!(loaded.skill_points, 3);
        assert_eq!(loaded.attributes, hero.attributes);
    }
}
