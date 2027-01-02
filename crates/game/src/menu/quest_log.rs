//! The quest log: every accepted quest in a list, and one page for each.

use emberfall_core::adventure::Adventure;
use emberfall_core::people::PersonId;
use emberfall_core::places::PlaceKind;
use emberfall_core::quest::{Goal, QuestId, Task};
use emberfall_core::world::AreaId;

use super::pages::{Action, Page, View};

/// What sort of quest it is, such as "Main story - Hunt".
pub fn kind(quest: QuestId) -> String {
    let line = if quest.is_main_story() {
        "Main story"
    } else {
        "Side quest"
    };
    format!("{line} - {}", quest.info().genre.label())
}

/// What an ending pays. Without one, what can be expected.
pub fn reward(quest: QuestId, ending: Option<usize>) -> String {
    let endings = quest.info().endings;
    let paid = endings[ending.unwrap_or(0)];
    let weapon = paid.weapon.map(|weapon| weapon.stats().name);
    let weapon = weapon.map_or(String::new(), |name| format!(", {name}"));
    if ending.is_none() && endings.len() > 1 {
        let gold = endings.iter().map(|ending| ending.gold);
        let (least, most) = (gold.clone().min().unwrap_or(0), gold.max().unwrap_or(0));
        return format!("{least} to {most} gold, depending on you");
    }
    format!("{} gold, {} experience{weapon}", paid.gold, paid.xp)
}

fn whereabouts(person: PersonId) -> String {
    let info = person.info();
    let home = info.home.info().name;
    match person.building() {
        Some(building) if info.home.info().kind != PlaceKind::Cabin => {
            format!("{}, {} in {home}", info.name, building.kind().label())
        }
        _ => format!("{}, {home}", info.name),
    }
}

fn place_of(goal: Goal) -> String {
    let place = goal.place.info().name;
    match goal.area {
        // A cabin is its only building.
        AreaId::Interior(building) if goal.place.info().kind != PlaceKind::Cabin => {
            format!("{} in {place}", building.kind().label())
        }
        _ => place.to_string(),
    }
}

/// A task as the quest log and the display say it.
pub fn task(task: &Task, count: u32) -> String {
    let place = task.goal().map_or(String::new(), place_of);
    match *task {
        Task::Kill(foe, need) => {
            format!("Kill: {}  {} / {need}", foe.stats().name, count.min(need))
        }
        Task::Gather(need) => format!("Gather frost blooms  {} / {need}", count.min(need)),
        Task::Defeat(foe) => format!("Defeat {}", foe.stats().name),
        Task::Visit(_) => format!("Find {place}"),
        Task::Loot(_) => format!("Open the chest in {place}"),
        Task::Search(search) | Task::Choose(search, _) => format!("{} ({place})", search.what),
        Task::Fight(what, ..) => format!("{what} ({place})"),
        Task::Betrayal(person, ..) => format!("Defeat {} ({place})", person.info().name),
        Task::Talk(person, _)
        | Task::Receive(person, ..)
        | Task::Hand(person, ..)
        | Task::Decide(person, ..) => format!("Speak to {}", whereabouts(person)),
    }
}

/// What is in the way of a task at this hour, in brackets, or nothing.
pub fn obstacle(adventure: &Adventure, task: &Task) -> String {
    let person = task.conversation().map(|(person, _)| person);
    let reason = task
        .goal()
        .and_then(|goal| adventure.obstacle(goal.area, person));
    reason.map_or_else(String::new, |reason| format!("  ({reason})"))
}

/// Who the main story goes on with, and when.
pub fn next_chapter(adventure: &Adventure) -> Option<(PersonId, String)> {
    let chapter = adventure.journal.next_chapter()?.info();
    let giver = whereabouts(chapter.giver);
    let text = if adventure.hero.level < chapter.level {
        format!("The story goes on at level {}: {giver}", chapter.level)
    } else {
        let asleep = adventure.obstacle(chapter.giver.area(), Some(chapter.giver));
        let asleep = asleep.map_or_else(String::new, |reason| format!("  ({reason})"));
        format!("The story goes on. Speak to {giver}{asleep}")
    };
    Some((chapter.giver, text))
}

pub fn list(adventure: &Adventure) -> View {
    let journal = &adventure.journal;
    let (main, side): (Vec<_>, Vec<_>) = journal.active().partition(|q| q.is_main_story());
    let done: Vec<_> = QuestId::ALL
        .into_iter()
        .filter(|quest| journal.is_done(*quest))
        .collect();
    let hint = if main.is_empty() && side.is_empty() {
        "No quest is calling you. Look for people with a ! above them, or search what lies around."
    } else {
        "Choose a quest to read more. > marks the one you are following."
    };
    let body = format!("{hint}\n{} of {} done", done.len(), QuestId::ALL.len());
    let mut view = View::new("Quest Log", body);
    if let Some((_, text)) = next_chapter(adventure) {
        view = view.highlight(text);
    }
    for (heading, quests) in [("MAIN STORY", main), ("SIDE QUESTS", side), ("DONE", done)] {
        if quests.is_empty() {
            continue;
        }
        view = view.note(format!("- {heading} -"));
        for quest in quests {
            let mark = if adventure.tracked == Some(quest) {
                "> "
            } else {
                ""
            };
            view = view.row(
                format!("{mark}{}", quest.info().title),
                Action::Open(Page::Entry(quest)),
            );
        }
    }
    view.row("Close", Action::Close)
}

pub fn entry(quest: QuestId, adventure: &Adventure) -> View {
    let info = quest.info();
    let journal = &adventure.journal;
    let is_done = journal.is_done(quest);
    let mut view = View {
        is_prose: true,
        ..View::new(info.title, kind(quest))
    }
    .note(match info.find {
        Some(find) => format!("Found: {}, {}", find.what, find.place().info().name),
        None => format!("From: {}", whereabouts(info.giver)),
    })
    .note("");
    let stages = journal.stages(quest);
    for (i, stage) in stages.iter().enumerate() {
        let is_current = i + 1 == stages.len() && !is_done;
        view = if is_current {
            view.highlight(stage.log)
        } else {
            view.note(stage.log)
        };
    }
    for (_, what, done) in journal.tasks(quest) {
        let mark = if done { "x" } else { " " };
        let obstacle = if done {
            String::new()
        } else {
            obstacle(adventure, what)
        };
        let text = task(what, journal.count(quest)) + &obstacle;
        view = view.highlight(format!("  [{mark}] {text}"));
    }
    if let Some(ending) = journal.ending(quest) {
        view = view.highlight(ending.epilogue);
    }
    view = view
        .note("")
        .note(format!(
            "Reward: {}",
            reward(quest, journal.ending_of(quest))
        ))
        .note("");
    for item in journal
        .items()
        .filter(|item| quest.items().any(|i| i == *item))
    {
        view = view.row(
            format!("In your pack: {}", item.info().name),
            Action::Open(Page::Item(item)),
        );
    }
    if adventure.tracked == Some(quest) {
        view = view.note("You are following this quest.").row(
            "Show it on the map",
            Action::Open(Page::Map(super::pages::Scale::World)),
        );
    } else if journal.stage(quest).is_some() {
        view = view.row("Follow this quest", Action::Track(quest));
    }
    view.row("Back to the quest log", Action::Open(Page::Journal))
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::hero::{Class, Gender, Hero, Race};
    use emberfall_core::places::PlaceId;
    use emberfall_core::quest::Deed;

    fn adventure() -> Adventure {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Mage);
        Adventure::new(1, hero)
    }

    fn says(view: &View, text: &str) -> bool {
        view.rows.iter().any(|row| row.text.contains(text))
    }

    #[test]
    fn the_log_lists_accepted_quests_only_and_opens_them() {
        let mut adventure = adventure();
        let wolves = QuestId::WolvesAtTheGate;
        let open = |view: View, quest| {
            view.rows
                .iter()
                .any(|row| row.action == Some(Action::Open(Page::Entry(quest))))
        };
        assert!(!open(list(&adventure), wolves));
        adventure.skip_prologue();
        adventure.accept(wolves);
        assert!(open(list(&adventure), wolves));
        assert!(!open(list(&adventure), QuestId::FrostBlooms));
    }

    #[test]
    fn tasks_are_ticked_off_one_by_one_and_the_past_stays_readable() {
        let mut adventure = adventure();
        let quest = QuestId::WhisperingStones;
        adventure.skip_prologue();
        adventure.accept(quest);
        adventure.record(Deed::Discovered(PlaceId::EastStone));
        let view = entry(quest, &adventure);
        assert!(says(&view, "[x] Find Sunward Stone"));
        assert!(says(&view, "[ ] Find Starfall Stone"));
        for place in [PlaceId::SouthStone, PlaceId::NorthStone] {
            adventure.record(Deed::Discovered(place));
        }
        let view = entry(quest, &adventure);
        assert!(says(&view, "[ ] Speak to Liora"));
        assert!(says(&view, quest.info().stages[0].log));
    }

    #[test]
    fn the_log_says_with_whom_the_story_goes_on_and_at_what_level() {
        let mut adventure = adventure();
        assert!(says(&list(&adventure), "Speak to Maren, Hearthvale"));
        adventure.accept(QuestId::TheNightItFlewOver);
        assert_eq!(next_chapter(&adventure), None);

        let mut adventure = self::adventure();
        adventure.hero.level = 5;
        while let Some(quest) = adventure.journal.next_chapter()
            && adventure.accept(quest)
        {
            while let Some((number, what)) = adventure.journal.open_tasks(quest).next() {
                match *what {
                    Task::Kill(foe, _) | Task::Defeat(foe) => {
                        drop(adventure.record(Deed::Killed(foe)));
                    }
                    Task::Visit(place) => drop(adventure.record(Deed::Discovered(place))),
                    Task::Loot(place) => drop(adventure.record(Deed::Opened(place))),
                    _ => drop(adventure.complete(quest, number, None)),
                }
            }
            // Only the quests are meant to move the story on.
            adventure.hero.level = 5;
        }
        assert!(says(&list(&adventure), "at level 8: Maren"));
    }

    #[test]
    fn only_a_running_quest_that_is_not_followed_can_be_followed() {
        let mut adventure = adventure();
        let (first, second) = (QuestId::WolvesAtTheGate, QuestId::LetterToTheNorth);
        let can_follow = |adventure: &Adventure, quest| {
            let rows = entry(quest, adventure).rows;
            rows.iter()
                .any(|row| row.action == Some(Action::Track(quest)))
        };
        adventure.skip_prologue();
        adventure.accept(first);
        adventure.accept(second);
        assert!(can_follow(&adventure, first));
        assert!(!can_follow(&adventure, second));
        adventure.complete(second, 0, None);
        assert!(!can_follow(&adventure, second));
    }

    #[test]
    fn what_was_found_can_be_read_from_the_log() {
        let mut adventure = adventure();
        let quest = QuestId::PipsTreasure;
        adventure.hero.level = 9;
        adventure.accept(QuestId::BloodOnTheCobbles);
        while let Some((number, what)) = adventure
            .journal
            .open_tasks(QuestId::BloodOnTheCobbles)
            .next()
        {
            let reply = (!what.replies().is_empty()).then_some(0);
            adventure.complete(QuestId::BloodOnTheCobbles, number, reply);
        }
        adventure.accept(quest);
        adventure.complete(quest, 0, None);
        assert!(says(&entry(quest, &adventure), "In your pack: Pip's Map"));
    }
}
