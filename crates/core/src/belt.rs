//! What is at hand without opening the pack: two weapons, and four slots for things to use.

use serde::{Deserialize, Serialize};

use crate::hero::Hero;
use crate::skill::SkillId;
use crate::weapon::WeaponId;

/// Something that a slot of the belt can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Usable {
    HealthPotion,
    ManaPotion,
    Apple,
    /// Thrown at beasts by whoever knows how to tame them.
    Rope,
}

impl Usable {
    pub const ALL: [Self; 4] = [
        Self::HealthPotion,
        Self::ManaPotion,
        Self::Apple,
        Self::Rope,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::HealthPotion => "Health potion",
            Self::ManaPotion => "Mana potion",
            Self::Apple => "Apple",
            Self::Rope => "Rope",
        }
    }
}

/// Which weapon is the primary and which the secondary one, and what lies in the other slots.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Belt {
    /// The weapon that is not in hand, as chosen by the player. It may have been sold since.
    other: Option<WeaponId>,
    /// Whether the secondary weapon is the one in hand.
    is_second_drawn: bool,
    usables: [Option<Usable>; Self::USABLES],
}

impl Default for Belt {
    fn default() -> Self {
        Self {
            other: None,
            is_second_drawn: false,
            usables: Usable::ALL.map(Some),
        }
    }
}

impl Belt {
    pub const WEAPONS: usize = 2;
    pub const USABLES: usize = 4;

    pub fn usables(&self) -> [Option<Usable>; Self::USABLES] {
        self.usables
    }

    /// The slot that something lies in.
    pub fn slot_of(&self, usable: Usable) -> Option<usize> {
        self.usables.iter().position(|held| *held == Some(usable))
    }

    /// Fills a slot or empties it. What already lies in another slot changes places with what was
    /// in this one.
    pub fn put(&mut self, slot: usize, usable: Option<Usable>) {
        if slot >= Self::USABLES {
            return;
        }
        if let Some(before) = usable.and_then(|usable| self.slot_of(usable)) {
            self.usables[before] = self.usables[slot];
        }
        self.usables[slot] = usable;
    }
}

impl Hero {
    /// How much there is of something for the belt.
    pub fn supply_of(&self, usable: Usable) -> u32 {
        match usable {
            Usable::HealthPotion => self.health_potions,
            Usable::ManaPotion => self.mana_potions,
            Usable::Apple => self.apples,
            Usable::Rope => self.knows(SkillId::Taming) as u32,
        }
    }

    /// The weapon that the hero can switch to. Until the player has chosen one, or when it is gone,
    /// that is the first in the pack that they can use.
    fn other_weapon(&self) -> Option<WeaponId> {
        let is_ready = |weapon: &WeaponId| {
            *weapon != self.equipped
                && self.weapons.contains(weapon)
                && weapon.usable_by(self.class)
        };
        let chosen = self.belt.other.filter(is_ready);
        chosen.or_else(|| self.weapons.iter().copied().find(is_ready))
    }

    /// The primary and the secondary weapon.
    pub fn arms(&self) -> [Option<WeaponId>; Belt::WEAPONS] {
        let mut arms = [Some(self.equipped), self.other_weapon()];
        if self.slot_in_hand() == 1 {
            arms.reverse();
        }
        arms
    }

    /// Whether the primary or the secondary weapon is in hand, as the number of its slot.
    pub fn slot_in_hand(&self) -> usize {
        (self.belt.is_second_drawn && self.other_weapon().is_some()) as usize
    }

    /// Returns false when there is no other weapon to switch to.
    pub fn switch_weapon(&mut self) -> bool {
        let Some(weapon) = self.other_weapon() else {
            return false;
        };
        let slot = self.slot_in_hand();
        self.belt.other = Some(self.equipped);
        self.equipped = weapon;
        self.belt.is_second_drawn = slot == 0;
        true
    }

    /// Draws a weapon that the hero can use. Unless it is the other one of the two at hand, it takes
    /// the slot of the one in hand.
    pub(crate) fn draw_weapon(&mut self, weapon: WeaponId) {
        let other = self.other_weapon();
        if weapon == self.equipped {
            return;
        }
        if other == Some(weapon) {
            self.switch_weapon();
            return;
        }
        self.belt.other = other;
        self.equipped = weapon;
    }

    /// Makes a weapon the primary or the secondary one. If it is the other of the two, they change
    /// places. Returns false, changing nothing, when that is not possible.
    pub fn arm(&mut self, slot: usize, weapon: WeaponId) -> bool {
        let is_ready = self.weapons.contains(&weapon) && weapon.usable_by(self.class);
        if slot >= Belt::WEAPONS || !is_ready {
            return false;
        }
        let mut arms = self.arms();
        let in_hand = self.slot_in_hand();
        if arms[1 - slot] == Some(weapon) {
            arms.reverse();
        } else {
            arms[slot] = Some(weapon);
        }
        // The only weapon cannot be put away.
        let Some(drawn) = arms[in_hand] else {
            return false;
        };
        self.equipped = drawn;
        self.belt.other = arms[1 - in_hand];
        true
    }

    /// Whoever has a single weapon left carries it as the primary one.
    pub(crate) fn tidy_belt(&mut self) {
        self.belt.is_second_drawn &= self.other_weapon().is_some();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Race};
    use WeaponId::{DragonboneGreatsword, IronSword, MoonlitKatanas, RustySword, SteelSword};

    fn hero(weapons: &[WeaponId]) -> Hero {
        let mut hero = Hero::new("Test".into(), Gender::Female, Race::Human, Class::Swordsman);
        for weapon in weapons {
            hero.receive_weapon(*weapon);
        }
        hero
    }

    #[test]
    fn the_first_other_weapon_found_is_the_secondary_one() {
        let mut hero = hero(&[]);
        assert_eq!(hero.arms(), [Some(RustySword), None]);
        assert!(!hero.switch_weapon());
        // Nobody but a samurai can do anything with these.
        hero.receive_weapon(MoonlitKatanas);
        assert_eq!(hero.arms(), [Some(RustySword), None]);
        hero.receive_weapon(SteelSword);
        hero.receive_weapon(IronSword);
        assert_eq!(hero.arms(), [Some(RustySword), Some(SteelSword)]);
    }

    #[test]
    fn switching_goes_back_and_forth_and_every_weapon_keeps_its_slot() {
        let mut hero = hero(&[SteelSword]);
        let arms = hero.arms();
        for (weapon, slot) in [(SteelSword, 1), (RustySword, 0), (SteelSword, 1)] {
            assert!(hero.switch_weapon());
            assert_eq!((hero.equipped, hero.slot_in_hand()), (weapon, slot));
            assert_eq!(hero.arms(), arms);
        }
    }

    #[test]
    fn a_weapon_from_the_pack_takes_the_place_of_the_one_in_hand() {
        let mut hero = hero(&[SteelSword, IronSword]);
        assert!(hero.equip(IronSword));
        assert_eq!(hero.arms(), [Some(IronSword), Some(SteelSword)]);
        // This one is at hand already.
        assert!(hero.equip(SteelSword));
        assert_eq!(hero.arms(), [Some(IronSword), Some(SteelSword)]);
        assert_eq!(hero.slot_in_hand(), 1);
        assert!(hero.equip(RustySword));
        assert_eq!(hero.arms(), [Some(IronSword), Some(RustySword)]);
        assert!(hero.equip(RustySword));
        assert_eq!(hero.slot_in_hand(), 1);
    }

    #[test]
    fn both_slots_can_be_filled_whichever_weapon_is_in_hand() {
        for is_second_drawn in [false, true] {
            let mut hero = hero(&[SteelSword, IronSword, DragonboneGreatsword]);
            if is_second_drawn {
                hero.switch_weapon();
            }
            assert!(hero.arm(0, IronSword));
            assert!(hero.arm(1, DragonboneGreatsword));
            let arms = [Some(IronSword), Some(DragonboneGreatsword)];
            assert_eq!(hero.arms(), arms);
            assert_eq!(Some(hero.equipped), arms[is_second_drawn as usize]);
            // The same weapon cannot be in both.
            assert!(hero.arm(0, DragonboneGreatsword));
            assert_eq!(hero.arms(), [arms[1], arms[0]]);
            assert_eq!(hero.slot_in_hand(), is_second_drawn as usize);
        }
    }

    #[test]
    fn what_cannot_be_wielded_cannot_be_put_at_hand() {
        let mut hero = hero(&[MoonlitKatanas]);
        let before = hero.clone();
        assert!(!hero.arm(1, MoonlitKatanas), "samurai only");
        assert!(!hero.arm(1, SteelSword), "not owned");
        assert!(!hero.arm(1, RustySword), "the only weapon stays in hand");
        assert!(!hero.arm(2, RustySword), "no such slot");
        assert_eq!(hero, before);
    }

    #[test]
    fn a_sold_weapon_leaves_its_slot_to_the_next() {
        let mut hero = hero(&[SteelSword, IronSword]);
        assert!(hero.arm(1, IronSword) && hero.switch_weapon());
        assert!(hero.sell_weapon(RustySword));
        assert_eq!(hero.arms(), [Some(SteelSword), Some(IronSword)]);
        assert!(hero.sell_weapon(SteelSword));
        assert_eq!(hero.arms(), [Some(IronSword), None]);
        hero.receive_weapon(SteelSword);
        assert_eq!(hero.arms(), [Some(IronSword), Some(SteelSword)]);
    }

    #[test]
    fn nothing_lies_in_two_slots_of_the_belt() {
        let mut belt = Belt::default();
        belt.put(0, Some(Usable::Apple));
        let (apple, potion) = (Some(Usable::Apple), Some(Usable::HealthPotion));
        assert_eq!(belt.usables()[0], apple);
        assert_eq!(belt.usables()[2], potion);
        belt.put(0, None);
        assert_eq!(belt.slot_of(Usable::Apple), None);
        belt.put(1, apple);
        assert_eq!(belt.slot_of(Usable::ManaPotion), None);
        assert_eq!(belt.usables(), [None, apple, potion, Some(Usable::Rope)]);
        belt.put(9, apple);
        assert_eq!(belt.slot_of(Usable::Apple), Some(1));
    }

    #[test]
    fn a_hero_from_before_there_was_a_belt_finds_everything_where_it_was() {
        let mut hero = hero(&[SteelSword]);
        hero.equipped = SteelSword;
        let mut old = serde_json::to_value(&hero).unwrap();
        assert!(old.as_object_mut().unwrap().remove("belt").is_some());
        let loaded: Hero = serde_json::from_value(old).unwrap();
        assert_eq!(loaded, hero);
        assert_eq!(loaded.arms(), [Some(SteelSword), Some(RustySword)]);
        assert_eq!(loaded.belt.usables(), Usable::ALL.map(Some));
    }
}
