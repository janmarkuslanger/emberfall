//! Guilds. Each has a hall in one of the cities and a row of quests, done one after the other. Every
//! one of them raises the hero by a rank.

use crate::catalogue::catalogue;
use crate::foe::{FoeKind, Nature};
use crate::hero::Hero;
use crate::people::PersonId;
use crate::places::PlaceId;
use crate::quest::{Journal, QuestId};
use crate::world::{BuildingId, PropKind};

/// What a guild teaches its members. Every rank adds as many percent again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Craft {
    /// More damage to a sort of foe.
    Against(Nature),
    /// Foes notice the hero from less far away.
    Quiet,
    /// The hero walks faster.
    Swift,
}

impl Craft {
    fn percent(self) -> u32 {
        match self {
            Self::Against(_) => 5,
            Self::Quiet => 4,
            Self::Swift => 2,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Guild {
    pub name: &'static str,
    /// What is written above the door.
    pub sign: &'static str,
    pub city: PlaceId,
    /// Who takes the hero in and has work for them.
    pub master: PersonId,
    pub about: &'static str,
    /// In the order in which they are done. The first one makes the hero a member.
    pub quests: [QuestId; 5],
    /// What a member is called after each of them.
    pub ranks: [&'static str; 5],
    pub craft: Craft,
    /// What people without a name say in the hall.
    pub(crate) talk: &'static [&'static str],
}

catalogue! {
    GuildId: Guild {
        Mages => Guild {
            name: "Mages' Guild",
            sign: "Mages' Guild",
            city: PlaceId::Aldermark,
            master: PersonId::Theodrun,
            about: "They keep a flame that has not gone out in six hundred years, and a list of those who tried to find out why.",
            quests: [
                QuestId::ACandleThatStaysLit,
                QuestId::WordsThatBite,
                QuestId::ThePupilWhoWasTooGood,
                QuestId::TheSeventhChair,
                QuestId::WhatTheFlameWants,
            ],
            ranks: ["Candle Bearer", "Reader", "Adept", "Magister", "Keeper of the Flame"],
            craft: Craft::Against(Nature::Unnatural),
            talk: &[
                "If something in here speaks to you and is not a person, be polite and keep walking.",
                "I can light a candle from across the room. It took me four years. Matches are cheaper.",
                "There are seven chairs in the council room. Do not ask about the seventh.",
            ],
        },
        Hunters => Guild {
            name: "Hunters' Guild",
            sign: "Hunters' Guild",
            city: PlaceId::Frosthold,
            master: PersonId::Hallbera,
            about: "They take what the winter can spare, and they say thank you. Whoever takes more has to explain it to Hallbera.",
            quests: [
                QuestId::SevenPaces,
                QuestId::SomebodyElsesSnares,
                QuestId::TheBearWithTheBell,
                QuestId::TheManWhoWentAhead,
                QuestId::TheOldGrey,
            ],
            ranks: ["Beater", "Tracker", "Stalker", "Hand of the Hunt", "Master of the Hunt"],
            craft: Craft::Against(Nature::Beast),
            talk: &[
                "Everybody here has a story about the one that got away. Hallbera has one about the one that came back.",
                "You walk like a bell. No offence. They will teach you.",
                "Wipe the blood off your boots. Any blood. It is the only rule on the wall.",
            ],
        },
        Thieves => Guild {
            name: "Thieves' Guild",
            sign: "Ropemakers' Hall",
            city: PlaceId::Saltmere,
            master: PersonId::Aleit,
            about: "On paper they make ropes. They have sold two in eleven years, both to people who did not know any better.",
            quests: [
                QuestId::AnHonestDaysWork,
                QuestId::ThePurseOfWidowMies,
                QuestId::AKeyForEveryDoor,
                QuestId::SomebodySings,
                QuestId::TheLastLock,
            ],
            ranks: ["Lookout", "Cutpurse", "Climber", "Locksmith", "Master of Shadows"],
            craft: Craft::Quiet,
            talk: &[
                "Rope? Yes. Certainly. We have... some. Somewhere. What does one do with it?",
                "Lovely purse. Left side, two knots. I am only saying.",
                "We are ropemakers. Look, there is a rope. Nobody touch it, it is the only one.",
            ],
        },
        Mercenaries => Guild {
            name: "Mercenaries' Guild",
            sign: "Mercenaries' Guild",
            city: PlaceId::Ironmoor,
            master: PersonId::Hauke,
            about: "They fight for whoever pays, and they read the contract first. Most trouble in the world, Hauke says, comes from doing it the other way round.",
            quests: [
                QuestId::SignHere,
                QuestId::TheWrongSideOfTheBridge,
                QuestId::BothSidesPaid,
                QuestId::TheCompanyThatDidNotComeBack,
                QuestId::ThePriceOfIronmoor,
            ],
            ranks: ["Recruit", "Shield Bearer", "Sergeant", "Banner Bearer", "Captain"],
            craft: Craft::Against(Nature::Person),
            talk: &[
                "Three meals a day, and somebody writes to your mother if it comes to that. Show me another trade that does.",
                "Read the small print. I was in the cavalry for two years because of the small print. I am afraid of horses.",
                "Quiet, Ilse is counting. If she loses count, we get paid in turnips again.",
            ],
        },
        Wayfinders => Guild {
            name: "Wayfinders' Guild",
            sign: "Wayfinders' Guild",
            city: PlaceId::Qaresh,
            master: PersonId::Roshan,
            about: "Every road was walked by somebody first. They write down who it was, and how far they got.",
            quests: [
                QuestId::WhitePaper,
                QuestId::TheVillageThatWasALie,
                QuestId::NineHundredStepsDown,
                QuestId::TheRivalMap,
                QuestId::TheEdgeOfThePaper,
            ],
            ranks: ["Stone Counter", "Pathwalker", "Surveyor", "Caravan Guide", "Master of Ways"],
            craft: Craft::Swift,
            talk: &[
                "North is a matter of opinion out there. In here it is that wall.",
                "I am not lost. I am measuring.",
                "If you find a place that is not on the map, do not tell anybody but us. They will want to build there.",
            ],
        },
    }
}

impl GuildId {
    /// The guild a quest is done for.
    pub fn of(quest: QuestId) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|guild| guild.info().quests.contains(&quest))
    }

    pub fn led_by(person: PersonId) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|guild| guild.info().master == person)
    }

    /// The guild that meets in a building.
    pub fn in_hall(building: BuildingId) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|guild| guild.hall() == Some(building))
    }

    pub fn hall(self) -> Option<BuildingId> {
        BuildingId::find(self.info().city, PropKind::GuildHall)
    }

    /// How far the hero has risen: 0 for a stranger, then one for each quest.
    pub fn rank(self, journal: &Journal) -> u32 {
        let quests = self.info().quests.into_iter();
        quests.take_while(|quest| journal.is_done(*quest)).count() as u32
    }

    /// What a member of a rank is called. Strangers have no title.
    pub fn title(self, rank: u32) -> Option<&'static str> {
        let ranks = self.info().ranks;
        ranks.get((rank as usize).checked_sub(1)?).copied()
    }

    /// The quest that leads to the next rank.
    pub fn next_quest(self, journal: &Journal) -> Option<QuestId> {
        let quests = self.info().quests;
        quests.get(self.rank(journal) as usize).copied()
    }

    /// What a rank does for a hero.
    pub fn perk(self, rank: u32) -> String {
        let craft = self.info().craft;
        let percent = rank * craft.percent();
        match craft {
            Craft::Against(Nature::Beast) => format!("You do {percent} % more damage to beasts"),
            Craft::Against(Nature::Person) => {
                format!("You do {percent} % more damage to people who attack you")
            }
            Craft::Against(Nature::Unnatural) => {
                format!("You do {percent} % more damage to the dead and to spirits")
            }
            Craft::Quiet => format!("Foes notice you from {percent} % less far away"),
            Craft::Swift => format!("You walk {percent} % faster"),
        }
    }
}

impl Hero {
    /// Notes the rank in every guild. The journal is what counts; this is only for quick looks.
    pub(crate) fn take_standing(&mut self, journal: &Journal) {
        self.standing = GuildId::ALL
            .into_iter()
            .map(|guild| (guild, guild.rank(journal)))
            .filter(|(_, rank)| *rank > 0)
            .collect();
    }

    fn learned(&self, craft: Craft) -> f32 {
        let guilds = self.standing.iter();
        let ranks: u32 = guilds
            .filter(|(guild, _)| guild.info().craft == craft)
            .map(|(_, rank)| rank)
            .sum();
        (ranks * craft.percent()) as f32 / 100.0
    }

    /// How many times as much damage the hero does to a kind of foe, thanks to what guilds teach.
    pub fn prowess(&self, foe: FoeKind) -> f32 {
        1.0 + self.learned(Craft::Against(foe.nature()))
    }

    pub(crate) fn hush(&self) -> f32 {
        1.0 - self.learned(Craft::Quiet)
    }

    pub(crate) fn haste(&self) -> f32 {
        1.0 + self.learned(Craft::Swift)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::adventure::Adventure;
    use crate::hero::{Class, Gender, Race};
    use crate::places::PlaceKind;

    fn adventure() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Swordsman);
        Adventure::new(1, hero)
    }

    #[test]
    fn every_guild_has_a_hall_in_a_city_of_its_own_and_somebody_to_lead_it() {
        let mut cities = vec![];
        for guild in GuildId::ALL {
            let info = guild.info();
            assert_eq!(info.city.info().kind, PlaceKind::City, "{guild:?}");
            assert!(!cities.contains(&info.city), "{guild:?}");
            cities.push(info.city);
            let hall = guild.hall().expect("a hall");
            assert_eq!(info.master.building(), Some(hall), "{guild:?}");
            assert_eq!(GuildId::in_hall(hall), Some(guild));
            assert_eq!(GuildId::led_by(info.master), Some(guild));
        }
        // And nobody builds a hall without a guild.
        for place in PlaceId::ALL {
            let halls = BuildingId::all_in(place).into_iter();
            for (hall, ..) in halls.filter(|(_, kind, _)| *kind == PropKind::GuildHall) {
                assert!(GuildId::in_hall(hall).is_some(), "{place:?}");
            }
        }
    }

    #[test]
    fn the_quests_of_a_guild_follow_each_other_and_get_harder() {
        let mut seen = BTreeSet::new();
        for guild in GuildId::ALL {
            let info = guild.info();
            for (i, quest) in info.quests.into_iter().enumerate() {
                assert!(seen.insert(quest), "{quest:?} belongs to two guilds");
                assert_eq!(GuildId::of(quest), Some(guild));
                let needed = quest.info();
                assert_eq!(needed.giver, info.master, "{quest:?}");
                assert!(needed.find.is_none(), "{quest:?}");
                let before = i.checked_sub(1).map(|before| info.quests[before]);
                assert_eq!(needed.requires, before.as_slice(), "{quest:?}");
                let easier = before.is_none_or(|quest| quest.info().level < needed.level);
                assert!(easier, "{quest:?}");
            }
            let titles: BTreeSet<_> = info.ranks.into_iter().collect();
            assert_eq!(titles.len(), info.ranks.len(), "{guild:?}");
        }
    }

    #[test]
    fn texts_only_use_characters_the_font_has() {
        for guild in GuildId::ALL {
            assert!(format!("{:?}", guild.info()).is_ascii(), "{guild:?}");
        }
    }

    #[test]
    fn quests_raise_the_hero_one_rank_at_a_time() {
        for guild in GuildId::ALL {
            let mut adventure = adventure();
            adventure.hero.level = 99;
            for (i, quest) in guild.info().quests.into_iter().enumerate() {
                let rank = i as u32;
                assert_eq!(guild.rank(&adventure.journal), rank);
                assert_eq!(guild.next_quest(&adventure.journal), Some(quest));
                adventure.journal.skip(quest);
                assert_eq!(guild.title(rank + 1), Some(guild.info().ranks[i]));
            }
            assert_eq!(guild.rank(&adventure.journal), 5);
            assert_eq!(guild.next_quest(&adventure.journal), None);
        }
        assert_eq!(GuildId::Mages.title(0), None);
    }

    #[test]
    fn what_a_guild_teaches_only_helps_where_it_should() {
        let mut adventure = adventure();
        let walk = adventure.hero.walk_speed();
        let sight = adventure.hero.conspicuousness();
        assert_eq!(adventure.hero.prowess(FoeKind::Wolf), 1.0);
        for guild in [GuildId::Hunters, GuildId::Thieves, GuildId::Wayfinders] {
            for quest in guild.info().quests {
                adventure.journal.skip(quest);
            }
        }
        adventure.catch_up();
        let hero = &adventure.hero;
        assert_eq!(hero.prowess(FoeKind::Wolf), 1.25);
        assert_eq!(hero.prowess(FoeKind::Bandit), 1.0);
        assert_eq!(hero.prowess(FoeKind::Wight), 1.0);
        assert!((hero.walk_speed() / walk - 1.1).abs() < 0.001);
        assert!((hero.conspicuousness() / sight - 0.8).abs() < 0.001);
    }

    #[test]
    fn a_rank_survives_saving() {
        let mut adventure = adventure();
        adventure.journal.skip(QuestId::SevenPaces);
        adventure.catch_up();
        let loaded = crate::save::from_json(&crate::save::to_json(&adventure).unwrap()).unwrap();
        assert_eq!(loaded.hero.prowess(FoeKind::Bear), 1.05);
        assert_eq!(loaded, adventure);
    }
}
