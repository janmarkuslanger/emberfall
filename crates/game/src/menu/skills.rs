//! What the hero has learned, and who can teach them more.

use emberfall_core::adventure::{Adventure, Spoil};
use emberfall_core::people::PersonId;
use emberfall_core::skill::SkillId;
use emberfall_core::theft::Pocket;

use super::pages::{Action, Page, Picture, Slotted, Thing, View};
use crate::remains::describe;

pub fn page(adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let body = format!(
        "Skill points: {}\nEvery level grants one. Teachers take one for a new skill.\nWhat you can deepen has a golden frame.",
        hero.skill_points
    );
    let (known, unknown): (Vec<_>, Vec<_>) = SkillId::ALL
        .into_iter()
        .filter(|skill| skill.suits(hero.class))
        .partition(|skill| hero.knows(*skill));
    let mut view = View::new("Skills", body);
    for skill in known {
        let rank = hero.rank(skill);
        let text = format!("{}: {}", title(skill, rank), effect(skill, rank));
        let slot = Slotted {
            thing: Thing::Skill(skill),
            count: (skill.max_rank() > 1).then_some(rank),
            is_marked: can_be_deepened(skill, adventure),
            is_faint: false,
        };
        view = view.slot(text, slot, Some(Action::Open(Page::Skill(skill))));
    }
    // Where a skill is taught is left for the hero to find out on their travels.
    for skill in unknown {
        let slot = Slotted {
            thing: Thing::Skill(skill),
            count: None,
            is_marked: false,
            is_faint: true,
        };
        let text = format!("{}: not yet learned", skill.info().name);
        view = view.slot(text, slot, None);
    }
    view.row("Close", Action::Close)
}

/// What a skill does now and what it would do with more points.
pub fn skill(skill: SkillId, adventure: &Adventure) -> View {
    let rank = adventure.hero.rank(skill);
    let points = format!("Skill points: {}", adventure.hero.skill_points);
    let mut view = View::new(title(skill, rank), points);
    view.picture = Some(Picture::Skill(skill));
    for at in 1..=skill.max_rank() {
        let text = effect(skill, at);
        view = if at == rank {
            view.highlight(text)
        } else if at == rank + 1 && can_be_deepened(skill, adventure) {
            view.row(format!("Deepen: {text}"), Action::Deepen(skill))
        } else {
            view.note(text)
        };
    }
    view.row("Back", Action::Open(Page::Skills))
}

fn title(skill: SkillId, rank: u32) -> String {
    let name = skill.info().name;
    if skill.max_rank() > 1 {
        format!("{name} {rank}/{}", skill.max_rank())
    } else {
        name.into()
    }
}

fn can_be_deepened(skill: SkillId, adventure: &Adventure) -> bool {
    let hero = &adventure.hero;
    hero.knows(skill) && hero.rank(skill) < skill.max_rank() && hero.skill_points > 0
}

fn effect(skill: SkillId, rank: u32) -> &'static str {
    let ranks = skill.info().ranks;
    ranks.get(rank as usize - 1).copied().unwrap_or_default()
}

/// What a teacher offers in a conversation.
pub fn lesson(view: View, teacher: PersonId, adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let Some(skill) =
        SkillId::taught_by(teacher).filter(|skill| skill.suits(hero.class) && !hero.knows(*skill))
    else {
        return view;
    };
    let info = skill.info();
    let text = format!(
        "\"What can you teach me?\"  [Skill: {}, 1 skill point, {} gold]",
        info.name, info.price
    );
    if hero.skill_points > 0 && hero.gold >= info.price {
        view.row(text, Action::Learn(teacher))
    } else {
        view.note(text).note(format!("{}.", effect(skill, 1)))
    }
}

/// The chance to steal from whoever the hero is talking to.
pub fn pocket(view: View, person: PersonId, adventure: &Adventure) -> View {
    match adventure.pocket_of(person) {
        None => view,
        Some(Pocket::Open(chance)) => view.row(
            format!("Reach into their pocket  [Steal, {:.0} %]", chance * 100.0),
            Action::Steal(person),
        ),
        Some(Pocket::Guarded) => view.note("They keep a hand on their purse until tomorrow."),
        Some(Pocket::Empty) => view.note("You have emptied these pockets already."),
    }
}

pub fn learned(teacher: PersonId, skill: SkillId) -> Page {
    let info = skill.info();
    let text = format!(
        "{}: \"{}\"\n\nYou have learned {}.\n{}.",
        teacher.info().name,
        info.lesson,
        info.name,
        effect(skill, 1)
    );
    Page::Notice(text, Some(Box::new(Page::Talk(teacher))))
}

/// Where the hero stands again after looking at something else.
fn beside(person: PersonId, adventure: &Adventure) -> Page {
    if adventure.is_asleep(person) {
        Page::Asleep(person)
    } else {
        Page::Talk(person)
    }
}

pub fn stolen(person: PersonId, spoils: Option<&[Spoil]>, adventure: &Adventure) -> Page {
    let text = match spoils {
        None if adventure.is_asleep(person) => {
            "They turn over in their sleep, right onto the purse. You stand there and count to a \
                 hundred before you breathe again."
                .into()
        }
        None => {
            let caught = "Your fingers touch the purse, and a hand closes over it.";
            match person.info().home.court() {
                Some(city) => format!(
                    "{caught} \"Thief! Somebody call the watch!\"\n\nYour bounty in {} is {} gold \
                     now.",
                    city.info().name,
                    adventure.bounty_in(city)
                ),
                None => format!("{caught} Nobody is here to call for, so you get a long look."),
            }
        }
        Some(spoils) => {
            let things: Vec<_> = spoils.iter().map(|spoil| describe(*spoil)).collect();
            format!(
                "Nobody has noticed a thing.\n\nYou have {}.",
                things.join(" and ")
            )
        }
    };
    Page::Notice(text, Some(Box::new(beside(person, adventure))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::hero::{Class, Gender, Hero, Race};

    fn adventure() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Archer);
        Adventure::new(1, hero)
    }

    fn offers(view: &View, action: &Action) -> bool {
        let mut rows = view.rows.iter();
        rows.any(|row| row.action.as_ref() == Some(action))
    }

    #[test]
    fn a_teacher_offers_a_skill_once_and_it_can_be_deepened_on_the_page() {
        let mut adventure = adventure();
        let (teacher, skill) = (PersonId::Kaveh, SkillId::Haggling);
        let talk = |adventure: &Adventure| super::super::dialogue::talk(teacher, adventure);
        let learn = Action::Learn(teacher);
        assert!(!offers(&talk(&adventure), &learn));
        (adventure.hero.gold, adventure.hero.skill_points) = (500, 2);
        assert!(offers(&talk(&adventure), &learn));
        assert!(!offers(
            &super::skill(skill, &adventure),
            &Action::Deepen(skill)
        ));
        adventure.learn(teacher);
        assert!(!offers(&talk(&adventure), &learn));
        assert!(offers(
            &super::skill(skill, &adventure),
            &Action::Deepen(skill)
        ));
        adventure.hero.deepen(skill);
        assert!(
            !offers(&super::skill(skill, &adventure), &Action::Deepen(skill)),
            "no points"
        );
    }

    #[test]
    fn the_page_does_not_tell_where_unknown_skills_are_taught() {
        let adventure = adventure();
        let view = page(&adventure);
        let pages = SkillId::ALL.map(|skill| super::skill(skill, &adventure));
        let text: Vec<String> = std::iter::once(view)
            .chain(pages)
            .flat_map(|view| {
                let rows = view.rows.into_iter().map(|row| row.text);
                [view.title, view.body].into_iter().chain(rows)
            })
            .collect();
        for skill in SkillId::ALL {
            for teacher in skill.info().teachers {
                let (name, home) = (teacher.info().name, teacher.info().home.info().name);
                assert!(
                    text.iter()
                        .all(|line| !line.contains(name) && !line.contains(home)),
                    "{name} of {home} is spoiled"
                );
            }
        }
    }

    #[test]
    fn stealing_is_only_offered_to_thieves() {
        let mut adventure = adventure();
        let person = PersonId::Osgood;
        let talk = |adventure: &Adventure| super::super::dialogue::talk(person, adventure);
        assert!(!offers(&talk(&adventure), &Action::Steal(person)));
        adventure.hero.skills.insert(SkillId::Theft, 1);
        let view = talk(&adventure);
        assert!(offers(&view, &Action::Steal(person)));
    }
}
