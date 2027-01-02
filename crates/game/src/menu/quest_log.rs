//! The quest log: every accepted quest in a list, and one page for each.

use emberfall_core::adventure::Adventure;
use emberfall_core::guild::GuildId;
use emberfall_core::people::PersonId;
use emberfall_core::places::PlaceKind;
use emberfall_core::quest::{Goal, Line, QuestId, Say, Scene, Task};
use emberfall_core::world::AreaId;

use super::pages::{Action, Page, Prose, Row, Scale, Tab, View};

/// What sort of quest it is, such as "Main story - Hunt".
pub fn kind(quest: QuestId) -> String {
    let line = match GuildId::of(quest) {
        Some(guild) => guild.info().name,
        None if quest.is_main_story() => "Main story",
        None => "Side quest",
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
            format!("{}, {} in {home}", info.name, building.name())
        }
        _ => format!("{}, {home}", info.name),
    }
}

fn place_of(goal: Goal) -> String {
    let place = goal.place.info().name;
    match goal.area {
        // A cabin is its only building.
        AreaId::Interior(building) if goal.place.info().kind != PlaceKind::Cabin => {
            format!("{} in {place}", building.name())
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

/// Who the main story goes on with, and when.
pub fn next_chapter(adventure: &Adventure) -> Option<(PersonId, String)> {
    let chapter = adventure.journal.next_chapter()?.info();
    let giver = whereabouts(chapter.giver);
    let text = if adventure.hero.level < chapter.level {
        format!("The story goes on at level {}: {giver}", chapter.level)
    } else {
        format!("The story goes on. Speak to {giver}")
    };
    Some((chapter.giver, text))
}

/// The quests of the log that are under way, and those that are over.
fn split(adventure: &Adventure) -> (Vec<QuestId>, Vec<QuestId>) {
    let journal = &adventure.journal;
    let done = QuestId::ALL.into_iter().filter(|q| journal.is_done(*q));
    (journal.active().collect(), done.collect())
}

fn page_of_log(adventure: &Adventure, page: &Page, body: impl Into<String>) -> View {
    let (active, done) = split(adventure);
    let tab = |label: &str, quests: &[QuestId], leads_to: Page| Tab {
        label: format!("{label} ({})", quests.len()),
        is_open: leads_to == *page,
        page: leads_to,
    };
    View {
        tabs: vec![
            tab("Active", &active, Page::Journal),
            tab("Completed", &done, Page::FinishedQuests),
        ],
        is_prose: true,
        ..View::new("Quest Log", body)
    }
}

/// The main story comes first, the other quests have a heading of their own.
fn by_story(quests: Vec<QuestId>) -> [(&'static str, Vec<QuestId>); 2] {
    let (main, side) = quests.into_iter().partition(|q| q.is_main_story());
    [("MAIN STORY", main), ("SIDE QUESTS", side)]
}

pub fn under_way(adventure: &Adventure) -> View {
    let (active, _) = split(adventure);
    let chapter = next_chapter(adventure);
    let body = match adventure.tracked {
        Some(quest) => format!("You are following: {}", quest.info().title),
        None if chapter.is_some() => "You are following the main story.".into(),
        None if active.is_empty() => {
            "No quest is calling you. Look for people with a ! above them, or search what lies around."
                .into()
        }
        None => "You are following no quest. Choose one to read more.".into(),
    };
    let has_goal = adventure.tracked.is_some() || chapter.is_some();
    let mut view = page_of_log(adventure, &Page::Journal, body);
    for (i, (heading, quests)) in by_story(active).into_iter().enumerate() {
        // Between two chapters, the story itself can be followed.
        let story = chapter.as_ref().filter(|_| i == 0).map(|(_, text)| Row {
            text: "The main story".into(),
            detail: text.clone(),
            action: Some(Action::Follow(None)),
            point: Some(adventure.tracked.is_none()),
            ..Row::default()
        });
        let quests = quests.into_iter().map(|quest| Row {
            text: quest.info().title.into(),
            detail: open_task(quest, adventure),
            action: Some(Action::Open(Page::Entry(quest))),
            point: Some(adventure.tracked == Some(quest)),
            ..Row::default()
        });
        let rows: Vec<_> = story.into_iter().chain(quests).collect();
        if !rows.is_empty() {
            view = view.prose(Prose::Heading, heading);
            view.rows.extend(rows);
        }
    }
    view.start = view.rows.iter().position(|row| row.point == Some(true));
    view = view.note("");
    if has_goal {
        view = view.row("Show the goal on the map", to_map());
    }
    view.row("Guilds", Action::Open(Page::Guilds))
        .row("Close", Action::Close)
}

pub fn finished(adventure: &Adventure) -> View {
    let (_, done) = split(adventure);
    let body = format!("{} of {} quests done", done.len(), QuestId::ALL.len());
    let mut view = page_of_log(adventure, &Page::FinishedQuests, body);
    if done.is_empty() {
        view = view.note("What you have brought to an end can be read again here.");
    }
    for (heading, quests) in by_story(done) {
        if !quests.is_empty() {
            view = view.prose(Prose::Heading, heading);
        }
        for quest in quests {
            view = view.row(quest.info().title, Action::Open(Page::Entry(quest)));
        }
    }
    view.note("").row("Close", Action::Close)
}

/// What is to be done next for a quest, in one line.
fn open_task(quest: QuestId, adventure: &Adventure) -> String {
    let journal = &adventure.journal;
    let mut tasks = journal.open_tasks(quest);
    let Some((_, first)) = tasks.next() else {
        return String::new();
    };
    let first = task(first, journal.count(quest));
    match tasks.count() {
        0 => first,
        more => format!("{first}  (and {more} more)"),
    }
}

fn to_map() -> Action {
    Action::Open(Page::Map(Scale::World))
}

/// Where a list leads that the quest is on.
fn back(quest: QuestId, adventure: &Adventure) -> Action {
    Action::Open(if adventure.journal.is_done(quest) {
        Page::FinishedQuests
    } else {
        Page::Journal
    })
}

pub fn entry(quest: QuestId, adventure: &Adventure) -> View {
    let info = quest.info();
    let journal = &adventure.journal;
    let is_done = journal.is_done(quest);
    let mut view = View {
        is_prose: true,
        ..View::new(info.title, kind(quest))
    };
    if adventure.tracked == Some(quest) {
        view.rows.push(Row {
            text: "You are following this quest.".into(),
            is_bright: true,
            point: Some(true),
            ..Row::default()
        });
        view = view.row("Show the goal on the map", to_map());
    } else if journal.stage(quest).is_some() {
        view.rows.push(Row {
            text: "Follow this quest".into(),
            action: Some(Action::Follow(Some(quest))),
            point: Some(false),
            ..Row::default()
        });
    }
    let talks = journal.episodes(quest).len();
    if talks > 0 {
        view = view.row(
            format!("Read again what was said ({talks})"),
            Action::Open(Page::History(quest)),
        );
    }
    view = view.prose(Prose::Heading, "THE STORY SO FAR");
    view = view.note(match info.find {
        Some(find) => format!("Found: {}, {}", find.what, find.place().info().name),
        None => format!("From: {}", whereabouts(info.giver)),
    });
    let stages = journal.stages(quest);
    for (i, stage) in stages.iter().enumerate() {
        view = view.prose(Prose::Told, stage.log);
        if i + 1 == stages.len() && !is_done {
            view = view.brightly();
        }
    }
    if let Some(ending) = journal.ending(quest) {
        view = view.prose(Prose::Told, ending.epilogue).brightly();
    }
    let tasks = journal.tasks(quest);
    if !tasks.is_empty() {
        view = view.prose(Prose::Heading, "TO DO");
    }
    for (_, what, done) in tasks {
        let mark = if done { "x" } else { " " };
        let text = task(what, journal.count(quest));
        view = view.highlight(format!("[{mark}] {text}"));
    }
    view = view.prose(Prose::Heading, "REWARD");
    view = view.note(reward(quest, journal.ending_of(quest))).note("");
    for item in journal
        .items()
        .filter(|item| quest.items().any(|i| i == *item))
    {
        view = view.row(
            format!("In your pack: {}", item.info().name),
            Action::Open(Page::Item(item)),
        );
    }
    view.row("Back to the quest log", back(quest, adventure))
}

/// Every conversation of a quest and everything that was examined, the oldest first.
pub fn history(quest: QuestId, adventure: &Adventure) -> View {
    let mut view = View {
        is_prose: true,
        ..View::new(
            quest.info().title,
            "What was said and found out, from the beginning.",
        )
    };
    let episodes = adventure.journal.episodes(quest);
    if episodes.is_empty() {
        view = view.note("Nobody has said anything about it yet.");
    }
    for episode in episodes {
        let (heading, name) = match episode.scene {
            Scene::With(person) => {
                let info = person.info();
                (format!("{}, {}", info.name, info.role), info.name)
            }
            Scene::At(what) => (what.to_string(), ""),
        };
        view = view.prose(Prose::Heading, heading);
        for line in episode.lines {
            view = match line {
                Line::Said(Say::Them(text)) => view.prose(Prose::Said(name), text),
                Line::Said(Say::You(text)) => view.prose(Prose::Answered, text),
                Line::Seen(text) => view.prose(Prose::Told, text).brightly(),
                Line::Decided(text) => view
                    .prose(Prose::Told, format!("You decided: {text}"))
                    .brightly(),
                Line::Forgotten => view.prose(
                    Prose::Told,
                    "You gave an answer then, but it was not written down.",
                ),
            };
        }
    }
    view.note("")
        .row("Back to the quest", Action::Open(Page::Entry(quest)))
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
        let mut rows = view.rows.iter();
        rows.any(|row| row.text.contains(text) || row.detail.contains(text))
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
        assert!(!open(under_way(&adventure), wolves));
        adventure.skip_prologue();
        adventure.accept(wolves);
        assert!(open(under_way(&adventure), wolves));
        assert!(!open(under_way(&adventure), QuestId::FrostBlooms));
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
        assert!(says(&under_way(&adventure), "Speak to Maren, Hearthvale"));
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
        assert!(says(&under_way(&adventure), "at level 8: Maren"));
    }

    #[test]
    fn only_a_running_quest_that_is_not_followed_can_be_followed() {
        let mut adventure = adventure();
        let (first, second) = (QuestId::WolvesAtTheGate, QuestId::LetterToTheNorth);
        let can_follow = |adventure: &Adventure, quest| {
            let rows = entry(quest, adventure).rows;
            rows.iter()
                .any(|row| row.action == Some(Action::Follow(Some(quest))))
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

    /// Finishes a quest with the first answer to every question.
    fn finish(adventure: &mut Adventure, quest: QuestId) {
        while let Some((number, what)) = adventure.journal.open_tasks(quest).next() {
            match *what {
                Task::Kill(foe, _) | Task::Defeat(foe) => {
                    adventure.record(Deed::Killed(foe));
                }
                Task::Visit(place) => drop(adventure.record(Deed::Discovered(place))),
                Task::Loot(place) => drop(adventure.record(Deed::Opened(place))),
                Task::Gather(_) => drop(adventure.record(Deed::Gathered)),
                _ => {
                    let reply = (!what.replies().is_empty()).then_some(0);
                    adventure.complete(quest, number, reply);
                }
            }
        }
    }

    fn leads_to(view: &View, page: Page) -> bool {
        let action = Some(Action::Open(page));
        view.rows.iter().any(|row| row.action == action)
    }

    #[test]
    fn quests_move_from_one_side_of_the_log_to_the_other_when_they_are_over() {
        let mut adventure = adventure();
        adventure.skip_prologue();
        let quest = QuestId::WolvesAtTheGate;
        adventure.accept(quest);
        assert!(leads_to(&under_way(&adventure), Page::Entry(quest)));
        assert!(!leads_to(&finished(&adventure), Page::Entry(quest)));
        finish(&mut adventure, quest);
        assert!(!leads_to(&under_way(&adventure), Page::Entry(quest)));
        assert!(leads_to(&finished(&adventure), Page::Entry(quest)));
        assert!(leads_to(&entry(quest, &adventure), Page::FinishedQuests));
        for view in [under_way(&adventure), finished(&adventure)] {
            let labels: Vec<_> = view.tabs.iter().map(|tab| tab.label.as_str()).collect();
            assert_eq!(labels, ["Active (0)", "Completed (2)"]);
            assert_eq!(view.tabs.iter().filter(|tab| tab.is_open).count(), 1);
        }
    }

    #[test]
    fn exactly_what_is_followed_has_a_golden_point_and_the_log_opens_there() {
        let mut adventure = adventure();
        adventure.skip_prologue();
        adventure.hero.level = 9;
        assert!(adventure.accept(QuestId::FrostBlooms));
        let followed = |adventure: &Adventure| {
            let view = under_way(adventure);
            let marked = view.rows.iter().filter(|row| row.point == Some(true));
            let marked: Vec<_> = marked.map(|row| row.text.clone()).collect();
            assert_eq!(view.rows[view.start.unwrap()].text, marked[0]);
            assert!(view.body.to_lowercase().contains(&marked[0].to_lowercase()));
            marked
        };
        adventure.tracked = Some(QuestId::FrostBlooms);
        assert_eq!(followed(&adventure), ["Frost Blooms"]);
        // Back to the main story, which goes on with a conversation and no quest.
        let story = Some(Action::Follow(None));
        let offers_story = |adventure: &Adventure| {
            let view = under_way(adventure);
            view.rows.iter().any(|row| row.action == story)
        };
        assert!(offers_story(&adventure));
        adventure.tracked = None;
        assert_eq!(followed(&adventure), ["The main story"]);
        // While a part of the story is under way, that is what can be followed.
        let chapter = QuestId::LetterToTheNorth;
        assert!(chapter.is_main_story() && adventure.accept(chapter));
        assert!(!offers_story(&adventure));
        adventure.tracked = Some(chapter);
        assert_eq!(followed(&adventure), [chapter.info().title]);
        adventure.tracked = Some(QuestId::FrostBlooms);
        assert_eq!(followed(&adventure), ["Frost Blooms"]);
    }

    #[test]
    fn the_history_tells_who_said_what_and_what_the_hero_answered() {
        let mut adventure = adventure();
        adventure.hero.level = 30;
        let mut is_any_answer_shown = false;
        for quest in QuestId::ALL {
            let info = quest.info();
            if !adventure.accept(quest) {
                continue;
            }
            for say in info.offer {
                let view = history(quest, &adventure);
                let wanted = match *say {
                    Say::Them(text) => (text, Prose::Said(info.giver.info().name)),
                    Say::You(text) => (text, Prose::Answered),
                };
                let mut rows = view.rows.iter();
                assert!(
                    rows.any(|row| (row.text.as_str(), row.prose) == (wanted.0, Some(wanted.1)))
                        || info.find.is_some(),
                    "{quest:?}: {wanted:?}"
                );
            }
            while let Some((number, what)) = adventure.journal.open_tasks(quest).next()
                && let Some(reply) = what.replies().first()
                && what.conversation().is_some()
            {
                adventure.complete(quest, number, Some(0));
                let view = history(quest, &adventure);
                let at = view.rows.iter().position(|row| row.text == reply.say);
                let at = at.unwrap_or_else(|| panic!("{quest:?}: {}", reply.say));
                assert_eq!(view.rows[at].prose, Some(Prose::Answered));
                assert_eq!(view.rows[at + 1].text, reply.answer);
                is_any_answer_shown = true;
            }
        }
        assert!(is_any_answer_shown);
    }

    #[test]
    fn everything_said_and_every_paragraph_of_the_story_can_be_scrolled_to() {
        let mut adventure = adventure();
        adventure.skip_prologue();
        let quest = QuestId::WolvesAtTheGate;
        adventure.accept(quest);
        finish(&mut adventure, quest);
        for view in [history(quest, &adventure), entry(quest, &adventure)] {
            let text = view.rows.iter().filter(|row| row.prose.is_some());
            let mut paragraphs = text.filter(|row| row.prose != Some(Prose::Heading));
            assert!(paragraphs.clone().count() > 1);
            assert!(paragraphs.all(Row::can_be_selected));
        }
    }
}
