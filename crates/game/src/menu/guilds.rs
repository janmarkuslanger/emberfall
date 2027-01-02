//! The guilds the hero has heard of, and how far they have risen in them.

use emberfall_core::adventure::Adventure;
use emberfall_core::guild::GuildId;
use emberfall_core::people::PersonId;
use emberfall_core::quest::QuestId;

use super::pages::{Action, Page, Picture, View};

/// What the hero calls it. Strangers only know what the sign says.
fn name(guild: GuildId, adventure: &Adventure) -> &'static str {
    match guild.rank(&adventure.journal) {
        0 => guild.info().sign,
        _ => guild.info().name,
    }
}

fn is_known(guild: GuildId, adventure: &Adventure) -> bool {
    let journal = &adventure.journal;
    let has_begun = journal.state(guild.info().quests[0]).is_some();
    has_begun || journal.is_discovered(guild.info().city)
}

pub fn list(adventure: &Adventure) -> View {
    let known = GuildId::ALL.into_iter();
    let known: Vec<_> = known.filter(|guild| is_known(*guild, adventure)).collect();
    let body = if known.is_empty() {
        "People say that there are guilds in some of the cities. You have not seen one yet."
    } else {
        "Every quest for a guild raises you by a rank. You can belong to all of them."
    };
    let has_all = known.len() == GuildId::ALL.len();
    let mut view = View::new("Guilds", body);
    for guild in known {
        let title = guild.title(guild.rank(&adventure.journal));
        view = view.row(
            format!(
                "{}, {}: {}",
                name(guild, adventure),
                guild.info().city.info().name,
                title.unwrap_or("not a member")
            ),
            Action::Open(Page::Guild(guild)),
        );
    }
    if !has_all {
        view = view.note("There may be others, in cities where you have not been.");
    }
    view.row("Back to the quest log", Action::Open(Page::Journal))
}

pub fn page(guild: GuildId, adventure: &Adventure) -> View {
    let (info, journal) = (guild.info(), &adventure.journal);
    let rank = guild.rank(journal);
    let mut view = View::new(
        format!("{}, {}", name(guild, adventure), info.city.info().name),
        info.about,
    );
    view.picture = Some(Picture::Guild(guild));
    for (i, title) in info.ranks.into_iter().enumerate() {
        let at = i as u32 + 1;
        view = match at.cmp(&rank) {
            std::cmp::Ordering::Equal => view.highlight(format!("> {title}: {}", guild.perk(at))),
            std::cmp::Ordering::Less => view.note(format!("[x] {title}")),
            std::cmp::Ordering::Greater => view.note(format!("[ ] {title}: {}", guild.perk(at))),
        };
    }
    view = view.note("").highlight(next_step(guild, adventure));
    view.row("All guilds", Action::Open(Page::Guilds))
        .row("Close", Action::Close)
}

/// What the hero has to do to rise.
fn next_step(guild: GuildId, adventure: &Adventure) -> String {
    let journal = &adventure.journal;
    let master = guild.info().master.info().name;
    let Some(quest) = guild.next_quest(journal) else {
        return "There is nobody above you any more.".into();
    };
    let info = quest.info();
    if journal.stage(quest).is_some() {
        format!("To rise, finish the quest: {}", info.title)
    } else if adventure.hero.level < info.level {
        format!("{master} will have work for you at level {}", info.level)
    } else if guild.rank(journal) == 0 {
        format!("To join, speak to {master} in the hall")
    } else {
        format!("{master} has work for you")
    }
}

/// What the end of a quest has made of the hero, such as "You are now a member".
pub fn promotion(quest: QuestId) -> Option<String> {
    let guild = GuildId::of(quest)?;
    let quests = guild.info().quests;
    let rank = quests.iter().position(|other| *other == quest)? as u32 + 1;
    let (name, title) = (guild.info().name, guild.title(rank)?);
    Some(if rank == 1 {
        format!("You have joined the {name}! Your rank: {title}")
    } else {
        format!("You have risen in the {name}! Your rank: {title}")
    })
}

/// What that rank is good for.
pub fn gain(quest: QuestId, adventure: &Adventure) -> Option<String> {
    let guild = GuildId::of(quest)?;
    Some(guild.perk(guild.rank(&adventure.journal)))
}

/// Whoever leads a guild can be asked about it.
pub fn inquiry(view: View, person: PersonId, adventure: &Adventure) -> View {
    let Some(guild) = GuildId::led_by(person) else {
        return view;
    };
    let text = match guild.title(guild.rank(&adventure.journal)) {
        Some(title) => format!("\"Where do I stand?\"  [{title}]"),
        None => "\"What is this place?\"  [Guild]".into(),
    };
    view.row(text, Action::Open(Page::Guild(guild)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::hero::{Class, Gender, Hero, Race};
    use emberfall_core::quest::{Deed, Task};

    fn adventure() -> Adventure {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Mage);
        Adventure::new(1, hero)
    }

    fn says(view: &View, text: &str) -> bool {
        view.rows.iter().any(|row| row.text.contains(text))
    }

    fn finish(adventure: &mut Adventure, quest: QuestId) {
        assert!(adventure.accept(quest), "{quest:?}");
        while let Some((number, task)) = adventure.journal.open_tasks(quest).next() {
            if let Task::Kill(foe, _) = *task {
                adventure.record(Deed::Killed(foe));
            } else {
                let reply = (!task.replies().is_empty()).then_some(0);
                adventure.complete(quest, number, reply);
            }
        }
    }

    #[test]
    fn a_guild_is_listed_once_its_city_has_been_found() {
        let mut adventure = adventure();
        let opens = |view: &View, guild| {
            let open = Some(Action::Open(Page::Guild(guild)));
            view.rows.iter().any(|row| row.action == open)
        };
        assert!(!opens(&list(&adventure), GuildId::Hunters));
        adventure.record(Deed::Discovered(GuildId::Hunters.info().city));
        assert!(opens(&list(&adventure), GuildId::Hunters));
        assert!(!opens(&list(&adventure), GuildId::Mages));
        assert!(says(&list(&adventure), "not a member"));
        assert!(says(&list(&adventure), "There may be others"));
    }

    #[test]
    fn the_page_says_what_has_been_reached_and_what_comes_next() {
        let mut adventure = adventure();
        let guild = GuildId::Hunters;
        let [first, second, ..] = guild.info().quests;
        assert!(says(&page(guild, &adventure), "at level 3"));
        adventure.hero.level = 3;
        assert!(says(&page(guild, &adventure), "To join, speak to Hallbera"));
        adventure.accept(first);
        assert!(says(&page(guild, &adventure), "To rise, finish the quest"));
        let mut adventure = self::adventure();
        adventure.hero.level = 9;
        finish(&mut adventure, first);
        assert!(says(&page(guild, &adventure), "> Beater: You do 5 %"));
        assert!(says(&page(guild, &adventure), "Hallbera has work for you"));
        finish(&mut adventure, second);
        assert!(says(&page(guild, &adventure), "[x] Beater"));
        assert!(says(&page(guild, &adventure), "> Tracker: You do 10 %"));
        assert!(promotion(second).unwrap().contains("Tracker"));
        assert_eq!(promotion(QuestId::WolvesAtTheGate), None);
    }

    #[test]
    fn thieves_only_call_themselves_that_among_themselves() {
        let mut adventure = adventure();
        let guild = GuildId::Thieves;
        assert!(page(guild, &adventure).title.starts_with("Ropemakers"));
        adventure.hero.level = 3;
        finish(&mut adventure, guild.info().quests[0]);
        assert!(page(guild, &adventure).title.starts_with("Thieves"));
    }
}
