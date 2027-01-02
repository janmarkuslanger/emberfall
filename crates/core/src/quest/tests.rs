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
        Task::Decide(..) | Task::Choose(..) => {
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
        let info = quest.info();
        let can_begin = info.find.is_some() || info.giver.is_present(&journal);
        assert!(can_begin, "{quest:?}");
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
                Presence::After(first) => assert!(
                    required(quest).contains(&first),
                    "{person:?} may not be there yet during {quest:?}"
                ),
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
        assert!(!info.title.is_empty(), "{quest:?}");
        // Somebody asks for it, or something says enough.
        assert_eq!(info.offer.is_empty(), info.find.is_some(), "{quest:?}");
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
    assert_eq!(told.last(), Some(&QuestId::TheOarbreaker));
    assert!(told.contains(&QuestId::TheBlackWyrm));
    // What the dead want leads to the warlord, who would like them to row for him.
    assert!(told.contains(&QuestId::WhatTheWyrmWasFor));
    assert!(told.ends_with(&[
        QuestId::TheHandsInThePits,
        QuestId::ThoseWhoFetchThemHome,
        QuestId::TheFirstMourner,
        QuestId::TheOarbreaker,
    ]));
    let levels: Vec<_> = told.iter().map(|quest| quest.info().level).collect();
    assert!(levels.is_sorted(), "{told:?}");
    let main = QuestId::ALL.into_iter().filter(|q| q.is_main_story());
    assert_eq!(told.len(), main.count());
}

#[test]
fn nobody_faces_the_warlord_while_the_dead_may_still_row_for_him() {
    let (pits, mourner) = (QuestId::TheHandsInThePits, QuestId::TheFirstMourner);
    let warlord = QuestId::TheOarbreaker;
    let after = |done: &[QuestId]| {
        let mut journal = Journal::default();
        journal.skip(QuestId::ThoseWhoFetchThemHome);
        done.iter().for_each(|quest| journal.skip(*quest));
        journal
    };
    assert!(!after(&[]).is_available(mourner, EXPERT));
    assert!(after(&[pits]).is_available(mourner, EXPERT));
    assert!(!after(&[pits]).is_available(warlord, EXPERT));
    // Both stories stood apart once, so an older save may have seen the end of this one first.
    assert!(!after(&[mourner]).is_available(warlord, EXPERT));
    assert!(after(&[pits, mourner]).is_available(warlord, EXPERT));
}

#[test]
fn the_story_is_over_with_the_warlord_whatever_an_older_save_has_left_out() {
    let mut journal = Journal::default();
    journal.skip(QuestId::TheHandsInThePits);
    journal.skip(QuestId::TheOarbreaker);
    assert_eq!(journal.next_chapter(), None);
    // What is left can still be played.
    journal.skip(QuestId::ThoseWhoFetchThemHome);
    assert!(journal.is_available(QuestId::TheFirstMourner, EXPERT));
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
fn foes_to_hunt_are_pointed_out_on_this_side_of_the_sea() {
    use crate::world::Island;

    for home in [PlaceId::GullsLanding, PlaceId::DhowHarbour] {
        for foe in [FoeKind::Drowned, FoeKind::Scorpion, FoeKind::Bandit] {
            let lair = PlaceId::lair_near(foe, home).unwrap();
            assert!(Island::at(lair.info().tile).is_none(), "{foe:?}: {lair:?}");
        }
    }
    let lair = PlaceId::lair_near(FoeKind::Bandit, PlaceId::Tidewake);
    assert_eq!(lair, Some(PlaceId::CorsairsCove));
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

    assert_eq!(QuestId::ALL.len(), 234);
    let titles: BTreeSet<_> = QuestId::ALL.iter().map(|q| q.info().title).collect();
    assert_eq!(titles.len(), 234, "two quests share a title");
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
    assert_eq!(treacherous.len(), 18);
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

/// Every quest that begins with something the hero comes across.
fn finds() -> Vec<(QuestId, Find)> {
    let quests = QuestId::ALL.into_iter();
    quests
        .filter_map(|quest| Some((quest, quest.info().find?)))
        .collect()
}

#[test]
fn some_quests_begin_with_a_find_in_the_far_countries() {
    use crate::world::{AreaMap, Region};

    let finds = finds();
    assert_eq!(finds.len(), 22);
    let map = AreaMap::generate(1, AreaId::Outdoors);
    let mut regions = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for (quest, find) in finds {
        let info = quest.info();
        assert!(!find.what.is_empty() && !find.text.is_empty(), "{quest:?}");
        assert!(info.stages.len() >= 5, "{quest:?} is over too soon");
        assert!(info.endings.len() >= 2, "{quest:?} leaves no choice");
        let region = map.region(find.place().info().tile).unwrap();
        assert!(region.peril() >= 1.4, "{quest:?}: {}", region.name());
        regions.insert(region.name());
        kinds.insert(match find.source {
            Source::Lies(_) => 0,
            Source::Wayside(..) => 1,
            Source::Carried(..) => 2,
        });
    }
    let far = [
        Region::Amberwood,
        Region::DrownedCoast,
        Region::Sunscar,
        Region::Windplains,
        Region::ShatteredPeaks,
    ];
    for region in far {
        assert!(
            regions.contains(region.name()),
            "nothing in {}",
            region.name()
        );
    }
    assert_eq!(kinds.len(), 3);
}

#[test]
fn islands_have_quests_of_their_own_and_quests_that_cross_the_sea() {
    use crate::world::{ISLANDS, Island};

    let mut crossing = 0;
    for island in &ISLANDS {
        let places: Vec<_> = island.places().collect();
        // Everywhere that a quest leads to, and where it begins.
        let leads_to = |quest: &QuestId| {
            let info = quest.info();
            let tasks = info.stages.iter().flat_map(|stage| stage.tasks);
            let goals = tasks.filter_map(Task::goal).map(|goal| goal.place);
            goals.chain([info.origin()]).collect::<Vec<_>>()
        };
        let of_island: Vec<_> = QuestId::ALL
            .iter()
            .map(leads_to)
            .filter(|goals| goals.iter().any(|goal| places.contains(goal)))
            .collect();
        assert!(of_island.len() >= 2, "{places:?}");
        for goals in &of_island {
            let is_below = |goal: &PlaceId| matches!(settlement_area(*goal), AreaId::Cave(_));
            let goes_below = goals
                .iter()
                .any(|goal| places.contains(goal) && is_below(goal));
            // Some only end on another island.
            let goes_on = goals.iter().any(|goal| {
                let other = Island::at(goal.info().tile);
                other.is_some_and(|other| other.harbour != island.harbour) && is_below(goal)
            });
            assert!(goes_below || goes_on, "{goals:?} never go underground");
            crossing += goals.iter().any(|goal| !places.contains(goal)) as usize;
        }
    }
    assert!(crossing >= 5, "only {crossing}");
}

#[test]
fn the_land_of_the_orcs_is_only_entered_late_and_has_more_to_tell_than_the_war() {
    use crate::world::Shore;

    let leads_overseas = |quest: &QuestId| {
        let stages = quest.info().stages.iter();
        let mut goals = stages
            .flat_map(|stage| stage.tasks)
            .filter_map(Task::goal)
            .map(|goal| goal.place);
        goals.any(|place| Shore::of(place.info().tile) == Shore::Orcland)
    };
    let overseas: Vec<_> = QuestId::ALL.into_iter().filter(leads_overseas).collect();
    for quest in &overseas {
        assert!(quest.info().level >= 18, "{quest:?}");
        let is_told_the_way =
            *quest == QuestId::TheOtherShore || required(*quest).contains(&QuestId::TheOtherShore);
        assert!(is_told_the_way, "{quest:?}");
    }
    let main = overseas
        .iter()
        .filter(|quest| quest.is_main_story())
        .count();
    assert!(main >= 4 && overseas.len() >= main + 3, "{overseas:?}");
}

#[test]
fn what_is_found_is_offered_by_nobody_and_taken_along() {
    for (quest, find) in finds() {
        let mut journal = Journal::default();
        for earlier in required(quest) {
            journal.skip(earlier);
        }
        let level = quest.info().level;
        let lies_around = |journal: &Journal, level| {
            let mut finds = journal.finds(level);
            finds.any(|(other, _)| other == quest)
        };
        assert!(!lies_around(&journal, level - 1), "{quest:?}");
        assert!(lies_around(&journal, level), "{quest:?}");
        let giver = quest.info().giver;
        let mut offers = journal.offers_of(giver, EXPERT);
        assert!(!offers.any(|other| other == quest), "{quest:?}");
        drop(offers);

        assert!(journal.accept(quest, level));
        assert!(!lies_around(&journal, EXPERT), "{quest:?}");
        let item = find.item.expect("something to read later");
        assert!(journal.items().eq([item]), "{quest:?}");
        assert!(item.info().text.is_some(), "{item:?} says nothing");
    }
}

#[test]
fn whoever_carries_a_find_lives_where_it_is_found() {
    let mut carriers = vec![];
    for (quest, find) in finds() {
        let Source::Carried(foe, place) = find.source else {
            continue;
        };
        let lives_there = place.garrison().iter().any(|(kind, _)| *kind == foe);
        assert!(lives_there, "{quest:?}");
        assert!(!foe.is_unique(), "{quest:?} could be missed for ever");
        assert!(!carriers.contains(&(foe, place)), "{quest:?}");
        carriers.push((foe, place));
    }
}

#[test]
fn a_choice_without_a_person_leads_on_like_any_other() {
    let quest = QuestId::TrapsInOrder;
    let mut journal = Journal::default();
    assert!(journal.accept(quest, EXPERT));
    while journal.stage(quest) == Some(0) {
        let (number, _) = journal.open_tasks(quest).next().unwrap();
        perform(&mut journal, quest, number, 0);
    }
    assert!(journal.complete(quest, 0, None).is_empty());
    assert!(journal.complete(quest, 0, Some(9)).is_empty());
    let mut wrong = journal.clone();
    journal.complete(quest, 0, Some(0));
    wrong.complete(quest, 0, Some(1));
    assert_eq!(
        (journal.stage(quest), wrong.stage(quest)),
        (Some(3), Some(2))
    );
}

#[test]
fn nobody_from_the_far_countries_is_in_two_places_at_once() {
    fn check(journal: Journal, quest: QuestId) {
        let mut met = BTreeSet::new();
        for person in PersonId::ALL {
            if person.is_present(&journal) {
                assert!(met.insert(person.identity()), "{quest:?}: {person:?}");
            }
        }
        let Some((number, task)) = journal.open_tasks(quest).next() else {
            return;
        };
        for reply in 0..task.replies().len().max(1) {
            let mut journal = journal.clone();
            perform(&mut journal, quest, number, reply);
            check(journal, quest);
        }
    }
    for (quest, _) in finds() {
        let mut journal = Journal::default();
        check(journal.clone(), quest);
        journal.accept(quest, EXPERT);
        check(journal, quest);
    }
}

/// The same journal as a file from before conversations were written down has it.
fn forgotten(journal: &Journal) -> Journal {
    let mut file = serde_json::to_value(journal).unwrap();
    for trail in file["trails"].as_object_mut().unwrap().values_mut() {
        assert!(trail.as_object_mut().unwrap().remove("memories").is_some());
    }
    serde_json::from_value(file).unwrap()
}

#[test]
fn what_was_said_and_answered_can_be_read_again_in_order() {
    let (quest, mut journal) = (QuestId::BloodOnTheCobbles, Journal::default());
    journal.skip(QuestId::TheNightItFlewOver);
    for earlier in required(quest) {
        journal.skip(earlier);
    }
    assert!(journal.accept(quest, EXPERT));
    let info = quest.info();
    let mut expected = vec![(Scene::With(info.giver), info.accept)];
    while let Some((number, task)) = journal.open_tasks(quest).next() {
        let scene = match task.conversation() {
            Some((person, _)) => Some(Scene::With(person)),
            None => task.search().map(|search| Scene::At(search.what)),
        };
        let reply = task.replies().get(1);
        let last = match task.conversation().and_then(|(_, says)| says.last()) {
            _ if reply.is_some() => reply.unwrap().answer,
            Some(Say::Them(text) | Say::You(text)) => text,
            None => task.search().map_or("", |search| search.text),
        };
        expected.extend(scene.map(|scene| (scene, last)));
        perform(&mut journal, quest, number, 1);
    }
    let told: Vec<_> = journal.episodes(quest);
    let ends: Vec<_> = told
        .iter()
        .map(|episode| match episode.lines.last().unwrap() {
            Line::Said(Say::Them(text) | Say::You(text)) => (episode.scene, *text),
            Line::Seen(text) | Line::Decided(text) => (episode.scene, *text),
            Line::Forgotten => panic!("{episode:?}"),
        })
        .collect();
    assert_eq!(ends, expected);
    // The hero's own answer stands right before what was said to it.
    let decision = told.iter().find(|episode| {
        let mine = |line: &Line| matches!(line, Line::Said(Say::You(_)));
        episode.lines.iter().rev().nth(1).is_some_and(mine) && episode.lines.len() > 2
    });
    assert!(decision.is_some());
}

/// How much an old journal recalls of a quest, and how much there was. Nothing is made up.
fn recalled(journal: &Journal, quest: QuestId) -> (usize, usize) {
    let mut old = forgotten(journal);
    assert!(old.episodes(quest).is_empty());
    old.recall();
    let (told, truth) = (old.episodes(quest), journal.episodes(quest));
    for episode in &told {
        let mut says = episode.lines.clone();
        says.retain(|line| *line != Line::Forgotten);
        let is_true = truth
            .iter()
            .any(|real| real.scene == episode.scene && real.lines.starts_with(&says));
        assert!(is_true, "{quest:?}: {episode:?}");
    }
    (told.len(), truth.len())
}

#[test]
fn old_journals_recall_what_must_have_been_said_and_invent_nothing() {
    let (mut told, mut truth) = (0, 0);
    for quest in QuestId::ALL {
        let mut fresh = Journal::default();
        for earlier in required(quest) {
            fresh.quests.insert(earlier, QuestState::Done);
        }
        assert!(fresh.accept(quest, EXPERT));
        // Always the same sort of answer is enough to come by every kind of turn.
        for choice in 0..3 {
            let mut journal = fresh.clone();
            loop {
                let (some, all) = recalled(&journal, quest);
                (told, truth) = (told + some, truth + all);
                let Some((number, task)) = journal.open_tasks(quest).next() else {
                    break;
                };
                let last = task.replies().len().saturating_sub(1);
                perform(&mut journal, quest, number, choice.min(last));
            }
        }
    }
    assert!(told * 10 > truth * 9, "{told} of {truth}");
}

#[test]
fn somebody_who_ran_after_the_hero_is_remembered_and_an_ambush_is_not() {
    for quest in QuestId::ALL {
        for (number, encounter) in quest.info().road.iter().enumerate() {
            let mut journal = Journal::default();
            for earlier in required(quest) {
                journal.skip(earlier);
            }
            assert!(journal.accept(quest, EXPERT));
            let before = journal.episodes(quest).len();
            (0..2).for_each(|_| journal.meet(quest, number));
            let added = &journal.episodes(quest)[before..];
            match encounter.meeting {
                Meeting::Runner(person, _) => {
                    assert_eq!(added.len(), 1);
                    assert_eq!(added[0].scene, Scene::With(person));
                }
                Meeting::Attack(..) => assert!(added.is_empty()),
            }
        }
    }
}
