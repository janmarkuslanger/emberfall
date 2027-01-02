//! Buying a horse, and having it brought from wherever it was left.

use emberfall_core::adventure::Adventure;
use emberfall_core::horse::Breed;
use emberfall_core::world::tile_centre;

use super::pages::{Action, View};

/// What the groom of a stable offers. Horses wait on the tile of the post.
pub fn page(post: (i32, i32), adventure: &Adventure) -> View {
    let gold = adventure.hero.gold;
    let own = adventure.horse().map(|(breed, ..)| breed);
    let body = match own {
        None => {
            "\"Every one of them comes with a saddle. What it thinks of you, you will find out.\""
        }
        Some(_) => "\"One rider, one horse. I take in the old one for half of what it was worth.\"",
    };
    let mut view = View::new("The Stables", body).highlight(format!("You carry {gold} gold."));
    for breed in Breed::ALL {
        let name = breed.name();
        if own == Some(breed) {
            view = view.note(format!("{name}   yours"));
            continue;
        }
        let price = adventure.price_of_horse(breed);
        let text = format!("{name}, {}   {price} gold", breed.pace());
        view = if price <= gold {
            view.row(text, Action::BuyHorse(breed, post))
        } else {
            view.note(text)
        };
        view = view.note(breed.about());
    }
    if let Some(price) = adventure.price_of_fetching(tile_centre(post)) {
        let text = format!("Have your horse brought here   {price} gold");
        view = if price <= gold {
            view.row(text, Action::FetchHorse(post))
        } else {
            view.note(text)
        };
    }
    view.row("Leave", Action::Close)
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::hero::{Class, Gender, Hero, Race};
    use emberfall_core::places::PlaceId;
    use emberfall_core::world::AreaId;

    const POST: (i32, i32) = (70, 50);

    fn customer(gold: u32) -> Adventure {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Archer);
        let mut adventure = Adventure::new(1, hero);
        adventure.area = AreaId::City(PlaceId::Saltmere);
        adventure.hero.gold = gold;
        adventure
    }

    fn actions(adventure: &Adventure) -> Vec<Action> {
        let rows = page(POST, adventure).rows;
        rows.into_iter().filter_map(|row| row.action).collect()
    }

    #[test]
    fn only_what_the_hero_can_pay_for_can_be_bought() {
        assert_eq!(actions(&customer(0)), [Action::Close]);
        let cob = Action::BuyHorse(Breed::Cob, POST);
        let adventure = customer(Breed::Cob.price());
        assert_eq!(actions(&adventure), [cob, Action::Close]);
        assert_eq!(actions(&customer(9000)).len(), Breed::ALL.len() + 1);
    }

    #[test]
    fn a_horse_that_was_left_behind_can_be_fetched() {
        let mut adventure = customer(9000);
        let fetch = Action::FetchHorse(POST);
        assert!(!actions(&adventure).contains(&fetch), "there is none");
        assert!(adventure.buy_horse(Breed::Cob, tile_centre(POST)));
        assert!(!actions(&adventure).contains(&fetch), "it is here");
        adventure.area = AreaId::City(PlaceId::Ironmoor);
        assert!(actions(&adventure).contains(&fetch));
        let is_own = |action: &Action| matches!(action, Action::BuyHorse(Breed::Cob, _));
        assert!(!actions(&adventure).iter().any(is_own));
    }
}
