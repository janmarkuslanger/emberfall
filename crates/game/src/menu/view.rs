//! Draws the open page and turns keys and clicks into actions.

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, ScrollPosition, UiGlobalTransform};
use emberfall_core::hero::MAX_NAME_LENGTH;

use super::map::map_picture;
use super::pages::{Page, Picture, SLOTS_IN_A_ROW, View, front_page, world_page};
use super::parts::{
    Caption, Choice, GOLD, PALE, grid, hero_picture, line, paper, speech_bubble, text,
    thing_picture,
};
use super::{Chosen, CreatedHero, Menu};
use crate::art::{Art, Look};
use crate::controls::{Bindings, Control};
use crate::settings::Settings;
use crate::terrain::Chart;
use crate::{Saves, Session};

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
        let below = self.cursor + SLOTS_IN_A_ROW;
        let wanted = if down {
            // The row below may be filled only in part.
            let in_slots =
                |i: &&usize| is_slot(**i) && **i / SLOTS_IN_A_ROW == below / SLOTS_IN_A_ROW;
            let same_column = choosable.iter().filter(in_slots).rfind(|i| **i <= below);
            let same_row = choosable.iter().rfind(in_slots);
            let after = choosable.iter().find(|i| !is_slot(**i));
            same_column.or(same_row).or(after)
        } else if self.cursor >= SLOTS_IN_A_ROW {
            choosable
                .iter()
                .rfind(|i| **i <= self.cursor - SLOTS_IN_A_ROW)
        } else {
            choosable.last()
        };
        if let Some(wanted) = wanted {
            self.cursor = *wanted;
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
                    text(
                        &view.title,
                        if big { 52.0 } else { 27.0 },
                        GOLD,
                        Justify::Center,
                    ),
                    Node {
                        margin: UiRect::bottom(px(6)),
                        ..default()
                    },
                ));
                match (view.picture, &session, &chart) {
                    (Some(Picture::Hero(gender, race, class)), ..) => {
                        hero_picture(panel, &Look::hero(gender, race, class), &mut images);
                    }
                    (Some(Picture::Map(scale)), Some(session), Some(chart)) => {
                        map_picture(panel, session, chart, scale, &mut images);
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
                if !view.body.is_empty() {
                    panel.spawn((
                        text(&view.body, 15.0, PALE, Justify::Center),
                        Node {
                            max_width: percent(100),
                            margin: UiRect::bottom(px(10)),
                            ..default()
                        },
                    ));
                }
                for speech in &view.speeches {
                    speech_bubble(panel, speech, &art, &mut images);
                }
                if !view.paper.is_empty() {
                    paper(panel, &view.paper);
                }
                let is_prose = view.is_prose || !view.speeches.is_empty();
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
                            grid(rows, &view.rows[..slots], &art);
                        }
                        for (i, row) in view.rows.iter().enumerate().skip(slots) {
                            line(rows, i, row, is_prose);
                        }
                    });
            });
        });
}

pub(super) fn highlight(
    shown: Res<Shown>,
    mut lines: Query<(&Choice, &mut BackgroundColor)>,
    mut captions: Query<&mut Text, With<Caption>>,
) {
    for (line, mut background) in &mut lines {
        background.set_if_neq(BackgroundColor(if line.0 == shown.cursor {
            Color::srgba(0.93, 0.79, 0.47, 0.17)
        } else {
            Color::NONE
        }));
    }
    let row = shown.view.rows.get(shown.cursor);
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
        let beyond = off - off.clamp(-reach.max(0.0), reach.max(0.0));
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
        if pressed(arrow, control) {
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
