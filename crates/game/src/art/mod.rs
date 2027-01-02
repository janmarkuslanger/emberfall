//! Every picture in the game is drawn in code at startup; there are no asset files.

mod animals;
mod buildings;
mod canvas;
mod creatures;
mod facades;
mod furniture;
mod guilds;
mod items;
mod people;
mod portraits;
mod scenery;
mod skills;
mod steeds;
mod streets;

use std::collections::HashMap;

use bevy::prelude::*;
use emberfall_core::foe::FoeKind;
use emberfall_core::guild::GuildId;
use emberfall_core::items::Icon;
use emberfall_core::people::{Berth, PersonId};
use emberfall_core::quest::Clue;
use emberfall_core::remains::Trophy;
use emberfall_core::skill::SkillId;
use emberfall_core::trade::Trade;
use emberfall_core::wayfarer::Wayfarer;
use emberfall_core::weapon::{Element, WeaponId, WeaponKind};
use emberfall_core::world::PropKind;

use animals::Pigeon;
pub use canvas::{Canvas, Rgb, shade};
pub use facades::{Facades, Picture};
pub use people::Look;
pub use portraits::{Expression, HEIGHT as PORTRAIT_HEIGHT, WIDTH as PORTRAIT_WIDTH, portrait};
pub use scenery::{BOW_GRIP, DRAWN_BOW_GRIP, element_colour};
pub use steeds::{APRON, SADDLE, View};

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

    /// An animal that is always seen from the side, and that one can walk up to.
    fn in_profile(draw: impl Fn(usize) -> Canvas, images: &mut Assets<Image>) -> Self {
        let steps: [_; 3] = std::array::from_fn(|step| images.add(draw(step).into_figure()));
        Self(std::array::from_fn(|i| steps[i % 3].clone()))
    }
}

/// A saddled horse from all sides.
pub struct Tack {
    /// From the side, from the front and from behind, each standing and in two steps.
    poses: [[Handle<Image>; 3]; 3],
    pub flank: Handle<Image>,
}

impl Tack {
    fn of(number: usize, images: &mut Assets<Image>) -> Self {
        let mut add = |canvas: Canvas| images.add(canvas.into_figure());
        Self {
            poses: [View::Side, View::Front, View::Back]
                .map(|view| [0, 1, 2].map(|step| add(steeds::steed(number, view, step)))),
            flank: add(steeds::flank(number)),
        }
    }

    pub fn pose(&self, view: View, step: usize) -> Handle<Image> {
        self.poses[view as usize][step].clone()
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
    /// What looks the same everywhere. For all the rest, see `Facades`.
    pub props: HashMap<PropKind, Handle<Image>>,
    /// By whether a board points west, one east, and one straight ahead or back.
    pub signposts: HashMap<(bool, bool, bool), Handle<Image>>,
    /// A lamp by day.
    pub unlit_lamp: Handle<Image>,
    /// People without a name.
    pub residents: [Poses; 8],
    /// People on their way, two of each kind.
    pub wayfarers: HashMap<Wayfarer, [Poses; 2]>,
    /// Those who stand behind a stall, in the colours of their trade.
    pub sellers: HashMap<Trade, Poses>,
    /// Those who sell horses.
    pub groom: Poses,
    /// Hang over the heads of those who sell weapons and of those who sell potions.
    pub weapon_sign: Handle<Image>,
    pub potion_sign: Handle<Image>,
    /// What people carry through the streets.
    pub loads: [Handle<Image>; 3],
    pub cats: [Poses; 3],
    pub dogs: [Poses; 3],
    pub hens: [Poses; 2],
    /// Looking around, pecking, and two beats of the wings.
    pub pigeon: [Handle<Image>; 4],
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
    pub coins: Handle<Image>,
    pub ember_ore: Handle<Image>,
    pub hide: Handle<Image>,
    pub skills: HashMap<SkillId, Handle<Image>>,
    pub guilds: HashMap<GuildId, Handle<Image>>,
    pub apple: Handle<Image>,
    /// An apple tree after the harvest.
    pub picked_tree: Handle<Image>,
    /// A chestnut, a grey and a black one.
    pub horses: [Poses; 3],
    /// The same with a saddle, in the order of their breeds.
    pub steeds: [Tack; 3],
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
        let sellers = Trade::ALL.map(|trade| {
            let look = Look::of_seller(trade as usize, streets::colour_of(trade));
            (trade, Poses::of(&look, images))
        });
        let groom = Poses::of(&Look::of_seller(5, [52, 88, 66]), images);
        let common = PropKind::ALL.into_iter().filter(|kind| !kind.is_building());
        let props = common
            .map(|kind| (kind, images.add(scenery::prop(kind).into_figure())))
            .collect();
        let sides = (0..8).map(|i| (i & 1 > 0, i & 2 > 0, i & 4 > 0));
        let signposts = sides.map(|(west, east, ahead)| {
            let canvas = scenery::signpost(west, east, ahead);
            ((west, east, ahead), images.add(canvas.into_figure()))
        });
        let signposts = signposts.collect();
        let unlit_lamp = buildings::unlit(scenery::prop(PropKind::Lamp));
        let drawn_bows = WeaponId::ALL
            .into_iter()
            .filter(|weapon| weapon.stats().kind == WeaponKind::Bow)
            .map(|weapon| (weapon, images.add(scenery::drawn_bow(weapon).into_image())))
            .collect();
        let weapons =
            WeaponId::ALL.map(|weapon| (weapon, images.add(scenery::weapon(weapon).into_image())));
        let horses =
            creatures::HORSES.map(|coat| Poses::in_profile(|i| creatures::horse(coat, i), images));
        let steeds = std::array::from_fn(|number| Tack::of(number, images));
        let cats = animals::CATS.map(|fur| Poses::in_profile(|i| animals::cat(fur, i), images));
        let dogs = animals::DOGS.map(|fur| Poses::in_profile(|i| animals::dog(fur, i), images));
        let hens = animals::HENS.map(|hue| Poses::in_profile(|i| animals::hen(hue, i), images));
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
            props,
            unlit_lamp: add(unlit_lamp),
            weapons: weapons.into(),
            drawn_bows,
            signposts,
            residents,
            wayfarers: wayfarers.into(),
            sellers: sellers.into(),
            groom,
            weapon_sign: add(items::weapon_sign()),
            potion_sign: add(items::potion_sign()),
            loads: animals::loads().map(&mut add),
            cats,
            dogs,
            hens,
            pigeon: [
                Pigeon::Looking,
                Pigeon::Pecking,
                Pigeon::WingsUp,
                Pigeon::WingsDown,
            ]
            .map(|pose| add(animals::pigeon(pose))),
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
            coins: add(items::coins()),
            ember_ore: add(items::ember_ore()),
            hide: add(items::hide()),
            apple: add(items::apple()),
            picked_tree: add(scenery::apple_tree(false)),
            heart: add(items::heart()),
            boat: add(scenery::boat(true)),
            boat_side: add(scenery::boat(false)),
            horses,
            steeds,
            health_potion: add(items::potion([196, 44, 52])),
            mana_potion: add(items::potion([58, 96, 214])),
        }
    }
}
