//! Who and what one comes across on the way.

use emberfall_core::adventure::{Adventure, Ware};
use emberfall_core::wayfarer::{Wayfarer, demand};
use emberfall_core::world::Region;

use super::pages::{Action, View};

/// Robbers have surrounded the hero, and the one in front has something to say.
pub fn robbers(region: Region, adventure: &Adventure) -> View {
    let (toll, gold) = (adventure.toll(), adventure.hero.gold);
    let wish = if toll == 0 {
        "Then they see your purse.".into()
    } else {
        format!("They want {toll} gold. You have {gold}.")
    };
    let pay = if toll == 0 {
        "Turn your empty purse inside out".into()
    } else {
        format!("Pay {toll} gold")
    };
    View::new("Robbers", format!("\"{}\"\n{wish}", demand(region)))
        .row(pay, Action::PayRobbers)
        .row(
            format!(
                "Refuse  [They let you go, {:.0} %]",
                adventure.composure() * 100.0
            ),
            Action::RefuseRobbers,
        )
        .row(
            "Draw your weapon  [They are not ready yet]",
            Action::FightRobbers,
        )
}

/// Somebody who carries a shop on the back, and something to say with it.
pub fn pedlar(region: Region, pick: usize, adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let line = Wayfarer::Pedlar.talk(region, adventure.daytime(), pick);
    let view = View {
        is_prose: true,
        ..View::new(
            "Pedlar",
            format!("\"{line}\"\nYou carry {} gold.", hero.gold),
        )
    };
    let wares = [
        (Ware::HealthPotion, "Health potion", hero.health_potions),
        (Ware::ManaPotion, "Mana potion", hero.mana_potions),
    ];
    let mut view = wares
        .into_iter()
        .fold(view, |view, (ware, name, count)| {
            let price = adventure.price_of(ware);
            let text = format!("{name} (you have {count})   {price} gold");
            let view = if price <= hero.gold {
                view.row(text, Action::Buy(ware))
            } else {
                view.note(text)
            };
            view.showing(ware)
        })
        .row("Go on", Action::Close);
    // Not at something that is too expensive.
    view.start = view.rows.iter().position(|row| row.action.is_some());
    view
}

/// Somebody who lies by the way and really cannot get up.
pub fn wounded(adventure: &Adventure) -> View {
    let potions = adventure.hero.health_potions;
    let view = View::new(
        "Somebody by the Wayside",
        "\"It looks worse than it is. No. It is the other way round.\"",
    );
    let help = format!("Give them a health potion (you have {potions})");
    let view = if potions > 0 {
        view.row(help, Action::Tend)
    } else {
        view.note(help)
    };
    view.row("Go on", Action::Close)
}
