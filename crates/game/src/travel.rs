//! Going from one area to another: the fade between them and the title of where one arrives.

use bevy::prelude::*;
use emberfall_core::world::{AreaId, Portal, tile_at};

use crate::menu;
use crate::{Land, Play, Scene, Session};

const FADE_OUT: f32 = 0.22;
const FADE_IN: f32 = 0.35;
/// Borders between regions are ragged, so a new one has to last this long to be announced.
const SETTLING: f32 = 1.2;
const TITLE_SECONDS: f32 = 4.0;

/// The door the hero is walking through, if any, and the seconds until the other side.
#[derive(Resource, Default)]
pub struct Journey(Option<(Portal, f32)>);

impl Journey {
    pub fn begin(&mut self, portal: Portal) {
        self.0 = Some((portal, FADE_OUT));
    }
}

/// The black picture over everything while areas change.
#[derive(Component)]
struct Curtain {
    opacity: f32,
}

#[derive(Component)]
struct Title;

/// The name of the land the hero was last told about.
#[derive(Resource, Default)]
struct Announced {
    name: &'static str,
    note: &'static str,
    /// Seconds the hero has been somewhere else since.
    elsewhere: f32,
    shown: f32,
}

pub fn is_staying(journey: Res<Journey>) -> bool {
    journey.0.is_none()
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Journey>()
        .init_resource::<Announced>()
        .add_systems(Startup, hang_curtain)
        .add_systems(OnEnter(Scene::Title), |mut announced: ResMut<Announced>| {
            *announced = Announced::default();
        })
        .add_systems(OnEnter(Scene::World), (arrive, spawn_title))
        .add_systems(
            Update,
            (
                depart.run_if(in_state(Scene::World).and_then(menu::is_closed)),
                draw_curtain,
            )
                .chain(),
        )
        .add_systems(Update, announce.in_set(Play::Present));
}

fn hang_curtain(mut commands: Commands) {
    commands.spawn((
        Curtain { opacity: 0.0 },
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::NONE),
        // Above the world and its displays, below the menus.
        GlobalZIndex(5),
        Pickable::IGNORE,
    ));
}

fn arrive(mut journey: ResMut<Journey>, mut curtain: Single<&mut Curtain>) {
    journey.0 = None;
    curtain.opacity = 1.0;
}

fn depart(
    time: Res<Time>,
    mut journey: ResMut<Journey>,
    mut session: ResMut<Session>,
    mut scene: ResMut<NextState<Scene>>,
) {
    if let Some((portal, left)) = &mut journey.0 {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            session.walk_through(*portal);
            scene.set(Scene::Loading);
        }
    }
}

fn draw_curtain(
    time: Res<Time>,
    scene: Res<State<Scene>>,
    journey: Res<Journey>,
    mut curtain: Single<(&mut Curtain, &mut BackgroundColor)>,
) {
    let (curtain, colour) = &mut *curtain;
    // Loading takes longer than a frame, which must not swallow the fade that follows.
    let step = time.delta_secs().min(0.03);
    curtain.opacity = match &journey.0 {
        Some((_, left)) => 1.0 - left.max(0.0) / FADE_OUT,
        None if *scene.get() == Scene::Loading => 1.0,
        None => (curtain.opacity - step / FADE_IN).max(0.0),
    };
    colour.set_if_neq(BackgroundColor(Color::srgba(
        0.0,
        0.0,
        0.0,
        curtain.opacity,
    )));
}

fn spawn_title(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(Scene::World),
            Node {
                position_type: PositionType::Absolute,
                top: percent(20),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Title,
            Text::default(),
            TextFont {
                font_size: FontSize::Px(34.0),
                ..default()
            },
            TextLayout {
                justify: Justify::Center,
                ..default()
            },
            TextColor(Color::NONE),
            TextShadow::default(),
        ));
}

/// The land the hero is in: a city or a region. Rooms have no name worth a title.
fn land_at(land: &Land, position: (f32, f32)) -> Option<(&'static str, &'static str)> {
    match land.id() {
        AreaId::City(place) => Some((place.info().name, "")),
        AreaId::Cave(place) => Some((place.info().name, "Dangerous depths")),
        AreaId::Outdoors => {
            let region = land.region(tile_at(position.0, position.1))?;
            let note = if region.is_dangerous() {
                "Dangerous lands"
            } else {
                ""
            };
            Some((region.name(), note))
        }
        AreaId::Interior(_) => None,
    }
}

fn announce(
    time: Res<Time>,
    land: Res<Land>,
    session: Res<Session>,
    mut announced: ResMut<Announced>,
    mut title: Single<(&mut Text, &mut TextColor, &mut TextShadow), With<Title>>,
) {
    let (text, colour, shadow) = &mut *title;
    announced.shown += time.delta_secs();
    match land_at(&land, session.position) {
        Some((name, note)) if name != announced.name => {
            announced.elsewhere += time.delta_secs();
            let is_enclosed = land.id() != AreaId::Outdoors;
            if announced.elsewhere > SETTLING || is_enclosed || announced.name.is_empty() {
                *announced = Announced {
                    name,
                    note,
                    ..default()
                };
            }
        }
        _ => announced.elsewhere = 0.0,
    }
    let left = TITLE_SECONDS - announced.shown;
    let opacity = (announced.shown / 0.6).min(left / 1.2).clamp(0.0, 1.0);
    if opacity > 0.0 {
        let wanted = format!("{}\n{}", announced.name, announced.note);
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
    colour.set_if_neq(TextColor(Color::srgba(0.95, 0.84, 0.56, opacity)));
    // It does not fade along by itself.
    shadow.color = TextShadow::default().color.with_alpha(0.75 * opacity);
}
