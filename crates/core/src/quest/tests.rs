use std::collections::BTreeSet;

use super::*;
use crate::adventure::Adventure;
use crate::hero::{Class, Gender, Hero, Race};
use crate::people::Presence;

const EXPERT: u32 = 99;

fn adventure() -> Adventure {
    let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Swordsman);
    Adventure::new(1, hero)
}

/// Does one task the way the game does it.
fn perform(journal: &mut Journal, quest: QuestId, number: usize, reply: usize) {
    let task = &quest.info().stages[journal.stage(quest).unwrap()].tasks[number];
    match *task {
        Task::Kill(foe, count) => {
            (0..count).for_each(|_| drop(journal.record(Deed::Killed(foe))));
        }
        Task::Gather(count) => (0..count).for_each(|_| drop(journal.record(Deed::Gathered))),
        Task::Defeat(foe) => drop(journal.record(Deed::Killed(foe))),
        Task::Visit(place) => drop(journal.record(Deed::Discovered(place))),
        Task::Loot(place) => drop(journal.record(Deed::Opened(place))),
        Task::Decide(..) => {
            assert!(journal.complete(quest, number, None).is_empty());
            assert!(!journal.complete(quest, number, Some(reply)).is_empty());
        }
        _ => {
            if let Task::Hand(_, _, item) = *task {
                assert!(journal.items.contains(&item), "{quest:?} needs {item:?}");
            }
            journal.complete(quest, number, None);
        }
    }
}

/// Plays a quest in every possible way and collects the endings reached.
fn explore(journal: Journal, quest: QuestId, endings: &mut BTreeSet<usize>, depth: usize) {
    assert!(depth < 40, "{quest:?} goes in circles");
    if let Some(ending) = journal.ending_of(quest) {
        endings.insert(ending);
        return;
    }
    let (number, task) = journal.open_tasks(quest).next().expect("something to do");
    if let Some((person, _)) = task.conversation() {
        assert!(person.is_present(&journal), "{quest:?}: {person:?} is away");
    }
    let replies = task.replies().len().max(1);
    for reply in 0..replies {
        let mut journal = journal.clone();
        perform(&mut journal, quest, number, reply);
        explore(journal, quest, endings, depth + 1);
    }
}

/// Everything a quest requires, however far back.
fn required(quest: QuestId) -> BTreeSet<QuestId> {
    let direct = quest.info().requires.iter();
    direct
        .flat_map(|q| required(*q).into_iter().chain([*q]))
        .collect()
}

#[test]
fn every_quest_can_be_brought_to_each_of_its_endings() {
    for quest in QuestId::ALL {
        let mut journal = Journal::default();
        for earlier in required(quest) {
            journal.quests.insert(earlier, QuestState::Done);
        }
        assert!(journal.accept(quest, EXPERT), "{quest:?}");
        let mut endings = BTreeSet::new();
        explore(journal, quest, &mut endings, 0);
        let all: BTreeSet<_> = (0..quest.info().endings.len()).collect();
        assert_eq!(endings, all, "{quest:?}");
    }
}

#[test]
fn all_quests_can_be_done_in_one_life() {
    let mut journal = Journal::default();
    while let Some(quest) = QuestId::ALL
        .into_iter()
        .find(|q| journal.is_available(*q, EXPERT))
    {
        assert!(quest.info().giver.is_present(&journal), "{quest:?}");
        journal.accept(quest, EXPERT);
        journal.advance();
        while let Some((number, _)) = journal.open_tasks(quest).next() {
            perform(&mut journal, quest, number, 0);
        }
    }
    assert!(QuestId::ALL.into_iter().all(|q| journal.is_done(q)));
    // Only what can be read again is kept.
    assert!(journal.items().all(|item| item.info().text.is_some()));
}

#[test]
fn nobody_leaves_while_another_quest_needs_them() {
    for quest in QuestId::ALL {
        let info = quest.info();
        let tasks = info.stages.iter().flat_map(|stage| stage.tasks);
        let needed = tasks.filter_map(|task| task.conversation().map(|(person, _)| person));
        for person in needed.chain([info.giver]) {
            match person.info().presence {
                Presence::Always => {}
                Presence::During(own, ..)
                | Presence::At(own, _)
                | Presence::Away(own, _)
                | Presence::Before(own, _) => {
                    assert_eq!(own, quest, "{person:?}")
                }
                Presence::Until(last) | Presence::UntilEnding(last, _) => assert!(
                    last == quest || required(last).contains(&quest),
                    "{person:?} may be gone during {quest:?}"
                ),
            }
        }
    }
}

#[test]
fn stages_are_told_completely() {
    for quest in QuestId::ALL {
        let info = quest.info();
        assert!(
            !info.title.is_empty() && !info.offer.is_empty(),
            "{quest:?}"
        );
        for stage in info.stages {
            let counted = stage.tasks.iter().filter(|task| task.count().is_some());
            assert!(counted.count() <= 1, "{quest:?} counts two things at once");
            let decides = stage.tasks.iter().any(|task| !task.replies().is_empty());
            assert!(!decides || stage.tasks.len() == 1, "{quest:?}");
            assert!(!stage.tasks.is_empty() && !stage.log.is_empty());
            for task in stage.tasks {
                if let Task::Fight(_, _, foes) = task {
                    assert!(!foes.is_empty());
                }
            }
        }
    }
}

#[test]
fn items_are_only_handed_out_once() {
    let mut seen = BTreeSet::new();
    for item in QuestId::ALL.into_iter().flat_map(QuestId::items) {
        assert!(seen.insert(item), "{item:?}");
    }
    assert_eq!(seen.len(), ItemId::ALL.len());
}

#[test]
fn texts_only_use_characters_the_font_has() {
    // `Debug` escapes everything that is not printable ASCII except for other alphabets.
    for quest in QuestId::ALL {
        assert!(format!("{:?}", quest.info()).is_ascii(), "{quest:?}");
    }
    for item in ItemId::ALL {
        assert!(format!("{:?}", item.info()).is_ascii(), "{item:?}");
    }
    for person in PersonId::ALL {
        assert!(format!("{:?}", person.info()).is_ascii(), "{person:?}");
    }
    for place in PlaceId::ALL {
        let talk = crate::people::city_talk(place);
        assert!(talk.iter().all(|line| line.is_ascii()), "{place:?}");
    }
}

#[test]
fn deeds_done_before_accepting_still_count() {
    let mut adventure = adventure();
    adventure.hero.level = EXPERT;
    adventure.record(Deed::Killed(FoeKind::BanditChief));
    assert!(adventure.accept(QuestId::AshhandBounty));
    let journal = &adventure.journal;
    assert_eq!(journal.stage(QuestId::AshhandBounty), Some(1));
    assert_eq!(
        journal.matters_for(PersonId::Eirik),
        [(QuestId::AshhandBounty, 0)]
    );
}

#[test]
fn only_matching_deeds_count_and_progress_is_reported_once() {
    let wolves = QuestId::WolvesAtTheGate;
    let mut journal = Journal::default();
    journal.skip(QuestId::TheNightItFlewOver);
    journal.record(Deed::Killed(FoeKind::Wolf));
    journal.accept(wolves, 1);
    journal.record(Deed::Killed(FoeKind::Bandit));
    assert_eq!(journal.count(wolves), 0);
    for _ in 0..4 {
        assert!(journal.record(Deed::Killed(FoeKind::Wolf)).is_empty());
    }
    let events = journal.record(Deed::Killed(FoeKind::Wolf));
    assert_eq!(events, [Event::Advanced(wolves)]);
    assert!(journal.record(Deed::Killed(FoeKind::Wolf)).is_empty());
}

#[test]
fn rewards_are_paid_exactly_once() {
    let wolves = QuestId::WolvesAtTheGate;
    let mut adventure = adventure();
    adventure.skip_prologue();
    adventure.accept(wolves);
    assert!(adventure.complete(wolves, 0, None).events.is_empty());
    for _ in 0..5 {
        adventure.record(Deed::Killed(FoeKind::Wolf));
    }
    let before = adventure.hero.gold;
    let progress = adventure.complete(wolves, 0, None);
    assert_eq!(progress.events, [Event::Finished(wolves)]);
    assert!(adventure.complete(wolves, 0, None).events.is_empty());
    assert_eq!(adventure.hero.gold, before + 50);
    assert!(!adventure.accept(wolves));
}

#[test]
fn letters_stay_and_other_items_are_given_away() {
    let quest = QuestId::TheQuietPoison;
    let mut journal = Journal::default();
    for earlier in required(quest) {
        journal.quests.insert(earlier, QuestState::Done);
    }
    journal.accept(quest, EXPERT);
    (0..3).for_each(|task| perform(&mut journal, quest, task, 0));
    perform(&mut journal, quest, 0, 0);
    assert!(journal.items().eq([ItemId::GreyPowder]));
    perform(&mut journal, quest, 1, 0);
    assert_eq!(journal.items().count(), 0);
    while let Some((number, _)) = journal.open_tasks(quest).next() {
        perform(&mut journal, quest, number, 0);
    }
    assert!(journal.items().eq([ItemId::LeofricLetter]));
}

#[test]
fn a_decision_changes_who_is_left() {
    let quest = QuestId::TheGullsLastVoyage;
    for (reply, stays) in [(0, false), (1, true)] {
        let mut journal = Journal::default();
        journal.accept(quest, EXPERT);
        while let Some((number, _)) = journal.open_tasks(quest).next() {
            perform(&mut journal, quest, number, reply);
        }
        assert_eq!(PersonId::Rurik.is_present(&journal), stays);
    }
}

#[test]
fn quests_wait_for_their_prerequisites_and_an_experienced_hero() {
    let mut journal = Journal::default();
    assert!(!journal.accept(QuestId::TheBlackWyrm, EXPERT));
    let riddles = QuestId::TheHermitsRiddles;
    assert!(!journal.accept(riddles, 1));
    assert!(journal.accept(riddles, 2));
}

#[test]
fn the_main_story_always_says_where_it_goes_on_until_it_ends() {
    let mut journal = Journal::default();
    let mut told = vec![];
    while let Some(quest) = journal.next_chapter() {
        told.push(quest);
        assert!(journal.accept(quest, EXPERT));
        assert_eq!(journal.next_chapter(), None, "{quest:?} is under way");
        journal.skip(quest);
    }
    assert_eq!(told[0], QuestId::TheNightItFlewOver);
    assert_eq!(told.last(), Some(&QuestId::TheFirstMourner));
    assert!(told.contains(&QuestId::TheBlackWyrm));
    let levels: Vec<_> = told.iter().map(|quest| quest.info().level).collect();
    assert!(levels.is_sorted(), "{told:?}");
    let main = QuestId::ALL.into_iter().filter(|q| q.is_main_story());
    assert_eq!(told.len(), main.count());
}

#[test]
fn a_task_says_where_it_can_be_done() {
    let mut journal = Journal::default();
    journal.skip(QuestId::TheNightItFlewOver);
    journal.accept(QuestId::LetterToTheNorth, 1);
    let goals = journal.goals(QuestId::LetterToTheNorth);
    assert_eq!(goals.len(), 1);
    assert_eq!(goals[0].place, PlaceId::Frosthold);
    assert_eq!(goals[0].area, PersonId::Sigrun.area());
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

#[test]
fn every_city_has_many_quests_of_many_kinds() {
    use crate::places::{PlaceId, PlaceKind};

    assert_eq!(QuestId::ALL.len(), 167);
    let titles: BTreeSet<_> = QuestId::ALL.iter().map(|q| q.info().title).collect();
    assert_eq!(titles.len(), 167, "two quests share a title");
    let cities = PlaceId::ALL.into_iter();
    for city in cities.filter(|place| place.info().kind == PlaceKind::City) {
        let of_city = QuestId::ALL
            .into_iter()
            .filter(|quest| quest.info().giver.info().home == city);
        let genres: Vec<_> = of_city.map(|quest| quest.info().genre.label()).collect();
        let kinds: BTreeSet<_> = genres.iter().collect();
        assert!(genres.len() >= 9, "{city:?} has {}", genres.len());
        assert!(kinds.len() >= 6, "{city:?} only has {kinds:?}");
    }
}

/// Somebody who turns on the hero in one of the quests, by their first entry.
fn traitors(quest: QuestId) -> BTreeSet<PersonId> {
    let tasks = quest.info().stages.iter().flat_map(|stage| stage.tasks);
    tasks
        .filter_map(|task| match task {
            Task::Betrayal(person, ..) => Some(person.identity()),
            _ => None,
        })
        .collect()
}

#[test]
fn some_quests_turn_on_the_hero_and_give_hints_before_they_do() {
    let treacherous: Vec<_> = QuestId::ALL
        .into_iter()
        .filter(|quest| !traitors(*quest).is_empty())
        .collect();
    assert_eq!(treacherous.len(), 13);
    for quest in treacherous {
        let info = quest.info();
        let is_betrayal = |stage: &Stage| matches!(stage.tasks, [Task::Betrayal(..)]);
        let first = info.stages.iter().position(is_betrayal).unwrap();
        assert!(first >= 4, "{quest:?} is over too soon");
        let clues = info.stages[..first].iter().flat_map(|stage| stage.tasks);
        let clues = clues.filter(|task| matches!(task, Task::Search(_)));
        assert!(clues.count() >= 2, "{quest:?} gives no fair warning");
    }
}

#[test]
fn whoever_turns_on_the_hero_is_needed_nowhere_else_and_never_returns() {
    for quest in QuestId::ALL {
        let traitors = traitors(quest);
        for other in QuestId::ALL.into_iter().filter(|other| *other != quest) {
            let info = other.info();
            let tasks = info.stages.iter().flat_map(|stage| stage.tasks);
            let people = tasks.filter_map(|task| task.conversation().map(|(who, _)| who));
            for person in people.chain([info.giver]) {
                assert!(!traitors.contains(&person.identity()), "{person:?}");
            }
        }
    }
    let mut journal = Journal::default();
    let quest = QuestId::TheHandsOfSisterClemence;
    assert!(PersonId::Clemence.is_present(&journal));
    journal.accept(quest, EXPERT);
    while let Some((number, _)) = journal.open_tasks(quest).next() {
        perform(&mut journal, quest, number, 0);
    }
    assert!(journal.is_done(quest));
    assert!(!PersonId::Clemence.is_present(&journal));
    assert!(!PersonId::ClemenceAtAbbey.is_present(&journal));
}

#[test]
fn nobody_is_in_two_places_at_once() {
    fn check(journal: Journal, quest: QuestId, depth: usize) {
        let mut met = BTreeSet::new();
        for person in PersonId::ALL {
            if person.is_present(&journal) {
                assert!(met.insert(person.identity()), "{quest:?}: {person:?}");
            }
        }
        let Some((number, task)) = journal.open_tasks(quest).next() else {
            return;
        };
        assert!(depth < 40);
        for reply in 0..task.replies().len().max(1) {
            let mut journal = journal.clone();
            perform(&mut journal, quest, number, reply);
            check(journal, quest, depth + 1);
        }
    }
    for quest in QuestId::ALL
        .into_iter()
        .filter(|q| !traitors(*q).is_empty())
    {
        let mut journal = Journal::default();
        check(journal.clone(), quest, 0);
        journal.accept(quest, EXPERT);
        check(journal, quest, 0);
    }
}

#[test]
fn companions_and_encounters_belong_to_stages_that_exist() {
    let (mut companions, mut encounters) = (0, 0);
    for quest in QuestId::ALL {
        let info = quest.info();
        for companion in info.company {
            companions += 1;
            assert!(companion.from <= companion.to && companion.to < info.stages.len());
            assert!(!companion.lines.is_empty(), "{quest:?}");
        }
        for encounter in info.road {
            encounters += 1;
            assert!(encounter.stage < info.stages.len(), "{quest:?}");
            match encounter.meeting {
                Meeting::Attack(notice, foes) => assert!(!notice.is_empty() && !foes.is_empty()),
                Meeting::Runner(_, says) => assert!(!says.is_empty()),
            }
        }
    }
    assert!(companions >= 6 && encounters >= 5);
}

#[test]
fn what_happened_on_the_road_is_remembered_and_old_journals_still_load() {
    let quest = QuestId::AKeyForYasmin;
    let mut journal = Journal::default();
    journal.accept(quest, EXPERT);
    let old = serde_json::to_string(&journal).unwrap();
    let old = old.replace(",\"met\":[]", "");
    assert!(!old.contains("met"));
    let mut journal: Journal = serde_json::from_str(&old).unwrap();
    while journal.stage(quest) != Some(1) {
        let (number, _) = journal.open_tasks(quest).next().unwrap();
        perform(&mut journal, quest, number, 0);
    }
    assert_eq!(journal.encounters().count(), 1);
    journal.meet(quest, 0);
    let text = serde_json::to_string(&journal).unwrap();
    let journal: Journal = serde_json::from_str(&text).unwrap();
    assert_eq!(journal.encounters().count(), 0);
}

#[test]
fn the_log_names_no_culprit_before_the_hero_has_decided() {
    for quest in QuestId::ALL {
        let stages = quest.info().stages;
        let turning = |stage: &Stage| matches!(stage.tasks, [Task::Betrayal(..)]);
        let Some(first) = stages.iter().position(turning) else {
            continue;
        };
        for stage in &stages[..first] {
            for word in ["murder", "poisons", "forged", "her own abduction", "slaves"] {
                // What somebody claims may be told as a claim.
                let is_claim = stage.log.contains(" says ");
                assert!(
                    is_claim || !stage.log.contains(word),
                    "{quest:?}: {}",
                    stage.log
                );
            }
        }
    }
}

#[test]
fn experienced_heroes_find_quests_at_every_stage_and_stronger_foes() {
    let levels: BTreeSet<_> = QuestId::ALL.iter().map(|q| q.info().level).collect();
    let steps: Vec<_> = levels.into_iter().collect();
    assert_eq!(steps.last(), Some(&30));
    assert!(steps.windows(2).all(|pair| pair[1] - pair[0] <= 3));
    assert_eq!(QuestId::WolvesAtTheGate.peril(), 1.0);
    assert!(QuestId::TheFirstMourner.peril() > QuestId::FortyPalms.peril());
    assert!(QuestId::FortyPalms.peril() > 1.8);
    assert_eq!(QuestId::WolvesAtTheGate.vigour(), 1.0);
    assert!(QuestId::TheFirstMourner.vigour() > 3.0);
}

#[test]
fn whoever_travels_along_is_not_needed_at_home() {
    for quest in QuestId::ALL {
        let info = quest.info();
        for companion in info.company {
            for stage in &info.stages[companion.from..=companion.to] {
                let mut talks = stage.tasks.iter().filter_map(Task::conversation);
                let needed = talks.any(|(person, _)| person == companion.person);
                assert!(!needed, "{quest:?}: {:?}", companion.person);
            }
        }
    }
}
