//! What the hero carries, and what traders sell.

use emberfall_core::adventure::{Adventure, Ware};
use emberfall_core::hero::Attribute;
use emberfall_core::people::PersonId;

use super::pages::{Action, Page, SLOTS_IN_A_ROW, Slotted, Thing, View};

pub fn page(adventure: &Adventure) -> View {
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
    let mut view = contents(View::new("Pack", body), adventure);
    if hero.unspent_points > 0 {
        view = view.highlight(format!(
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
    view.row("Close", Action::Close)
}

/// The slots of the pack: weapons, potions, then whatever quests have brought.
fn contents(mut view: View, adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let just = |thing| Slotted {
        thing,
        count: None,
        is_marked: false,
    };
    for weapon in &hero.weapons {
        let stats = weapon.stats();
        let mana = if stats.mana > 0.0 {
            format!(", {:.0} mana", stats.mana)
        } else {
            String::new()
        };
        let note = if *weapon == hero.equipped {
            "  (equipped)"
        } else if !weapon.usable_by(hero.class) {
            "  (samurai only)"
        } else if hero.class.favours(stats.kind) {
            "  (your class fights well with it)"
        } else {
            ""
        };
        let text = format!(
            "{}: {}, {:.0} damage{mana}{note}",
            stats.name,
            stats.kind.label(),
            hero.strike_damage(*weapon)
        );
        let slot = Slotted {
            is_marked: *weapon == hero.equipped,
            ..just(Thing::Weapon(*weapon))
        };
        view = view.slot(text, slot, Some(Action::Equip(*weapon)));
    }
    for (name, thing, count, action) in [
        (
            "Health potion",
            Thing::HealthPotion,
            hero.health_potions,
            Action::DrinkHealth,
        ),
        (
            "Mana potion",
            Thing::ManaPotion,
            hero.mana_potions,
            Action::DrinkMana,
        ),
    ] {
        if count > 0 {
            let slot = Slotted {
                count: Some(count),
                ..just(thing)
            };
            view = view.slot(format!("{name}: choose to drink"), slot, Some(action));
        }
    }
    for item in adventure.journal.items() {
        let info = item.info();
        let verb = if info.text.is_some() { "read" } else { "look" };
        view = view.slot(
            format!("{}: choose to {verb}", info.name),
            just(Thing::Item(info.icon)),
            Some(Action::Open(Page::Item(item))),
        );
    }
    // There is always room for more.
    let used = view.rows.len();
    let slots = (used + 1)
        .next_multiple_of(SLOTS_IN_A_ROW)
        .max(3 * SLOTS_IN_A_ROW);
    (used..slots).fold(view, |view, _| view.slot("", just(Thing::Nothing), None))
}

pub fn shop(person: PersonId, adventure: &Adventure) -> View {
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
    use emberfall_core::hero::{Class, Gender, Hero, Race};
    use emberfall_core::items::ItemId;
    use emberfall_core::quest::QuestId;

    fn adventure() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Mage);
        Adventure::new(1, hero)
    }

    #[test]
    fn the_pack_has_a_slot_for_everything_and_room_to_spare() {
        let mut adventure = adventure();
        adventure.hero.level = 9;
        let slots = |adventure: &Adventure| -> Vec<Slotted> {
            page(adventure)
                .rows
                .iter()
                .filter_map(|row| row.slot)
                .collect()
        };
        let before = slots(&adventure);
        assert_eq!(before.len() % SLOTS_IN_A_ROW, 0);
        let empty = |slots: &[Slotted]| {
            let nothing = slots.iter().filter(|slot| slot.thing == Thing::Nothing);
            nothing.count()
        };
        adventure.accept(QuestId::TheSingerAndTheSea);
        adventure.complete(QuestId::TheSingerAndTheSea, 0, None);
        let after = slots(&adventure);
        assert_eq!(empty(&after) + 1, empty(&before));
        let letter = Action::Open(Page::Item(ItemId::TamlinLetter));
        assert!(
            page(&adventure)
                .rows
                .iter()
                .any(|row| row.action == Some(letter.clone()))
        );
        assert!(
            !super::super::dialogue::item(ItemId::TamlinLetter)
                .paper
                .is_empty()
        );
    }
}
