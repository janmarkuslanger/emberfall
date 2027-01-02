//! Darkness over the world and the lights that push it back.
//!
//! A small picture covers the view, a few world units per pixel. Each pixel holds how dark its
//! spot is, given the time of day, the region and every light nearby.

use bevy::asset::{AssetEventSystems, RenderAssetUsages};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use emberfall_core::adventure::DAY_LENGTH;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::world::{AreaId, Ground, TILE, tile_at, tile_centre};

use crate::ambience::VIEW_HEIGHT;
use crate::art::Rgb;
use crate::{Land, Play, Scene, Session};

/// World units per pixel of the light map.
const GRAIN: f32 = 4.0;
/// Size of the light map in pixels: a little more than the view, and wide enough for 21:9.
const WIDTH: usize = 152;
const HEIGHT: usize = VIEW_HEIGHT as usize / GRAIN as usize + 6;
/// Above the world and its effects, below the interface.
const DEPTH: f32 = 45.0;
const DARK: [f32; 3] = [8.0, 10.0, 22.0];
/// Share of the darkness that stays out of a city by day.
const CITY_RELIEF: f32 = 0.85;
/// How strongly lights colour what they fall on.
const TINT: f32 = 0.13;

#[derive(Component)]
pub struct Light {
    radius: f32,
    colour: Rgb,
    flickers: bool,
    /// From 0, dark, to 1, fully lit. Short-lived lights fade with it instead of popping.
    pub strength: f32,
}

impl Light {
    pub fn steady(radius: f32, colour: Rgb) -> Self {
        Self {
            radius,
            colour,
            flickers: false,
            strength: 1.0,
        }
    }

    pub fn with_strength(self, strength: f32) -> Self {
        Self { strength, ..self }
    }

    pub fn flickering(radius: f32, colour: Rgb) -> Self {
        Self {
            flickers: true,
            ..Self::steady(radius, colour)
        }
    }
}

#[derive(Component)]
struct LightMap(Handle<Image>);

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::World), spawn_map)
        .add_systems(
            Update,
            cover_view
                .in_set(Play::Present)
                .after(crate::ambience::follow_hero),
        )
        .add_systems(
            PostUpdate,
            // Before that, lights born this frame have no place yet and would blink.
            shine
                .after(TransformSystems::Propagate)
                .before(AssetEventSystems)
                .run_if(in_state(Scene::World).and_then(crate::menu::is_closed)),
        );
}

fn spawn_map(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_fill(
        Extent3d {
            width: WIDTH as u32,
            height: HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[DARK[0] as u8, DARK[1] as u8, DARK[2] as u8, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    let image = images.add(image);
    commands.spawn((
        DespawnOnExit(Scene::World),
        Sprite {
            image: image.clone(),
            custom_size: Some(Vec2::new(WIDTH as f32, HEIGHT as f32) * GRAIN),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, DEPTH),
        LightMap(image),
    ));
}

/// Darkness in the open, from the time of day alone.
fn darkness_at(clock: f32) -> f32 {
    // 1 at noon, -1 at midnight.
    let sun = -(clock / DAY_LENGTH * std::f32::consts::TAU).cos();
    let night = ((0.25 - sun) / 0.8).clamp(0.0, 1.0);
    0.5 + 0.42 * night
}

/// How far a position is inside a place: 1 well within its bounds, falling to 0 outside.
fn shelter(place: PlaceId, at: Vec2) -> f32 {
    let info = place.info();
    let distance = at.distance(tile_centre(info.tile).into()) / TILE;
    ((info.radius as f32 + 6.0 - distance) / 8.0).clamp(0.0, 1.0)
}

/// By night even a city is dark between its lamps.
fn by_hour(open: f32) -> f32 {
    (1.45 - open * 0.9).min(1.0)
}

fn city_relief(open: f32) -> f32 {
    CITY_RELIEF * by_hour(open)
}

/// Settlements keep the dark at bay, cities most of all.
fn gloom(clock: f32, area: AreaId, ground: Ground, at: Vec2) -> f32 {
    let open = darkness_at(clock);
    match area {
        AreaId::Outdoors => {}
        AreaId::City(_) => return open * (1.0 - city_relief(open)),
        // Rooms are lit by their own fires at any hour.
        AreaId::Interior(_) => return 0.5,
        AreaId::Cave(_) => return 0.86,
    }
    let region = match ground {
        Ground::Gloom => 0.16,
        Ground::Mire | Ground::Bog | Ground::Ash => 0.1,
        _ => 0.0,
    };
    let mut share = 1.0_f32;
    for place in PlaceId::ALL {
        let relief = match place.info().kind {
            PlaceKind::City => CITY_RELIEF,
            PlaceKind::Village => 0.45,
            PlaceKind::Hamlet | PlaceKind::Harbour | PlaceKind::Farm => 0.25,
            _ => continue,
        };
        let relief = relief * by_hour(open);
        share = share.min(1.0 - relief * shelter(place, at));
    }
    ((open + region) * share).min(0.95)
}

struct Glow {
    at: Vec2,
    radius: f32,
    colour: [f32; 3],
    strength: f32,
}

fn cover_view(
    camera: Single<&Transform, (With<Camera>, Without<LightMap>)>,
    mut map: Single<&mut Transform, With<LightMap>>,
) {
    map.translation = camera.translation.truncate().extend(DEPTH);
}

fn shine(
    time: Res<Time>,
    session: Res<Session>,
    land: Res<Land>,
    mut images: ResMut<Assets<Image>>,
    map: Single<(&LightMap, &Transform)>,
    lights: Query<(Entity, &Light, &GlobalTransform)>,
    mut settled: Local<Option<(AreaId, f32)>>,
) {
    let (map, transform) = *map;
    let centre = transform.translation.truncate();

    let hero = Vec2::from(session.position);
    let (x, y) = tile_at(hero.x, hero.y);
    let wanted = gloom(session.clock, land.id(), land.ground(x, y), hero);
    // Regions change from tile to tile, but eyes take a moment to adjust.
    if settled.is_none_or(|(area, _)| area != land.id()) {
        *settled = Some((land.id(), wanted));
    }
    let Some((_, ambient)) = settled.as_mut() else {
        return;
    };
    *ambient += (wanted - *ambient) * (time.delta_secs() * 1.5).min(1.0);

    let half = Vec2::new(WIDTH as f32, HEIGHT as f32) * GRAIN / 2.0;
    let seconds = time.elapsed_secs();
    let glows: Vec<_> = lights
        .iter()
        .map(|(entity, light, place)| {
            let phase = entity.index_u32() as f32;
            let flicker = if light.flickers {
                1.0 + 0.04 * (seconds * 9.0 + phase).sin() + 0.03 * (seconds * 23.0 + phase).sin()
            } else {
                1.0
            };
            Glow {
                at: place.translation().truncate() + Vec2::Y * 10.0,
                radius: light.radius * flicker,
                colour: light.colour.map(f32::from),
                strength: light.strength,
            }
        })
        .filter(|glow| {
            let apart = (glow.at - centre).abs();
            apart.x < half.x + glow.radius && apart.y < half.y + glow.radius
        })
        .collect();

    let Some(mut image) = images.get_mut(&map.0) else {
        return;
    };
    let Some(data) = &mut image.data else {
        return;
    };
    for (i, pixel) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (column, row) = (i % WIDTH, i / WIDTH);
        let at = centre
            + Vec2::new(
                (column as f32 + 0.5) * GRAIN - half.x,
                half.y - (row as f32 + 0.5) * GRAIN,
            );
        let (x, y) = tile_at(at.x, at.y);
        // No light gets through the walls of a room.
        *pixel = match land.ground(x, y) {
            Ground::Void => [0; 4],
            _ => veil(*ambient, &glows, at),
        };
    }
}

/// Colour and opacity of the darkness at one spot.
fn veil(ambient: f32, glows: &[Glow], at: Vec2) -> [u8; 4] {
    let (mut lit, mut colour) = (0.0, [0.0; 3]);
    for glow in glows {
        let share = 1.0 - at.distance_squared(glow.at) / (glow.radius * glow.radius);
        if share > 0.0 {
            let strength = share * share * glow.strength;
            lit += strength;
            for (sum, channel) in colour.iter_mut().zip(glow.colour) {
                *sum += channel * strength;
            }
        }
    }
    // Overlapping lights approach full brightness without a visible edge.
    let bright = 1.0 - (-1.8 * lit).exp();
    let dark = ambient * (1.0 - bright);
    // In broad daylight a lamp hardly colours anything.
    let tint = TINT * bright * (ambient * 1.6).min(1.0);
    let alpha = dark + tint;
    let mix = |i: usize| {
        let glow = if lit > 0.0 { colour[i] / lit } else { 0.0 };
        ((DARK[i] * dark + glow * tint) / alpha.max(0.001)) as u8
    };
    [mix(0), mix(1), mix(2), (alpha * 255.0) as u8]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn centre_of(place: PlaceId) -> Vec2 {
        tile_centre(place.info().tile).into()
    }

    #[test]
    fn cities_are_brighter_than_villages_and_the_wilds() {
        for clock in [0.0, DAY_LENGTH / 2.0] {
            let at = |area, place| gloom(clock, area, Ground::Grass, centre_of(place));
            let city = at(AreaId::City(PlaceId::Aldermark), PlaceId::Aldermark);
            let village = at(AreaId::Outdoors, PlaceId::Hearthvale);
            let wilds = at(AreaId::Outdoors, PlaceId::WolfDen);
            assert!(city < village && village < wilds, "at {clock}");
        }
    }

    #[test]
    fn nights_are_darker_than_days_but_never_black() {
        let at = |clock| {
            let hollow = centre_of(PlaceId::SpiderHollow);
            gloom(clock, AreaId::Outdoors, Ground::Gloom, hollow)
        };
        assert!(at(0.0) > at(DAY_LENGTH / 2.0));
        assert!(at(0.0) <= 0.95);
    }

    #[test]
    fn a_light_without_strength_changes_nothing() {
        let glow = Glow {
            at: Vec2::ZERO,
            radius: 50.0,
            colour: [255.0, 180.0, 90.0],
            strength: 0.0,
        };
        assert_eq!(veil(0.9, &[glow], Vec2::ZERO), veil(0.9, &[], Vec2::ZERO));
    }

    #[test]
    fn a_light_thins_the_darkness_around_it() {
        let glow = Glow {
            at: Vec2::ZERO,
            radius: 50.0,
            colour: [255.0, 180.0, 90.0],
            strength: 1.0,
        };
        let opacity = |x| veil(0.9, std::slice::from_ref(&glow), Vec2::X * x)[3];
        assert!(opacity(0.0) < opacity(25.0));
        assert!(opacity(25.0) < opacity(60.0));
    }
}
