//! What the hero wears against blows.

use serde::{Deserialize, Serialize};

use crate::hero::Hero;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Coat {
    BearFur,
}

/// Gold and bear hides for a coat.
pub const COAT_PRICE: (u32, u32) = (80, 3);

impl Coat {
    pub fn name(self) -> &'static str {
        match self {
            Self::BearFur => "Bear Fur Coat",
        }
    }

    /// The share of damage that it keeps off.
    pub fn protection(self) -> f32 {
        match self {
            Self::BearFur => 0.12,
        }
    }
}

impl Hero {
    /// The share of damage that gets through what the hero wears.
    pub(crate) fn unsheltered(&self) -> f32 {
        1.0 - self.coat.map_or(0.0, Coat::protection)
    }

    /// Has a coat made of bear hides and puts it on. Returns false, changing nothing, without the
    /// hides or the gold, or when there is one already.
    pub fn order_coat(&mut self) -> bool {
        let (gold, hides) = COAT_PRICE;
        if self.coat.is_some() || self.gold < gold || self.hides < hides {
            return false;
        }
        self.gold -= gold;
        self.hides -= hides;
        self.coat = Some(Coat::BearFur);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Race};

    #[test]
    fn a_coat_takes_hides_and_gold_and_keeps_off_blows() {
        let mut hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Archer);
        let (gold, hides) = COAT_PRICE;
        let bare = hero.clone().suffer(50.0);
        (hero.gold, hero.hides) = (gold, hides - 1);
        assert!(!hero.order_coat(), "too few hides");
        (hero.gold, hero.hides) = (gold - 1, hides);
        assert!(!hero.order_coat(), "too little gold");
        (hero.gold, hero.hides) = (gold, 2 * hides);
        assert!(hero.order_coat());
        assert_eq!((hero.gold, hero.hides), (0, hides));
        hero.gold = gold;
        assert!(!hero.order_coat(), "one is enough");
        assert!(hero.suffer(50.0) < bare);
    }
}
