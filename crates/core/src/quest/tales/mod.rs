//! The texts of the quests, grouped by where they begin. Only ASCII: the built-in font has no more.

pub mod aldermark;
pub mod cities;
pub mod country;
pub mod finds;
pub mod frosthold;
pub mod guilds;
pub mod islands;
pub mod late;
pub mod orcs;
pub mod saltmere;
pub mod traitors;
pub mod waylight;
pub mod wilds;
pub mod wyrm;

/// Everything a tale needs, and shorthand that keeps the tables readable.
mod prelude {
    pub use super::super::{
        Clue, Companion, Encounter, Ending, Find, Genre, Meeting, Meeting::*, Outcome::*, Quest,
        QuestId, Reply, Say::*, Search, Source, Source::*, Spot, Spot::*, Stage, Task, Task::*, To,
    };
    pub use crate::foe::FoeKind::*;
    pub use crate::items::ItemId::*;
    pub use crate::people::PersonId::*;
    pub use crate::places::PlaceId::*;
    pub use crate::weapon::WeaponId;
    pub use crate::world::PropKind::{
        Barn, Barracks, GreatHall, GuildHall, House, Smithy, Tavern, Temple, Tower, TownHouse,
        Warehouse,
    };

    use crate::items::ItemId;
    use crate::people::PersonId;

    /// What most quests have in common.
    pub const SIMPLE: Quest = Quest {
        title: "",
        genre: Genre::Hunt,
        giver: PersonId::Maren,
        find: None,
        hails: false,
        requires: &[],
        level: 1,
        offer: &[],
        accept: "I will do it.",
        stages: &[],
        endings: &[],
        scene: &[],
        company: &[],
        road: &[],
    };

    pub const fn stage(log: &'static str, tasks: &'static [Task]) -> Stage {
        stage_to(log, tasks, To::Next)
    }

    pub const fn stage_to(log: &'static str, tasks: &'static [Task], next: To) -> Stage {
        Stage { log, tasks, next }
    }

    pub const fn reward(gold: u32, xp: u32) -> Ending {
        ending("", gold, xp)
    }

    pub const fn ending(epilogue: &'static str, gold: u32, xp: u32) -> Ending {
        Ending {
            epilogue,
            gold,
            xp,
            weapon: None,
        }
    }

    pub const fn reply(say: &'static str, answer: &'static str, to: To) -> Reply {
        Reply { say, answer, to }
    }

    /// Somebody who travels with the hero and helps in fights.
    pub const fn ally(
        person: PersonId,
        from: usize,
        to: usize,
        lines: &'static [&'static str],
    ) -> Companion {
        Companion {
            person,
            from,
            to,
            fights: true,
            lines,
        }
    }

    /// Somebody who only comes along.
    pub const fn fellow(
        person: PersonId,
        from: usize,
        to: usize,
        lines: &'static [&'static str],
    ) -> Companion {
        Companion {
            fights: false,
            ..ally(person, from, to, lines)
        }
    }

    pub const fn meet(stage: usize, meeting: Meeting) -> Encounter {
        Encounter { stage, meeting }
    }

    /// Something to examine.
    pub const fn look(what: &'static str, clue: Clue, spot: Spot, text: &'static str) -> Task {
        Task::Search(Search {
            what,
            clue,
            spot,
            text,
            item: None,
        })
    }

    /// Something to examine that leaves the hero with a choice.
    pub const fn choose(
        what: &'static str,
        clue: Clue,
        spot: Spot,
        text: &'static str,
        replies: &'static [Reply],
    ) -> Task {
        let search = Search {
            what,
            clue,
            spot,
            text,
            item: None,
        };
        Task::Choose(search, replies)
    }

    /// What a quest begins with, and what the hero takes along.
    pub const fn found(
        what: &'static str,
        clue: Clue,
        source: Source,
        text: &'static str,
        item: ItemId,
    ) -> Option<Find> {
        Some(Find {
            what,
            clue,
            source,
            text,
            item: Some(item),
        })
    }

    /// Something to examine and take along.
    pub const fn find(
        what: &'static str,
        clue: Clue,
        spot: Spot,
        text: &'static str,
        item: ItemId,
    ) -> Task {
        Task::Search(Search {
            what,
            clue,
            spot,
            text,
            item: Some(item),
        })
    }
}
