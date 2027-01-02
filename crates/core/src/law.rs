//! Crimes, and what comes of them. Every city has a watch and keeps its own list of what the hero
//! owes. Nobody is ever killed over it: whoever loses a fight in a town lies there for a while.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::adventure::{Adventure, Spoil};
use crate::daytime::{DAY_LENGTH, HOUR};
use crate::guild::GuildId;
use crate::noise::Rng;
use crate::people::PersonId;
use crate::places::{PlaceId, PlaceKind};
use crate::skill::SkillId;
use crate::world::{
    AreaId, BuildingId, PropKind, Shore, cell_door, distance, tile_at, tile_centre,
};

/// Seconds until somebody who was knocked out is back on their feet.
pub const KNOCKED_OUT: f32 = 120.0;
/// Days until the thieves have forgiven a hero who beats up people.
const DISGRACE: u32 = 5;
/// What a day takes off a bounty: at least as much gold, and at least that share of it.
const FORGOTTEN: (u32, f32) = (10, 0.1);
/// The hour at which the cell is opened in the morning.
const RELEASE: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Crime {
    BreakingIn,
    Pickpocketing,
    Strongbox,
    Assault,
    /// Raising a hand against the watch.
    Resistance,
    Jailbreak,
}

impl Crime {
    pub const ALL: [Self; 6] = [
        Self::BreakingIn,
        Self::Pickpocketing,
        Self::Strongbox,
        Self::Assault,
        Self::Resistance,
        Self::Jailbreak,
    ];

    /// What the watch writes down.
    pub fn label(self) -> &'static str {
        match self {
            Self::BreakingIn => "Breaking in",
            Self::Pickpocketing => "Theft",
            Self::Strongbox => "Breaking a strongbox",
            Self::Assault => "Assault",
            Self::Resistance => "Assault on the watch",
            Self::Jailbreak => "Escape from the cell",
        }
    }

    /// Gold on the head of a hero. More is expected of somebody with a name.
    pub fn bounty(self, level: u32) -> u32 {
        let (flat, per_level) = match self {
            Self::BreakingIn => (30, 0),
            Self::Pickpocketing => (20, 5),
            Self::Strongbox => (100, 15),
            Self::Assault => (80, 10),
            Self::Resistance => (150, 20),
            Self::Jailbreak => (60, 10),
        };
        flat + per_level * level
    }
}

/// What a crime has added to a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Charge {
    pub crime: Crime,
    /// Whose watch has heard of it.
    pub city: PlaceId,
    /// What the hero owes there by now.
    pub bounty: u32,
}

impl fmt::Display for Charge {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (crime, city) = (self.crime.label(), self.city.info().name);
        write!(f, "{crime}. Bounty in {city}: {} gold", self.bounty)
    }
}

/// Somebody who lies where they were beaten.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Knockout {
    area: AreaId,
    position: (f32, f32),
    /// Seconds until they get up.
    left: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Record {
    /// What the hero owes in each city. Never 0.
    bounties: BTreeMap<PlaceId, u32>,
    /// The city whose cell the hero sits in.
    cell: Option<PlaceId>,
    knocked_out: BTreeMap<PersonId, Knockout>,
    /// Days until the thieves' guild helps the hero again.
    disgrace: u32,
}

impl Record {
    pub(crate) fn pass(&mut self, seconds: f32, days: u32) {
        self.knocked_out.retain(|_, knockout| {
            knockout.left -= seconds;
            knockout.left > 0.0
        });
        self.disgrace = self.disgrace.saturating_sub(days);
        let (least, share) = FORGOTTEN;
        for _ in 0..days {
            self.bounties.retain(|_, bounty| {
                let less = least.max((*bounty as f32 * share) as u32);
                *bounty = bounty.saturating_sub(less);
                *bounty > 0
            });
        }
    }

    /// Whether all of it is possible, which an edited save file cannot be trusted with.
    pub(crate) fn is_valid(&self) -> bool {
        let mut cities = self.bounties.keys().chain(&self.cell);
        cities.all(|city| city.info().kind == PlaceKind::City)
            && self.knocked_out.values().all(|knockout| {
                let (x, y) = knockout.position;
                knockout.area.is_valid()
                    && x.is_finite()
                    && y.is_finite()
                    && (0.0..=KNOCKED_OUT).contains(&knockout.left)
            })
    }
}

impl PlaceId {
    /// The city whose watch hears of what happens in a place. Nobody keeps the law in the wilds, or
    /// where the orcs rule.
    pub fn court(self) -> Option<Self> {
        let place = self.info();
        if !place.kind.is_settled() || Shore::of(place.tile) == Shore::Orcland {
            return None;
        }
        let cities = Self::ALL.into_iter();
        cities
            .filter(|city| city.info().kind == PlaceKind::City)
            .min_by(|a, b| {
                let away = |city: &Self| distance(city.info().tile, place.tile);
                away(a).total_cmp(&away(b))
            })
    }

    /// Where a city keeps its prisoners.
    pub fn gaol(self) -> Option<BuildingId> {
        // In Saltmere, the gaoler has a barracks to himself.
        let number = (self == Self::Saltmere) as usize;
        BuildingId::nth(self, PropKind::Barracks, number)
    }
}

impl Adventure {
    /// What the hero owes in a city.
    pub fn bounty_in(&self, city: PlaceId) -> u32 {
        self.record.bounties.get(&city).copied().unwrap_or(0)
    }

    /// Every city in which the hero owes something, and how much.
    pub fn bounties(&self) -> impl Iterator<Item = (PlaceId, u32)> + '_ {
        let bounties = self.record.bounties.iter();
        bounties.map(|(city, bounty)| (*city, *bounty))
    }

    /// The city whose watch is responsible where the hero is.
    pub fn court(&self) -> Option<PlaceId> {
        self.area.place()?.court()
    }

    /// Whether the watch of a city no longer takes gold and comes for the hero on sight.
    pub fn is_hunted_in(&self, city: PlaceId) -> bool {
        self.bounty_in(city) >= 120 + 18 * self.hero.level
    }

    /// Puts a crime that somebody has seen on the list. Returns `None` where there is no law.
    pub fn commit(&mut self, crime: Crime, place: PlaceId) -> Option<Charge> {
        let city = place.court()?;
        let bounty = self.record.bounties.entry(city).or_default();
        *bounty += crime.bounty(self.hero.level);
        Some(Charge {
            crime,
            city,
            bounty: *bounty,
        })
    }

    /// Pays what the hero owes in a city. Returns false, changing nothing, when they owe nothing,
    /// cannot afford it or have done too much.
    pub fn pay_fine(&mut self, city: PlaceId) -> bool {
        !self.is_hunted_in(city) && self.pay_off(city, self.bounty_in(city))
    }

    fn pay_off(&mut self, city: PlaceId, price: u32) -> bool {
        let Some(rest) = self.hero.gold.checked_sub(price) else {
            return false;
        };
        if self.record.bounties.remove(&city).is_none() {
            return false;
        }
        self.hero.gold = rest;
        true
    }

    /// Days until the thieves' guild talks to the hero about bounties again.
    pub fn disgrace(&self) -> u32 {
        self.record.disgrace
    }

    /// For how much the thieves' guild makes a list disappear. Every rank makes it cheaper.
    /// Returns `None` if the hero owes nothing there, is no member or in disgrace.
    pub fn bribe_for(&self, city: PlaceId) -> Option<u32> {
        let rank = GuildId::Thieves.rank(&self.journal);
        let bounty = self.bounty_in(city);
        if rank == 0 || bounty == 0 || self.record.disgrace > 0 {
            return None;
        }
        Some((bounty * (85 - 10 * rank)).div_ceil(100))
    }

    /// Lets the thieves' guild take care of it, no matter how bad it is.
    pub fn bribe(&mut self, city: PlaceId) -> bool {
        self.bribe_for(city)
            .is_some_and(|price| self.pay_off(city, price))
    }

    /// Whether somebody will not trade with the hero because the watch is after them.
    pub fn is_shunned_by(&self, person: PersonId) -> bool {
        let city = person.info().home.court();
        city.is_some_and(|city| self.is_hunted_in(city))
    }

    /// Whether the hero could raise a hand against somebody. Never against children, nor against
    /// those who travel with them.
    pub fn can_attack(&self, person: PersonId) -> bool {
        let mut company = self.journal.company();
        !person.info().is_child
            && !self.is_asleep(person)
            && !self.is_knocked_out(person)
            && company.all(|(_, mate)| mate.person != person)
    }

    pub fn is_knocked_out(&self, person: PersonId) -> bool {
        self.record.knocked_out.contains_key(&person)
    }

    /// Everybody who was knocked out in the area where the hero is, and where they lie.
    pub fn unconscious(&self) -> impl Iterator<Item = (PersonId, (f32, f32))> + '_ {
        let lying = self.record.knocked_out.iter();
        lying
            .filter(|(_, knockout)| knockout.area == self.area)
            .map(|(person, knockout)| (*person, knockout.position))
    }

    /// Leaves somebody unconscious where they stood. Thieves have no respect for that.
    pub fn knock_out(&mut self, person: PersonId, position: (f32, f32)) {
        let knockout = Knockout {
            area: self.area,
            position,
            left: KNOCKED_OUT,
        };
        self.record.knocked_out.insert(person, knockout);
        if !person.is_guard() {
            self.record.disgrace = DISGRACE;
        }
    }

    /// Whether somebody lies there with something left in their pockets.
    pub fn can_rob(&self, person: PersonId) -> bool {
        self.is_knocked_out(person) && !self.has_robbed(person)
    }

    /// Empties the pockets of somebody who cannot object. That takes no skill.
    pub fn rob(&mut self, person: PersonId, dice: &mut Rng) -> Option<Vec<Spoil>> {
        let can_rob = self.can_rob(person);
        can_rob.then(|| self.empty_pockets(person, dice))
    }

    /// The city whose cell the hero sits in.
    pub fn prisoner_of(&self) -> Option<PlaceId> {
        self.record.cell
    }

    /// Days that the hero has to sit for what they owe in a city.
    pub fn sentence_in(&self, city: PlaceId) -> u32 {
        let bounty = self.bounty_in(city);
        if self.is_hunted_in(city) {
            3
        } else if bounty >= Crime::Assault.bounty(self.hero.level) {
            2
        } else {
            1
        }
    }

    /// Locks the hero up. Somebody has looked after the worst of their wounds.
    pub fn imprison(&mut self, city: PlaceId) {
        let Some((gaol, (x, y))) = city.gaol().and_then(|gaol| Some((gaol, cell_door(gaol)?)))
        else {
            return;
        };
        self.dismount();
        self.beach();
        self.record.cell = Some(city);
        self.area = AreaId::Interior(gaol);
        self.position = tile_centre((x, y + 1));
        self.hero.health = self.hero.health.max(self.hero.max_health() / 2.0);
    }

    /// Sits it out. The list is clean afterwards, but a cell is no place to practise anything.
    pub fn serve_sentence(&mut self) {
        let Some(city) = self.record.cell.take() else {
            return;
        };
        self.pass_time(self.sentence_in(city) as f32 * DAY_LENGTH);
        self.clock = RELEASE as f32 * HOUR;
        self.record.bounties.remove(&city);
        self.hero.get_rusty();
        if let Some(gaol) = city.gaol() {
            self.area = gaol.surroundings();
            self.position = tile_centre(gaol.doorstep());
        }
    }

    /// Picks the lock of the cell from the inside. An empty cell is always noticed. Returns
    /// `None`, changing nothing, when the hero sits in none or cannot pick locks.
    pub fn break_out(&mut self) -> Option<Charge> {
        let city = self.record.cell?;
        if !self.hero.knows(SkillId::Lockpicking) {
            return None;
        }
        self.record.cell = None;
        let (x, y) = tile_at(self.position.0, self.position.1);
        let (x, y) = city.gaol().and_then(cell_door).unwrap_or((x, y));
        self.position = tile_centre((x, y - 1));
        self.commit(Crime::Jailbreak, city)
    }

    /// Whoever turns up somewhere else is no longer in a cell.
    pub(crate) fn leave_cell(&mut self) {
        self.record.cell = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Hero, Race};
    use crate::world::AreaMap;

    fn adventure() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Archer);
        Adventure::new(1, hero)
    }

    fn cities() -> impl Iterator<Item = PlaceId> {
        let places = PlaceId::ALL.into_iter();
        places.filter(|place| place.info().kind == PlaceKind::City)
    }

    #[test]
    fn villages_answer_to_the_nearest_city_and_the_wilds_to_nobody() {
        for city in cities() {
            assert_eq!(city.court(), Some(city));
        }
        assert_eq!(PlaceId::Hearthvale.court(), Some(PlaceId::Aldermark));
        assert_eq!(PlaceId::WolfDen.court(), None);
        assert_eq!(PlaceId::Lastanchor.court(), None, "across the sea");
        let mut adventure = adventure();
        assert_eq!(adventure.commit(Crime::Assault, PlaceId::WolfDen), None);
        assert_eq!(adventure.bounties().count(), 0);
        let charge = adventure.commit(Crime::BreakingIn, PlaceId::Hearthvale);
        assert_eq!(charge.unwrap().city, PlaceId::Aldermark);
        assert_eq!(adventure.bounty_in(PlaceId::Aldermark), 30);
        assert_eq!(adventure.bounty_in(PlaceId::Saltmere), 0);
    }

    #[test]
    fn a_small_bounty_can_be_paid_and_a_large_one_cannot() {
        let city = PlaceId::Saltmere;
        let mut adventure = adventure();
        adventure.hero.gold = 1000;
        assert!(!adventure.pay_fine(city), "nothing to pay");
        adventure.commit(Crime::Strongbox, city);
        assert!(!adventure.is_hunted_in(city));
        adventure.hero.gold = 114;
        assert!(!adventure.pay_fine(city));
        assert_eq!((adventure.hero.gold, adventure.bounty_in(city)), (114, 115));
        adventure.hero.gold = 1000;
        assert!(adventure.pay_fine(city));
        assert_eq!((adventure.hero.gold, adventure.bounty_in(city)), (885, 0));
        adventure.commit(Crime::Resistance, city);
        assert!(adventure.is_hunted_in(city));
        assert!(!adventure.pay_fine(city));
    }

    #[test]
    fn only_raising_a_hand_against_the_watch_makes_it_come_at_once() {
        for level in [1, 5, 12, 30] {
            for crime in Crime::ALL {
                let mut adventure = adventure();
                adventure.hero.level = level;
                adventure.commit(crime, PlaceId::Ironmoor);
                let is_hunted = adventure.is_hunted_in(PlaceId::Ironmoor);
                assert_eq!(is_hunted, crime == Crime::Resistance, "{crime:?} {level}");
            }
        }
    }

    #[test]
    fn a_bounty_sinks_every_day_until_nobody_remembers() {
        let city = PlaceId::Qaresh;
        let mut adventure = adventure();
        adventure.commit(Crime::Strongbox, city);
        adventure.pass_time(DAY_LENGTH);
        assert_eq!(adventure.bounty_in(city), 104);
        adventure.pass_time(DAY_LENGTH * 30.0);
        assert_eq!(adventure.bounties().count(), 0);
    }

    #[test]
    fn whoever_is_knocked_out_gets_up_after_two_minutes() {
        let bram = PersonId::Bram;
        let mut adventure = adventure();
        adventure.area = bram.area();
        assert!(adventure.can_attack(bram) && !adventure.can_rob(bram));
        adventure.knock_out(bram, (5.0, 6.0));
        let lying = |adventure: &Adventure| adventure.unconscious().collect::<Vec<_>>();
        assert_eq!(lying(&adventure), [(bram, (5.0, 6.0))]);
        assert!(!adventure.can_attack(bram));
        adventure.area = AreaId::City(PlaceId::Saltmere);
        assert_eq!(lying(&adventure), []);
        adventure.pass_time(119.0);
        assert!(adventure.is_knocked_out(bram));
        adventure.pass_time(1.5);
        assert!(!adventure.is_knocked_out(bram) && adventure.can_attack(bram));
    }

    #[test]
    fn the_unconscious_can_be_robbed_once_and_without_any_skill() {
        let bram = PersonId::Bram;
        let (mut adventure, mut dice) = (adventure(), Rng::new(3));
        assert_eq!(adventure.rob(bram, &mut dice), None);
        adventure.knock_out(bram, (0.0, 0.0));
        let gold = adventure.hero.gold;
        assert!(adventure.rob(bram, &mut dice).is_some());
        assert!(adventure.hero.gold > gold);
        adventure.pass_time(KNOCKED_OUT + 1.0);
        adventure.knock_out(bram, (0.0, 0.0));
        assert_eq!(adventure.rob(bram, &mut dice), None);
    }

    #[test]
    fn nobody_can_attack_a_child_or_somebody_asleep() {
        let mut adventure = adventure();
        for person in PersonId::ALL.into_iter().filter(|p| p.info().is_child) {
            assert!(!adventure.can_attack(person), "{person:?}");
        }
        adventure.clock = 3.0 * HOUR;
        assert!(!adventure.can_attack(PersonId::Bram));
    }

    #[test]
    fn thieves_make_a_bounty_cheaper_with_every_rank_unless_the_hero_beats_people_up() {
        let city = PlaceId::Saltmere;
        let mut adventure = adventure();
        adventure.commit(Crime::Resistance, city);
        let bounty = adventure.bounty_in(city);
        assert_eq!(adventure.bribe_for(city), None, "not a member");
        let mut price = bounty;
        for quest in GuildId::Thieves.info().quests {
            adventure.journal.skip(quest);
            let cheaper = adventure.bribe_for(city).unwrap();
            assert!(cheaper < price);
            price = cheaper;
        }
        assert!(price * 2 < bounty);
        adventure.knock_out(PersonId::Runa, (0.0, 0.0));
        assert!(adventure.bribe_for(city).is_some(), "guards do not count");
        adventure.knock_out(PersonId::Bram, (0.0, 0.0));
        assert_eq!((adventure.bribe_for(city), adventure.disgrace()), (None, 5));
        assert!(!adventure.bribe(city));
        adventure.record.pass(0.0, 5);
        adventure.hero.gold = 5000;
        let price = adventure.bribe_for(city).expect("forgiven");
        assert!(adventure.bribe(city));
        assert_eq!(adventure.hero.gold, 5000 - price);
        assert_eq!(adventure.bounty_in(city), 0);
    }

    #[test]
    fn every_city_has_a_cell_that_only_a_key_or_a_lockpick_opens() {
        for city in cities() {
            let mut adventure = adventure();
            adventure.hero.health = 1.0;
            adventure.commit(Crime::Strongbox, city);
            adventure.imprison(city);
            assert_eq!(adventure.prisoner_of(), Some(city));
            assert!(adventure.hero.health > 1.0);
            let map = AreaMap::generate(1, adventure.area);
            let (x, y) = adventure.position;
            assert!(map.fits(x, y, 4.0), "{city:?}");
            let way_out = map.portals()[0].tile;
            assert_eq!(map.path(tile_at(x, y), way_out), None, "{city:?}");

            assert_eq!(adventure.break_out(), None);
            adventure.hero.skills.insert(SkillId::Lockpicking, 1);
            let before = adventure.bounty_in(city);
            let charge = adventure.break_out().unwrap();
            assert!(charge.bounty > before);
            assert_eq!(adventure.prisoner_of(), None);
            let (x, y) = adventure.position;
            assert!(map.fits(x, y, 4.0), "{city:?}");
            assert!(map.path(tile_at(x, y), way_out).is_some(), "{city:?}");
        }
    }

    #[test]
    fn a_sentence_takes_days_and_leaves_a_clean_list() {
        let city = PlaceId::Ironmoor;
        for (crimes, days) in [
            (&[Crime::BreakingIn][..], 1),
            (&[Crime::Assault], 2),
            (&[Crime::Assault, Crime::Strongbox], 3),
        ] {
            let mut adventure = adventure();
            for crime in crimes {
                adventure.commit(*crime, city);
            }
            adventure.commit(Crime::BreakingIn, PlaceId::Saltmere);
            adventure.hero.walked(24_000.0);
            assert_eq!(adventure.sentence_in(city), days, "{crimes:?}");
            adventure.imprison(city);
            adventure.serve_sentence();
            assert_eq!((adventure.hour(), adventure.prisoner_of()), (8.0, None));
            assert_eq!(adventure.bounty_in(city), 0);
            // The other city forgets at its own pace.
            let elsewhere = adventure.bounty_in(PlaceId::Saltmere);
            assert_eq!(elsewhere, 30 - 10 * days);
            assert_eq!(adventure.area, AreaId::City(city));
            let map = AreaMap::generate(1, adventure.area);
            assert!(map.fits(adventure.position.0, adventure.position.1, 4.0));
            let practised = crate::hero::Attribute::Speed;
            assert_eq!(adventure.hero.practised(practised), 0.0);
        }
    }

    #[test]
    fn nobody_travels_by_waylight_out_of_a_cell() {
        let mut adventure = adventure();
        adventure.imprison(PlaceId::Elarion);
        assert_eq!(adventure.waylights(), []);
        adventure.seek_refuge();
        assert_eq!(adventure.prisoner_of(), None);
    }

    #[test]
    fn traders_shun_those_whom_the_watch_hunts() {
        let mut adventure = adventure();
        adventure.commit(Crime::Assault, PlaceId::Aldermark);
        assert!(!adventure.is_shunned_by(PersonId::Bram));
        adventure.commit(Crime::Resistance, PlaceId::Aldermark);
        assert!(adventure.is_shunned_by(PersonId::Bram));
        assert!(!adventure.is_shunned_by(PersonId::Torvald), "another city");
    }

    #[test]
    fn every_guard_lives_where_there_is_a_law() {
        let guards = PersonId::ALL.into_iter().filter(|p| p.is_guard());
        for guard in guards {
            assert!(guard.info().home.court().is_some(), "{guard:?}");
        }
    }
}
