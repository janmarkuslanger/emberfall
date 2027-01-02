//! Draws the open page and turns keys and clicks into actions.

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, ScrollPosition, UiGlobalTransform};
use emberfall_core::hero::MAX_NAME_LENGTH;

use super::faces::{TALK_WIDTH, faces, quest_plate, said_aloud};
use super::map::{map_picture, map_size};
use super::pages::{Page, Picture, SLOTS_IN_A_ROW, View, front_page, world_page};
use super::parts::{
    Caption, Choice, GOLD, PALE, Sideways, grid, hero_picture, line, paper, tabs, text,
    thing_picture,
};
use super::{Action, Chosen, CreatedHero, Menu};
use crate::art::{Art, Look};
use crate::controls::{Bindings, Control};
use crate::settings::Settings;
use crate::terrain::Chart;
use crate::{Saves, Session};

/// Between the edge of a page and what is on it.
const MARGIN: f32 = 34.0;

#[derive(Component)]
pub(super) struct MenuRoot;

/// Holds the rows and scrolls when there are more than fit.
#[derive(Component)]
pub(super) struct Rows;

/// The rows of the page on screen and the highlighted one.
#[derive(Resource, Default)]
pub(super) struct Shown {
    view: View,
    cursor: usize,
}

impl Shown {
    fn choosable(&self) -> Vec<usize> {
        let rows = self.view.rows.iter().enumerate();
        rows.filter(|(_, row)| row.can_be_selected())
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

    /// Up or down: by a whole row within the slots of the pack, otherwise to the next line.
    fn step_line(&mut self, down: bool) {
        let rows = &self.view.rows;
        let is_slot = |i: usize| rows.get(i).is_some_and(|row| row.slot.is_some());
        if !is_slot(self.cursor) {
            return self.step(down);
        }
        let choosable = self.choosable();
        let slots = || choosable.iter().copied().filter(|i| is_slot(*i));
        let row = |i: usize| i / SLOTS_IN_A_ROW;
        // Rows may be filled only in part or not at all.
        let beyond = if down {
            slots().find(|i| row(*i) > row(self.cursor))
        } else {
            slots().rfind(|i| row(*i) < row(self.cursor))
        };
        let wanted = match beyond {
            Some(beyond) => {
                let column = self.cursor % SLOTS_IN_A_ROW;
                let mut there = slots().filter(|i| row(*i) == row(beyond));
                let same_column = there.rfind(|i| i % SLOTS_IN_A_ROW <= column);
                same_column.or(Some(beyond))
            }
            None if down => choosable.iter().copied().find(|i| !is_slot(*i)),
            None => choosable.last().copied(),
        };
        if let Some(wanted) = wanted {
            self.cursor = wanted;
        }
    }
}

pub(super) fn draw(
    mut commands: Commands,
    menu: Res<Menu>,
    draft: Res<CreatedHero>,
    session: Option<Res<Session>>,
    saves: Res<Saves>,
    bindings: Res<Bindings>,
    settings: Res<Settings>,
    chart: Option<Res<Chart>>,
    mut shown: ResMut<Shown>,
    mut last_page: Local<Option<Page>>,
    roots: Query<Entity, With<MenuRoot>>,
    windows: Query<&Window>,
    art: Res<Art>,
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
        // Until the next page is drawn, a key must not choose anything from this one.
        shown.view = View::default();
        return;
    };
    let view = match &session {
        Some(session) => world_page(page, session, &bindings, &settings),
        None => front_page(
            page,
            &draft.0,
            |slot| saves.read(slot),
            &bindings,
            &settings,
        ),
    };
    shown.view = view;
    // Keep the highlight when the same page is redrawn after a choice.
    let rows = shown.choosable();
    if last_page.as_ref() != Some(page) || !rows.contains(&shown.cursor) {
        let same_page = last_page.as_ref() == Some(page);
        // Back in a list with pages beside it, whatever was open there is found again.
        let came_from = last_page.clone().map(Action::Open);
        let mut listed = shown.view.rows.iter();
        let origin = listed.position(|row| came_from.is_some() && row.action == came_from);
        let origin = origin.filter(|_| !shown.view.tabs.is_empty());
        let first = rows.first().copied();
        let fallback = origin.or(shown.view.start).or(first).unwrap_or(0);
        shown.cursor = rows
            .iter()
            .copied()
            .rfind(|row| same_page && *row <= shown.cursor)
            .unwrap_or(fallback);
    }
    *last_page = Some(page.clone());

    let map_size = map_size(windows.iter().next().map(Window::size));
    let in_world = session.is_some();
    let view = &shown.view;
    let is_talk = !view.speeches.is_empty();
    commands
        .spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                // Whoever talks leaves the world in view.
                justify_content: if is_talk {
                    JustifyContent::FlexEnd
                } else {
                    JustifyContent::Center
                },
                align_items: AlignItems::Center,
                padding: UiRect::bottom(px(if is_talk { 14 } else { 0 })),
                ..default()
            },
            BackgroundColor(Color::srgba(
                0.02,
                0.02,
                0.04,
                match (in_world, is_talk) {
                    (true, false) => 0.5,
                    (true, true) => 0.3,
                    (false, _) => 0.0,
                },
            )),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            if let Some(session) = session.as_ref().filter(|_| is_talk) {
                faces(root, view, &session.hero, &mut images);
            }
            root.spawn((
                Node {
                    width: px(match view.picture {
                        _ if is_talk => TALK_WIDTH,
                        Some(Picture::Map(_)) => map_size.x + 2.0 * MARGIN,
                        _ => 720.0,
                    }),
                    max_width: percent(98),
                    max_height: percent(if is_talk { 64 } else { 96 }),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(MARGIN), px(if is_talk { 14 } else { 22 })),
                    row_gap: px(2),
                    border: UiRect::axes(px(0), px(1)),
                    ..default()
                },
                // A conversation covers the displays at the bottom, which must not shine through.
                BackgroundColor(Color::srgba(
                    0.045,
                    0.05,
                    0.075,
                    if is_talk { 1.0 } else { 0.93 },
                )),
                BorderColor::from(Color::srgb(0.45, 0.4, 0.28)),
            ))
            .with_children(|panel| {
                if is_talk {
                    for (i, speech) in view.speeches.iter().enumerate() {
                        let is_same = i > 0 && view.speeches[i - 1].speaker == speech.speaker;
                        said_aloud(panel, speech, !is_same);
                    }
                    let about = [view.title.as_str(), view.body.as_str()];
                    let about: Vec<_> = about.into_iter().filter(|text| !text.is_empty()).collect();
                    if !about.is_empty() {
                        quest_plate(panel, &about.join("  -  "));
                    }
                } else {
                    heading(panel, view, *page == Page::Title);
                }
                if !view.tabs.is_empty() {
                    tabs(panel, &view.tabs);
                }
                match (view.picture, &session, &chart) {
                    (Some(Picture::Hero(gender, race, class)), ..) => {
                        hero_picture(panel, &Look::hero(gender, race, class), &mut images);
                    }
                    (Some(Picture::Map(scale)), Some(session), Some(chart)) => {
                        map_picture(panel, session, chart, scale, map_size, &mut images);
                    }
                    (Some(Picture::Clue(clue)), ..) => thing_picture(panel, &art.clues[&clue]),
                    (Some(Picture::Item(icon)), ..) => thing_picture(panel, &art.items[&icon]),
                    (Some(Picture::Skill(skill)), ..) => {
                        thing_picture(panel, &art.skills[&skill]);
                    }
                    (Some(Picture::Guild(guild)), ..) => {
                        thing_picture(panel, &art.guilds[&guild]);
                    }
                    _ => {}
                }
                if !view.body.is_empty() && !is_talk {
                    panel.spawn((
                        text(&view.body, 15.0, PALE, Justify::Center),
                        Node {
                            max_width: percent(100),
                            margin: UiRect::bottom(px(10)),
                            ..default()
                        },
                    ));
                }
                if !view.paper.is_empty() {
                    paper(panel, &view.paper);
                }
                panel
                    .spawn((
                        Rows,
                        Node {
                            width: percent(100),
                            min_height: px(0),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(2),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                    ))
                    .with_children(|rows| {
                        let slots = view.rows.iter().filter(|row| row.slot.is_some()).count();
                        if slots > 0 {
                            grid(rows, &view.rows[..slots], &art, &bindings);
                        }
                        for (i, row) in view.rows.iter().enumerate().skip(slots) {
                            line(rows, i, row, view.is_prose || is_talk, &art);
                        }
                    });
            });
        });
}

fn heading(panel: &mut ChildSpawnerCommands, view: &View, is_big: bool) {
    panel.spawn((
        text(
            &view.title,
            if is_big { 52.0 } else { 27.0 },
            GOLD,
            Justify::Center,
        ),
        Node {
            margin: UiRect::bottom(px(6)),
            ..default()
        },
    ));
}

pub(super) fn highlight(
    shown: Res<Shown>,
    mut lines: Query<(&Choice, &mut BackgroundColor)>,
    mut captions: Query<&mut Text, With<Caption>>,
) {
    let row = shown.view.rows.get(shown.cursor);
    // What can only be read does not look like something to choose.
    let is_text = row.is_some_and(|row| row.action.is_none() && row.slot.is_none());
    for (line, mut background) in &mut lines {
        background.set_if_neq(BackgroundColor(if line.0 != shown.cursor {
            Color::NONE
        } else if is_text {
            Color::srgba(0.88, 0.88, 0.84, 0.05)
        } else {
            Color::srgba(0.93, 0.79, 0.47, 0.17)
        }));
    }
    let about = row.filter(|row| row.slot.is_some());
    let about = about.map_or("", |row| row.text.as_str());
    for mut caption in &mut captions {
        if caption.0 != about {
            caption.0 = about.into();
        }
    }
}

/// Scrolls until the highlighted row is in view.
pub(super) fn follow(
    shown: Res<Shown>,
    lines: Query<(&Choice, &ComputedNode, &UiGlobalTransform)>,
    mut lists: Query<(&mut ScrollPosition, &ComputedNode, &UiGlobalTransform), With<Rows>>,
) {
    let Some((_, line, place)) = lines.iter().find(|(line, ..)| line.0 == shown.cursor) else {
        return;
    };
    for (mut scroll, list, frame) in &mut lists {
        let reach = (list.size().y - line.size().y) / 2.0;
        let off = place.translation.y - frame.translation.y;
        let mut beyond = off - off.clamp(-reach.max(0.0), reach.max(0.0));
        // Whatever stands above the first row that can be chosen comes into view with it.
        let scrolled = scroll.0.y / list.inverse_scale_factor();
        if shown.choosable().first() == Some(&shown.cursor) && off + scrolled <= reach {
            beyond = -scrolled;
        }
        if beyond.abs() > 0.5 {
            let furthest = (list.content_size().y - list.size().y).max(0.0);
            let scale = list.inverse_scale_factor();
            scroll.0.y = (scroll.0.y + beyond * scale).clamp(0.0, furthest * scale);
        }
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
    others: Query<&Sideways>,
    shown: Res<Shown>,
    mut chosen: MessageWriter<Chosen>,
) {
    if let Ok(line) = lines.get(click.entity) {
        choose(&shown, line.0, &mut chosen);
    }
    if let Ok(other) = others.get(click.entity) {
        chosen.write(Chosen(Action::Open(other.0.clone())));
    }
}

fn choose(shown: &Shown, row: usize, chosen: &mut MessageWriter<Chosen>) {
    if let Some(action) = shown.view.rows.get(row).and_then(|row| row.action.clone()) {
        chosen.write(Chosen(action));
    }
}

/// The arrow keys and Enter always work. So do the keys for walking and for talking, so that the hand
/// that walks can stay where it is, except where every key is waited for.
pub(super) fn navigate(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    bindings: Res<Bindings>,
    menu: Res<Menu>,
    mut shown: ResMut<Shown>,
    mut wheel: MessageReader<MouseWheel>,
    mut chosen: MessageWriter<Chosen>,
) {
    for turn in wheel.read().filter(|turn| turn.y != 0.0) {
        shown.step_line(turn.y < 0.0);
    }
    let takes_keys = matches!(menu.page(), Some(Page::Create(_) | Page::PressKey(_)));
    let pressed = |arrow, control| {
        keys.just_pressed(arrow) || !takes_keys && keys.just_pressed(bindings.code(control))
    };
    for (arrow, control, down) in [
        (KeyCode::ArrowDown, Control::Down, true),
        (KeyCode::ArrowUp, Control::Up, false),
    ] {
        if pressed(arrow, control) {
            shown.step_line(down);
        }
    }
    for (arrow, control, forward) in [
        (KeyCode::ArrowRight, Control::Right, true),
        (KeyCode::ArrowLeft, Control::Left, false),
    ] {
        if !pressed(arrow, control) {
            continue;
        }
        let tabs = &shown.view.tabs;
        if let Some(open) = tabs.iter().position(|tab| tab.is_open) {
            let next = if forward {
                open + 1
            } else {
                open + tabs.len() - 1
            };
            let next = tabs[next % tabs.len()].page.clone();
            chosen.write(Chosen(Action::Open(next)));
        } else {
            shown.step(forward);
        }
    }
    // Beside a body the same key takes everything. As a choice can close the page, the key must not
    // go on to the world.
    let is_taken = takes_keys || matches!(menu.page(), Some(Page::Remains(_)));
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
        || !is_taken && keys.clear_just_pressed(bindings.code(Control::Interact))
    {
        choose(&shown, shown.cursor, &mut chosen);
    }
}

pub(super) fn type_name(
    menu: Res<Menu>,
    mut typed: MessageReader<KeyboardInput>,
    mut draft: ResMut<CreatedHero>,
) {
    if !matches!(menu.page(), Some(Page::Create(_))) {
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
