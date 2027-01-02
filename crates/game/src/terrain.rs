//! Streams the ground and its scenery in around the hero.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::daytime::{Bedding, is_between, sunlight};
use emberfall_core::noise::hash_unit;
use emberfall_core::world::{
    CHUNK, Ground, HEARTH, HEIGHT, Prop, PropKind, Signpost, TILE, WIDTH, tile_at,
};

use crate::actor::standing_at;
use crate::art::{Art, Canvas, Facades, Picture, Rgb, shade};
use crate::folk::Interactable;
use crate::light::{LIGHTS_OUT, Light};
use crate::routines::is_free_bed;
use crate::{Country, Land, Play, Scene, Session};

/// Chunks kept around the hero in every direction.
const VIEW: i32 = 2;
const PIXELS: i32 = TILE as i32;

#[derive(Resource, Default)]
struct LoadedChunks(HashMap<(i32, i32), Entity>);

/// Frost blooms and apples already gathered; they regrow when a save is loaded.
#[derive(Resource, Default)]
pub struct Picked(pub HashSet<(i32, i32)>);

/// The world drawn from above, one pixel per tile.
#[derive(Resource)]
pub struct Chart(pub Handle<Image>);

pub fn plugin(app: &mut App) {
    app.init_resource::<LoadedChunks>()
        .init_resource::<Picked>()
        .init_resource::<Facades>()
        .add_systems(OnEnter(Scene::World), (unroll, stream_chunks).chain())
        .add_systems(
            Update,
            (stream_chunks, (tend_lights, tend_stalls))
                .chain()
                .in_set(Play::Present),
        );
}

fn unroll(
    mut commands: Commands,
    country: Res<Country>,
    mut images: ResMut<Assets<Image>>,
    mut loaded: ResMut<LoadedChunks>,
) {
    // The chunk entities themselves were despawned with the previous scene.
    loaded.0.clear();
    // The map only has to be drawn again in another world.
    if !country.is_changed() {
        return;
    }
    let mut chart = Canvas::new(WIDTH, HEIGHT);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            chart.set(
                x,
                HEIGHT - 1 - y,
                shade(base_colour(country.ground(x, y)), 1.25),
            );
        }
    }
    commands.insert_resource(Chart(images.add(chart.into_image())));
}

fn stream_chunks(
    mut commands: Commands,
    session: Res<Session>,
    land: Res<Land>,
    art: Res<Art>,
    picked: Res<Picked>,
    mut facades: ResMut<Facades>,
    mut images: ResMut<Assets<Image>>,
    mut loaded: ResMut<LoadedChunks>,
) {
    let (x, y) = tile_at(session.position.0, session.position.1);
    let centre = (x.div_euclid(CHUNK), y.div_euclid(CHUNK));
    // One chunk of slack keeps a hero on a border from reloading chunks back and forth.
    loaded.0.retain(|chunk, entity| {
        let keep = (chunk.0 - centre.0).abs().max((chunk.1 - centre.1).abs()) <= VIEW + 1;
        if !keep {
            commands.entity(*entity).despawn();
        }
        keep
    });
    for cy in centre.1 - VIEW..=centre.1 + VIEW {
        for cx in centre.0 - VIEW..=centre.0 + VIEW {
            loaded.0.entry((cx, cy)).or_insert_with(|| {
                let chunk = (cx, cy);
                let ground = images.add(paint_chunk(&land, chunk).into_image());
                let mut local = |prop: &Prop| facades.of(&land, prop, &mut images);
                spawn_chunk(
                    &mut commands,
                    &land,
                    &art,
                    &mut local,
                    &picked,
                    chunk,
                    ground,
                )
            });
        }
    }
}

fn spawn_chunk(
    commands: &mut Commands,
    land: &Land,
    art: &Art,
    local: &mut dyn FnMut(&Prop) -> Option<Picture>,
    picked: &Picked,
    chunk: (i32, i32),
    ground: Handle<Image>,
) -> Entity {
    let side = CHUNK as f32 * TILE;
    commands
        .spawn((
            DespawnOnExit(Scene::World),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                Sprite::from_image(ground),
                Anchor::BOTTOM_LEFT,
                Transform::from_xyz(chunk.0 as f32 * side, chunk.1 as f32 * side, 0.0),
            ));
            for prop in land.props_in_chunk(chunk) {
                if prop.kind == PropKind::FrostBloom && picked.0.contains(&prop.tile) {
                    continue;
                }
                let is_bare = prop.kind == PropKind::AppleTree && picked.0.contains(&prop.tile);
                let common = || art.props[&prop.kind].clone();
                let (image, at_rest) = match local(prop) {
                    Some(picture) => (picture.image, picture.at_rest),
                    None if is_bare => (art.picked_tree.clone(), None),
                    None if prop.kind == PropKind::Lamp => (common(), Some(art.unlit_lamp.clone())),
                    None => match land.signpost(prop.tile) {
                        Some(signpost) => (signpost_image(art, signpost), None),
                        None => (common(), None),
                    },
                };
                let mut entity = parent.spawn((
                    Sprite::from_image(image.clone()),
                    Anchor::BOTTOM_CENTER,
                    prop_transform(prop),
                ));
                let stall = land
                    .stalls()
                    .iter()
                    .position(|stall| stall.tile == prop.tile);
                match (at_rest, stall) {
                    (Some(shut), Some(number)) => {
                        entity.insert(Counter {
                            open: image,
                            shut,
                            stall: number,
                        });
                    }
                    (Some(unlit), None) => {
                        entity.insert(Windows {
                            lit: image,
                            unlit,
                            sleeps: sleeps_by_night(prop.kind),
                            early: hash_unit(1, prop.tile.0, prop.tile.1) * 0.8,
                        });
                    }
                    (None, _) => {}
                }
                if let Some(light) = prop_light(prop.kind) {
                    entity.insert(light);
                }
                if prop.kind == PropKind::FrostBloom {
                    entity.insert(Interactable::FrostBloom(prop.tile));
                }
                if prop.kind == PropKind::AppleTree && !is_bare {
                    entity.insert(Interactable::AppleTree(prop.tile));
                }
                if prop.kind == PropKind::Signpost {
                    entity.insert(Interactable::Signpost(prop.tile));
                }
                if let Some(number) = land.nook_at(prop) {
                    entity.insert(Interactable::Nook(number));
                }
                if let Some(bedding) = bedding(land, prop) {
                    entity.insert(Interactable::Rest(bedding));
                }
            }
        })
        .id()
}

/// A post with boards that point to where its places lie.
fn signpost_image(art: &Art, signpost: &Signpost) -> Handle<Image> {
    let points = |east| {
        let mut boards = signpost.boards.iter();
        boards.any(|board| board.heading.east() == east)
    };
    art.signposts[&(points(-1), points(1), points(0))].clone()
}

/// Lights behind the windows of a building, or in a lamp.
#[derive(Component)]
struct Windows {
    lit: Handle<Image>,
    unlit: Handle<Image>,
    /// Whether they go out when people go to bed.
    sleeps: bool,
    /// By how many hours this one is ahead of the others.
    early: f32,
}

/// The pictures of a stall with goods on it and of the same one covered up.
#[derive(Component)]
struct Counter {
    open: Handle<Image>,
    shut: Handle<Image>,
    /// Its number in the city.
    stall: usize,
}

/// Goods are put away when the seller goes home.
fn tend_stalls(
    session: Res<Session>,
    land: Res<Land>,
    mut counters: Query<(&Counter, &mut Sprite)>,
) {
    for (counter, mut sprite) in &mut counters {
        let stall = land.stalls().get(counter.stall);
        let is_open = stall.is_some_and(|stall| stall.is_open(counter.stall, session.hour()));
        let image = if is_open {
            &counter.open
        } else {
            &counter.shut
        };
        if sprite.image != *image {
            sprite.image = image.clone();
        }
    }
}

/// Where people live or work who sleep by night.
fn sleeps_by_night(kind: PropKind) -> bool {
    kind.is_home() || matches!(kind, PropKind::Shop | PropKind::Smithy)
}

/// Lights are lit at dusk, one after the other.
fn tend_lights(session: Res<Session>, mut windows: Query<(&Windows, &mut Sprite)>) {
    for (windows, mut sprite) in &mut windows {
        let hour = session.hour() + windows.early;
        let is_dark = sunlight(hour % 24.0) < 0.9;
        let image = if is_dark && !(windows.sleeps && is_between(hour % 24.0, LIGHTS_OUT)) {
            &windows.lit
        } else {
            &windows.unlit
        };
        if sprite.image != *image {
            sprite.image = image.clone();
        }
    }
}

fn prop_transform(prop: &Prop) -> Transform {
    let (width, _) = prop.kind.footprint();
    let x = (prop.tile.0 as f32 + width as f32 / 2.0) * TILE;
    let y = prop.tile.1 as f32 * TILE;
    if prop.kind.is_flat() {
        Transform::from_xyz(x, y, 1.0)
    } else {
        standing_at(x, y + 1.0)
    }
}

/// Whether the hero can sleep on something, or next to it.
fn bedding(land: &Land, prop: &Prop) -> Option<Bedding> {
    match prop.kind {
        PropKind::Campfire => Some(Bedding::Fire),
        PropKind::Haystack => Some(Bedding::Hay),
        PropKind::Bed => is_free_bed(land, prop.tile).then_some(Bedding::Bed),
        _ => None,
    }
}

fn prop_light(kind: PropKind) -> Option<Light> {
    const WARM: Rgb = [255, 176, 92];
    Some(match kind {
        PropKind::Campfire => Light::flickering(100.0, WARM),
        PropKind::Lamp => Light::steady(92.0, [255, 206, 130]),
        PropKind::Barn | PropKind::Warehouse => return None,
        home if sleeps_by_night(home) => Light::window(58.0, WARM),
        building if building.is_building() => Light::steady(58.0, WARM),
        PropKind::Brazier => Light::flickering(84.0, WARM),
        PropKind::Nook => Light::steady(26.0, [255, 206, 130]),
        PropKind::Hearth => Light::flickering(120.0, WARM),
        PropKind::Forge => Light::flickering(100.0, [255, 130, 60]),
        PropKind::Candles => Light::flickering(64.0, [255, 206, 130]),
        PropKind::StandingStone => Light::steady(70.0, [110, 210, 240]),
        PropKind::GlowShroom => Light::steady(34.0, [90, 220, 200]),
        PropKind::FrostBloom => Light::steady(26.0, [150, 210, 255]),
        PropKind::Vent => Light::flickering(44.0, [255, 110, 40]),
        _ => return None,
    })
}

fn base_colour(ground: Ground) -> Rgb {
    match ground {
        Ground::Water => [26, 44, 62],
        Ground::Sand => [106, 98, 80],
        Ground::Grass => [70, 78, 50],
        Ground::Forest => [46, 62, 46],
        Ground::Gloom => [36, 46, 48],
        Ground::Mire => [62, 62, 44],
        Ground::Bog => [36, 50, 38],
        Ground::Ash => [58, 52, 54],
        Ground::Lava => [226, 88, 26],
        Ground::Tundra => [96, 92, 76],
        Ground::Snow => [164, 174, 190],
        Ground::Amber => [104, 78, 44],
        Ground::Steppe => [112, 104, 62],
        Ground::Dune => [146, 120, 82],
        Ground::Scree => [92, 96, 106],
        Ground::Clay => [126, 74, 52],
        Ground::Felled => [88, 74, 56],
        Ground::Rock => [72, 74, 84],
        Ground::Road => [94, 80, 64],
        Ground::Bridge => [88, 64, 46],
        Ground::Flagstone => [72, 74, 82],
        Ground::Cobble => [136, 126, 112],
        Ground::Field => [118, 100, 50],
        Ground::CaveFloor => [74, 68, 70],
        Ground::Planks => [104, 76, 52],
        Ground::InnerWall => [128, 112, 92],
        Ground::Void => [7, 7, 11],
    }
}

fn paint_chunk(land: &Land, chunk: (i32, i32)) -> Canvas {
    let side = CHUNK * PIXELS;
    let (left, bottom) = (chunk.0 * side, chunk.1 * side);
    let mut canvas = Canvas::new(side, side);
    for py in 0..side {
        for px in 0..side {
            let colour = pixel_colour(land, left + px, bottom + py);
            canvas.set(px, side - 1 - py, colour);
        }
    }
    canvas
}

/// Colour of one pixel of ground, addressed in world units.
fn pixel_colour(land: &Land, x: i32, y: i32) -> Rgb {
    let seed = land.seed();
    let tile = |x: i32, y: i32| land.ground(x.div_euclid(PIXELS), y.div_euclid(PIXELS));
    let straight = tile(x, y);
    // Looking up a slightly displaced tile frays the borders between landscapes.
    let fray = |salt: u64| (hash_unit(seed ^ salt, x / 2, y / 2) * 7.0) as i32 - 3;
    // Anything built has straight edges.
    let is_straight = |ground| {
        matches!(
            ground,
            Ground::Bridge | Ground::Rock | Ground::Planks | Ground::InnerWall | Ground::Void
        )
    };
    let frayed = tile(x + fray(11), y + fray(23));
    let ground = if is_straight(straight) || is_straight(frayed) {
        straight
    } else {
        frayed
    };
    let base = base_colour(ground);
    let grain = hash_unit(seed ^ 5, x, y);
    let patch = hash_unit(seed ^ 9, x.div_euclid(5), y.div_euclid(4));
    let (ix, iy) = (x.rem_euclid(PIXELS), y.rem_euclid(PIXELS));
    match ground {
        Ground::Water | Ground::Bog => {
            let wave = hash_unit(seed ^ 31, x.div_euclid(6), y.div_euclid(2));
            if wave > 0.94 {
                shade(base, 1.35)
            } else {
                shade(base, 0.97 + 0.06 * patch)
            }
        }
        Ground::Rock if tile(x, y - PIXELS) != Ground::Rock => {
            // The southern side of a mountain is a cliff face.
            let crack = hash_unit(seed ^ 41, x.div_euclid(3), y.div_euclid(7));
            shade(base, 0.45 + 0.2 * crack + 0.015 * iy as f32)
        }
        Ground::Rock => {
            // Level with where the Frozen North begins.
            let snow_line = y > (HEARTH.1 + 920) * PIXELS;
            let top = if snow_line { [116, 126, 146] } else { base };
            // A dark rim and a lit ledge inside it set mountains apart from the ground around.
            let near_edge = |reach: i32| {
                [(reach, 0), (-reach, 0), (0, reach)]
                    .into_iter()
                    .any(|(dx, dy)| tile(x + dx, y + dy) != Ground::Rock)
            };
            let relief = if near_edge(2) {
                0.5
            } else if near_edge(5) {
                1.18
            } else {
                1.0
            };
            shade(top, relief * (0.85 + 0.12 * patch + 0.1 * grain))
        }
        Ground::Bridge => {
            let plank = if ix % 5 == 0 { 0.65 } else { 1.0 };
            shade(base, plank * (0.92 + 0.14 * grain))
        }
        Ground::Void => base,
        Ground::InnerWall => {
            // Only walls with a room to the south show their face.
            if matches!(tile(x, y - PIXELS), Ground::InnerWall | Ground::Void) {
                [38, 32, 34]
            } else if !(2..13).contains(&iy) || ix == 0 {
                [70, 50, 36]
            } else {
                shade(base, 0.9 + 0.08 * patch)
            }
        }
        Ground::Planks => {
            let board = y.div_euclid(4);
            let joint = (x + 23 * board).rem_euclid(37) == 0;
            let tone = 0.88 + 0.2 * hash_unit(seed ^ 81, (x + 23 * board).div_euclid(37), board);
            let gap = y.rem_euclid(4) == 0 || joint;
            shade(base, if gap { 0.68 } else { tone })
        }
        Ground::Field => {
            let furrow = y.rem_euclid(5) < 2;
            let ears = grain > 0.8;
            let tone = if furrow { 0.62 } else { 1.0 };
            shade(
                base,
                tone * (0.9 + 0.1 * patch) + if ears { 0.3 } else { 0.0 },
            )
        }
        Ground::Lava => {
            let crust = hash_unit(seed ^ 61, x.div_euclid(4), y.div_euclid(3));
            if crust > 0.72 {
                [70, 34, 30]
            } else {
                shade(base, 0.85 + 0.35 * patch)
            }
        }
        Ground::CaveFloor => {
            let pebble = hash_unit(seed ^ 43, x.div_euclid(2), y.div_euclid(2));
            let rough = 0.86 + 0.16 * patch + 0.08 * grain;
            shade(base, if pebble > 0.97 { 1.3 } else { rough })
        }
        Ground::Cobble => {
            // Every other row of stones is shifted by half a stone.
            let row = y.div_euclid(5);
            let shifted = x + 3 * (row & 1);
            let gap = shifted.rem_euclid(6) == 0 || y.rem_euclid(5) == 0;
            let stone = hash_unit(seed ^ 71, shifted.div_euclid(6), row);
            shade(base, if gap { 0.76 } else { 0.9 + 0.18 * stone })
        }
        Ground::Flagstone => {
            let gap = ix % 8 == 0 || iy % 8 == 0;
            let slab = hash_unit(seed ^ 51, x.div_euclid(8), y.div_euclid(8));
            shade(base, if gap { 0.7 } else { 0.9 + 0.2 * slab })
        }
        Ground::Snow => shade(
            base,
            0.95 + 0.05 * patch + if grain > 0.985 { 0.12 } else { 0.0 },
        ),
        Ground::Dune => {
            // Long ripples that the wind has left.
            let ripple = ((y as f32 + 5.0 * (x as f32 / 23.0).sin()) / 4.0).sin();
            shade(base, 0.96 + 0.05 * ripple + 0.05 * grain)
        }
        Ground::Amber => {
            let leaf = hash_unit(seed ^ 47, x.div_euclid(2), y.div_euclid(2));
            match leaf {
                0.95.. => [172, 112, 44],
                0.9.. => [136, 62, 36],
                _ => shade(base, 0.9 + 0.14 * patch),
            }
        }
        Ground::Scree => {
            let stone = hash_unit(seed ^ 53, x.div_euclid(3), y.div_euclid(2));
            shade(
                base,
                if stone > 0.93 {
                    1.25
                } else {
                    0.9 + 0.12 * patch
                },
            )
        }
        Ground::Grass
        | Ground::Forest
        | Ground::Tundra
        | Ground::Gloom
        | Ground::Mire
        | Ground::Steppe => {
            let tuft = grain > 0.93;
            shade(base, 0.92 + 0.14 * patch + if tuft { 0.25 } else { 0.0 })
        }
        Ground::Clay => {
            // Dried out, with cracks that run through it.
            let crack = hash_unit(seed ^ 59, x.div_euclid(7), y.div_euclid(5));
            let on_crack = crack > 0.7 && (x + y).rem_euclid(7) == 0;
            shade(base, if on_crack { 0.72 } else { 0.93 + 0.1 * patch })
        }
        Ground::Felled => {
            // Chips of wood all over the mud.
            let chip = hash_unit(seed ^ 67, x.div_euclid(3), y.div_euclid(2));
            match chip {
                0.97.. => [158, 128, 88],
                0.93.. => [124, 98, 70],
                _ => shade(base, 0.88 + 0.16 * patch),
            }
        }
        Ground::Sand | Ground::Road | Ground::Ash => shade(
            base,
            0.92 + 0.1 * patch + if grain > 0.95 { -0.18 } else { 0.0 },
        ),
    }
}
