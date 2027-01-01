//! Every picture in the game is drawn in code at startup; there are no asset files.

mod buildings;
mod canvas;
mod creatures;
mod furniture;
mod items;
mod people;
mod scenery;

use std::collections::HashMap;

use bevy::prelude::*;
use emberfall_core::foe::FoeKind;
use emberfall_core::items::Icon;
use emberfall_core::people::PersonId;
use emberfall_core::quest::Clue;
use emberfall_core::weapon::{Element, WeaponId, WeaponKind};
use emberfall_core::world::PropKind;

pub use buildings::Finish;
pub use canvas::{Canvas, Rgb, shade};
pub use people::Look;
pub use scenery::{BOW_GRIP, DRAWN_BOW_GRIP, element_colour};

/// Poses of a walking figure: standing and two strides, seen from the front and then the back.
#[derive(Clone)]
pub struct Poses([Handle<Image>; 6]);

impl Poses {
    pub fn pose(&self, back: bool, step: usize) -> Handle<Image> {
        self.0[step + 3 * back as usize].clone()
    }

    pub fn of(look: &Look, images: &mut Assets<Image>) -> Self {
        Self(std::array::from_fn(|i| {
            images.add(people::humanoid(look, i >= 3, i % 3).into_figure())
        }))
    }

    fn of_creature(draw: fn(usize) -> Canvas, images: &mut Assets<Image>) -> Self {
        let steps: [_; 3] = std::array::from_fn(|step| images.add(draw(step).into_image()));
        Self(std::array::from_fn(|i| steps[i % 3].clone()))
    }
}

#[derive(Resource)]
pub struct Art {
    pub foes: HashMap<FoeKind, Poses>,
    pub people: HashMap<PersonId, Poses>,
    pub props: HashMap<PropKind, Handle<Image>>,
    /// Buildings in the style of a region.
    pub local_props: HashMap<(Finish, PropKind), Handle<Image>>,
    /// People without a name.
    pub residents: [Poses; 8],
    pub altar: Handle<Image>,
    pub spent_altar: Handle<Image>,
    pub target_ring: Handle<Image>,
    pub weapons: HashMap<WeaponId, Handle<Image>>,
    /// Bows with an arrow on the string.
    pub drawn_bows: HashMap<WeaponId, Handle<Image>>,
    pub chest: Handle<Image>,
    pub open_chest: Handle<Image>,
    pub arrow: Handle<Image>,
    pub rope: Handle<Image>,
    pub fire: Handle<Image>,
    pub lightning: Handle<Image>,
    pub wind: Handle<Image>,
    pub slash: Handle<Image>,
    pub burst: Handle<Image>,
    pub shadow: Handle<Image>,
    pub clues: HashMap<Clue, Handle<Image>>,
    pub items: HashMap<Icon, Handle<Image>>,
    pub health_potion: Handle<Image>,
    pub mana_potion: Handle<Image>,
}

impl FromWorld for Art {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        let images = &mut *images;
        let foes = FoeKind::ALL.map(|foe| {
            let poses = match (Look::of_foe(foe), foe) {
                (Some(look), _) => Poses::of(&look, images),
                (None, FoeKind::FrostTroll) => Poses::of_creature(creatures::troll, images),
                (None, FoeKind::Dragon) => Poses::of_creature(creatures::dragon, images),
                (None, FoeKind::Bear) => Poses::of_creature(creatures::bear, images),
                (None, FoeKind::Scorpion) => Poses::of_creature(creatures::scorpion, images),
                (None, FoeKind::Spider) => Poses::of_creature(creatures::spider, images),
                (None, _) => Poses::of_creature(creatures::wolf, images),
            };
            (foe, poses)
        });
        let people =
            PersonId::ALL.map(|person| (person, Poses::of(&Look::of_person(person), images)));
        let residents = std::array::from_fn(|i| Poses::of(&Look::of_resident(i), images));
        let props = PropKind::ALL.map(|kind| (kind, images.add(scenery::prop(kind).into_figure())));
        let local_props = Finish::ALL
            .into_iter()
            .flat_map(|finish| PropKind::ALL.map(|kind| (finish, kind)))
            .filter_map(|(finish, kind)| {
                let canvas = buildings::building(kind, Some(finish))?;
                Some(((finish, kind), images.add(canvas.into_image())))
            })
            .collect();
        let drawn_bows = WeaponId::ALL
            .into_iter()
            .filter(|weapon| weapon.stats().kind == WeaponKind::Bow)
            .map(|weapon| (weapon, images.add(scenery::drawn_bow(weapon).into_image())))
            .collect();
        let weapons =
            WeaponId::ALL.map(|weapon| (weapon, images.add(scenery::weapon(weapon).into_image())));
        let mut add = |canvas: Canvas| images.add(canvas.into_figure());
        Self {
            foes: foes.into(),
            people: people.into(),
            props: props.into(),
            weapons: weapons.into(),
            drawn_bows,
            local_props,
            residents,
            altar: add(scenery::altar(true)),
            spent_altar: add(scenery::altar(false)),
            target_ring: add(scenery::target_ring()),
            chest: add(scenery::chest(false)),
            open_chest: add(scenery::chest(true)),
            arrow: add(scenery::arrow()),
            rope: add(scenery::rope()),
            fire: add(scenery::bolt(Element::Fire)),
            lightning: add(scenery::bolt(Element::Lightning)),
            wind: add(scenery::bolt(Element::Wind)),
            slash: add(scenery::slash()),
            burst: add(scenery::burst()),
            shadow: add(scenery::shadow()),
            clues: Clue::ALL.map(|clue| (clue, add(items::clue(clue)))).into(),
            items: Icon::ALL.map(|icon| (icon, add(items::icon(icon)))).into(),
            health_potion: add(items::potion([196, 44, 52])),
            mana_potion: add(items::potion([58, 96, 214])),
        }
    }
}
