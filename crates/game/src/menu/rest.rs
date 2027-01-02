//! Going to bed, and standing beside those who have.

use emberfall_core::adventure::Adventure;
use emberfall_core::daytime::{Bedding, clock_face};
use emberfall_core::people::PersonId;

use super::pages::{Action, View};
use super::skills;

/// When the hero can ask to be woken.
const WAKING: [(&str, u32); 4] = [("morning", 6), ("noon", 12), ("evening", 18), ("night", 22)];

pub fn rest(bedding: Bedding, adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let price = bedding.price(hero);
    let place = match bedding {
        Bedding::Inn => "A narrow room above the taproom. The sheets are clean, or nearly.",
        Bedding::Bed => "Nobody seems to sleep here. The straw is fresh.",
        Bedding::Hay => "It is warm, it pricks, and something in it is smaller than you.",
        Bedding::Fire => "The ground is hard, and you will wake with one side cold.",
    };
    let hour = clock_face(adventure.hour());
    let body = format!("{place}\nIt is {hour}. A long sleep heals better than a short one.");
    let mut view = View::new("Rest", body);
    if price > 0 {
        view = view.highlight(format!("{price} gold, and you have {}", hero.gold));
    }
    let mut waking = WAKING;
    waking.sort_by(|a, b| {
        let wait = |hour| adventure.hours_until(hour);
        wait(a.1).total_cmp(&wait(b.1))
    });
    for (name, hour) in waking {
        let hours = adventure.hours_until(hour).ceil();
        let plural = if hours == 1.0 { "" } else { "s" };
        let text = format!("Until {name}, {hour}:00   ({hours:.0} hour{plural})");
        view = if price <= hero.gold {
            view.row(text, Action::Rest(bedding, hour))
        } else {
            view.note(text)
        };
    }
    view.row("Stay awake", Action::Close)
}

/// Nobody who is asleep answers, and not everybody who stands beside them is honest.
pub fn asleep(person: PersonId, adventure: &Adventure) -> View {
    let info = person.info();
    let until = person.sleep().map_or(0, |(_, until)| until);
    let body = format!("{} is asleep.\nThey will be up at {until}:00.", info.name);
    let view = View::new(info.name, body);
    skills::pocket(view, person, adventure).row("Let them sleep", Action::Close)
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::daytime::HOUR;
    use emberfall_core::hero::{Class, Gender, Hero, Race};
    use emberfall_core::skill::SkillId;

    fn adventure(hour: f32) -> Adventure {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Mage);
        let mut adventure = Adventure::new(1, hero);
        adventure.clock = hour * HOUR;
        adventure
    }

    fn actions(view: &View) -> Vec<Action> {
        view.rows
            .iter()
            .filter_map(|row| row.action.clone())
            .collect()
    }

    #[test]
    fn the_next_hour_to_wake_up_comes_first() {
        let view = rest(Bedding::Hay, &adventure(20.0));
        assert_eq!(actions(&view)[0], Action::Rest(Bedding::Hay, 22));
        assert_eq!(actions(&view)[1], Action::Rest(Bedding::Hay, 6));
    }

    #[test]
    fn a_bed_at_an_inn_is_for_those_who_can_pay() {
        let mut adventure = adventure(20.0);
        adventure.hero.gold = 0;
        assert_eq!(actions(&rest(Bedding::Inn, &adventure)), [Action::Close]);
        assert_eq!(actions(&rest(Bedding::Fire, &adventure)).len(), 5);
    }

    #[test]
    fn a_sleeper_cannot_be_talked_to_but_robbed() {
        let mut adventure = adventure(2.0);
        let only = [Action::Close];
        assert_eq!(actions(&asleep(PersonId::Maren, &adventure)), only);
        adventure.hero.skills.insert(SkillId::Theft, 1);
        let all = actions(&asleep(PersonId::Maren, &adventure));
        assert_eq!(all[0], Action::Steal(PersonId::Maren));
    }
}
