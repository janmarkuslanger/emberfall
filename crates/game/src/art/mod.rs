//! Every picture in the game is drawn in code at startup; there are no asset files.

mod buildings;
mod canvas;
mod creatures;
mod furniture;
mod guilds;
mod items;
mod people;
mod portraits;
mod scenery;
mod skills;

use std::collections::HashMap;

use bevy::prelude::*;
use emberfall_core::foe::FoeKind;
use emberfall_core::guild::GuildId;
use emberfall_core::items::Icon;
use emberfall_core::people::{Berth, PersonId};
use emberfall_core::quest::Clue;
use emberfall_core::remains::Trophy;
use emberfall_core::skill::SkillId;
use emberfall_core::wayfarer::Wayfarer;
use emberfall_core::weapon::{Element, WeaponId, WeaponKind};
use emberfall_core::world::PropKind;

pub use buildings::Finish;
pub use canvas::{Canvas, Rgb, shade};
pub use people::Look;
pub use portraits::{Expression, HEIGHT as PORTRAIT_HEIGHT, WIDTH as PORTRAIT_WIDTH, portrait};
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

    fn of_creature(draw: Creature, images: &mut Assets<Image>) -> Self {
        let steps: [_; 3] = std::array::from_fn(|step| images.add(draw(step).into_image()));
        Self(std::array::from_fn(|i| steps[i % 3].clone()))
    }
}

/// Draws a creature at a step of its walk.
type Creature = fn(usize) -> Canvas;

/// How foes are drawn that do not look like people.
fn creature(foe: FoeKind) -> Creature {
    match foe {
        FoeKind::FrostTroll => creatures::troll,
        FoeKind::Dragon => creatures::dragon,
        FoeKind::Bear => creatures::bear,
        FoeKind::Scorpion => creatures::scorpion,
        FoeKind::Spider => creatures::spider,
        _ => creatures::wolf,
    }
}

/// What a foe leaves on the ground around it.
pub fn blood_of(foe: FoeKind) -> Rgb {
    match foe {
        FoeKind::Spider | FoeKind::Scorpion => [72, 92, 44],
        FoeKind::FrostTroll => [70, 92, 128],
        // Dust, ashes and water.
        FoeKind::Wight | FoeKind::BarrowKing => [78, 76, 82],
        FoeKind::EmberFiend | FoeKind::CinderLord => [48, 40, 42],
        FoeKind::Drowned => [44, 62, 66],
        _ => [96, 24, 26],
    }
}

/// What is left of a foe.
fn fallen(foe: FoeKind) -> Canvas {
    match Look::of_foe(foe) {
        Some(look) => people::humanoid(&look, false, 0).lying_down(blood_of(foe)),
        None => creature(foe)(0).on_its_back(blood_of(foe)),
    }
}

/// Somebody lying unconscious: a person, or a guard without a name. There are few of them, so they
/// are only drawn when they are needed.
pub fn knocked_out(person: Option<PersonId>) -> Image {
    let look = person.map(Look::of_person);
    let look = look.or_else(|| Look::of_foe(FoeKind::Guard));
    look.map_or_else(Image::default, |look| {
        people::knocked_out(&look).into_figure()
    })
}

/// Somebody without a name who lies by the way.
pub fn lying_by_the_way(number: usize) -> Image {
    people::knocked_out(&Look::of_wayfarer(Wayfarer::Traveller, number % 2 == 1)).into_figure()
}

#[derive(Resource)]
pub struct Art {
    pub foes: HashMap<FoeKind, Poses>,
    /// What is left of them.
    pub fallen: HashMap<FoeKind, Handle<Image>>,
    pub people: HashMap<PersonId, Poses>,
    pub props: HashMap<PropKind, Handle<Image>>,
    /// Buildings in the style of a region.
    pub local_props: HashMap<(Finish, PropKind), Handle<Image>>,
    /// Guild halls with their emblems, in the style of a region.
    pub halls: HashMap<(GuildId, Option<Finish>), Handle<Image>>,
    /// Buildings and lamps without light in them, by the picture that has it.
    pub unlit: HashMap<AssetId<Image>, Handle<Image>>,
    /// People without a name.
    pub residents: [Poses; 8],
    /// People on their way, two of each kind.
    pub wayfarers: HashMap<Wayfarer, [Poses; 2]>,
    /// Everybody who sleeps, the way they do it.
    pub sleepers: HashMap<PersonId, Handle<Image>>,
    pub sleeping_residents: [Handle<Image>; 8],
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
    pub trophies: HashMap<Trophy, Handle<Image>>,
    pub skills: HashMap<SkillId, Handle<Image>>,
    pub guilds: HashMap<GuildId, Handle<Image>>,
    pub apple: Handle<Image>,
    /// An apple tree after the harvest.
    pub picked_tree: Handle<Image>,
    /// A chestnut, a grey and a black one.
    pub horses: [Poses; 3],
    pub heart: Handle<Image>,
    pub boat: Handle<Image>,
    /// Its near side alone, to be drawn in front of whoever sits in it.
    pub boat_side: Handle<Image>,
    pub health_potion: Handle<Image>,
    pub mana_potion: Handle<Image>,
}

impl FromWorld for Art {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        let images = &mut *images;
        let foes = FoeKind::ALL.map(|foe| {
            let poses = match Look::of_foe(foe) {
                Some(look) => Poses::of(&look, images),
                None => Poses::of_creature(creature(foe), images),
            };
            (foe, poses)
        });
        let people =
            PersonId::ALL.map(|person| (person, Poses::of(&Look::of_person(person), images)));
        let residents = std::array::from_fn(|i| Poses::of(&Look::of_resident(i), images));
        let wayfarers = Wayfarer::ALL.map(|who| {
            let both = [false, true].map(|second| Look::of_wayfarer(who, second));
            (who, both.map(|look| Poses::of(&look, images)))
        });
        let sleepers = PersonId::ALL.into_iter().filter_map(|person| {
            let look = Look::of_person(person);
            let canvas = match person.berth()? {
                Berth::Bed(..) => people::in_bed(&look),
                Berth::Floor(..) | Berth::Rough => people::bedded_down(&look),
            };
            Some((person, images.add(canvas.into_figure())))
        });
        let sleepers = sleepers.collect();
        let sleeping_residents =
            std::array::from_fn(|i| images.add(people::in_bed(&Look::of_resident(i)).into_image()));
        let mut unlit = HashMap::new();
        let props = PropKind::ALL.map(|kind| {
            let canvas = scenery::prop(kind);
            let dark = (kind.is_building() || kind == PropKind::Lamp).then(|| canvas.clone());
            let image = images.add(canvas.into_figure());
            unlit.extend(dark.map(|canvas| {
                let dark = images.add(buildings::unlit(canvas).into_image());
                (image.id(), dark)
            }));
            (kind, image)
        });
        let local_props = Finish::ALL
            .into_iter()
            .flat_map(|finish| PropKind::ALL.map(|kind| (finish, kind)))
            .filter_map(|(finish, kind)| {
                let canvas = buildings::building(kind, Some(finish))?;
                let dark = images.add(buildings::unlit(canvas.clone()).into_image());
                let image = images.add(canvas.into_image());
                unlit.insert(image.id(), dark);
                Some(((finish, kind), image))
            })
            .collect();
        let finishes = Finish::ALL.into_iter().map(Some).chain([None]);
        let halls = finishes
            .flat_map(|finish| GuildId::ALL.map(|guild| (guild, finish)))
            .filter_map(|(guild, finish)| {
                let canvas = guilds::hall(guild, finish)?;
                let dark = images.add(buildings::unlit(canvas.clone()).into_image());
                let image = images.add(canvas.into_image());
                unlit.insert(image.id(), dark);
                Some(((guild, finish), image))
            })
            .collect();
        let drawn_bows = WeaponId::ALL
            .into_iter()
            .filter(|weapon| weapon.stats().kind == WeaponKind::Bow)
            .map(|weapon| (weapon, images.add(scenery::drawn_bow(weapon).into_image())))
            .collect();
        let weapons =
            WeaponId::ALL.map(|weapon| (weapon, images.add(scenery::weapon(weapon).into_image())));
        let horses = creatures::HORSES.map(|coat| {
            let steps: [_; 3] =
                std::array::from_fn(|step| images.add(creatures::horse(coat, step).into_figure()));
            Poses(std::array::from_fn(|i| steps[i % 3].clone()))
        });
        let mut add = |canvas: Canvas| images.add(canvas.into_figure());
        Self {
            foes: foes.into(),
            fallen: FoeKind::ALL.map(|foe| (foe, add(fallen(foe)))).into(),
            trophies: Trophy::ALL
                .map(|trophy| (trophy, add(items::trophy(trophy))))
                .into(),
            skills: SkillId::ALL
                .map(|skill| (skill, add(skills::sign(skill))))
                .into(),
            guilds: GuildId::ALL
                .map(|guild| (guild, add(guilds::emblem(guild))))
                .into(),
            people: people.into(),
            props: props.into(),
            weapons: weapons.into(),
            drawn_bows,
            local_props,
            halls,
            unlit,
            residents,
            wayfarers: wayfarers.into(),
            sleepers,
            sleeping_residents,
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
            apple: add(items::apple()),
            picked_tree: add(scenery::apple_tree(false)),
            heart: add(items::heart()),
            boat: add(scenery::boat(true)),
            boat_side: add(scenery::boat(false)),
            horses,
            health_potion: add(items::potion([196, 44, 52])),
            mana_potion: add(items::potion([58, 96, 214])),
        }
    }
}
