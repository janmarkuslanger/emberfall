//! Conversations. Whatever is said aloud is a speech; the rows are what the hero can answer.

use emberfall_core::adventure::Adventure;
use emberfall_core::daytime::Bedding;
use emberfall_core::guild::GuildId;
use emberfall_core::items::ItemId;
use emberfall_core::people::PersonId;
use emberfall_core::quest::{Clue, Meeting, QuestId, Say, Task};

use super::Moment;
use super::pages::{Action, Page, Picture, View};
use super::{guilds, law, quest_log, skills};

/// Lines of a conversation shown at a time. One is easy to take in, and whoever says it is seen.
const LINES: usize = 1;

fn answers(view: View, adventure: &Adventure) -> View {
    view.note(format!("{} answers:", adventure.hero.name))
}

/// The part of a conversation that begins with a line.
fn conversation(
    view: View,
    adventure: &Adventure,
    person: PersonId,
    says: &[Say],
    from: usize,
) -> View {
    let lines = says.iter().skip(from).take(LINES);
    let view = view.with(person);
    lines.fold(view, |view, line| match line {
        Say::Them(text) => view.person_says(person, text),
        Say::You(text) => view.hero_says(&adventure.hero, text),
    })
}

/// The task a page has brought to its end, and the chosen reply.
pub fn concludes(page: &Page) -> Option<(Moment, Option<usize>)> {
    match *page {
        Page::Found(moment) => moment
            .task()?
            .replies()
            .is_empty()
            .then_some((moment, None)),
        Page::Answer(moment, reply) => Some((moment, Some(reply))),
        Page::Said(moment, from) => {
            let task = moment.task()?;
            let (_, says) = task.conversation()?;
            (from + LINES >= says.len() && task.replies().is_empty()).then_some((moment, None))
        }
        _ => None,
    }
}

/// Goes on after a task is done.
fn and_then(view: View, moment: Moment, adventure: &Adventure) -> View {
    let journal = &adventure.journal;
    let task = moment.task();
    if let Some(item) = task.and_then(Task::gives) {
        let verb = if item.info().text.is_some() {
            "Read"
        } else {
            "Look at"
        };
        return view
            .row(
                format!("{verb}: {}", item.info().name),
                Action::Open(Page::Item(item)),
            )
            .row("Put it in the pack", Action::Close);
    }
    if journal.is_done(moment.quest) {
        return view.row("Continue", Action::Open(Page::Reward(moment.quest)));
    }
    let person = task.and_then(Task::conversation).map(|(person, _)| person);
    match person {
        Some(person) if !journal.matters_for(person).is_empty() => {
            view.row("Continue", Action::Open(Page::Talk(person)))
        }
        _ => view.row("Continue", Action::Close),
    }
}

pub fn talk(person: PersonId, adventure: &Adventure) -> View {
    let (info, journal, level) = (person.info(), &adventure.journal, adventure.hero.level);
    let is_shunned = adventure.is_shunned_by(person);
    let is_open = adventure.is_trading(person) && !is_shunned;
    let sells = !adventure.wares_of(person).is_empty();
    let mut view = View::new("", "").person_says(person, info.greeting);
    if sells && !is_open {
        let excuse = if is_shunned {
            "I know who you are. Everybody does. I sell nothing to people the watch is after."
        } else if adventure.hour() < 12.0 {
            "If it is about the wares, nothing is unpacked yet. Come back when the sun is up."
        } else {
            "If it is about the wares, I have packed up for today. I am back tomorrow morning."
        };
        view = view.person_says(person, excuse);
    }
    let mut view = answers(view, adventure);
    for (quest, task) in journal.matters_for(person) {
        let stage = journal.stage(quest).unwrap_or(0);
        view = view.row(
            format!("\"We need to talk.\"  [Quest: {}]", quest.info().title),
            Action::Open(Page::Said(Moment { quest, stage, task }, 0)),
        );
    }
    for quest in journal.offers_of(person, level) {
        view = view.row(
            format!("\"You need help?\"  [New quest: {}]", quest.info().title),
            Action::Open(Page::Offer(quest, 0)),
        );
    }
    for quest in journal.offers_of(person, u32::MAX) {
        let needed = quest.info().level;
        if level < needed {
            view = view.note(format!(
                "{} has work for somebody more experienced. [Level {needed}]",
                info.name
            ));
        }
    }
    view = guilds::inquiry(view, person, adventure);
    view = law::debts(view, person, adventure);
    if let Some(attribute) = info.teaches {
        let price = adventure.hero.lesson_price();
        let text = format!(
            "\"Teach me.\"  [{} {} +{}, {price} gold]",
            attribute.label(),
            adventure.hero.attribute(attribute),
            attribute.step()
        );
        view = if price <= adventure.hero.gold {
            view.row(text, Action::Train(person))
        } else {
            view.note(text)
        };
    }
    view = skills::lesson(view, person, adventure);
    if person.keeps_an_inn() {
        view = view.row(
            "\"I need a bed.\"  [Sleep]",
            Action::Open(Page::Rest(Bedding::Inn)),
        );
    }
    if is_open && sells {
        view = view.row(
            "\"Show me your wares.\"  [Trade]",
            Action::Open(Page::Shop(person)),
        );
    }
    // Whoever sells weapons knows how to make them better.
    if is_open && !person.info().wares.is_empty() {
        view = view.row(
            "\"Can you improve my weapons?\"  [Forge]",
            Action::Open(Page::Forge(person)),
        );
    }
    let view = skills::pocket(view, person, adventure);
    let view = view.row("\"Farewell.\"  [Leave]", Action::Close);
    // Below the farewell, where nobody gets by accident.
    if adventure.can_attack(person) {
        let text = format!("Attack {}", info.name);
        return view.row(text, Action::Open(Page::Attack(person)));
    }
    view
}

pub fn offer(quest: QuestId, from: usize, adventure: &Adventure) -> View {
    let info = quest.info();
    let view = View::new(info.title, quest_log::kind(quest));
    let view = conversation(view, adventure, info.giver, info.offer, from);
    if from + LINES < info.offer.len() {
        return view
            .row("Continue", Action::Open(Page::Offer(quest, from + LINES)))
            .row("\"Not now.\"  [Leave]", Action::Close);
    }
    let view = view
        .note(format!(
            "Reward: {}{}",
            quest_log::reward(quest, None),
            persuasion(adventure)
        ))
        .note("");
    answers(view, adventure)
        .row(
            format!("\"{}\"  [Accept the quest]", info.accept),
            Action::Accept(quest),
        )
        .row("\"Not now.\"  [Leave]", Action::Close)
}

pub fn said(moment: Moment, from: usize, adventure: &Adventure) -> View {
    let Some((task, (person, says))) = moment
        .task()
        .and_then(|task| Some((task, task.conversation()?)))
    else {
        return View::new("", "").row("Continue", Action::Close);
    };
    let view = View::new(moment.quest.info().title, "");
    let view = conversation(view, adventure, person, says, from);
    if from + LINES < says.len() {
        return view.row("Continue", Action::Open(Page::Said(moment, from + LINES)));
    }
    if task.replies().is_empty() {
        return and_then(view, moment, adventure);
    }
    let view = answers(view, adventure);
    let replies = task.replies().iter().enumerate();
    replies
        .fold(view, |view, (i, reply)| {
            view.row(
                format!("\"{}\"", reply.say),
                Action::Open(Page::Answer(moment, i)),
            )
        })
        .row("\"I need to think about it.\"  [Leave]", Action::Close)
}

/// What somebody has run after the hero to say.
pub fn runner(quest: QuestId, number: usize, from: usize, adventure: &Adventure) -> View {
    let view = View::new(quest.info().title, "");
    let Some(Meeting::Runner(person, says)) = quest.info().road.get(number).map(|e| e.meeting)
    else {
        return view.row("Continue", Action::Close);
    };
    let view = conversation(view, adventure, person, says, from);
    let next = Page::Runner(quest, number, from + LINES);
    let is_over = from + LINES >= says.len();
    view.row(
        "Continue",
        if is_over {
            Action::Close
        } else {
            Action::Open(next)
        },
    )
}

/// What the other one says to a decision, or what comes of it if nobody is there.
pub fn answer(moment: Moment, reply: usize, adventure: &Adventure) -> View {
    let title = moment.quest.info().title;
    let task = moment.task();
    let chosen = task.and_then(|task| Some((task, task.replies().get(reply)?)));
    let view = match chosen {
        Some((Task::Choose(search, _), reply)) => examined(title, search.clue, reply.answer),
        Some((task, reply)) => {
            match task.conversation() {
                // What the hero says was just chosen.
                Some((person, _)) => View::new(title, "").person_says(person, reply.answer),
                None => View::new(title, "").hero_says(&adventure.hero, reply.say),
            }
        }
        None => View::new(title, ""),
    };
    and_then(view, moment, adventure)
}

fn examined(title: &str, clue: Clue, text: &str) -> View {
    View {
        picture: Some(Picture::Clue(clue)),
        ..View::new(title, text)
    }
}

/// The result of examining something.
pub fn found(moment: Moment, adventure: &Adventure) -> View {
    let title = moment.quest.info().title;
    let Some((task, search)) = moment.task().and_then(|task| Some((task, task.search()?))) else {
        return View::new(title, "").row("Continue", Action::Close);
    };
    let view = examined(title, search.clue, search.text);
    if task.replies().is_empty() {
        return and_then(view, moment, adventure);
    }
    let replies = task.replies().iter().enumerate();
    replies
        .fold(view, |view, (i, reply)| {
            view.row(reply.say, Action::Open(Page::Answer(moment, i)))
        })
        .row("Think about it first.  [Leave]", Action::Close)
}

/// Something that nobody has asked for.
pub fn find(quest: QuestId) -> View {
    let info = quest.info();
    let Some(find) = info.find else {
        return View::new(info.title, "").row("Continue", Action::Close);
    };
    examined(find.what, find.clue, find.text)
        .row(
            "Read what is written there",
            Action::Open(Page::Read(quest)),
        )
        .row("Leave it", Action::Close)
}

/// What is written on a find, and what the hero makes of it. It has a page of its own, as letters
/// can be long.
pub fn read(quest: QuestId, adventure: &Adventure) -> View {
    let info = quest.info();
    let item = info.find.and_then(|find| find.item).map(ItemId::info);
    let view = View {
        paper: item.and_then(|item| item.text).unwrap_or_default().into(),
        ..View::new(item.map_or(info.title, |item| item.name), "")
    };
    if !adventure.journal.is_available(quest, adventure.hero.level) {
        return view.row("Continue", Action::Close);
    }
    view.row(
        format!("\"{}\"  [Begin the quest]", info.accept),
        Action::Accept(quest),
    )
    .row("Leave it", Action::Close)
}

/// What a persuasive hero gets on top of a reward.
fn persuasion(adventure: &Adventure) -> String {
    match adventure.hero.bonus_on(100) {
        0 => String::new(),
        percent => format!("  (and {percent} % more gold for your persuasion)"),
    }
}

pub fn reward(quest: QuestId, adventure: &Adventure) -> View {
    let epilogue = adventure.journal.ending(quest);
    let epilogue = epilogue.map_or("", |ending| ending.epilogue);
    let received = quest_log::reward(quest, adventure.journal.ending_of(quest));
    let body = if epilogue.is_empty() {
        "Quest finished".into()
    } else {
        format!("Quest finished\n\n{epilogue}")
    };
    let mut view = View::new(quest.info().title, body)
        .note(format!("Received: {received}{}", persuasion(adventure)));
    if let Some(promotion) = guilds::promotion(quest) {
        view.picture = GuildId::of(quest).map(Picture::Guild);
        view = view.highlight(promotion);
    }
    if let Some(gain) = guilds::gain(quest, adventure) {
        view = view.highlight(gain);
    }
    view.row("Continue", Action::Close)
}

pub fn item(item: ItemId) -> View {
    let info = item.info();
    View {
        picture: Some(Picture::Item(info.icon)),
        paper: info.text.unwrap_or_default().into(),
        ..View::new(info.name, info.about)
    }
    .row("Close", Action::Close)
    .row("Open the pack", Action::Open(Page::Pack))
}

#[cfg(test)]
mod tests {
    use super::super::pages::Speaker;
    use super::*;
    use emberfall_core::hero::{Class, Gender, Hero, Race};

    fn adventure() -> Adventure {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Mage);
        Adventure::new(1, hero)
    }

    fn lines(view: &View) -> Vec<(Speaker, String)> {
        let speeches = view.speeches.iter();
        speeches
            .map(|speech| (speech.speaker, speech.text.clone()))
            .collect()
    }

    #[test]
    fn everything_said_has_the_right_speaker() {
        let mut adventure = adventure();
        let quest = QuestId::LetterToTheNorth;
        adventure.skip_prologue();
        let view = offer(quest, 0, &adventure);
        assert!(
            lines(&view)
                .iter()
                .all(|(speaker, _)| *speaker == Speaker::Person(PersonId::Tomas))
        );

        // The letter is handed to someone other than the giver.
        adventure.accept(quest);
        let (stage, task) = (0, 0);
        let hero = Speaker::Hero(Gender::Female, Race::Elf, Class::Mage);
        for (from, speaker) in [(0, hero), (1, Speaker::Person(PersonId::Sigrun))] {
            let view = said(Moment { quest, stage, task }, from, &adventure);
            let speakers: Vec<_> = lines(&view).into_iter().map(|line| line.0).collect();
            assert_eq!(speakers, [speaker]);
            // Both can be seen, whoever is speaking.
            assert_eq!(view.partner, Some(PersonId::Sigrun));
        }
    }

    /// Turns the pages of every conversation and collects what is said.
    #[test]
    fn no_line_of_a_conversation_is_lost() {
        let adventure = adventure();
        for quest in QuestId::ALL {
            for (stage, info) in quest.info().stages.iter().enumerate() {
                for (task, what) in info.tasks.iter().enumerate() {
                    let Some((_, says)) = what.conversation() else {
                        continue;
                    };
                    let moment = Moment { quest, stage, task };
                    let (mut heard, mut from) = (0, 0);
                    loop {
                        let page = Page::Said(moment, from);
                        heard += said(moment, from, &adventure).speeches.len();
                        let is_last = from + LINES >= says.len();
                        let decides = !what.replies().is_empty();
                        assert_eq!(concludes(&page).is_some(), is_last && !decides);
                        if is_last {
                            break;
                        }
                        from += LINES;
                    }
                    assert_eq!(heard, says.len(), "{quest:?}");
                }
            }
        }
    }

    #[test]
    fn a_decision_offers_every_reply_and_is_only_final_once_given() {
        let adventure = adventure();
        let quest = QuestId::BloodOnTheCobbles;
        let (stage, task) = (4, 0);
        let moment = Moment { quest, stage, task };
        let (_, says) = moment.task().unwrap().conversation().unwrap();
        let view = said(moment, says.len() - 1, &adventure);
        for reply in 0..2 {
            let page = Page::Answer(moment, reply);
            assert_eq!(concludes(&page), Some((moment, Some(reply))));
            let action = Some(Action::Open(page));
            assert!(view.rows.iter().any(|row| row.action == action));
        }
        assert!(view.rows.last().unwrap().action == Some(Action::Close));
    }

    #[test]
    fn a_choice_without_anybody_to_ask_is_only_final_once_made() {
        let mut adventure = adventure();
        let quest = QuestId::TrapsInOrder;
        let (stage, task) = (1, 0);
        let moment = Moment { quest, stage, task };
        let view = found(moment, &adventure);
        assert_eq!(concludes(&Page::Found(moment)), None);
        let replies = moment.task().unwrap().replies();
        for (i, reply) in replies.iter().enumerate() {
            let page = Page::Answer(moment, i);
            assert_eq!(concludes(&page), Some((moment, Some(i))));
            assert!(view.rows[i].action == Some(Action::Open(page)));
            assert_eq!(answer(moment, i, &adventure).body, reply.answer);
        }
        assert!(view.rows.last().unwrap().action == Some(Action::Close));

        // What is only looked at is over at once.
        let moment = Moment { stage: 0, ..moment };
        adventure.hero.level = 99;
        adventure.accept(quest);
        assert!(concludes(&Page::Found(moment)).is_some());
    }

    #[test]
    fn a_find_can_be_read_before_the_quest_begins_and_is_gone_afterwards() {
        let mut adventure = adventure();
        for quest in QuestId::ALL {
            let Some(found) = quest.info().find else {
                continue;
            };
            adventure.hero.level = quest.info().level;
            let begins = |adventure: &Adventure| {
                let rows = read(quest, adventure).rows;
                rows.iter()
                    .any(|row| row.action == Some(Action::Accept(quest)))
            };
            let view = find(quest);
            assert_eq!(view.title, found.what);
            assert!(view.rows[0].action == Some(Action::Open(Page::Read(quest))));
            let written = found.item.unwrap().info().text.unwrap();
            assert_eq!(read(quest, &adventure).paper, written);
            assert!(begins(&adventure));
            adventure.accept(quest);
            assert!(!begins(&adventure));
        }
    }

    #[test]
    fn work_for_experienced_heroes_is_hinted_at_but_not_offered() {
        let view = talk(PersonId::Aldous, &adventure());
        assert!(view.rows.iter().any(|row| row.text.contains("[Level 2]")));
        let offer = Some(Action::Open(Page::Offer(QuestId::TheHermitsRiddles, 0)));
        assert!(!view.rows.iter().any(|row| row.action == offer));
    }
}
