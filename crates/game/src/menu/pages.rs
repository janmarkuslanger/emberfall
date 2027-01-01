//! What each menu page says and offers, as plain data.

use emberfall_core::adventure::{Adventure, Ware};
use emberfall_core::hero::{Attribute, Attributes, Class, Gender, Hero, Race};
use emberfall_core::people::PersonId;
use emberfall_core::quest::{QuestId, QuestState};
use emberfall_core::weapon::WeaponId;

use crate::controls::{Bindings, Control};
use crate::storage::Slot;

/// What was found in a slot: a hero, nothing, or a file that cannot be read.
pub type Saved = Result<Option<Adventure>, String>;

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Title,
    /// Creates the hero for an empty slot.
    Create(Slot),
    /// Shows who is in a slot.
    Hero(Slot),
    ConfirmDelete(Slot),
    Pause,
    Dead,
    Pack,
    Journal,
    Map,
    Talk(PersonId),
    Offer(QuestId),
    Thanks(QuestId),
    Shop(PersonId),
    /// A message that has to be acknowledged, and the page to show after that.
    Notice(String, Option<Box<Page>>),
    /// Lists the controls and their keys.
    Keys,
    /// Waits for the key to assign.
    PressKey(Control),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Open(Page),
    Close,
    NextGender,
    NextRace,
    NextClass,
    Begin(Slot),
    Load(Slot),
    /// Goes back to the last save of the running adventure.
    Reload,
    Delete(Slot),
    Save,
    SaveAndLeave,
    LeaveToTitle,
    Exit,
    Revive,
    Accept(QuestId),
    HandIn(QuestId),
    Track(QuestId),
    Buy(Ware),
    Equip(WeaponId),
    Raise(Attribute),
    Train(PersonId),
    ToggleMusic,
    ResetKeys,
}

/// The hero being created.
#[derive(Clone, Debug)]
pub struct Draft {
    pub name: String,
    pub gender: Gender,
    pub race: Race,
    pub class: Class,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            name: "Wanderer".into(),
            gender: Gender::Female,
            race: Race::Human,
            class: Class::Swordsman,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Picture {
    Hero(Gender, Race, Class),
    Map,
}

/// One line of a menu. Without an action it is only information.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub text: String,
    pub action: Option<Action>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub title: String,
    pub body: String,
    pub rows: Vec<Row>,
    pub picture: Option<Picture>,
}

impl View {
    fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            ..Self::default()
        }
    }

    fn row(mut self, text: impl Into<String>, action: Action) -> Self {
        self.rows.push(Row {
            text: text.into(),
            action: Some(action),
        });
        self
    }

    fn note(mut self, text: impl Into<String>) -> Self {
        self.rows.push(Row {
            text: text.into(),
            action: None,
        });
        self
    }
}

/// Pages that belong to the title screen, where no adventure is running.
pub fn front_page(
    page: &Page,
    draft: &Draft,
    read: impl Fn(Slot) -> Saved,
    bindings: &Bindings,
) -> View {
    match page {
        Page::Create(slot) => create(*slot, draft),
        Page::Hero(slot) => hero(*slot, &read(*slot)),
        Page::ConfirmDelete(slot) => {
            let name = match read(*slot) {
                Ok(Some(saved)) => saved.hero.name,
                _ => "This hero".into(),
            };
            View::new(
                "Farewell?",
                format!("{name} and everything they have achieved will be gone for good."),
            )
            .row("Keep", Action::Open(Page::Hero(*slot)))
            .row("Delete for good", Action::Delete(*slot))
        }
        Page::Notice(text, next) => notice(text, next.as_deref()),
        Page::Keys => keys(bindings, Page::Title),
        Page::PressKey(control) => press_key(*control, bindings),
        _ => title(read),
    }
}

fn title(read: impl Fn(Slot) -> Saved) -> View {
    let view = View::new(
        "EMBERFALL",
        "Snow falls on old stones. Something stirs above them.",
    );
    Slot::ALL
        .into_iter()
        .fold(view, |view, slot| match read(slot) {
            Ok(Some(saved)) => view.row(summary(&saved.hero), Action::Open(Page::Hero(slot))),
            Ok(None) => view.row("- New hero -", Action::Open(Page::Create(slot))),
            Err(_) => view.row("Unreadable save", Action::Open(Page::Hero(slot))),
        })
        .row("Keys", Action::Open(Page::Keys))
        .row("Music on / off", Action::ToggleMusic)
        .row("Quit", Action::Exit)
}

fn summary(hero: &Hero) -> String {
    format!(
        "{}, level {} {} {}",
        hero.name,
        hero.level,
        hero.race.label(),
        hero.class.label()
    )
}

fn hero(slot: Slot, saved: &Saved) -> View {
    let view = match saved {
        Ok(Some(saved)) => {
            let hero = &saved.hero;
            let done = QuestId::ALL
                .into_iter()
                .filter(|quest| saved.journal.state(*quest) == Some(QuestState::Done))
                .count();
            let body = format!(
                "{}\n{} gold   {done} / {} quests done",
                summary(hero),
                hero.gold,
                QuestId::ALL.len()
            );
            View {
                picture: Some(Picture::Hero(hero.gender, hero.race, hero.class)),
                ..View::new(&hero.name, body)
            }
            .row("Continue", Action::Load(slot))
        }
        Ok(None) => View::new("Empty", "Nobody is here."),
        Err(problem) => View::new("Unreadable Save", problem),
    };
    // Even a damaged file may be worth rescuing, so nothing is deleted without asking.
    let view = match saved {
        Ok(None) => view,
        _ => view.row("Delete", Action::Open(Page::ConfirmDelete(slot))),
    };
    view.row("Back", Action::Open(Page::Title))
}

fn create(slot: Slot, draft: &Draft) -> View {
    let attributes = Attributes::starting(draft.race, draft.class);
    let weapons = Hero::new(String::new(), draft.gender, draft.race, draft.class).weapons;
    let weapons: Vec<_> = weapons.iter().map(|weapon| weapon.stats().name).collect();
    let body = format!(
        "{}\n\nHealth {}   Mana {}   Strength {}   Speed {}   Spirit {}\nStarts with: {}",
        draft.class.summary(),
        attributes.health,
        attributes.mana,
        attributes.strength,
        attributes.speed,
        attributes.spirit,
        weapons.join(", ")
    );
    let view = View {
        picture: Some(Picture::Hero(draft.gender, draft.race, draft.class)),
        ..View::new("Who Are You?", body)
    }
    .note(format!("Name (type):  {}_", draft.name))
    .row(
        format!("Gender:  {}", draft.gender.label()),
        Action::NextGender,
    )
    .row(format!("Race:  {}", draft.race.label()), Action::NextRace)
    .row(
        format!("Class:  {}", draft.class.label()),
        Action::NextClass,
    );
    let view = if draft.name.trim().is_empty() {
        view.note("Enter a name to begin")
    } else {
        view.row("Begin the adventure", Action::Begin(slot))
    };
    view.row("Back", Action::Open(Page::Title))
}

fn notice(text: &str, next: Option<&Page>) -> View {
    let action = next.map_or(Action::Close, |page| Action::Open(page.clone()));
    View::new("Notice", text).row("Continue", action)
}

fn keys(bindings: &Bindings, back: Page) -> View {
    let view = View::new(
        "Keys",
        "Choose a line to change its key. The left mouse button always attacks, the arrow keys always walk, 1-9 pick a weapon and Esc opens the menu.",
    );
    Control::ALL
        .into_iter()
        .fold(view, |view, control| {
            let text = format!("{:<20}{:>14}", control.label(), bindings.label(control));
            view.row(text, Action::Open(Page::PressKey(control)))
        })
        .row("Restore the defaults", Action::ResetKeys)
        .row("Back", Action::Open(back))
}

fn press_key(control: Control, bindings: &Bindings) -> View {
    View::new(
        control.label(),
        format!(
            "Press the new key. It is {} now.\nIf something else uses the new key, the two are swapped.",
            bindings.label(control)
        ),
    )
    .note("Not available: Enter, arrows, 1-9, Caps Lock, Fn, Cmd / Windows")
    .row("Cancel (Esc)", Action::Open(Page::Keys))
}

/// Pages shown over a running adventure.
pub fn world_page(page: &Page, adventure: &Adventure, bindings: &Bindings) -> View {
    match page {
        Page::Dead => View::new(
            "You Have Fallen",
            "The cold takes you, but not for long. Villagers can carry you home for a tenth of your gold.",
        )
        .row("Wake up in the nearest village", Action::Revive)
        .row("Load the last save", Action::Reload)
        .row("Leave to title", Action::LeaveToTitle),
        Page::Pack => pack(adventure),
        Page::Journal => journal(adventure),
        Page::Map => View {
            picture: Some(Picture::Map),
            ..View::new("Map", "").row("Close", Action::Close)
        },
        Page::Talk(person) => talk(*person, adventure),
        Page::Offer(quest) => {
            let info = quest.info();
            View::new(info.title, info.offer)
                .note(info.summary)
                .row("I will do it", Action::Accept(*quest))
                .row("Not now", Action::Open(Page::Talk(info.giver)))
        }
        Page::Thanks(quest) => {
            let info = quest.info();
            let mut reward = format!("Received {} gold and {} experience", info.gold, info.xp);
            if let Some(weapon) = info.weapon {
                reward += &format!(" and a {}", weapon.stats().name);
            }
            View::new(info.title, info.thanks)
                .note(reward)
                .row("Continue", Action::Open(Page::Talk(info.receiver)))
        }
        Page::Shop(person) => shop(*person, adventure),
        Page::Notice(text, next) => notice(text, next.as_deref()),
        Page::Keys => keys(bindings, Page::Pause),
        Page::PressKey(control) => press_key(*control, bindings),
        Page::Pause
        | Page::Title
        | Page::Create(_)
        | Page::Hero(_)
        | Page::ConfirmDelete(_) => View::new(
            "Paused",
            "Bows and magic aim at the nearest foe; the mouse aims blades.\nAttack with the left mouse button or your key for it.",
        )
        .row("Continue", Action::Close)
        .row("Save", Action::Save)
        .row("Load the last save", Action::Reload)
        .row("Keys", Action::Open(Page::Keys))
        .row("Music on / off", Action::ToggleMusic)
        .row("Save and leave to title", Action::SaveAndLeave),
    }
}

fn pack(adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let body = format!(
        "{} {}, {}\nLevel {}   {} / {} experience   {} gold",
        hero.race.label(),
        hero.class.label(),
        hero.name,
        hero.level,
        hero.xp,
        hero.xp_for_next_level(),
        hero.gold
    );
    let mut view = View::new("Pack", body);
    if hero.unspent_points > 0 {
        view = view.note(format!(
            "Attribute points to spend: {}",
            hero.unspent_points
        ));
    }
    for attribute in Attribute::ALL {
        let (name, value) = (attribute.label(), hero.attribute(attribute));
        let text = format!("{name:<8} {value:>4}   {:<32}", attribute.effect());
        view = if hero.unspent_points > 0 {
            view.row(
                format!("{text}  {:>+4}", attribute.step()),
                Action::Raise(attribute),
            )
        } else {
            view.note(text)
        };
    }
    for weapon in &hero.weapons {
        let stats = weapon.stats();
        let mana = if stats.mana > 0.0 {
            format!(", {:.0} mana", stats.mana)
        } else {
            String::new()
        };
        let favoured = if hero.class.favours(stats.kind) {
            " *"
        } else {
            ""
        };
        let text = format!(
            "{}: {}, {:.0} damage{mana}{favoured}",
            stats.name,
            stats.kind.label(),
            hero.strike_damage(*weapon)
        );
        view = if *weapon == hero.equipped {
            view.note(format!("{text}  (equipped)"))
        } else if weapon.usable_by(hero.class) {
            view.row(text, Action::Equip(*weapon))
        } else {
            view.note(format!("{text}  (samurai only)"))
        };
    }
    view.row("Close", Action::Close)
}

fn journal(adventure: &Adventure) -> View {
    let journal = &adventure.journal;
    let active: Vec<_> = journal.active().collect();
    let body = match adventure.tracked {
        Some(quest) if journal.is_ready(quest) => {
            format!("Return to {}.", quest.info().receiver.info().name)
        }
        Some(quest) => quest.info().summary.to_string(),
        None => "No quest is calling you. Look for people with a ! above them.".into(),
    };
    let mut view = View::new("Journal", body);
    for quest in active {
        let (have, need) = journal.progress(quest);
        let text = format!("{}  ({have} / {need})", quest.info().title);
        view = if adventure.tracked == Some(quest) {
            view.note(format!("> {text}"))
        } else {
            view.row(text, Action::Track(quest))
        };
    }
    for quest in QuestId::ALL {
        if journal.state(quest) == Some(QuestState::Done) {
            view = view.note(format!("{}  (done)", quest.info().title));
        }
    }
    view.row("Close", Action::Close)
}

fn talk(person: PersonId, adventure: &Adventure) -> View {
    let info = person.info();
    let mut view = View::new(format!("{}, {}", info.name, info.role), info.greeting);
    for quest in adventure.journal.ready_for(person) {
        view = view.row(
            format!("It is done: {}", quest.info().title),
            Action::HandIn(quest),
        );
    }
    for quest in adventure.journal.offers_of(person) {
        view = view.row(
            format!("Quest: {}", quest.info().title),
            Action::Open(Page::Offer(quest)),
        );
    }
    if let Some(attribute) = info.teaches {
        let price = adventure.hero.lesson_price();
        let text = format!(
            "Train {} ({} +{})   {price} gold",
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
    if !adventure.wares_of(person).is_empty() {
        view = view.row("Show me your wares", Action::Open(Page::Shop(person)));
    }
    view.row("Farewell", Action::Close)
}

fn shop(person: PersonId, adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let mut view = View::new(
        format!("{}'s Wares", person.info().name),
        format!("You carry {} gold.", hero.gold),
    );
    for ware in adventure.wares_of(person) {
        let name = match ware {
            Ware::HealthPotion => format!("Health potion (you have {})", hero.health_potions),
            Ware::ManaPotion => format!("Mana potion (you have {})", hero.mana_potions),
            Ware::Weapon(weapon) => {
                let stats = weapon.stats();
                format!(
                    "{}: {}, {:.0} damage",
                    stats.name,
                    stats.kind.label(),
                    hero.strike_damage(weapon)
                )
            }
        };
        let text = format!("{name}   {} gold", ware.price());
        view = if ware.price() <= hero.gold {
            view.row(text, Action::Buy(ware))
        } else {
            view.note(text)
        };
    }
    view.row("Back", Action::Open(Page::Talk(person)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::foe::FoeKind;
    use emberfall_core::quest::Deed;

    fn adventure() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Mage);
        Adventure::new(1, hero)
    }

    fn offers(view: &View, action: &Action) -> bool {
        view.rows
            .iter()
            .any(|row| row.action.as_ref() == Some(action))
    }

    fn front(page: Page, saved: Saved) -> View {
        let read = |_| saved.clone();
        front_page(&page, &Draft::default(), read, &Bindings::default())
    }

    #[test]
    fn only_empty_slots_take_a_new_hero() {
        let slot = Slot::ALL[0];
        let create = Action::Open(Page::Create(slot));
        let look = Action::Open(Page::Hero(slot));
        assert!(offers(&front(Page::Title, Ok(None)), &create));
        for taken in [Ok(Some(adventure())), Err("damaged".into())] {
            let view = front(Page::Title, taken);
            assert!(!offers(&view, &create));
            assert!(offers(&view, &look));
        }
    }

    #[test]
    fn heroes_are_only_deleted_after_asking() {
        let slot = Slot::ALL[0];
        for saved in [Ok(Some(adventure())), Err("damaged".into())] {
            let view = front(Page::Hero(slot), saved.clone());
            assert!(!offers(&view, &Action::Delete(slot)));
            assert!(offers(&view, &Action::Open(Page::ConfirmDelete(slot))));
            assert_eq!(offers(&view, &Action::Load(slot)), saved.is_ok());
            let view = front(Page::ConfirmDelete(slot), saved);
            assert!(offers(&view, &Action::Delete(slot)));
            // The first row is highlighted, so a hasty Enter must be harmless.
            let first = view.rows[0].action.clone();
            assert_eq!(first, Some(Action::Open(Page::Hero(slot))));
        }
    }

    #[test]
    fn a_hero_needs_a_name() {
        let slot = Slot::ALL[0];
        let mut draft = Draft::default();
        assert!(offers(&create(slot, &draft), &Action::Begin(slot)));
        draft.name = "  ".into();
        assert!(!offers(&create(slot, &draft), &Action::Begin(slot)));
    }

    #[test]
    fn a_quest_moves_from_offer_to_reward() {
        let mut adventure = adventure();
        let quest = QuestId::WolvesAtTheGate;
        let offer = Action::Open(Page::Offer(quest));
        let page = Page::Talk(PersonId::Maren);
        assert!(offers(
            &world_page(&page, &adventure, &Bindings::default()),
            &offer
        ));
        adventure.accept(quest);
        assert!(!offers(
            &world_page(&page, &adventure, &Bindings::default()),
            &offer
        ));
        for _ in 0..5 {
            adventure.journal.record(Deed::Killed(FoeKind::Wolf));
        }
        assert!(offers(
            &world_page(&page, &adventure, &Bindings::default()),
            &Action::HandIn(quest)
        ));
    }

    #[test]
    fn unaffordable_wares_cannot_be_bought() {
        let mut adventure = adventure();
        adventure.hero.gold = 0;
        let view = world_page(
            &Page::Shop(PersonId::Bram),
            &adventure,
            &Bindings::default(),
        );
        assert!(
            !view
                .rows
                .iter()
                .any(|row| matches!(row.action, Some(Action::Buy(_))))
        );
    }

    #[test]
    fn the_fallen_cannot_save_or_walk_on() {
        let view = world_page(&Page::Dead, &adventure(), &Bindings::default());
        for forbidden in [Action::Save, Action::SaveAndLeave, Action::Close] {
            assert!(!offers(&view, &forbidden));
        }
    }

    #[test]
    fn every_page_can_be_left() {
        let adventure = adventure();
        let mut pages = vec![
            Page::Pause,
            Page::Dead,
            Page::Pack,
            Page::Journal,
            Page::Map,
            Page::Keys,
            Page::PressKey(Control::Dash),
        ];
        pages.extend(PersonId::ALL.map(Page::Talk));
        pages.extend(PersonId::ALL.map(Page::Shop));
        pages.extend(QuestId::ALL.map(Page::Offer));
        pages.extend(QuestId::ALL.map(Page::Thanks));
        for page in pages {
            let view = world_page(&page, &adventure, &Bindings::default());
            assert!(
                view.rows.last().is_some_and(|row| row.action.is_some()),
                "{page:?}"
            );
        }
    }
}
