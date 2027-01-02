//! The building blocks of a menu page.

use bevy::prelude::*;

use super::pages::{Row, SLOTS_IN_A_ROW, Slotted, Speaker, Speech, Thing};
use crate::art::{Art, Look, Poses};

const SLOT_SIZE: f32 = 52.0;
pub(super) const PALE: Color = Color::srgb(0.88, 0.88, 0.84);
const DIM: Color = Color::srgb(0.56, 0.57, 0.6);
pub(super) const GOLD: Color = Color::srgb(0.93, 0.79, 0.47);
/// What makes the picture of something the hero does not have look far away.
const FAINT: Color = Color::srgba(0.45, 0.47, 0.55, 0.4);
const BLUE: Color = Color::srgb(0.55, 0.75, 0.95);

/// A selectable line and its position among the rows of the page.
#[derive(Component)]
pub(super) struct Choice(pub usize);

/// Says what is in the selected slot of the pack.
#[derive(Component)]
pub(super) struct Caption;

pub(super) fn line(panel: &mut ChildSpawnerCommands, number: usize, row: &Row, is_prose: bool) {
    let (align, justify) = if is_prose {
        (JustifyContent::FlexStart, Justify::Left)
    } else {
        (JustifyContent::Center, Justify::Center)
    };
    let colour = if row.action.is_some() || row.is_bright {
        PALE
    } else {
        DIM
    };
    let mut line = panel.spawn((
        Node {
            width: percent(100),
            flex_shrink: 0.0,
            justify_content: align,
            padding: UiRect::axes(px(12), px(3)),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
    if row.action.is_some() {
        line.insert(Choice(number));
    }
    line.with_child((text(&row.text, 15.0, colour, justify), Pickable::IGNORE));
}

/// The slots of the pack, and below them what is in the selected one.
pub(super) fn grid(panel: &mut ChildSpawnerCommands, slots: &[Row], art: &Art) {
    panel
        .spawn(Node {
            width: px((SLOT_SIZE + 4.0) * SLOTS_IN_A_ROW as f32),
            flex_shrink: 0.0,
            flex_wrap: FlexWrap::Wrap,
            align_self: AlignSelf::Center,
            row_gap: px(4),
            column_gap: px(4),
            ..default()
        })
        .with_children(|grid| {
            for (i, row) in slots.iter().enumerate() {
                let Some(slot) = row.slot else { continue };
                let mut field = grid.spawn((
                    Node {
                        width: px(SLOT_SIZE),
                        height: px(SLOT_SIZE),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(px(if slot.is_marked { 2 } else { 1 })),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::from(if slot.is_marked {
                        GOLD
                    } else {
                        Color::srgb(0.24, 0.25, 0.3)
                    }),
                ));
                if row.can_be_selected() {
                    field.insert(Choice(i));
                }
                field.with_children(|field| slot_content(field, slot, art));
            }
        });
    panel
        .spawn(Node {
            width: percent(100),
            min_height: px(30),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            margin: UiRect::vertical(px(6)),
            ..default()
        })
        .with_child((Caption, text("", 15.0, GOLD, Justify::Center)));
}

pub(super) fn slot_content(field: &mut ChildSpawnerCommands, slot: Slotted, art: &Art) {
    let (image, width, height) = match slot.thing {
        Thing::Nothing => return,
        // Weapons are drawn lying down and longer than high.
        Thing::Weapon(weapon) => (&art.weapons[&weapon], px(44), auto()),
        Thing::HealthPotion => (&art.health_potion, px(36), px(36)),
        Thing::ManaPotion => (&art.mana_potion, px(36), px(36)),
        Thing::Apple => (&art.apple, px(36), px(36)),
        Thing::Item(icon) => (&art.items[&icon], px(36), px(36)),
        Thing::Trophy(trophy) => (&art.trophies[&trophy], px(36), px(36)),
        Thing::Skill(skill) => (&art.skills[&skill], px(36), px(36)),
    };
    field.spawn((
        ImageNode::new(image.clone()).with_color(if slot.is_faint { FAINT } else { Color::WHITE }),
        Node {
            width,
            height,
            ..default()
        },
        Pickable::IGNORE,
    ));
    if let Some(count) = slot.count {
        field.spawn((
            text(&count.to_string(), 13.0, PALE, Justify::Right),
            Node {
                position_type: PositionType::Absolute,
                right: px(4),
                bottom: px(1),
                ..default()
            },
            TextShadow::default(),
            Pickable::IGNORE,
        ));
    }
}

/// A sheet with something written on it.
pub(super) fn paper(panel: &mut ChildSpawnerCommands, writing: &str) {
    panel
        .spawn((
            Node {
                width: percent(86),
                padding: UiRect::axes(px(30), px(22)),
                margin: UiRect::bottom(px(12)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.84, 0.77, 0.61)),
        ))
        .with_child(text(
            writing,
            16.0,
            Color::srgb(0.2, 0.14, 0.1),
            Justify::Left,
        ));
}

pub(super) fn thing_picture(panel: &mut ChildSpawnerCommands, image: &Handle<Image>) {
    panel.spawn((
        ImageNode::new(image.clone()),
        Node {
            height: px(64),
            margin: UiRect::bottom(px(10)),
            ..default()
        },
    ));
}

pub(super) fn text(content: &str, size: f32, colour: Color, justify: Justify) -> impl Bundle {
    (
        Text::new(content),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(colour),
        TextLayout {
            justify,
            ..default()
        },
    )
}

pub(super) fn hero_picture(
    panel: &mut ChildSpawnerCommands,
    look: &Look,
    images: &mut Assets<Image>,
) {
    let poses = Poses::of(look, images);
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

/// Others speak from the left, the hero from the right.
pub(super) fn speech_bubble(
    panel: &mut ChildSpawnerCommands,
    speech: &Speech,
    art: &Art,
    images: &mut Assets<Image>,
) {
    let (face, colour, direction, justify) = match speech.speaker {
        Speaker::Person(person) => (
            art.people[&person].pose(false, 0),
            GOLD,
            FlexDirection::Row,
            Justify::Left,
        ),
        Speaker::Hero(gender, race, class) => (
            Poses::of(&Look::hero(gender, race, class), images).pose(false, 0),
            BLUE,
            FlexDirection::RowReverse,
            Justify::Right,
        ),
    };
    panel
        .spawn(Node {
            width: percent(100),
            flex_direction: direction,
            align_items: AlignItems::FlexStart,
            column_gap: px(14),
            margin: UiRect::bottom(px(12)),
            ..default()
        })
        .with_children(|line| {
            line.spawn((
                ImageNode {
                    image: face,
                    // Head and shoulders.
                    rect: Some(Rect::new(0.0, 0.0, 18.0, 16.0)),
                    ..default()
                },
                Node {
                    width: px(18 * 4),
                    height: px(16 * 4),
                    flex_shrink: 0.0,
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.1, 0.11, 0.15)),
                BorderColor::from(colour),
            ));
            line.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                row_gap: px(4),
                ..default()
            })
            .with_children(|column| {
                for (content, size, colour) in
                    [(&speech.name, 16.0, colour), (&speech.text, 15.0, PALE)]
                {
                    column.spawn(text(content, size, colour, justify));
                }
            });
        });
}
