//! When people sleep, and where.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use super::{PersonId, Presence};
use crate::daytime::is_between;
use crate::world::{AreaId, BuildingId, PropKind, beds, distance, floor_space};

/// Where somebody spends the night.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Berth {
    /// In a bed, by the tile of the bed.
    Bed(BuildingId, (i32, i32)),
    /// On the floor of a crowded house.
    Floor(BuildingId, (i32, i32)),
    /// Right where they spend their day.
    Rough,
}

/// Everybody's place for the night. It does not depend on the world of a hero.
static BERTHS: LazyLock<HashMap<PersonId, Berth>> = LazyLock::new(assign_berths);

impl PersonId {
    /// From when to when they sleep, in hours. Some never do, as far as anybody knows.
    pub fn sleep(self) -> Option<(u32, u32)> {
        use PersonId::*;
        let person = self.info();
        // Whoever waits for the hero, hides or is held somewhere does not get much sleep.
        let is_restless = matches!(person.presence, Presence::During(..) | Presence::At(..));
        // Nor does the sea, and somebody has to count its sails.
        let counts_sails = self == Aslaug;
        if is_restless || self.guards_a_gate() || counts_sails || self.keeps_an_inn() {
            return None;
        }
        // Lamps, stars, the traffic of the desert and other people's locks belong to the night.
        if matches!(
            self,
            Ludger
                | Fenna
                | Sverre
                | OldWick
                | Sunniva
                | Jalil
                | Mahin
                | Hormoz
                | Melchior
                | Seraphine
                | Hesper
                | Aleit
        ) {
            return Some((7, 15));
        }
        // A little earlier or later than the neighbours.
        let shift = self as u32 % 3;
        Some(if person.is_child {
            (20, 7)
        } else if person.indoors == Some(PropKind::Tavern) {
            (1, 9 + shift)
        } else if person.is_old {
            (20 + shift, 5)
        } else {
            (21 + shift, 5 + shift)
        })
    }

    /// A gate is never left alone.
    fn guards_a_gate(self) -> bool {
        use PersonId::*;
        matches!(
            self,
            Runa | Einar | Saelith | Merryn | Dankmar | Kamila | Torhild
        )
    }

    /// Whether they belong to the watch of a city.
    pub fn is_guard(self) -> bool {
        use PersonId::*;
        self.guards_a_gate() || matches!(self, Ansgar | Celan | Ermengard | Ivo)
    }

    /// Innkeepers sleep with one ear open.
    pub fn keeps_an_inn(self) -> bool {
        use PersonId::*;
        matches!(
            self,
            Hedda
                | Rosamund
                | Gudula
                | Ragna
                | Wilmot
                | Kerensa
                | Goli
                | Mechthild
                | Fridolin
                | Adelind
        )
    }

    pub fn is_asleep(self, hour: f32) -> bool {
        self.sleep().is_some_and(|sleep| is_between(hour, sleep))
    }

    /// Where they sleep, for those who do.
    pub fn berth(self) -> Option<Berth> {
        BERTHS.get(&self).copied()
    }

    /// The area and the tile they sleep on.
    pub fn sleeps_at(self) -> Option<(AreaId, (i32, i32))> {
        Some(match self.berth()? {
            Berth::Bed(building, tile) | Berth::Floor(building, tile) => {
                (AreaId::Interior(building), tile)
            }
            Berth::Rough => (self.area(), self.tile()),
        })
    }

    /// Where the way home begins: their door, or where they stand.
    fn threshold(self) -> (i32, i32) {
        self.building()
            .map_or_else(|| self.tile(), BuildingId::doorstep)
    }
}

/// From when to when somebody without a name is not about, in hours. `pick` tells them apart.
pub fn absence(area: AreaId, pick: usize) -> Option<(u32, u32)> {
    let shift = pick as u32 % 3;
    let kind = match area {
        AreaId::Interior(building) => Some(building.kind()),
        _ => None,
    };
    match kind {
        // Few drink in the morning, and many in the evening.
        Some(PropKind::Tavern) if pick.is_multiple_of(3) => Some((1, 11)),
        Some(PropKind::Tavern) => Some((2, 16 + shift)),
        // Somebody always keeps watch, or keeps the candles burning.
        Some(PropKind::Barracks | PropKind::Temple) if pick.is_multiple_of(2) => None,
        Some(PropKind::Shop | PropKind::Smithy | PropKind::Warehouse) => Some((20, 7)),
        // Nor does a city ever sleep as a whole.
        None if pick.is_multiple_of(7) => None,
        _ => Some((20 + shift, 5 + shift)),
    }
}

/// The beds of a building that nobody with a name sleeps in.
pub fn spare_beds(building: BuildingId) -> Vec<(i32, i32)> {
    let mut beds = beds(building);
    beds.retain(|tile| {
        !BERTHS
            .values()
            .any(|berth| *berth == Berth::Bed(building, *tile))
    });
    beds
}

/// Everybody gets the closest free bed: first those who live in a house with one, then the
/// neighbours. When all beds are taken, there is the floor.
fn assign_berths() -> HashMap<PersonId, Berth> {
    let mut assigned = HashMap::new();
    let mut taken = HashSet::new();
    let sleepers = || PersonId::ALL.into_iter().filter(|p| p.sleep().is_some());
    let at_home = sleepers().filter(|person| person.building().is_some());
    let others = sleepers().filter(|person| person.building().is_none());
    for person in at_home.chain(others) {
        let from = person.threshold();
        let mut homes: Vec<_> = BuildingId::all_in(person.info().home)
            .into_iter()
            .filter(|(building, kind, _)| {
                matches!(kind, PropKind::House | PropKind::TownHouse)
                    || person.building() == Some(*building)
            })
            .map(|(building, ..)| building)
            .collect();
        homes.sort_by(|a, b| {
            let own = |building| person.building() != Some(building);
            let away = |building: BuildingId| distance(building.doorstep(), from);
            own(*a).cmp(&own(*b)).then(away(*a).total_cmp(&away(*b)))
        });
        // The beggar has nowhere to go.
        if person == PersonId::Hollis {
            homes.clear();
        }
        let beds = homes.iter().flat_map(|home| {
            let tiles = beds(*home).into_iter();
            tiles.map(|tile| Berth::Bed(*home, tile))
        });
        let floors = homes.iter().flat_map(|home| {
            let tiles = floor_space(*home).into_iter();
            tiles.map(|tile| Berth::Floor(*home, tile))
        });
        let berth = beds.chain(floors).find(|berth| !taken.contains(berth));
        taken.extend(berth);
        assigned.insert(person, berth.unwrap_or(Berth::Rough));
    }
    assigned
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::{PlaceId, PlaceKind};

    #[test]
    fn everybody_who_sleeps_has_a_place_of_their_own() {
        let mut taken = HashSet::new();
        for person in PersonId::ALL {
            assert_eq!(person.berth().is_some(), person.sleep().is_some());
            match person.berth() {
                None | Some(Berth::Rough) => {}
                Some(berth) => assert!(taken.insert(berth), "{person:?} shares {berth:?}"),
            }
        }
    }

    #[test]
    fn only_those_without_a_house_near_them_sleep_rough() {
        for person in PersonId::ALL {
            if person.berth() == Some(Berth::Rough) && person != PersonId::Hollis {
                let kind = person.info().home.info().kind;
                let has_houses = kind.is_settled() || kind == PlaceKind::Cabin;
                assert!(!has_houses, "{person:?} has to sleep outside");
            }
        }
    }

    #[test]
    fn taverns_fill_in_the_evening_and_streets_empty() {
        let about = |area, hour| {
            let picks = (0..42).filter(|pick| {
                absence(area, *pick).is_none_or(|absence| !is_between(hour, absence))
            });
            picks.count()
        };
        let street = AreaId::City(PlaceId::Aldermark);
        let inn = BuildingId::find(PlaceId::Aldermark, PropKind::Tavern).unwrap();
        let inn = AreaId::Interior(inn);
        assert_eq!(about(street, 12.0), 42);
        assert!((1..10).contains(&about(street, 2.0)));
        assert!(about(inn, 20.0) > about(inn, 12.0) && about(inn, 5.0) == 0);
    }

    #[test]
    fn a_barracks_has_beds_to_spare() {
        let barracks = BuildingId::find(PlaceId::Aldermark, PropKind::Barracks).unwrap();
        assert!(spare_beds(barracks).len() > 4);
    }

    #[test]
    fn whoever_waits_for_the_hero_stays_up() {
        for person in PersonId::ALL {
            if matches!(
                person.info().presence,
                Presence::During(..) | Presence::At(..)
            ) {
                assert_eq!(person.sleep(), None, "{person:?}");
            }
        }
    }

    #[test]
    fn everybody_is_up_for_at_least_half_of_the_day() {
        for person in PersonId::ALL {
            let up = (0..24).filter(|hour| !person.is_asleep(*hour as f32));
            assert!(up.count() >= 12, "{person:?}");
        }
    }

    #[test]
    fn late_in_the_afternoon_everybody_can_be_met() {
        for person in PersonId::ALL {
            assert!(!person.is_asleep(17.0), "{person:?}");
        }
    }

    #[test]
    fn a_city_is_asleep_at_three_except_for_those_who_work_then() {
        let asleep = |hour: f32| {
            let people = PersonId::ALL.into_iter();
            people.filter(|person| person.is_asleep(hour)).count()
        };
        assert!(asleep(3.0) > 200 && asleep(12.0) < 13);
        assert!(!PersonId::Ludger.is_asleep(3.0) && PersonId::Ludger.is_asleep(10.0));
        assert!(!PersonId::Hedda.is_asleep(3.0));
    }
}
