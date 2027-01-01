use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::foe::FoeKind;
use crate::hero::Hero;
use crate::people::PersonId;
use crate::places::PlaceId;
use crate::weapon::WeaponId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum QuestId {
    WolvesAtTheGate,
    FrostBlooms,
    LetterToTheNorth,
    AshhandBounty,
    WhisperingStones,
    TrollOfThePass,
    CrownOfTheBarrow,
    TheBlackWyrm,
    SilkAndVenom,
    WitchOfTheFen,
    SongOfTheDrowned,
    TheCinderLord,
    TheExilesSignet,
    ThePilgrimsWay,
}

#[derive(Clone, Copy, Debug)]
pub enum Objective {
    /// Kill a number of common foes while the quest is active.
    Cull(FoeKind, u32),
    /// Kill a unique foe.
    Defeat(FoeKind),
    /// Pick frost blooms while the quest is active.
    Gather(u32),
    /// Set foot in every listed place.
    Visit(&'static [PlaceId]),
    /// Open the chest of a place.
    Loot(PlaceId),
    /// Bring word to the person who ends the quest.
    Deliver,
}

#[derive(Clone, Copy, Debug)]
pub struct Quest {
    pub title: &'static str,
    pub giver: PersonId,
    /// Who rewards the finished quest.
    pub receiver: PersonId,
    pub requires: &'static [QuestId],
    pub objective: Objective,
    pub offer: &'static str,
    pub summary: &'static str,
    pub thanks: &'static str,
    pub xp: u32,
    pub gold: u32,
    pub weapon: Option<WeaponId>,
}

impl QuestId {
    pub const ALL: [Self; 14] = [
        Self::WolvesAtTheGate,
        Self::FrostBlooms,
        Self::LetterToTheNorth,
        Self::AshhandBounty,
        Self::WhisperingStones,
        Self::TrollOfThePass,
        Self::CrownOfTheBarrow,
        Self::TheBlackWyrm,
        Self::SilkAndVenom,
        Self::WitchOfTheFen,
        Self::SongOfTheDrowned,
        Self::TheCinderLord,
        Self::TheExilesSignet,
        Self::ThePilgrimsWay,
    ];

    pub fn info(self) -> Quest {
        use PersonId::*;
        match self {
            Self::WolvesAtTheGate => Quest {
                title: "Wolves at the Gate",
                giver: Maren,
                receiver: Maren,
                requires: &[],
                objective: Objective::Cull(FoeKind::Wolf, 5),
                offer: "Three sheep gone this week, and last night they came for the dog. The pack dens to the south-east. Thin it out before they come for the children.",
                summary: "Kill 5 wolves. The pack dens south-east of Hearthvale.",
                thanks: "I slept tonight without hearing them. Take this, with the thanks of the village.",
                xp: 60,
                gold: 50,
                weapon: None,
            },
            Self::FrostBlooms => Quest {
                title: "Frost Blooms",
                giver: Ysolde,
                receiver: Ysolde,
                requires: &[],
                objective: Objective::Gather(6),
                offer: "The fever needs frost blooms, and my stores are empty. They glow pale blue and grow in the forests and up on the tundra. Nothing so clean grows in this fen. Bring me six.",
                summary: "Gather 6 frost blooms in the wild, in forests and on the tundra.",
                thanks: "Still cold to the touch. Perfect. Three lives will owe you their spring.",
                xp: 60,
                gold: 40,
                weapon: None,
            },
            Self::LetterToTheNorth => Quest {
                title: "A Letter to the North",
                giver: Tomas,
                receiver: Sigrun,
                requires: &[],
                objective: Objective::Deliver,
                offer: "This letter must reach Thane Sigrun in Frosthold, and my knee will not carry me past the tundra. Follow the north road. She pays on delivery.",
                summary: "Carry Tomas' letter to Thane Sigrun in Frosthold.",
                thanks: "From Tomas? Hm. So the south has heard the wings as well. You have earned your coin, courier.",
                xp: 70,
                gold: 60,
                weapon: None,
            },
            Self::AshhandBounty => Quest {
                title: "The Ashhand Bounty",
                giver: Eirik,
                receiver: Eirik,
                requires: &[],
                objective: Objective::Defeat(FoeKind::BanditChief),
                offer: "Korga Ashhand burned my brother's farm and laughed about it. Their camp lies far to the east, beyond Millbrook. I want to hear that the laughing has stopped.",
                summary: "Defeat Korga Ashhand in the bandit camp east of Millbrook.",
                thanks: "Then it is done. Steel for steel, take this sword. It was my brother's.",
                xp: 140,
                gold: 100,
                weapon: Some(WeaponId::SteelSword),
            },
            Self::WhisperingStones => Quest {
                title: "Whispering Stones",
                giver: Liora,
                receiver: Liora,
                requires: &[],
                objective: Objective::Visit(&[
                    PlaceId::SouthStone,
                    PlaceId::EastStone,
                    PlaceId::NorthStone,
                ]),
                offer: "Three standing stones ring this land, and lately they whisper. Stand before each one and listen. Then tell me what you heard.",
                summary: "Visit the three standing stones in the south, east and north.",
                thanks: "A name, you say? All three the same? Then the old king stirs beneath his barrow, and worse stirs above it.",
                xp: 130,
                gold: 80,
                weapon: None,
            },
            Self::TrollOfThePass => Quest {
                title: "The Troll of the Pass",
                giver: Sigrun,
                receiver: Sigrun,
                requires: &[],
                objective: Objective::Defeat(FoeKind::FrostTroll),
                offer: "Grimjaw holds the eastern pass and eats my patrols. Bring fire if you have it, and courage if you do not.",
                summary: "Defeat Grimjaw at Troll Pass, east of Frosthold.",
                thanks: "The pass is open and my patrols have stopped drawing lots. Frosthold remembers its friends.",
                xp: 160,
                gold: 130,
                weapon: None,
            },
            Self::CrownOfTheBarrow => Quest {
                title: "Crown of the Barrow",
                giver: Liora,
                receiver: Liora,
                requires: &[Self::WhisperingStones],
                objective: Objective::Loot(PlaceId::KingsBarrow),
                offer: "The Barrow King was buried with the crown that once bound the wyrm. Open the chest behind his throne. He will object.",
                summary: "Open the chest in the Barrow of Kings, north of Pinehollow.",
                thanks: "It hums, do you feel it? With this crown the wyrm can be grounded. Go to Maren. She must know.",
                xp: 200,
                gold: 120,
                weapon: None,
            },
            Self::TheBlackWyrm => Quest {
                title: "The Black Wyrm",
                giver: Maren,
                receiver: Maren,
                requires: &[
                    Self::WolvesAtTheGate,
                    Self::CrownOfTheBarrow,
                    Self::TrollOfThePass,
                ],
                objective: Objective::Defeat(FoeKind::Dragon),
                offer: "So it is true. Vharnoth has woken on the peak above Frosthold. You carry the crown, and you have faced worse than most who sing about it. End this.",
                summary: "Slay Vharnoth on Wyrm's Peak, north of Frosthold.",
                thanks: "The sky is quiet. They will sing of you long after these roofs have fallen. Welcome home, Wyrmbane.",
                xp: 1000,
                gold: 1000,
                weapon: None,
            },
            Self::SilkAndVenom => Quest {
                title: "Silk and Venom",
                giver: Eirik,
                receiver: Eirik,
                requires: &[],
                objective: Objective::Cull(FoeKind::Spider, 6),
                offer: "My snares come back full of silk. They nest in the hollow at the far edge of the Gloomwood, and they are growing bolder. Burn them, cut them, I do not care.",
                summary: "Kill 6 gloom spiders. They nest in Spider Hollow, in the far west.",
                thanks: "The wood is quiet again. As quiet as it ever gets.",
                xp: 110,
                gold: 80,
                weapon: None,
            },
            Self::WitchOfTheFen => Quest {
                title: "The Witch of the Fen",
                giver: Ysolde,
                receiver: Ysolde,
                requires: &[Self::FrostBlooms],
                objective: Objective::Defeat(FoeKind::FenWitch),
                offer: "The fever does not come from the water. It comes from Mother Grell, who stirs the water. Follow the fen to its darkest corner, and do not answer if she calls your name.",
                summary: "Defeat Mother Grell in Hag Hollow, in the south-western fen.",
                thanks: "The wind smells of reeds again, not of rot. You have done more than any medicine of mine.",
                xp: 170,
                gold: 130,
                weapon: None,
            },
            Self::SongOfTheDrowned => Quest {
                title: "Song of the Drowned",
                giver: Joran,
                receiver: Joran,
                requires: &[],
                objective: Objective::Cull(FoeKind::Drowned, 6),
                offer: "My crew went down off the southern fen, and they did not stay down. You will find them around the sunken chapel. Give them the rest I could not.",
                summary: "Lay 6 drowned ones to rest around the Drowned Chapel in the south-west.",
                thanks: "The singing has stopped. I thought I would be glad. Take the gold, friend, they have no use for it.",
                xp: 150,
                gold: 120,
                weapon: None,
            },
            Self::TheCinderLord => Quest {
                title: "The Cinder Lord",
                giver: Odric,
                receiver: Odric,
                requires: &[Self::TheExilesSignet],
                objective: Objective::Defeat(FoeKind::CinderLord),
                offer: "So Varro was right, and I sent him away for it. Azgrim gathers his fiends in the Cinder Maw. If he marches, no wall of mine will hold.",
                summary: "Defeat Azgrim in the Cinder Maw, in the south-eastern Ashlands.",
                thanks: "The glow on the horizon is gone. Aldermark will light a lamp for you every night from now on.",
                xp: 320,
                gold: 300,
                weapon: None,
            },
            Self::TheExilesSignet => Quest {
                title: "The Exile's Signet",
                giver: Varro,
                receiver: Odric,
                requires: &[],
                objective: Objective::Deliver,
                offer: "I warned Aldermark about the fire in the Maw and was banished for it. Take my signet to Castellan Odric. He will know what it means that I am willing to part with it.",
                summary: "Bring Varro's signet to Castellan Odric in Aldermark.",
                thanks: "Varro's ring. He swore he would only give it up with his life, or with the truth. Gods, what have I done?",
                xp: 90,
                gold: 70,
                weapon: None,
            },
            Self::ThePilgrimsWay => Quest {
                title: "The Pilgrim's Way",
                giver: Halvar,
                receiver: Halvar,
                requires: &[],
                objective: Objective::Visit(&[
                    PlaceId::ShrineOfEndurance,
                    PlaceId::ShrineOfTheMind,
                    PlaceId::ShrineOfMight,
                    PlaceId::ShrineOfHaste,
                    PlaceId::ShrineOfTheSoul,
                ]),
                offer: "Five shrines stand in the corners of this land, and no road leads to any of them. I am too old to see them again. Go in my stead, and kneel at each one. They give more than they ask.",
                summary: "Find the five hidden shrines. Praying at their altars makes you stronger for good.",
                thanks: "All five? Then you have walked further than I ever did. Sit. The crows want to hear all of it.",
                xp: 400,
                gold: 200,
                weapon: None,
            },
        }
    }
}

/// Something that happened in the world and may matter to a quest.
#[derive(Clone, Copy, Debug)]
pub enum Deed {
    Killed(FoeKind),
    Gathered,
    Opened(PlaceId),
    Discovered(PlaceId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestState {
    /// `count` only matters to objectives that count deeds.
    Active {
        count: u32,
    },
    Done,
}

/// Lasting facts about the world plus the state of every accepted quest.
///
/// Objectives about unique events are answered from the facts, so a foe slain or a chest opened
/// before the quest was accepted can never leave that quest impossible to finish.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Journal {
    quests: BTreeMap<QuestId, QuestState>,
    slain: BTreeSet<FoeKind>,
    opened: BTreeSet<PlaceId>,
    discovered: BTreeSet<PlaceId>,
}

impl Journal {
    pub fn state(&self, quest: QuestId) -> Option<QuestState> {
        self.quests.get(&quest).copied()
    }

    pub fn is_slain(&self, unique: FoeKind) -> bool {
        self.slain.contains(&unique)
    }

    pub fn is_opened(&self, place: PlaceId) -> bool {
        self.opened.contains(&place)
    }

    pub fn is_discovered(&self, place: PlaceId) -> bool {
        self.discovered.contains(&place)
    }

    pub fn is_available(&self, quest: QuestId) -> bool {
        self.state(quest).is_none()
            && quest
                .info()
                .requires
                .iter()
                .all(|required| self.state(*required) == Some(QuestState::Done))
    }

    pub fn is_ready(&self, quest: QuestId) -> bool {
        matches!(self.state(quest), Some(QuestState::Active { .. })) && {
            let (have, need) = self.progress(quest);
            have >= need
        }
    }

    /// Fulfilled and required steps of a quest's objective.
    pub fn progress(&self, quest: QuestId) -> (u32, u32) {
        let count = match self.state(quest) {
            Some(QuestState::Active { count }) => count,
            _ => 0,
        };
        match quest.info().objective {
            Objective::Cull(_, need) | Objective::Gather(need) => (count.min(need), need),
            Objective::Defeat(foe) => (self.is_slain(foe) as u32, 1),
            Objective::Loot(place) => (self.is_opened(place) as u32, 1),
            Objective::Visit(places) => {
                let seen = places.iter().filter(|place| self.is_discovered(**place));
                (seen.count() as u32, places.len() as u32)
            }
            Objective::Deliver => (1, 1),
        }
    }

    /// Returns false when the quest is not on offer.
    pub fn accept(&mut self, quest: QuestId) -> bool {
        let available = self.is_available(quest);
        if available {
            self.quests.insert(quest, QuestState::Active { count: 0 });
        }
        available
    }

    /// Records a deed and returns the quests it made ready to hand in.
    pub fn record(&mut self, deed: Deed) -> Vec<QuestId> {
        let ready_before: Vec<_> = self.ready().collect();
        match deed {
            Deed::Killed(foe) if foe.is_unique() => {
                self.slain.insert(foe);
            }
            Deed::Opened(place) => {
                self.opened.insert(place);
            }
            Deed::Discovered(place) => {
                self.discovered.insert(place);
            }
            Deed::Killed(_) | Deed::Gathered => {}
        }
        for (quest, state) in &mut self.quests {
            let counts = match (quest.info().objective, deed) {
                (Objective::Cull(wanted, _), Deed::Killed(foe)) => wanted == foe,
                (Objective::Gather(_), Deed::Gathered) => true,
                _ => false,
            };
            if let (true, QuestState::Active { count }) = (counts, state) {
                *count += 1;
            }
        }
        self.ready()
            .filter(|quest| !ready_before.contains(quest))
            .collect()
    }

    /// Completes a ready quest and pays the hero. Returns the levels gained, or `None` when the
    /// quest is not ready.
    pub fn hand_in(&mut self, quest: QuestId, hero: &mut Hero) -> Option<u32> {
        if !self.is_ready(quest) {
            return None;
        }
        self.quests.insert(quest, QuestState::Done);
        let reward = quest.info();
        hero.gold += reward.gold;
        if let Some(weapon) = reward.weapon {
            hero.receive_weapon(weapon);
        }
        Some(hero.gain_xp(reward.xp))
    }

    pub fn active(&self) -> impl Iterator<Item = QuestId> + '_ {
        self.quests
            .iter()
            .filter(|(_, state)| matches!(state, QuestState::Active { .. }))
            .map(|(quest, _)| *quest)
    }

    fn ready(&self) -> impl Iterator<Item = QuestId> + '_ {
        self.active().filter(|quest| self.is_ready(*quest))
    }

    pub fn offers_of(&self, person: PersonId) -> impl Iterator<Item = QuestId> + '_ {
        QuestId::ALL
            .into_iter()
            .filter(move |quest| quest.info().giver == person && self.is_available(*quest))
    }

    pub fn ready_for(&self, person: PersonId) -> impl Iterator<Item = QuestId> + '_ {
        self.ready()
            .filter(move |quest| quest.info().receiver == person)
    }

    /// Places worth heading to for an active quest. Empty when it can be done anywhere.
    pub fn destinations(&self, quest: QuestId) -> Vec<PlaceId> {
        let info = quest.info();
        if self.is_ready(quest) {
            return vec![info.receiver.info().home];
        }
        match info.objective {
            Objective::Cull(foe, _) | Objective::Defeat(foe) => {
                PlaceId::lair_of(foe).into_iter().collect()
            }
            Objective::Visit(places) => places
                .iter()
                .copied()
                .filter(|place| !self.is_discovered(*place))
                .collect(),
            Objective::Loot(place) => vec![place],
            Objective::Gather(_) | Objective::Deliver => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Race};

    fn hero() -> Hero {
        Hero::new("Test".into(), Gender::Male, Race::Human, Class::Swordsman)
    }

    /// Performs whatever deeds the objective asks for.
    fn fulfil(journal: &mut Journal, quest: QuestId) {
        match quest.info().objective {
            Objective::Cull(foe, count) => {
                (0..count).for_each(|_| drop(journal.record(Deed::Killed(foe))))
            }
            Objective::Defeat(foe) => drop(journal.record(Deed::Killed(foe))),
            Objective::Gather(count) => {
                (0..count).for_each(|_| drop(journal.record(Deed::Gathered)))
            }
            Objective::Visit(places) => places
                .iter()
                .for_each(|place| drop(journal.record(Deed::Discovered(*place)))),
            Objective::Loot(place) => drop(journal.record(Deed::Opened(place))),
            Objective::Deliver => {}
        }
    }

    #[test]
    fn the_whole_story_can_be_completed() {
        let (mut journal, mut hero) = (Journal::default(), hero());
        while let Some(quest) = QuestId::ALL.into_iter().find(|q| journal.is_available(*q)) {
            assert!(journal.accept(quest));
            fulfil(&mut journal, quest);
            assert!(journal.hand_in(quest, &mut hero).is_some(), "{quest:?}");
        }
        for quest in QuestId::ALL {
            assert_eq!(journal.state(quest), Some(QuestState::Done), "{quest:?}");
        }
    }

    #[test]
    fn deeds_done_before_accepting_still_finish_the_quest() {
        for quest in QuestId::ALL {
            let unique = matches!(
                quest.info().objective,
                Objective::Defeat(_) | Objective::Visit(_) | Objective::Loot(_)
            );
            if !unique {
                continue;
            }
            let (mut journal, mut hero) = (Journal::default(), hero());
            fulfil(&mut journal, quest);
            for required in quest.info().requires {
                journal.quests.insert(*required, QuestState::Done);
            }
            assert!(journal.accept(quest));
            assert!(journal.hand_in(quest, &mut hero).is_some(), "{quest:?}");
        }
    }

    #[test]
    fn only_matching_deeds_count_and_readiness_is_reported_once() {
        let mut journal = Journal::default();
        journal.record(Deed::Killed(FoeKind::Wolf));
        journal.accept(QuestId::WolvesAtTheGate);
        journal.record(Deed::Killed(FoeKind::Bandit));
        assert_eq!(journal.progress(QuestId::WolvesAtTheGate), (0, 5));
        for _ in 0..4 {
            assert!(journal.record(Deed::Killed(FoeKind::Wolf)).is_empty());
        }
        let ready = journal.record(Deed::Killed(FoeKind::Wolf));
        assert_eq!(ready, [QuestId::WolvesAtTheGate]);
        assert!(journal.record(Deed::Killed(FoeKind::Wolf)).is_empty());
    }

    #[test]
    fn rewards_are_paid_exactly_once() {
        let (mut journal, mut hero) = (Journal::default(), hero());
        journal.accept(QuestId::WolvesAtTheGate);
        assert!(
            journal
                .hand_in(QuestId::WolvesAtTheGate, &mut hero)
                .is_none()
        );
        fulfil(&mut journal, QuestId::WolvesAtTheGate);
        let before = hero.gold;
        assert!(
            journal
                .hand_in(QuestId::WolvesAtTheGate, &mut hero)
                .is_some()
        );
        assert!(
            journal
                .hand_in(QuestId::WolvesAtTheGate, &mut hero)
                .is_none()
        );
        assert_eq!(hero.gold, before + 50);
        assert!(!journal.accept(QuestId::WolvesAtTheGate));
    }

    #[test]
    fn the_wyrm_waits_for_its_prerequisites() {
        let mut journal = Journal::default();
        assert!(!journal.accept(QuestId::TheBlackWyrm));
        assert!(
            !journal
                .offers_of(PersonId::Maren)
                .any(|q| q == QuestId::TheBlackWyrm)
        );
    }

    #[test]
    fn a_ready_quest_points_to_its_receiver() {
        let mut journal = Journal::default();
        journal.accept(QuestId::LetterToTheNorth);
        assert_eq!(
            journal.destinations(QuestId::LetterToTheNorth),
            [PlaceId::Frosthold]
        );
    }

    #[test]
    fn unique_foes_have_exactly_one_lair() {
        for foe in FoeKind::ALL.into_iter().filter(|foe| foe.is_unique()) {
            let spawns = PlaceId::ALL
                .into_iter()
                .flat_map(|place| place.garrison())
                .filter(|(kind, _)| *kind == foe);
            assert_eq!(spawns.count(), 1, "{foe:?}");
        }
    }
}
