//! The building blocks of a menu page.

use bevy::prelude::*;
use emberfall_core::weapon::WeaponKind;

use super::pages::{Page, Prose, Row, SLOTS_IN_A_ROW, Slotted, Tab, Thing};
use crate::art::{Art, Look, Poses};
use crate::controls::Bindings;

pub const SLOT_SIZE: f32 = 52.0;
pub(super) const PALE: Color = Color::srgb(0.88, 0.88, 0.84);
pub(super) const DIM: Color = Color::srgb(0.56, 0.57, 0.6);
pub(super) const GOLD: Color = Color::srgb(0.93, 0.79, 0.47);
/// What makes the picture of something the hero does not have look far away.
const FAINT: Color = Color::srgba(0.45, 0.47, 0.55, 0.4);
pub(super) const BLUE: Color = Color::srgb(0.55, 0.75, 0.95);

/// A selectable line and its position among the rows of the page.
#[derive(Component)]
pub(super) struct Choice(pub usize);

/// Leads to another page beside the open one.
#[derive(Component)]
pub(super) struct Sideways(pub Page);

/// Says what is in the selected slot of the pack.
#[derive(Component)]
pub(super) struct Caption;

pub(super) fn line(
    panel: &mut ChildSpawnerCommands,
    number: usize,
    row: &Row,
    is_prose: bool,
    art: &Art,
) {
    if let Some(prose) = row.prose {
        return paragraph(panel, number, row, prose);
    }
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
            align_items: if row.icon.is_some() {
                AlignItems::Center
            } else {
                AlignItems::default()
            },
            column_gap: px(10),
            padding: UiRect::axes(px(12), px(3)),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
    if row.can_be_selected() {
        line.insert(Choice(number));
    }
    line.with_children(|line| {
        if let Some(thing) = row.icon {
            // As wide for everything, so that the texts stand below each other.
            line.spawn((
                Node {
                    width: px(40),
                    height: px(32),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|field| picture(field, thing, art, 30.0, Color::WHITE));
        }
        if let Some(is_filled) = row.point {
            line.spawn(point(is_filled));
        }
        if row.detail.is_empty() {
            line.spawn((text(&row.text, 15.0, colour, justify), Pickable::IGNORE));
            return;
        }
        line.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|lines| {
            for (words, size, colour) in [(&row.text, 15.0, colour), (&row.detail, 13.0, DIM)] {
                lines.spawn((text(words, size, colour, justify), Pickable::IGNORE));
            }
        });
    });
}

/// Filled with gold for what is chosen, an empty ring for what could be.
fn point(is_filled: bool) -> impl Bundle {
    const SIZE: f32 = 10.0;
    (
        Node {
            width: px(SIZE),
            height: px(SIZE),
            flex_shrink: 0.0,
            // In the middle of the first line of text.
            margin: UiRect::top(px(4)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(SIZE / 2.0)),
            ..default()
        },
        BackgroundColor(if is_filled { GOLD } else { Color::NONE }),
        BorderColor::from(if is_filled { GOLD } else { DIM }),
        Pickable::IGNORE,
    )
}

/// Something to read. The cursor stops at every paragraph, so that long texts can be scrolled.
fn paragraph(panel: &mut ChildSpawnerCommands, number: usize, row: &Row, prose: Prose) {
    let is_heading = prose == Prose::Heading;
    let (name, colour) = match prose {
        Prose::Heading => (None, GOLD),
        Prose::Told if row.is_bright => (None, PALE),
        Prose::Told => (None, DIM),
        Prose::Said(name) => (Some((name, GOLD)), PALE),
        Prose::Answered => (Some(("You", BLUE)), PALE),
    };
    let mut line = panel.spawn((
        Node {
            width: percent(100),
            flex_shrink: 0.0,
            column_gap: px(10),
            padding: UiRect::axes(px(12), px(3)),
            margin: UiRect::top(px(if is_heading { 10 } else { 0 })),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
    if row.can_be_selected() {
        line.insert(Choice(number));
    }
    line.with_children(|line| {
        if let Some((name, colour)) = name {
            line.spawn((
                text(name, 15.0, colour, Justify::Left),
                Node {
                    width: px(96),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ));
        }
        line.spawn((
            text(
                &row.text,
                if is_heading { 14.0 } else { 15.0 },
                colour,
                Justify::Left,
            ),
            Node {
                flex_shrink: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ));
    });
}

/// The pages beside each other, with the open one marked.
pub(super) fn tabs(panel: &mut ChildSpawnerCommands, tabs: &[Tab]) {
    panel
        .spawn(Node {
            flex_shrink: 0.0,
            column_gap: px(6),
            margin: UiRect::bottom(px(8)),
            ..default()
        })
        .with_children(|row| {
            for tab in tabs {
                let (words, edge) = if tab.is_open {
                    (GOLD, GOLD)
                } else {
                    (DIM, Color::srgb(0.24, 0.25, 0.3))
                };
                row.spawn((
                    Sideways(tab.page.clone()),
                    Node {
                        padding: UiRect::axes(px(18), px(5)),
                        border: UiRect::bottom(px(2)),
                        ..default()
                    },
                    BackgroundColor(if tab.is_open {
                        Color::srgba(0.93, 0.79, 0.47, 0.1)
                    } else {
                        Color::NONE
                    }),
                    BorderColor::from(edge),
                ))
                .with_child((
                    text(&tab.label, 16.0, words, Justify::Center),
                    Pickable::IGNORE,
                ));
            }
        });
}

/// The slots of the pack, and below them what is in the selected one.
pub(super) fn grid(
    panel: &mut ChildSpawnerCommands,
    slots: &[Row],
    art: &Art,
    bindings: &Bindings,
) {
    let is_at_hand = |row: &Row| row.slot.is_some_and(|slot| slot.is_at_hand);
    let at_hand = slots.iter().position(is_at_hand);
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
                // What is at hand begins a part of its own.
                if at_hand == Some(i) {
                    grid.spawn((
                        text("At hand", 13.0, DIM, Justify::Left),
                        Node {
                            width: percent(100),
                            margin: UiRect::top(px(6)),
                            ..default()
                        },
                    ));
                }
                let mut field = grid.spawn((slot_frame(slot), BackgroundColor(Color::NONE)));
                if row.can_be_selected() {
                    field.insert(Choice(i));
                }
                field.with_children(|field| slot_content(field, slot, art, bindings));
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

/// The field of a slot, without what is in it.
pub fn slot_frame(slot: Slotted) -> impl Bundle {
    (
        Node {
            width: px(SLOT_SIZE),
            height: px(SLOT_SIZE),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(if slot.is_marked { 2 } else { 1 })),
            ..default()
        },
        BorderColor::from(if slot.is_marked {
            GOLD
        } else {
            Color::srgb(0.24, 0.25, 0.3)
        }),
    )
}

/// What lies in a slot, how much of it there is, and the key for it.
pub fn slot_content(
    field: &mut ChildSpawnerCommands,
    slot: Slotted,
    art: &Art,
    bindings: &Bindings,
) {
    let mut note = |content: &str, size: f32, place: Node| {
        field.spawn((
            text(content, size, PALE, Justify::Left),
            Node {
                position_type: PositionType::Absolute,
                ..place
            },
            TextShadow {
                offset: Vec2::splat(1.0),
                color: Color::BLACK,
            },
            // In front of the picture, which comes later.
            ZIndex(1),
            Pickable::IGNORE,
        ));
    };
    if let Some(count) = slot.count {
        let place = Node {
            right: px(4),
            bottom: px(1),
            ..default()
        };
        note(&count.to_string(), 13.0, place);
    }
    if let Some(control) = slot.key {
        let place = Node {
            left: px(3),
            top: px(1),
            max_width: percent(100),
            ..default()
        };
        note(bindings.label(control), 11.0, place);
    }
    let colour = if slot.is_faint { FAINT } else { Color::WHITE };
    picture(field, slot.thing, art, 36.0, colour);
}

/// What a thing looks like. Most are squares of a size; long ones reach a little further.
fn picture(field: &mut ChildSpawnerCommands, thing: Thing, art: &Art, size: f32, colour: Color) {
    let square = (px(size), px(size));
    let (image, (width, height)) = match thing {
        Thing::Nothing => return,
        // Bows stand upright, all other weapons lie.
        Thing::Weapon(weapon) if weapon.stats().kind == WeaponKind::Bow => {
            (&art.weapons[&weapon], (auto(), px(size * 1.05)))
        }
        Thing::Weapon(weapon) => (&art.weapons[&weapon], (px(size * 1.22), auto())),
        Thing::Rope => (&art.rope, (px(size * 1.1), auto())),
        Thing::HealthPotion => (&art.health_potion, square),
        Thing::ManaPotion => (&art.mana_potion, square),
        Thing::Apple => (&art.apple, square),
        Thing::Item(icon) => (&art.items[&icon], square),
        Thing::Trophy(trophy) => (&art.trophies[&trophy], square),
        Thing::Skill(skill) => (&art.skills[&skill], square),
        Thing::Gold => (&art.coins, square),
        Thing::EmberOre => (&art.ember_ore, square),
        Thing::Hide => (&art.hide, square),
    };
    field.spawn((
        ImageNode::new(image.clone()).with_color(colour),
        Node {
            width,
            height,
            ..default()
        },
        Pickable::IGNORE,
    ));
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
