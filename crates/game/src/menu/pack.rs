//! What the hero carries, and what traders sell.

use emberfall_core::adventure::{Adventure, Spoil, Ware};
use emberfall_core::belt::{Belt, Usable};
use emberfall_core::coat::{COAT_PRICE, Coat};
use emberfall_core::hero::{Attribute, Hero};
use emberfall_core::people::PersonId;
use emberfall_core::skill::SkillId;
use emberfall_core::weapon::WeaponId;

use super::law::wanted;
use super::pages::{Action, Page, SLOTS_IN_A_ROW, Slotted, Thing, View};
use crate::controls::{Bindings, Control};
use crate::remains::describe as name_of;

pub fn page(adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let body = format!(
        "{} {}, {}\nLevel {}   {} / {} experience   {} gold   {} ember ore",
        hero.race.label(),
        hero.class.label(),
        hero.name,
        hero.level,
        hero.xp,
        hero.xp_for_next_level(),
        hero.gold,
        hero.ore
    );
    let mut view = contents(View::new("Pack", body), adventure);
    if let Some(coat) = hero.coat {
        view = view.note(format!("You wear a {}", describe(coat)));
    }
    for line in wanted(adventure) {
        view = view.note(line);
    }
    if hero.hides > 0 {
        view = view.note(format!("Bear hides for a smith: {}", hero.hides));
    }
    if let Some(pet) = adventure.pet {
        view = view.note(format!("{} follows you", pet.stats().name));
    }
    view = view.highlight("Attributes grow with use");
    for attribute in Attribute::ALL {
        let (name, value) = (attribute.label(), hero.attribute(attribute));
        view = view.note(format!(
            "{name:<8} {value:>4}   {:<30} {:<17} {:>2.0} %",
            attribute.effect(),
            attribute.exercise(),
            (100.0 * hero.practised(attribute)).floor()
        ));
    }
    let skills = format!("Skills  ({} points to spend)", hero.skill_points);
    view = view.row(skills, Action::Open(Page::Skills));
    view.row("Close", Action::Close)
}

fn describe(coat: Coat) -> String {
    let kept_off = 100.0 * coat.protection();
    format!("{}: {kept_off:.0} % less damage", coat.name())
}

fn thing_of(usable: Usable) -> Thing {
    match usable {
        Usable::HealthPotion => Thing::HealthPotion,
        Usable::ManaPotion => Thing::ManaPotion,
        Usable::Apple => Thing::Apple,
        Usable::Rope => Thing::Rope,
    }
}

/// Something to use, and how much of it the hero has.
fn supply(hero: &Hero, usable: Usable) -> Slotted {
    let count = hero.supply_of(usable);
    Slotted {
        count: (usable != Usable::Rope).then_some(count),
        is_faint: count == 0,
        ..Slotted::new(thing_of(usable))
    }
}

/// A rope is nothing to those who have never learned what to do with it.
fn knows_use_of(hero: &Hero, usable: Usable) -> bool {
    usable != Usable::Rope || hero.knows(SkillId::Taming)
}

/// What can be reached without opening the pack: the two weapons, then the four things to use.
pub fn at_hand(hero: &Hero) -> [Slotted; Belt::WEAPONS + Belt::USABLES] {
    let arms = hero.arms();
    let usables = hero.belt.usables();
    std::array::from_fn(|i| {
        let slot = match i.checked_sub(Belt::WEAPONS) {
            None => {
                let is_drawn = i == hero.slot_in_hand();
                Slotted {
                    is_marked: is_drawn,
                    // It stands where there is something to switch to.
                    key: (!is_drawn && arms[i].is_some()).then_some(Control::SwitchWeapon),
                    ..Slotted::new(arms[i].map_or(Thing::Nothing, Thing::Weapon))
                }
            }
            Some(number) => {
                let held = usables[number].filter(|usable| knows_use_of(hero, *usable));
                Slotted {
                    key: Some(Control::USABLES[number]),
                    ..held.map_or(Slotted::new(Thing::Nothing), |held| supply(hero, held))
                }
            }
        };
        Slotted {
            is_at_hand: true,
            ..slot
        }
    })
}

/// The same slots on the page of the pack, where choosing one leads to what else could be in it.
fn with_things_at_hand(view: View, hero: &Hero) -> View {
    let arms = hero.arms();
    let usables = hero.belt.usables();
    let slots = at_hand(hero).into_iter().enumerate();
    slots.fold(view, |view, (i, slot)| {
        let (text, page) = match i.checked_sub(Belt::WEAPONS) {
            None => {
                let what = match arms[i] {
                    Some(weapon) => format!("{}, choose to change it", hero.label_of(weapon)),
                    None => "nothing yet, choose to fill it".into(),
                };
                let name = name_of_slot(i);
                (format!("{name}: {what}"), Page::ChooseWeapon(i))
            }
            Some(number) => {
                let what = match usables[number] {
                    Some(held) if slot.thing != Thing::Nothing => {
                        format!("{}, choose to change it", held.name())
                    }
                    _ => "nothing, choose to fill it".into(),
                };
                let text = format!("Slot {}: {what}", number + 1);
                (text, Page::ChooseUsable(number))
            }
        };
        view.slot(text, slot, Some(Action::Open(page)))
    })
}

fn name_of_slot(weapon: usize) -> &'static str {
    match weapon {
        0 => "Primary weapon",
        _ => "Secondary weapon",
    }
}

pub fn choose_weapon(slot: usize, adventure: &Adventure, bindings: &Bindings) -> View {
    let hero = &adventure.hero;
    let about = format!(
        "{} switches between your two weapons.",
        bindings.label(Control::SwitchWeapon)
    );
    let mut view = View::new(name_of_slot(slot), about);
    let chosen = hero.arms().get(slot).copied().flatten();
    for weapon in &hero.weapons {
        if weapon.usable_by(hero.class) {
            let content = Slotted {
                is_marked: chosen == Some(*weapon),
                ..Slotted::new(Thing::Weapon(*weapon))
            };
            let action = Action::Arm(slot, *weapon);
            view = view.slot(describe_weapon(hero, *weapon), content, Some(action));
        }
    }
    view.row("Back to the pack", Action::Open(Page::Pack))
}

pub fn choose_usable(slot: usize, adventure: &Adventure, bindings: &Bindings) -> View {
    let hero = &adventure.hero;
    let key = Control::USABLES.get(slot).copied();
    let key = key.map_or("Nothing", |control| bindings.label(control));
    let mut view = View::new(
        format!("Slot {}", slot + 1),
        format!("{key} uses what lies here."),
    );
    let chosen = hero.belt.usables().get(slot).copied().flatten();
    for usable in Usable::ALL {
        if knows_use_of(hero, usable) {
            let content = Slotted {
                is_marked: chosen == Some(usable),
                ..supply(hero, usable)
            };
            let action = Action::Put(slot, Some(usable));
            view = view.slot(usable.name(), content, Some(action));
        }
    }
    view.row("Leave it empty", Action::Put(slot, None))
        .row("Back to the pack", Action::Open(Page::Pack))
}

fn describe_weapon(hero: &Hero, weapon: WeaponId) -> String {
    let stats = weapon.stats();
    let mana = if stats.mana > 0.0 {
        format!(", {:.0} mana", stats.mana)
    } else {
        String::new()
    };
    let note = if weapon == hero.equipped {
        "  (equipped)"
    } else if !weapon.usable_by(hero.class) {
        "  (samurai only)"
    } else if hero.class.favours(stats.kind) {
        "  (your class fights well with it)"
    } else {
        ""
    };
    format!(
        "{}: {}, {:.0} damage{mana}{note}",
        hero.label_of(weapon),
        stats.kind.label(),
        hero.strike_damage(weapon)
    )
}

/// The slots of the pack: weapons, potions, trophies, then whatever quests have brought. Below them
/// is what is at hand.
fn contents(mut view: View, adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let just = Slotted::new;
    for weapon in &hero.weapons {
        let slot = Slotted {
            is_marked: *weapon == hero.equipped,
            ..just(Thing::Weapon(*weapon))
        };
        let text = describe_weapon(hero, *weapon);
        view = view.slot(text, slot, Some(Action::Equip(*weapon)));
    }
    for (name, use_of_it, thing, count, action) in [
        (
            "Health potion",
            "choose to drink",
            Thing::HealthPotion,
            hero.health_potions,
            Action::DrinkHealth,
        ),
        (
            "Mana potion",
            "choose to drink",
            Thing::ManaPotion,
            hero.mana_potions,
            Action::DrinkMana,
        ),
        (
            "Apple",
            "choose to eat, or give it to a horse",
            Thing::Apple,
            hero.apples,
            Action::EatApple,
        ),
    ] {
        if count > 0 {
            let slot = Slotted {
                count: Some(count),
                ..just(thing)
            };
            view = view.slot(format!("{name}: {use_of_it}"), slot, Some(action));
        }
    }
    for (trophy, count) in &hero.trophies {
        let text = format!(
            "{}: weapon traders pay {} gold for one",
            trophy.name(),
            trophy.price()
        );
        let slot = Slotted {
            count: Some(*count),
            ..just(Thing::Trophy(*trophy))
        };
        view = view.slot(text, slot, None);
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
    let view = (used..slots).fold(view, |view, _| view.slot("", just(Thing::Nothing), None));
    with_things_at_hand(view, hero)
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
        let text = format!("{name}   {} gold", adventure.price_of(ware));
        view = if adventure.price_of(ware) <= hero.gold {
            view.row(text, Action::Buy(ware))
        } else {
            view.note(text)
        };
    }
    for weapon in &hero.weapons {
        // The one in hand is not for sale.
        if *weapon != hero.equipped && !person.info().wares.is_empty() {
            view = view.row(
                format!(
                    "Sell {}   {} gold",
                    hero.label_of(*weapon),
                    hero.resale(*weapon)
                ),
                Action::Sell(*weapon),
            );
        }
    }
    if !person.info().wares.is_empty() {
        for (trophy, count) in &hero.trophies {
            view = view.row(
                format!(
                    "Sell {}   {} gold",
                    trophy.several(*count),
                    hero.worth_of(*trophy)
                ),
                Action::SellTrophies(*trophy),
            );
        }
    }
    view.row("Back", Action::Open(Page::Talk(person)))
}

/// What is on a body. Nothing of it is taken unless the hero wants it.
pub fn remains(id: u32, adventure: &Adventure, bindings: &Bindings) -> View {
    let Some(body) = adventure.body(id) else {
        return View::new("", "Nothing is left.").row("Continue", Action::Close);
    };
    let letter = adventure.letter_of(body);
    let about = if letter.is_some() {
        "There is something that does not belong here."
    } else if body.spoils.is_empty() {
        "Nothing of use."
    } else {
        "Take what you need. The rest stays here for a while."
    };
    let mut view = View::new(body.name(), about);
    if let Some(quest) = letter {
        let what = quest.info().find.map_or("", |find| find.what);
        view = view.row(format!("Look at: {what}"), Action::Open(Page::Find(quest)));
    }
    if body.spoils.len() > 1 {
        let key = bindings.label(Control::Interact);
        view = view.row(format!("Take everything  [{key}]"), Action::TakeAll(id));
    }
    for (number, spoil) in body.spoils.iter().enumerate() {
        let name = match *spoil {
            Spoil::Weapon(weapon) => format!(
                "{}, {}, {:.0} damage",
                name_of(*spoil),
                weapon.stats().kind.label(),
                adventure.hero.strike_damage(weapon)
            ),
            _ => name_of(*spoil),
        };
        view = view.row(format!("Take: {name}"), Action::Take(id, number));
    }
    view.row("Leave the rest", Action::Close)
}

pub fn forge(person: PersonId, adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let body = format!(
        "You carry {} gold and {} ember ore. Ore is found in chests and on fallen foes.",
        hero.gold, hero.ore
    );
    let mut view = View::new(format!("{}'s Forge", person.info().name), body);
    for weapon in &hero.weapons {
        let name = hero.label_of(*weapon);
        let now = hero.strike_damage(*weapon);
        let Some((gold, ore)) = hero.upgrade_price(*weapon) else {
            view = view.note(format!("{name}: {now:.0} damage, as good as it gets"));
            continue;
        };
        let mut improved = hero.clone();
        *improved.upgrades.entry(*weapon).or_default() += 1;
        let text = format!(
            "{name}: {now:.0} > {:.0} damage   {gold} gold, {ore} ore",
            improved.strike_damage(*weapon)
        );
        view = if hero.gold >= gold && hero.ore >= ore {
            view.row(text, Action::Improve(*weapon))
        } else {
            view.note(text)
        };
    }
    if hero.coat.is_none() {
        let (gold, hides) = COAT_PRICE;
        let text = format!(
            "{}   {gold} gold, {hides} bear hides (you have {})",
            describe(Coat::BearFur),
            hero.hides
        );
        view = if hero.gold >= gold && hero.hides >= hides {
            view.row(text, Action::OrderCoat)
        } else {
            view.note(text)
        };
    }
    view.row("Back", Action::Open(Page::Talk(person)))
}

#[cfg(test)]
mod tests {
    use super::super::pages::Row;
    use super::*;
    use emberfall_core::foe::FoeKind;
    use emberfall_core::hero::{Class, Gender, Hero, Race};
    use emberfall_core::items::ItemId;
    use emberfall_core::noise::Rng;
    use emberfall_core::quest::QuestId;
    use emberfall_core::remains::Trophy;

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
                .filter(|slot| !slot.is_at_hand)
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

    #[test]
    fn a_body_offers_each_thing_by_itself_and_everything_at_once() {
        let mut adventure = adventure();
        let mut dice = Rng::new(1);
        // Sooner or later, a bandit has more than gold.
        let id = loop {
            let id = adventure.lay_down(FoeKind::Bandit, None, (9.0, 9.0), 1.0, &mut dice);
            if adventure.body(id).unwrap().spoils.len() > 1 {
                break id;
            }
        };
        let open = |adventure: &Adventure| remains(id, adventure, &Bindings::default());
        let offers = |adventure: &Adventure, action: Action| {
            let rows = open(adventure).rows;
            rows.iter().any(|row| row.action == Some(action.clone()))
        };
        assert_eq!(open(&adventure).title, "Bandit");
        assert!(offers(&adventure, Action::TakeAll(id)));
        let count = adventure.body(id).unwrap().spoils.len();
        for number in 0..count {
            assert!(offers(&adventure, Action::Take(id, number)));
        }
        let gold = adventure.hero.gold;
        assert!(matches!(adventure.loot(id, 0), Some(Spoil::Gold(found)) if found > 0));
        assert!(adventure.hero.gold > gold);
        assert!(!offers(&adventure, Action::Take(id, count - 1)));
        adventure.loot_all(id);
        assert!(!offers(&adventure, Action::TakeAll(id)));
        assert!(!offers(&adventure, Action::Take(id, 0)));
    }

    #[test]
    fn trophies_lie_in_the_pack_until_a_weapon_trader_buys_them() {
        let mut adventure = adventure();
        adventure.hero.trophies.insert(Trophy::WolfPelt, 3);
        let is_pelt = |row: &&Row| {
            let slot = row.slot;
            slot.is_some_and(|slot| slot.thing == Thing::Trophy(Trophy::WolfPelt))
        };
        let pack = page(&adventure);
        let pelts = pack.rows.iter().find(is_pelt).unwrap();
        assert!(pelts.can_be_selected() && pelts.action.is_none());
        assert_eq!(pelts.slot.unwrap().count, Some(3));
        let sells = |person, adventure: &Adventure| {
            let rows = shop(person, adventure).rows;
            let sale = Some(Action::SellTrophies(Trophy::WolfPelt));
            rows.iter().any(|row| row.action == sale)
        };
        let innkeeper = PersonId::ALL.into_iter().find(|person| {
            person.info().wares.is_empty() && !adventure.wares_of(*person).is_empty()
        });
        assert!(sells(PersonId::Torvald, &adventure));
        assert!(innkeeper.is_none_or(|person| !sells(person, &adventure)));
        assert!(adventure.hero.sell_trophies(Trophy::WolfPelt));
        assert!(!sells(PersonId::Torvald, &adventure));
    }

    #[test]
    fn a_smith_only_offers_what_can_be_paid() {
        let mut adventure = adventure();
        let staff = adventure.hero.equipped;
        let offers = |adventure: &Adventure| {
            let rows = forge(PersonId::Torvald, adventure).rows;
            rows.iter()
                .any(|row| row.action == Some(Action::Improve(staff)))
        };
        assert!(!offers(&adventure));
        (adventure.hero.gold, adventure.hero.ore) = (500, 1);
        assert!(offers(&adventure));
        assert!(adventure.hero.improve_weapon(staff));
        assert!(!offers(&adventure), "the next time takes more ore");
    }

    #[test]
    fn a_smith_makes_one_coat_for_whoever_brings_the_hides() {
        let mut adventure = adventure();
        let offers = |adventure: &Adventure| {
            let rows = forge(PersonId::Torvald, adventure).rows;
            rows.iter().any(|row| row.action == Some(Action::OrderCoat))
        };
        adventure.hero.gold = COAT_PRICE.0;
        assert!(!offers(&adventure));
        adventure.hero.hides = COAT_PRICE.1;
        assert!(offers(&adventure));
        assert!(adventure.hero.order_coat());
        (adventure.hero.gold, adventure.hero.hides) = COAT_PRICE;
        assert!(!offers(&adventure));
    }
}
