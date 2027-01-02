//! The hours of the day and what they mean for doors, shops and a tired hero.

use serde::{Deserialize, Serialize};

use crate::adventure::Adventure;
use crate::hero::Hero;
use crate::people::PersonId;
use crate::world::{AreaId, BuildingId, PropKind};

/// Length of a full day in seconds of play.
pub const DAY_LENGTH: f32 = 30.0 * 60.0;
pub const HOUR: f32 = DAY_LENGTH / 24.0;

/// When people lock their doors, and when they open them again.
const LOCKED: (u32, u32) = (22, 6);
/// When things are for sale. Inns do not care.
pub const TRADE: (u32, u32) = (8, 20);
const BED_PRICE: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Daytime {
    Morning,
    Day,
    Evening,
    Night,
}

impl Daytime {
    pub const ALL: [Self; 4] = [Self::Morning, Self::Day, Self::Evening, Self::Night];

    pub fn at(hour: f32) -> Self {
        match hour {
            5.0..9.0 => Self::Morning,
            9.0..18.0 => Self::Day,
            18.0..22.0 => Self::Evening,
            _ => Self::Night,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Morning => "Morning",
            Self::Day => "Day",
            Self::Evening => "Evening",
            Self::Night => "Night",
        }
    }

    /// The hour at which it begins.
    pub fn begins(self) -> u32 {
        match self {
            Self::Morning => 5,
            Self::Day => 9,
            Self::Evening => 18,
            Self::Night => 22,
        }
    }
}

/// Whether an hour lies in a span of the day, which may go past midnight.
pub fn is_between(hour: f32, (from, to): (u32, u32)) -> bool {
    let (from, to) = (from as f32, to as f32);
    if from <= to {
        (from..to).contains(&hour)
    } else {
        hour >= from || hour < to
    }
}

/// How much light comes from the sky, from 0 by night to 1 by day.
pub fn sunlight(hour: f32) -> f32 {
    let rise = (hour - 4.5) / 3.0;
    let fall = (21.5 - hour) / 3.5;
    let share = rise.min(fall).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Where the hero can lie down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Bedding {
    /// A room at an inn, for gold.
    Inn,
    Bed,
    Hay,
    /// On the ground beside a fire.
    Fire,
}

impl Bedding {
    /// Hours of sleep after which even a badly wounded hero is well again.
    fn hours_to_recover(self) -> f32 {
        match self {
            Self::Inn => 5.0,
            Self::Bed => 7.0,
            Self::Hay => 9.0,
            Self::Fire => 12.0,
        }
    }

    pub fn price(self, hero: &Hero) -> u32 {
        match self {
            Self::Inn => hero.haggled(BED_PRICE),
            _ => 0,
        }
    }
}

impl BuildingId {
    /// Whether nobody without business there gets in by night.
    fn is_private(self) -> bool {
        !matches!(
            self.kind(),
            PropKind::Tavern | PropKind::Temple | PropKind::Barracks | PropKind::Barn
        )
    }
}

impl Adventure {
    /// The time of day in hours, from 0 up to 24.
    pub fn hour(&self) -> f32 {
        self.clock / HOUR
    }

    pub fn daytime(&self) -> Daytime {
        Daytime::at(self.hour())
    }

    /// Whether somebody is asleep right now. Whoever travels with the hero is not.
    pub fn is_asleep(&self, person: PersonId) -> bool {
        person.is_asleep(self.hour())
            && !self
                .journal
                .company()
                .any(|(_, companion)| companion.person == person)
    }

    /// Whether the front door of a building is locked. It is not while somebody is up behind it.
    pub fn is_locked(&self, building: BuildingId) -> bool {
        is_between(self.hour(), LOCKED)
            && building.is_private()
            && !PersonId::ALL.into_iter().any(|person| {
                person.info().home == building.place
                    && !self.is_asleep(person)
                    && person.building() == Some(building)
                    && person.is_present(&self.journal)
            })
    }

    /// Whether somebody who sells things does so at this hour.
    pub fn is_trading(&self, person: PersonId) -> bool {
        person.keeps_an_inn() || is_between(self.hour(), TRADE)
    }

    /// Sleeps or waits until an hour comes round. Returns false, changing nothing, when the hero
    /// cannot afford the bed.
    pub fn rest(&mut self, bedding: Bedding, until: u32) -> bool {
        let Some(gold) = self.hero.gold.checked_sub(bedding.price(&self.hero)) else {
            return false;
        };
        self.hero.gold = gold;
        let hours = self.hours_until(until);
        self.pass_time(hours * HOUR);
        // Adding up hours must not end a moment before the one that was asked for.
        self.clock = until as f32 * HOUR;
        let share = (hours / bedding.hours_to_recover()).min(1.0);
        let hero = &mut self.hero;
        let (health, mana) = (hero.max_health(), hero.max_mana());
        hero.health = (hero.health + health * share).min(health);
        hero.mana = (hero.mana + mana * share).min(mana);
        true
    }

    /// How many hours it is until an hour of the day, at least a part of one and at most a day.
    pub fn hours_until(&self, hour: u32) -> f32 {
        let wait = (hour as f32 - self.hour()).rem_euclid(24.0);
        if wait > 0.0 { wait } else { 24.0 }
    }

    /// Why something cannot be done yet, if somebody is asleep or a door is locked.
    pub fn obstacle(&self, area: AreaId, person: Option<PersonId>) -> Option<String> {
        if let Some((_, until)) = person.and_then(PersonId::sleep)
            && person.is_some_and(|person| self.is_asleep(person))
        {
            return Some(format!("asleep until {until}:00"));
        }
        match area {
            AreaId::Interior(building) if self.area != area && self.is_locked(building) => {
                Some(format!("locked until {}:00", LOCKED.1))
            }
            _ => None,
        }
    }
}

/// An hour as a clock shows it, to the nearest ten minutes that have passed.
pub fn clock_face(hour: f32) -> String {
    let minutes = (hour * 60.0) as u32 / 10 * 10;
    format!("{}:{:02}", minutes / 60 % 24, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Race};
    use crate::places::PlaceId;

    fn at(hour: f32) -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Mage);
        let mut adventure = Adventure::new(1, hero);
        adventure.skip_prologue();
        adventure.clock = hour * HOUR;
        adventure
    }

    #[test]
    fn a_day_is_bright_at_noon_and_dark_at_midnight_with_something_between() {
        assert_eq!((sunlight(12.0), sunlight(0.0)), (1.0, 0.0));
        for hour in [6.0, 20.0] {
            assert!((0.1..0.9).contains(&sunlight(hour)), "at {hour}");
        }
        for daytime in Daytime::ALL {
            assert_eq!(Daytime::at(daytime.begins() as f32), daytime);
        }
    }

    #[test]
    fn spans_go_past_midnight() {
        for (hour, is_night) in [(21.9, false), (22.0, true), (0.0, true), (6.0, false)] {
            assert_eq!(is_between(hour, LOCKED), is_night, "at {hour}");
        }
    }

    #[test]
    fn clocks_show_steps_of_ten_minutes() {
        assert_eq!(clock_face(0.0), "0:00");
        assert_eq!(clock_face(19.72), "19:40");
        assert_eq!(clock_face(23.999), "23:50");
    }

    #[test]
    fn a_night_at_an_inn_costs_gold_and_heals() {
        let mut adventure = at(21.0);
        adventure.hero.health = 1.0;
        adventure.hero.gold = 5;
        assert!(!adventure.rest(Bedding::Inn, 6));
        assert_eq!((adventure.hour(), adventure.hero.health), (21.0, 1.0));
        adventure.hero.gold = 10;
        assert!(adventure.rest(Bedding::Inn, 6));
        assert_eq!((adventure.hour(), adventure.hero.gold), (6.0, 4));
        assert_eq!(adventure.hero.health, adventure.hero.max_health());
    }

    #[test]
    fn a_short_rest_by_a_fire_heals_little() {
        let mut adventure = at(12.0);
        adventure.hero.health = 1.0;
        assert!(adventure.rest(Bedding::Fire, 18));
        let share = adventure.hero.health / adventure.hero.max_health();
        assert!((0.4..0.7).contains(&share), "{share}");
    }

    #[test]
    fn a_rest_never_takes_longer_than_a_day() {
        let mut adventure = at(6.0);
        assert_eq!(adventure.hours_until(6), 24.0);
        assert!(adventure.rest(Bedding::Hay, 6));
        assert_eq!(adventure.hour(), 6.0);
    }

    #[test]
    fn homes_are_locked_by_night_and_inns_are_not() {
        let place = PlaceId::Hearthvale;
        let home = BuildingId::nth(place, PropKind::House, 2).unwrap();
        let inn = BuildingId::find(PlaceId::Aldermark, PropKind::Tavern).unwrap();
        assert!(!at(12.0).is_locked(home));
        assert!(at(23.0).is_locked(home) && !at(23.0).is_locked(inn));
        let mut adventure = at(23.0);
        assert!(adventure.obstacle(AreaId::Interior(home), None).is_some());
        // Whoever is inside already has no door in the way.
        adventure.area = AreaId::Interior(home);
        assert_eq!(adventure.obstacle(AreaId::Interior(home), None), None);
    }

    #[test]
    fn a_door_is_open_as_long_as_somebody_is_up_behind_it() {
        // The astronomers work while others sleep.
        let tower = PersonId::Mahin.building().unwrap();
        for hour in [0.0, 3.0, 12.0, 20.0] {
            assert!(!at(hour).is_locked(tower), "at {hour}");
        }
    }

    #[test]
    fn shops_close_and_innkeepers_do_not() {
        for (hour, is_open) in [(7.0, false), (12.0, true), (21.0, false)] {
            assert_eq!(at(hour).is_trading(PersonId::Bram), is_open, "at {hour}");
            assert!(at(hour).is_trading(PersonId::Hedda));
        }
    }
}
