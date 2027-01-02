//! How far every quest has come.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::memory::{self, Episode, Memory};
use super::{Companion, Ending, Find, Goal, Meeting, Outcome, QuestId, Stage, Task, To};
use crate::foe::FoeKind;
use crate::items::ItemId;
use crate::people::PersonId;
use crate::places::PlaceId;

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
    /// `count` only matters to the task of the current stage that counts deeds.
    Active {
        count: u32,
    },
    Done,
}

/// What a deed or conversation changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Advanced(QuestId),
    Finished(QuestId),
}

/// The way taken through a quest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Trail {
    /// Every stage so far. The last one is the current one.
    stages: Vec<usize>,
    /// Finished tasks of the current stage.
    done: BTreeSet<usize>,
    ending: usize,
    /// What has happened on the road.
    #[serde(default)]
    met: BTreeSet<usize>,
    /// What was said, in that order. Saves from before it was written down lack this.
    #[serde(default)]
    memories: Option<Vec<Memory>>,
}

impl Trail {
    fn remember(&mut self, memory: Memory) {
        self.memories.get_or_insert_default().push(memory);
    }
}

impl Default for Trail {
    fn default() -> Self {
        Self {
            stages: vec![0],
            done: BTreeSet::new(),
            ending: 0,
            met: BTreeSet::new(),
            memories: Some(vec![]),
        }
    }
}

/// Lasting facts about the world plus the state of every accepted quest.
///
/// Tasks about unique events are answered from the facts, so a foe slain or a chest opened before
/// the quest was accepted can never leave that quest impossible to finish.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Journal {
    pub(super) quests: BTreeMap<QuestId, QuestState>,
    slain: BTreeSet<FoeKind>,
    opened: BTreeSet<PlaceId>,
    discovered: BTreeSet<PlaceId>,
    // Saves from before quests had stages lack these.
    #[serde(default)]
    trails: BTreeMap<QuestId, Trail>,
    /// Quest items the hero carries.
    #[serde(default)]
    pub(super) items: BTreeSet<ItemId>,
}

impl Journal {
    pub fn state(&self, quest: QuestId) -> Option<QuestState> {
        self.quests.get(&quest).copied()
    }

    pub fn is_done(&self, quest: QuestId) -> bool {
        self.state(quest) == Some(QuestState::Done)
    }

    /// How many quests have come to an end.
    pub fn finished(&self) -> usize {
        let states = self.quests.values();
        states.filter(|state| **state == QuestState::Done).count()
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

    pub fn items(&self) -> impl Iterator<Item = ItemId> + '_ {
        self.items.iter().copied()
    }

    pub fn is_available(&self, quest: QuestId, level: u32) -> bool {
        let info = quest.info();
        self.state(quest).is_none()
            && level >= info.level
            && info.requires.iter().all(|required| self.is_done(*required))
    }

    /// Where the main story goes on, whatever level that takes. `None` while a part of it is under
    /// way and after its end.
    pub fn next_chapter(&self) -> Option<QuestId> {
        // Older saves may have come to the end without all that leads there today.
        if self.active().any(QuestId::is_main_story) || self.is_done(QuestId::TheOarbreaker) {
            return None;
        }
        QuestId::ALL
            .into_iter()
            .filter(|quest| quest.is_main_story() && self.is_available(*quest, u32::MAX))
            .min_by_key(|quest| quest.info().level)
    }

    pub fn active(&self) -> impl Iterator<Item = QuestId> + '_ {
        let quests = self.quests.iter();
        quests
            .filter(|(_, state)| matches!(state, QuestState::Active { .. }))
            .map(|(quest, _)| *quest)
    }

    pub fn offers_of(&self, person: PersonId, level: u32) -> impl Iterator<Item = QuestId> + '_ {
        QuestId::ALL
            .into_iter()
            .filter(move |q| q.info().giver == person && q.info().find.is_none())
            .filter(move |q| self.is_available(*q, level))
    }

    /// What lies around for the hero to come across, and the quests that begin with it.
    pub fn finds(&self, level: u32) -> impl Iterator<Item = (QuestId, Find)> + '_ {
        QuestId::ALL
            .into_iter()
            .filter_map(|quest| Some((quest, quest.info().find?)))
            .filter(move |(quest, _)| self.is_available(*quest, level))
    }

    /// The number of the current stage of an active quest.
    pub fn stage(&self, quest: QuestId) -> Option<usize> {
        let Some(QuestState::Active { .. }) = self.state(quest) else {
            return None;
        };
        let trail = self.trails.get(&quest);
        Some(trail.and_then(|t| t.stages.last()).copied().unwrap_or(0))
    }

    /// Every stage the quest has come through, the current or last one at the end.
    pub fn stages(&self, quest: QuestId) -> Vec<&'static Stage> {
        let all = quest.info().stages;
        match self.trails.get(&quest) {
            Some(trail) => trail.stages.iter().filter_map(|i| all.get(*i)).collect(),
            // Done before quests had stages.
            None if self.is_done(quest) => all.iter().collect(),
            None => all.iter().take(1).collect(),
        }
    }

    /// The number of the ending a quest was brought to. `None` while it is not done.
    pub fn ending_of(&self, quest: QuestId) -> Option<usize> {
        let ending = self.trails.get(&quest).map_or(0, |trail| trail.ending);
        self.is_done(quest).then_some(ending)
    }

    pub fn ending(&self, quest: QuestId) -> Option<Ending> {
        self.ending_of(quest).map(|i| quest.info().endings[i])
    }

    /// Whether somebody has turned on the hero. Nobody comes back from that, except for a last word
    /// with those who gave up, where they did, and with those who ran, anywhere else.
    pub fn has_turned(&self, person: PersonId) -> bool {
        let who = person.identity();
        self.trails.iter().any(|(quest, trail)| {
            let all = quest.info().stages;
            let (now, before) = trail.stages.split_last().unwrap_or((&0, &[]));
            let turned = |stage: &usize, is_over: bool| {
                let tasks = all.get(*stage).map_or(&[][..], |stage| stage.tasks);
                tasks.iter().any(|task| match *task {
                    Task::Betrayal(at, _, _, outcome) if at.identity() == who => {
                        !is_over
                            || match outcome {
                                Outcome::Death => true,
                                Outcome::Surrender => at != person,
                                Outcome::Flight => at == person,
                            }
                    }
                    _ => false,
                })
            };
            turned(now, false) || before.iter().any(|stage| turned(stage, true))
        })
    }

    /// Everybody who travels with the hero at the moment.
    pub fn company(&self) -> impl Iterator<Item = (QuestId, &'static Companion)> + '_ {
        self.active().flat_map(|quest| {
            let stage = self.stage(quest).unwrap_or(0);
            let company = quest.info().company.iter();
            company
                .filter(move |companion| (companion.from..=companion.to).contains(&stage))
                .map(move |companion| (quest, companion))
        })
    }

    /// What can still happen on the road, with its number.
    pub fn encounters(&self) -> impl Iterator<Item = (QuestId, usize, Meeting)> + '_ {
        self.active().flat_map(|quest| {
            let stage = self.stage(quest);
            let met = self.trails.get(&quest).map(|trail| &trail.met);
            let road = quest.info().road.iter().enumerate();
            road.filter(move |(number, encounter)| {
                Some(encounter.stage) == stage && met.is_none_or(|met| !met.contains(number))
            })
            .map(move |(number, encounter)| (quest, number, encounter.meeting))
        })
    }

    /// Remembers that something on the road has happened.
    pub fn meet(&mut self, quest: QuestId, number: usize) {
        let trail = self.trails.entry(quest).or_default();
        let encounter = quest.info().road.get(number);
        if trail.met.insert(number)
            && encounter.is_some_and(|e| matches!(e.meeting, Meeting::Runner(..)))
        {
            trail.remember(Memory::Runner(number));
        }
    }

    /// Everything that was said and found out because of a quest, the oldest first.
    pub fn episodes(&self, quest: QuestId) -> Vec<Episode> {
        let trail = self.trails.get(&quest);
        let memories = trail.and_then(|trail| trail.memories.as_ref());
        let info = quest.info();
        let told = memories.into_iter().flatten();
        told.filter_map(|memory| memory.tell(&info)).collect()
    }

    /// Fills in what was said before it was written down, as far as the way of each quest tells.
    pub(crate) fn recall(&mut self) {
        // The oldest files have no trail for quests that are still at their beginning.
        let active: Vec<_> = self.active().collect();
        for quest in active {
            self.trails.entry(quest).or_insert_with(|| Trail {
                memories: None,
                ..Trail::default()
            });
        }
        let endings: Vec<_> = self
            .trails
            .keys()
            .map(|q| (*q, self.ending_of(*q)))
            .collect();
        for (quest, ending) in endings {
            let Some(trail) = self.trails.get_mut(&quest) else {
                continue;
            };
            if trail.memories.is_none() {
                let met: Vec<_> = trail.met.iter().copied().collect();
                let done = trail.done.iter().copied();
                let told = memory::recall(&quest.info(), &trail.stages, done, ending, &met);
                trail.memories = Some(told);
            }
        }
    }

    /// The tasks of the current stage with their numbers and whether each is done.
    pub fn tasks(&self, quest: QuestId) -> Vec<(usize, &'static Task, bool)> {
        let Some(stage) = self.stage(quest) else {
            return vec![];
        };
        let tasks = quest.info().stages[stage].tasks.iter().enumerate();
        tasks
            .map(|(i, task)| (i, task, self.is_fulfilled(quest, i, task)))
            .collect()
    }

    pub fn open_tasks(
        &self,
        quest: QuestId,
    ) -> impl Iterator<Item = (usize, &'static Task)> + use<> {
        let tasks = self.tasks(quest).into_iter();
        tasks
            .filter(|(.., done)| !done)
            .map(|(i, task, _)| (i, task))
    }

    /// How many deeds were done for the task of the current stage that counts them.
    pub fn count(&self, quest: QuestId) -> u32 {
        match self.state(quest) {
            Some(QuestState::Active { count }) => count,
            _ => 0,
        }
    }

    fn is_fulfilled(&self, quest: QuestId, number: usize, task: &Task) -> bool {
        match *task {
            Task::Kill(_, need) | Task::Gather(need) => self.count(quest) >= need,
            Task::Defeat(foe) => self.is_slain(foe),
            Task::Visit(place) => self.is_discovered(place),
            Task::Loot(place) => self.is_opened(place),
            _ => self
                .trails
                .get(&quest)
                .is_some_and(|trail| trail.done.contains(&number)),
        }
    }

    /// Conversations a person is waiting for, as quest and number of the task.
    pub fn matters_for(&self, person: PersonId) -> Vec<(QuestId, usize)> {
        let waits = |task: &Task| task.conversation().is_some_and(|(who, _)| who == person);
        self.active()
            .flat_map(|quest| {
                let tasks = self.open_tasks(quest);
                tasks
                    .filter(|(_, task)| waits(task))
                    .map(move |(number, _)| (quest, number))
            })
            .collect()
    }

    /// Where the open tasks of a quest can be done. Foes of a kind live in many places, so the
    /// one closest to where the quest began stands for all of them.
    pub fn goals(&self, quest: QuestId) -> Vec<Goal> {
        let tasks = self.open_tasks(quest);
        let home = quest.info().origin();
        tasks
            .filter_map(|(_, task)| match *task {
                Task::Kill(foe, _) => PlaceId::lair_near(foe, home).map(Goal::middle_of),
                _ => task.goal(),
            })
            .collect()
    }

    /// Takes a quest for done without anybody having done it.
    pub(crate) fn skip(&mut self, quest: QuestId) {
        self.quests.insert(quest, QuestState::Done);
    }

    /// Returns false when the quest is not on offer.
    pub(crate) fn accept(&mut self, quest: QuestId, level: u32) -> bool {
        let available = self.is_available(quest, level);
        if available {
            self.quests.insert(quest, QuestState::Active { count: 0 });
            let mut trail = Trail::default();
            trail.remember(Memory::Beginning);
            self.trails.insert(quest, trail);
            let find = quest.info().find;
            self.items.extend(find.and_then(|find| find.item));
        }
        available
    }

    pub(crate) fn record(&mut self, deed: Deed) -> Vec<Event> {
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
        let active: Vec<_> = self.active().collect();
        for quest in active {
            let counts = self.open_tasks(quest).any(|(_, task)| match (task, deed) {
                (Task::Kill(wanted, _), Deed::Killed(foe)) => *wanted == foe,
                (Task::Gather(_), Deed::Gathered) => true,
                _ => false,
            });
            if counts && let Some(QuestState::Active { count }) = self.quests.get_mut(&quest) {
                *count += 1;
            }
        }
        self.advance()
    }

    /// Finishes a task that is done by talking, searching or fighting at a spot. `reply` is the
    /// number of the chosen answer. Returns nothing when there is no such task to do.
    pub(crate) fn complete(
        &mut self,
        quest: QuestId,
        number: usize,
        reply: Option<usize>,
    ) -> Vec<Event> {
        let Some((_, task)) = self.open_tasks(quest).find(|(i, _)| *i == number) else {
            return vec![];
        };
        let to = match (task, reply) {
            (Task::Decide(_, _, replies) | Task::Choose(_, replies), Some(reply)) => {
                match replies.get(reply) {
                    Some(reply) => reply.to,
                    None => return vec![],
                }
            }
            (Task::Decide(..) | Task::Choose(..), None) | (_, Some(_)) => return vec![],
            (Task::Kill(..) | Task::Gather(_) | Task::Defeat(_), _)
            | (Task::Visit(_) | Task::Loot(_), _) => return vec![],
            _ => To::Next,
        };
        self.items.extend(task.gives());
        if let Task::Hand(_, _, item) = task {
            self.items.remove(item);
        }
        let stage = self.stage(quest).unwrap_or(0);
        let trail = self.trails.entry(quest).or_default();
        trail.done.insert(number);
        if memory::is_memorable(task) {
            trail.remember(Memory::Task {
                stage,
                task: number,
                reply,
            });
        }
        if to == To::Next {
            return self.advance();
        }
        let mut events = vec![self.go(quest, to)];
        events.extend(self.advance());
        events
    }

    /// Moves every quest on whose current stage is complete.
    pub(crate) fn advance(&mut self) -> Vec<Event> {
        let mut events = vec![];
        let active: Vec<_> = self.active().collect();
        for quest in active {
            while let Some(stage) = self.stage(quest)
                && self.open_tasks(quest).next().is_none()
            {
                events.push(self.go(quest, quest.info().stages[stage].next));
            }
        }
        events
    }

    fn go(&mut self, quest: QuestId, to: To) -> Event {
        let info = quest.info();
        let now = self.stage(quest).unwrap_or(0);
        let trail = self.trails.entry(quest).or_default();
        let (next, ending) = match to {
            To::Next if now + 1 < info.stages.len() => (Some(now + 1), 0),
            To::Next => (None, 0),
            To::Stage(stage) => (Some(stage), 0),
            To::End(ending) => (None, ending),
        };
        trail.done.clear();
        if let Some(stage) = next {
            trail.stages.push(stage);
            self.quests.insert(quest, QuestState::Active { count: 0 });
            return Event::Advanced(quest);
        }
        trail.ending = ending;
        self.quests.insert(quest, QuestState::Done);
        // Letters are kept to be read again; everything else has served its purpose.
        for item in quest.items() {
            if item.info().text.is_none() {
                self.items.remove(&item);
            }
        }
        Event::Finished(quest)
    }

    /// Whether every recorded stage exists, which an edited save file cannot be trusted with.
    pub(crate) fn is_valid(&self) -> bool {
        self.trails.iter().all(|(quest, trail)| {
            let info = quest.info();
            !trail.stages.is_empty()
                && trail.stages.iter().all(|stage| *stage < info.stages.len())
                && trail.ending < info.endings.len()
        })
    }
}
