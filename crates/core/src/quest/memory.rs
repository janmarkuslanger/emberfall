//! What was said and found out in the course of a quest, to be read again.

use serde::{Deserialize, Serialize};

use super::{Meeting, Quest, Reply, Say, Task, To};
use crate::people::PersonId;

/// A conversation that has taken place, or something that was examined. The words are those of the
/// quest, so only their place is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Memory {
    /// How the quest began.
    Beginning,
    Task {
        stage: usize,
        task: usize,
        /// The number of the chosen answer. Also missing where files from before there were
        /// memories do not tell it.
        reply: Option<usize>,
    },
    /// Somebody has run after the hero, by the number of the encounter.
    Runner(usize),
}

/// A memory in full.
#[derive(Clone, Debug, PartialEq)]
pub struct Episode {
    pub scene: Scene,
    pub lines: Vec<Line>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scene {
    /// The hero has spoken with somebody.
    With(PersonId),
    /// The hero has looked at something, such as "A dead courier".
    At(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Line {
    /// Said aloud by one of the two.
    Said(Say),
    /// What the hero has seen.
    Seen(&'static str),
    /// What the hero has decided without anybody to tell.
    Decided(&'static str),
    /// The hero has given an answer, but nobody knows which.
    Forgotten,
}

fn spoken(person: PersonId, says: &[Say]) -> Episode {
    Episode {
        scene: Scene::With(person),
        lines: says.iter().copied().map(Line::Said).collect(),
    }
}

impl Memory {
    /// Returns nothing for what was neither talking nor looking.
    pub(super) fn tell(self, quest: &Quest) -> Option<Episode> {
        match self {
            Self::Beginning => Some(match quest.find {
                Some(find) => Episode {
                    scene: Scene::At(find.what),
                    lines: vec![Line::Seen(find.text), Line::Said(Say::You(quest.accept))],
                },
                None => {
                    let mut episode = spoken(quest.giver, quest.offer);
                    episode.lines.push(Line::Said(Say::You(quest.accept)));
                    episode
                }
            }),
            Self::Runner(number) => match quest.road.get(number)?.meeting {
                Meeting::Runner(person, says) => Some(spoken(person, says)),
                Meeting::Attack(..) => None,
            },
            Self::Task { stage, task, reply } => {
                let task = quest.stages.get(stage)?.tasks.get(task)?;
                let mut episode = match (task.conversation(), task.search()) {
                    (Some((person, says)), _) => spoken(person, says),
                    (None, Some(search)) => Episode {
                        scene: Scene::At(search.what),
                        lines: vec![Line::Seen(search.text)],
                    },
                    (None, None) => return None,
                };
                let replies = task.replies();
                let is_talk = task.conversation().is_some();
                match reply.and_then(|reply| replies.get(reply)) {
                    Some(Reply { say, answer, .. }) if is_talk => {
                        let words = [Say::You(say), Say::Them(answer)];
                        episode.lines.extend(words.map(Line::Said));
                    }
                    Some(Reply { say, answer, .. }) => {
                        episode
                            .lines
                            .extend([Line::Decided(say), Line::Seen(answer)]);
                    }
                    None if !replies.is_empty() => episode.lines.push(Line::Forgotten),
                    None => {}
                }
                Some(episode)
            }
        }
    }
}

/// Works out what must have been said from the way a quest has taken, for files that do not say so.
/// What may or may not have happened is left out.
pub(super) fn recall(
    quest: &Quest,
    stages: &[usize],
    done: impl Iterator<Item = usize>,
    ending: Option<usize>,
    met: &[usize],
) -> Vec<Memory> {
    let mut memories = vec![Memory::Beginning];
    let resolve = |to: To, stage: usize| match to {
        To::Next if stage + 1 < quest.stages.len() => To::Stage(stage + 1),
        To::Next => To::End(0),
        _ => to,
    };
    let mut done = Some(done);
    for (i, stage) in stages.iter().copied().enumerate() {
        let Some(info) = quest.stages.get(stage) else {
            continue;
        };
        let next = match stages.get(i + 1) {
            Some(next) => Some(To::Stage(*next)),
            None => ending.map(To::End),
        };
        let remember = |(task, reply)| Memory::Task { stage, task, reply };
        if let Some(next) = next {
            let leads_on = |reply: &Reply| match reply.to {
                To::Next => resolve(info.next, stage) == next,
                to => to == next,
            };
            let tasks = info.tasks.iter().enumerate();
            let decisions = tasks.clone().filter_map(|(number, task)| {
                let mut fitting =
                    (0..task.replies().len()).filter(|i| leads_on(&task.replies()[*i]));
                let first = fitting.next()?;
                let is_clear = fitting.next().is_none();
                Some((number, is_clear.then_some(first)))
            });
            let decisions: Vec<_> = decisions.collect();
            // An answer can lead on while other things are still to be done.
            let mut replies = info.tasks.iter().flat_map(|task| task.replies());
            if replies.all(|reply| reply.to == To::Next) {
                memories.extend(tasks.map(|(number, _)| {
                    let decision = decisions.iter().find(|(at, _)| *at == number);
                    remember((number, decision.and_then(|(_, reply)| *reply)))
                }));
            } else if let [decision] = decisions[..] {
                memories.push(remember(decision));
            }
        } else {
            let done = done.take().into_iter().flatten();
            memories.extend(done.map(|task| remember((task, None))));
        }
        let encounters = quest.road.iter().enumerate();
        let here = encounters.filter(|(number, e)| e.stage == stage && met.contains(number));
        memories.extend(here.map(|(number, _)| Memory::Runner(number)));
    }
    memories.retain(|memory| memory.tell(quest).is_some());
    memories
}

/// Whether doing a task leaves something to remember.
pub(super) fn is_memorable(task: &Task) -> bool {
    task.conversation().is_some() || task.search().is_some()
}
