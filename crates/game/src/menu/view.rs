//! Draws the open page and turns keys and clicks into actions.

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use emberfall_core::hero::MAX_NAME_LENGTH;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::world::{SIZE, TILE};

use super::pages::{Draft, Page, Picture, View, front_page, world_page};
use super::{Chosen, CreatedHero, Menu};
use crate::art::{Look, Poses};
use crate::controls::Bindings;
use crate::terrain::Chart;
use crate::{SaveSlot, Session};

const MAP_SIZE: f32 = 540.0;
const PALE: Color = Color::srgb(0.88, 0.88, 0.84);
const DIM: Color = Color::srgb(0.56, 0.57, 0.6);
const GOLD: Color = Color::srgb(0.93, 0.79, 0.47);

#[derive(Component)]
pub(super) struct MenuRoot;

/// A selectable line and its position among the rows of the page.
#[derive(Component)]
pub(super) struct Choice(usize);

/// The rows of the page on screen and the highlighted one.
#[derive(Resource, Default)]
pub(super) struct Shown {
    view: View,
    cursor: usize,
}

impl Shown {
    fn choosable(&self) -> Vec<usize> {
        let rows = self.view.rows.iter().enumerate();
        rows.filter(|(_, row)| row.action.is_some())
            .map(|(i, _)| i)
            .collect()
    }

    /// Moves the highlight to the next selectable row in a direction, wrapping around.
    fn step(&mut self, forward: bool) {
        let rows = self.choosable();
        let count = rows.len();
        if count == 0 {
            return;
        }
        let now = rows.iter().position(|row| *row == self.cursor).unwrap_or(0);
        let next = if forward { now + 1 } else { now + count - 1 };
        self.cursor = rows[next % count];
    }
}

pub(super) fn draw(
    mut commands: Commands,
    menu: Res<Menu>,
    draft: Res<CreatedHero>,
    session: Option<Res<Session>>,
    slot: Res<SaveSlot>,
    bindings: Res<Bindings>,
    chart: Option<Res<Chart>>,
    mut shown: ResMut<Shown>,
    mut last_page: Local<Option<Page>>,
    roots: Query<Entity, With<MenuRoot>>,
    mut images: ResMut<Assets<Image>>,
) {
    if !menu.is_changed() && !draft.is_changed() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some(page) = menu.page() else {
        *last_page = None;
        return;
    };
    let view = match &session {
        Some(session) => world_page(page, session, &bindings),
        None => {
            // Only the title shows the save; the other pages need not read the file.
            let save = match page {
                Page::Title => slot.read(),
                _ => Ok(None),
            };
            front_page(page, &draft.0, &save, &bindings)
        }
    };
    shown.view = view;
    // Keep the highlight when the same page is redrawn after a choice.
    let rows = shown.choosable();
    if last_page.as_ref() != Some(page) || !rows.contains(&shown.cursor) {
        let same_page = last_page.as_ref() == Some(page);
        let fallback = rows.first().copied().unwrap_or(0);
        shown.cursor = rows
            .iter()
            .copied()
            .rfind(|row| same_page && *row <= shown.cursor)
            .unwrap_or(fallback);
    }
    *last_page = Some(page.clone());

    let in_world = session.is_some();
    let view = &shown.view;
    commands
        .spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(
                0.02,
                0.02,
                0.04,
                if in_world { 0.5 } else { 0.0 },
            )),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: px(720),
                    max_height: percent(96),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(34), px(22)),
                    row_gap: px(2),
                    border: UiRect::axes(px(0), px(1)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.045, 0.05, 0.075, 0.93)),
                BorderColor::from(Color::srgb(0.45, 0.4, 0.28)),
            ))
            .with_children(|panel| {
                let big = *page == Page::Title;
                panel.spawn((
                    text(&view.title, if big { 52.0 } else { 27.0 }, GOLD),
                    Node {
                        margin: UiRect::bottom(px(6)),
                        ..default()
                    },
                ));
                match (view.picture, &session, &chart) {
                    (Some(Picture::Hero), ..) => hero_picture(panel, &draft.0, &mut images),
                    (Some(Picture::Map), Some(session), Some(chart)) => {
                        map_picture(panel, session, chart);
                    }
                    _ => {}
                }
                if !view.body.is_empty() {
                    panel.spawn((
                        text(&view.body, 15.0, PALE),
                        Node {
                            max_width: percent(100),
                            margin: UiRect::bottom(px(10)),
                            ..default()
                        },
                    ));
                }
                for (i, row) in view.rows.iter().enumerate() {
                    let colour = if row.action.is_some() { PALE } else { DIM };
                    let mut line = panel.spawn((
                        Node {
                            width: percent(100),
                            justify_content: JustifyContent::Center,
                            padding: UiRect::axes(px(12), px(3)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                    ));
                    if row.action.is_some() {
                        line.insert(Choice(i));
                    }
                    line.with_child((text(&row.text, 15.0, colour), Pickable::IGNORE));
                }
            });
        });
}

fn text(content: &str, size: f32, colour: Color) -> impl Bundle {
    (
        Text::new(content),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(colour),
        TextLayout {
            justify: Justify::Center,
            ..default()
        },
    )
}

fn hero_picture(panel: &mut ChildSpawnerCommands, draft: &Draft, images: &mut Assets<Image>) {
    let look = Look::hero(draft.gender, draft.race, draft.class);
    let poses = Poses::of(&look, images);
    panel.spawn((
        ImageNode::new(poses.pose(false, 0)),
        Node {
            width: px(18 * 8),
            height: px(25 * 8),
            margin: UiRect::bottom(px(8)),
            ..default()
        },
    ));
}

fn map_picture(panel: &mut ChildSpawnerCommands, session: &Session, chart: &Chart) {
    let goals = session
        .tracked
        .map(|quest| session.journal.destinations(quest))
        .unwrap_or_default();
    panel
        .spawn((
            ImageNode::new(chart.0.clone()),
            Node {
                width: px(MAP_SIZE),
                height: px(MAP_SIZE),
                margin: UiRect::bottom(px(8)),
                ..default()
            },
        ))
        .with_children(|map| {
            let mut pin = |tile: Vec2, size: f32, colour: Color, name: Option<&str>| {
                let at = tile / SIZE as f32 * MAP_SIZE;
                map.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x - size / 2.0),
                        bottom: px(at.y - size / 2.0),
                        width: px(size),
                        height: px(size),
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(colour),
                    BorderColor::from(Color::BLACK),
                ));
                if let Some(name) = name {
                    map.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(at.x + size / 2.0 + 3.0),
                            bottom: px(at.y - 8.0),
                            ..default()
                        },
                        text(name, 12.0, Color::WHITE),
                        TextShadow {
                            offset: Vec2::splat(1.0),
                            color: Color::BLACK,
                        },
                    ));
                }
            };
            for place in PlaceId::ALL {
                let info = place.info();
                let goal = goals.contains(&place);
                let known = session.journal.is_discovered(place);
                // Cities and villages are common knowledge; other places must be found or asked about.
                let famous = matches!(info.kind, PlaceKind::City | PlaceKind::Village);
                if !goal && !known && !famous {
                    continue;
                }
                let colour = if goal {
                    GOLD
                } else {
                    Color::srgb(0.75, 0.75, 0.78)
                };
                let size = if goal { 11.0 } else { 7.0 };
                let tile = Vec2::new(info.tile.0 as f32, info.tile.1 as f32);
                pin(tile, size, colour, Some(info.name));
            }
            let hero = Vec2::from(session.position) / TILE;
            pin(hero, 9.0, Color::srgb(0.9, 0.2, 0.2), None);
        });
}

pub(super) fn highlight(shown: Res<Shown>, mut lines: Query<(&Choice, &mut BackgroundColor)>) {
    for (line, mut background) in &mut lines {
        background.set_if_neq(BackgroundColor(if line.0 == shown.cursor {
            Color::srgba(0.93, 0.79, 0.47, 0.17)
        } else {
            Color::NONE
        }));
    }
}

pub(super) fn hover(over: On<PointerOver>, lines: Query<&Choice>, mut shown: ResMut<Shown>) {
    if let Ok(line) = lines.get(over.entity) {
        shown.cursor = line.0;
    }
}

pub(super) fn click(
    click: On<PointerClick>,
    lines: Query<&Choice>,
    shown: Res<Shown>,
    mut chosen: MessageWriter<Chosen>,
) {
    if let Ok(line) = lines.get(click.entity) {
        choose(&shown, line.0, &mut chosen);
    }
}

fn choose(shown: &Shown, row: usize, chosen: &mut MessageWriter<Chosen>) {
    if let Some(action) = shown.view.rows.get(row).and_then(|row| row.action.clone()) {
        chosen.write(Chosen(action));
    }
}

pub(super) fn navigate(
    keys: Res<ButtonInput<KeyCode>>,
    mut shown: ResMut<Shown>,
    mut chosen: MessageWriter<Chosen>,
) {
    if keys.just_pressed(KeyCode::ArrowDown) {
        shown.step(true);
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        shown.step(false);
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        choose(&shown, shown.cursor, &mut chosen);
    }
}

pub(super) fn type_name(
    menu: Res<Menu>,
    mut typed: MessageReader<KeyboardInput>,
    mut draft: ResMut<CreatedHero>,
) {
    if menu.page() != Some(&Page::Create) {
        typed.clear();
        return;
    }
    for key in typed.read() {
        if key.state != ButtonState::Pressed {
            continue;
        }
        if key.key_code == KeyCode::Backspace {
            draft.0.name.pop();
            continue;
        }
        for letter in key.text.iter().flat_map(|text| text.chars()) {
            // The built-in font only covers ASCII.
            let allowed = letter.is_ascii_alphabetic() || matches!(letter, ' ' | '-' | '\'');
            if allowed && draft.0.name.len() < MAX_NAME_LENGTH {
                draft.0.name.push(letter);
            }
        }
    }
}
