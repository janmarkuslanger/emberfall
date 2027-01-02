//! Small things hidden in the far corners of the cities, for those who look behind the houses.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::adventure::{Adventure, Spoil};
use crate::places::PlaceId;

/// A niche in a wall that few people know of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nook {
    /// What the hero sees when they look into it.
    pub sight: &'static str,
    /// What they may take with them.
    pub gift: Spoil,
}

/// The nooks that the hero has emptied, by their city and their number in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Nooks(BTreeSet<(PlaceId, usize)>);

/// The nooks of a city, in the order in which its plan lists them.
pub fn nooks(city: PlaceId) -> &'static [Nook] {
    const fn nook(sight: &'static str, gift: Spoil) -> Nook {
        Nook { sight, gift }
    }
    use Spoil::{Gold, HealthPotions, ManaPotions, Ore};
    match city {
        PlaceId::Aldermark => {
            const {
                &[
                    nook(
                        "\"Here stood the first well of Aldermark. It was better than the new one.\"",
                        HealthPotions(1),
                    ),
                    nook(
                        "Somebody has scratched a line for every tax since the old king. The wall is full.",
                        Gold(24),
                    ),
                    nook(
                        "A tin soldier keeps watch over a purse. He has lost a leg, but not the purse.",
                        Gold(30),
                    ),
                ]
            }
        }
        PlaceId::Saltmere => {
            const {
                &[
                    nook(
                        "Nineteen candles, one for each who sailed with the Gull. One of them is new.",
                        ManaPotions(1),
                    ),
                    nook(
                        "A bottle with a letter: \"If you read this, I was too drunk to throw it far enough.\"",
                        Gold(18),
                    ),
                    nook(
                        "A harbour cat has buried fish bones here, and a coin for every winter.",
                        Gold(26),
                    ),
                ]
            }
        }
        PlaceId::Frosthold => {
            const {
                &[
                    nook(
                        "A cup of mead, frozen to the stone. \"For Father, when he comes down again.\"",
                        HealthPotions(1),
                    ),
                    nook(
                        "The old wall ends here. The mason has carved his own face into it, and it is cold.",
                        Ore(1),
                    ),
                    nook(
                        "Somebody has knitted a small hat for the saint in this niche. It suits her.",
                        Gold(22),
                    ),
                ]
            }
        }
        PlaceId::Elarion => {
            const {
                &[
                    nook(
                        "A leaf of beaten gold. \"Four hundred autumns with you. I would like some more.\"",
                        Gold(28),
                    ),
                    nook(
                        "A flute for a very small mouth. When the wind stands right, it plays by itself.",
                        ManaPotions(1),
                    ),
                    nook(
                        "Two names cut into the bark of a root. One of them belongs to a human.",
                        HealthPotions(1),
                    ),
                ]
            }
        }
        PlaceId::Greywater => {
            const {
                &[
                    nook(
                        "Marks of every flood, with years beside them. The highest is above your head.",
                        ManaPotions(1),
                    ),
                    nook(
                        "A wooden frog with a coin in its mouth. The coin is wet, and so is the frog.",
                        Gold(20),
                    ),
                    nook(
                        "A lamp for those who did not find the way through the reeds. Somebody fills it.",
                        HealthPotions(1),
                    ),
                ]
            }
        }
        PlaceId::Qaresh => {
            const {
                &[
                    nook(
                        "A bowl of water for strangers, and the sand in it is swept out every day.",
                        HealthPotions(1),
                    ),
                    nook(
                        "\"Whoever finds this has walked past eleven carpet sellers. Here is your prize.\"",
                        Gold(33),
                    ),
                    nook(
                        "A scorpion in amber. It looks as surprised as you are.",
                        ManaPotions(1),
                    ),
                ]
            }
        }
        PlaceId::Ironmoor => {
            const {
                &[
                    nook(
                        "A miner's lamp, and under it: \"They closed shaft nine. We did not all come out.\"",
                        Ore(2),
                    ),
                    nook(
                        "A horseshoe that somebody made for the first time. It would fit a table.",
                        Ore(1),
                    ),
                    nook(
                        "Wages, hidden from a husband, a landlord, or both.",
                        Gold(27),
                    ),
                ]
            }
        }
        PlaceId::Highspire => {
            const {
                &[
                    nook(
                        "An apprentice has written down the formula for silence here, and then a rude word.",
                        ManaPotions(2),
                    ),
                    nook(
                        "From here one sees the whole country. Somebody has left a cushion and a coin.",
                        Gold(21),
                    ),
                    nook(
                        "A star chart with one star too many. The ink around it has run, as if from tears.",
                        ManaPotions(1),
                    ),
                ]
            }
        }
        _ => &[],
    }
}

impl Adventure {
    /// Takes what is hidden in a nook. Returns `None` when there is nothing left in it.
    pub fn empty_nook(&mut self, city: PlaceId, number: usize) -> Option<Spoil> {
        let nook = nooks(city).get(number)?;
        if !self.nooks.0.insert((city, number)) {
            return None;
        }
        self.take(nook.gift);
        Some(nook.gift)
    }

    /// How many nooks of a city the hero has found.
    pub fn nooks_found(&self, city: PlaceId) -> usize {
        self.nooks.0.iter().filter(|(of, _)| *of == city).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Hero, Race};
    use crate::places::PlaceKind;
    use crate::world::{AreaId, AreaMap, CHUNK, PropKind};
    use std::collections::HashSet;

    fn cities() -> impl Iterator<Item = PlaceId> {
        let places = PlaceId::ALL.into_iter();
        places.filter(|place| place.info().kind == PlaceKind::City)
    }

    #[test]
    fn every_nook_of_a_city_holds_something_of_its_own() {
        let mut sights = HashSet::new();
        for city in cities() {
            let map = AreaMap::generate(7, AreaId::City(city));
            let (width, height) = map.size();
            let chunks =
                (0..=height / CHUNK).flat_map(|y| (0..=width / CHUNK).map(move |x| (x, y)));
            let mut numbers: Vec<_> = chunks
                .flat_map(|chunk| map.props_in_chunk(chunk))
                .filter(|prop| prop.kind == PropKind::Nook)
                .map(|prop| map.nook_at(prop).unwrap())
                .collect();
            numbers.sort();
            let all: Vec<_> = (0..nooks(city).len()).collect();
            assert_eq!(numbers, all, "{city:?}");
            assert_eq!(all.len(), 3, "{city:?}");
            assert!(nooks(city).iter().all(|nook| sights.insert(nook.sight)));
        }
    }

    #[test]
    fn a_nook_can_be_emptied_once() {
        let hero = Hero::new("Test".into(), Gender::Female, Race::Elf, Class::Archer);
        let mut adventure = Adventure::new(1, hero);
        let gold = adventure.hero.gold;
        let city = PlaceId::Qaresh;
        assert_eq!(adventure.empty_nook(city, 1), Some(Spoil::Gold(33)));
        assert_eq!(adventure.empty_nook(city, 1), None);
        assert_eq!(adventure.empty_nook(city, 3), None);
        assert_eq!(adventure.hero.gold, gold + 33);
        assert_eq!(adventure.nooks_found(city), 1);
        assert_eq!(adventure.nooks_found(PlaceId::Saltmere), 0);
    }

    #[test]
    fn saves_from_before_there_were_nooks_still_load() {
        let hero = Hero::new("Test".into(), Gender::Female, Race::Elf, Class::Archer);
        let mut adventure = Adventure::new(1, hero);
        adventure.empty_nook(PlaceId::Ironmoor, 2);
        let mut saved = serde_json::to_value(&adventure).unwrap();
        assert_eq!(
            serde_json::from_value::<Adventure>(saved.clone()).unwrap(),
            adventure
        );
        saved.as_object_mut().unwrap().remove("nooks");
        let old: Adventure = serde_json::from_value(saved).unwrap();
        assert_eq!(old.nooks_found(PlaceId::Ironmoor), 0);
    }
}
