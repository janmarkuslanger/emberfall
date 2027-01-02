//! What the hero has learned, and who can teach them more.

use emberfall_core::adventure::{Adventure, Spoil};
use emberfall_core::people::PersonId;
use emberfall_core::skill::SkillId;
use emberfall_core::theft::Pocket;

use super::pages::{Action, Page, View};
use crate::remains::describe;

pub fn page(adventure: &Adventure) -> View {
    let hero = &adventure.hero;
    let body = format!(
        "Skill points: {}\nEvery level grants one. Teachers all over the world take one for a new skill.",
        hero.skill_points
    );
    let (known, unknown): (Vec<_>, Vec<_>) = SkillId::ALL
        .into_iter()
        .filter(|skill| skill.suits(hero.class))
        .partition(|skill| hero.knows(*skill));
    let mut view = View::new("Skills", body);
    view.is_prose = true;
    for skill in known {
        let (info, rank) = (skill.info(), hero.rank(skill));
        let rank_of = if skill.max_rank() > 1 {
            format!(" {rank}/{}", skill.max_rank())
        } else {
            String::new()
        };
        view = view.highlight(format!("{}{rank_of}: {}", info.name, effect(skill, rank)));
        if rank < skill.max_rank() {
            let next = format!("   Deepen: {}", effect(skill, rank + 1));
            view = if hero.skill_points > 0 {
                view.row(next, Action::Deepen(skill))
            } else {
                view.note(next)
            };
        }
    }
    // Where a skill is taught is left for the hero to find out on their travels.
    for skill in unknown {
        view = view.note(format!("{}: not yet learned", skill.info().name));
    }
    view.row("Close", Action::Close)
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
            "Your fingers touch the purse, and a hand closes over it. You scratch your arm and \
                 talk about the weather."
                .into()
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
        assert!(!offers(&page(&adventure), &Action::Deepen(skill)));
        adventure.learn(teacher);
        assert!(!offers(&talk(&adventure), &learn));
        assert!(offers(&page(&adventure), &Action::Deepen(skill)));
        adventure.hero.deepen(skill);
        assert!(
            !offers(&page(&adventure), &Action::Deepen(skill)),
            "no points"
        );
    }

    #[test]
    fn the_page_does_not_tell_where_unknown_skills_are_taught() {
        let adventure = adventure();
        let view = page(&adventure);
        let text: Vec<String> = std::iter::once(view.body.clone())
            .chain(view.rows.iter().map(|row| row.text.clone()))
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
