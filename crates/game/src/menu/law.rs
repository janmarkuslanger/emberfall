//! Crimes and what comes of them: the watch, the cell, and those who get hurt.

use emberfall_core::adventure::Adventure;
use emberfall_core::guild::GuildId;
use emberfall_core::law::Crime;
use emberfall_core::people::PersonId;
use emberfall_core::places::PlaceId;
use emberfall_core::skill::SkillId;

use super::pages::{Action, View};

fn days(count: u32) -> String {
    format!("{count} day{}", if count == 1 { "" } else { "s" })
}

fn cell(city: PlaceId, adventure: &Adventure) -> String {
    format!("[Cell, {}]", days(adventure.sentence_in(city)))
}

/// A guard has caught up with the hero, or the hero has had enough of fighting them.
pub fn arrest(city: PlaceId, adventure: &Adventure) -> View {
    let (name, cell) = (city.info().name, cell(city, adventure));
    let (bounty, gold) = (adventure.bounty_in(city), adventure.hero.gold);
    if adventure.is_hunted_in(city) {
        return View::new(
            "Halt!",
            format!("All of {name} has heard about you. Gold does not settle this any more."),
        )
        .row(format!("Give yourself up  {cell}"), Action::GoToCell(city))
        .row("Fight on", Action::Close);
    }
    let view = View::new(
        "Halt!",
        format!(
            "There is a list in the guardhouse of {name}, and your name is on it.\nYou owe {bounty} gold and have {gold}."
        ),
    );
    let pay = format!("Pay {bounty} gold");
    let view = if bounty <= gold {
        view.row(pay, Action::PayFine(city))
    } else {
        view.note(pay)
    };
    view.row(format!("Go with them  {cell}"), Action::GoToCell(city))
        .row(
            format!(
                "Resist  [The bounty rises by {} gold, and they draw their swords]",
                Crime::Resistance.bounty(adventure.hero.level)
            ),
            Action::Resist(city),
        )
}

/// The hero has lost against people from a town, and those do not leave anybody to die.
pub fn beaten(city: PlaceId) -> View {
    View::new(
        "Beaten",
        format!(
            "Your knees give way. Somebody says that this is enough. Then you are carried, and it is a long way to the guardhouse of {}.",
            city.info().name
        ),
    )
    .row("Wake up in the cell", Action::GoToCell(city))
    .row("Load the last save", Action::Reload)
    .row("Leave to title", Action::LeaveToTitle)
}

pub fn locked_up(adventure: &Adventure) -> View {
    let Some(city) = adventure.prisoner_of() else {
        return View::new("The Cell", "The door is open.").row("Leave", Action::Close);
    };
    let sentence = days(adventure.sentence_in(city));
    let view = View::new(
        "The Cell",
        format!(
            "A straw bed, a bucket and a door with a lock. They want to keep you for {sentence}."
        ),
    )
    .note("Afterwards your name is off the list,")
    .note("but every attribute loses the progress towards its next step.")
    .row(format!("Sit it out  [{sentence}]"), Action::SitItOut);
    let view = if adventure.hero.knows(SkillId::Lockpicking) {
        view.row(
            format!(
                "Pick the lock  [The bounty rises by {} gold]",
                Crime::Jailbreak.bounty(adventure.hero.level)
            ),
            Action::BreakOut,
        )
    } else {
        view.note("Somebody who can pick locks would not have to wait.")
    };
    view.row("Look around", Action::Close)
}

/// Asks before the hero attacks somebody, so that it never happens by accident.
pub fn attack(person: PersonId, adventure: &Adventure) -> View {
    let name = person.info().name;
    let crime = if person.is_guard() {
        Crime::Resistance
    } else {
        Crime::Assault
    };
    let mut view = View::new(
        format!("Attack {name}?"),
        "They will defend themselves. Whoever loses is knocked out, and nobody dies.",
    );
    if let Some(city) = person.info().home.court() {
        view = view.note(format!(
            "Your bounty in {} rises by {} gold.",
            city.info().name,
            crime.bounty(adventure.hero.level)
        ));
    }
    if GuildId::Thieves.rank(&adventure.journal) > 0 && !person.is_guard() {
        view = view.note("The Ropemakers do not help those who knock people down.");
    }
    view.row("Leave them alone", Action::Close)
        .row(format!("Attack {name}"), Action::Attack(person))
}

pub fn unconscious(person: PersonId, adventure: &Adventure) -> View {
    let name = person.info().name;
    let view = View::new(
        name,
        format!("{name} is out cold, but breathes. It will not be long until they wake up."),
    );
    let view = if adventure.can_rob(person) {
        view.row("Go through their pockets  [Theft]", Action::Rob(person))
    } else {
        view.note("There is nothing left in these pockets.")
    };
    view.row("Leave them be", Action::Close)
}

/// What can be settled in a conversation with a guard, or with somebody who knows a guard.
pub fn debts(mut view: View, person: PersonId, adventure: &Adventure) -> View {
    let gold = adventure.hero.gold;
    let home = person.info().home.court();
    if let Some(city) = home.filter(|city| person.is_guard() && adventure.bounty_in(*city) > 0) {
        let (bounty, cell) = (adventure.bounty_in(city), cell(city, adventure));
        if !adventure.is_hunted_in(city) {
            let pay = format!("\"I want to pay for it.\"  [Bounty, {bounty} gold]");
            view = if bounty <= gold {
                view.row(pay, Action::PayFine(city))
            } else {
                view.note(pay)
            };
        }
        view = view.row(
            format!("\"I give myself up.\"  {cell}"),
            Action::GoToCell(city),
        );
    }
    if GuildId::led_by(person) != Some(GuildId::Thieves)
        || GuildId::Thieves.rank(&adventure.journal) == 0
        || adventure.bounties().next().is_none()
    {
        return view;
    }
    if adventure.disgrace() > 0 {
        return view.note(format!(
            "{} does not help those who knock people down. [{} left]",
            person.info().name,
            days(adventure.disgrace())
        ));
    }
    for (city, bounty) in adventure.bounties() {
        let Some(price) = adventure.bribe_for(city) else {
            continue;
        };
        let text = format!(
            "\"They have my name in {}.\"  [Make it disappear, {price} instead of {bounty} gold]",
            city.info().name
        );
        view = if price <= gold {
            view.row(text, Action::Bribe(city))
        } else {
            view.note(text)
        };
    }
    view
}

/// Every city that is looking for the hero, a line each.
pub fn wanted(adventure: &Adventure) -> Vec<String> {
    let bounties = adventure.bounties().map(|(city, bounty)| {
        let verb = if adventure.is_hunted_in(city) {
            "Hunted"
        } else {
            "Wanted"
        };
        format!("{verb} in {}: {bounty} gold", city.info().name)
    });
    bounties.collect()
}

#[cfg(test)]
mod tests {
    use super::super::dialogue::talk;
    use super::super::pages::Page;
    use super::*;
    use emberfall_core::hero::{Class, Gender, Hero, Race};

    const CITY: PlaceId = PlaceId::Saltmere;

    fn adventure() -> Adventure {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Mage);
        let mut adventure = Adventure::new(1, hero);
        adventure.hero.gold = 1000;
        adventure
    }

    fn actions(view: &View) -> Vec<Action> {
        let rows = view.rows.iter();
        rows.filter_map(|row| row.action.clone()).collect()
    }

    #[test]
    fn a_guard_takes_gold_for_small_things_only() {
        let mut adventure = adventure();
        adventure.commit(Crime::Strongbox, CITY);
        let choices = [
            Action::PayFine(CITY),
            Action::GoToCell(CITY),
            Action::Resist(CITY),
        ];
        assert_eq!(actions(&arrest(CITY, &adventure)), choices);
        adventure.hero.gold = 3;
        assert_eq!(actions(&arrest(CITY, &adventure)), choices[1..]);
        adventure.hero.gold = 1000;
        adventure.commit(Crime::Resistance, CITY);
        let choices = [Action::GoToCell(CITY), Action::Close];
        assert_eq!(actions(&arrest(CITY, &adventure)), choices);
    }

    #[test]
    fn nobody_is_attacked_by_a_hasty_enter() {
        let adventure = adventure();
        let bram = PersonId::Bram;
        let talk = actions(&talk(bram, &adventure));
        assert_ne!(talk[0], Action::Open(Page::Attack(bram)));
        assert!(talk.contains(&Action::Open(Page::Attack(bram))));
        assert!(!talk.contains(&Action::Attack(bram)), "it asks first");
        let ask = actions(&attack(bram, &adventure));
        assert_eq!(ask, [Action::Close, Action::Attack(bram)]);
    }

    #[test]
    fn only_a_lockpick_opens_the_cell_from_the_inside() {
        let mut adventure = adventure();
        adventure.commit(Crime::Assault, CITY);
        adventure.imprison(CITY);
        let waiting = [Action::SitItOut, Action::Close];
        assert_eq!(actions(&locked_up(&adventure)), waiting);
        adventure.hero.skills.insert(SkillId::Lockpicking, 1);
        assert!(actions(&locked_up(&adventure)).contains(&Action::BreakOut));
    }

    #[test]
    fn bounties_are_settled_with_the_guards_of_the_city_or_with_the_thieves() {
        let mut adventure = adventure();
        adventure.commit(Crime::Assault, CITY);
        let pay = Action::PayFine(CITY);
        let offers = |person, adventure: &Adventure| actions(&talk(person, adventure));
        assert!(offers(PersonId::Ansgar, &adventure).contains(&pay));
        assert!(!offers(PersonId::Ermengard, &adventure).contains(&pay));
        assert!(!offers(PersonId::Bram, &adventure).contains(&pay));
        let bribe = Action::Bribe(CITY);
        assert!(!offers(PersonId::Aleit, &adventure).contains(&bribe));
        let first = GuildId::Thieves.info().quests[0];
        adventure.hero.level = first.info().level;
        assert!(adventure.accept(first));
        while let Some((number, task)) = adventure.journal.open_tasks(first).next() {
            let reply = (!task.replies().is_empty()).then_some(0);
            adventure.complete(first, number, reply);
        }
        assert!(offers(PersonId::Aleit, &adventure).contains(&bribe));
        adventure.knock_out(PersonId::Bram, (0.0, 0.0));
        assert!(!offers(PersonId::Aleit, &adventure).contains(&bribe));
    }

    #[test]
    fn traders_sell_nothing_to_the_hunted_and_say_why() {
        let mut adventure = adventure();
        let wares = Action::Open(Page::Shop(PersonId::Bram));
        assert!(actions(&talk(PersonId::Bram, &adventure)).contains(&wares));
        adventure.commit(Crime::Resistance, PlaceId::Aldermark);
        let view = talk(PersonId::Bram, &adventure);
        assert!(!actions(&view).contains(&wares));
        assert_eq!(view.speeches.len(), 2);
    }

    #[test]
    fn the_unconscious_can_be_robbed_until_nothing_is_left() {
        let mut adventure = adventure();
        adventure.area = PersonId::Bram.area();
        adventure.knock_out(PersonId::Bram, (0.0, 0.0));
        let rob = Action::Rob(PersonId::Bram);
        assert!(actions(&unconscious(PersonId::Bram, &adventure)).contains(&rob));
        adventure.rob(PersonId::Bram, &mut emberfall_core::noise::Rng::new(1));
        let only = [Action::Close];
        assert_eq!(actions(&unconscious(PersonId::Bram, &adventure)), only);
    }
}
