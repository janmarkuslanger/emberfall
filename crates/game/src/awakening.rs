//! How every run begins: the hero wakes in a grave by the north road and walks towards a fire. What
//! burns there has nothing to do with the grave. Nothing has to be done here, and nothing can be:
//! it plays once for every new hero.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use emberfall_core::noise::hash_unit;

use crate::art::{Canvas, Look, Poses, Rgb, shade};
use crate::menu::Menu;
use crate::{Scene, Session};

/// What is told, and for how many seconds each part is shown. The music follows the same times.
const STORY: [(f32, &str); 5] = [
    (
        5.5,
        "You died on the north road. Somebody buried you there, in the snow.",
    ),
    (
        6.5,
        "Tonight you opened your eyes.\nNobody had called, and nobody was there.",
    ),
    (5.0, "You do not know why.\nIt will have to wait."),
    (
        6.5,
        "There is a fire behind the hills.\nSomething flies away from it, to the north.",
    ),
    (
        6.5,
        "A bell is ringing, and people are shouting.\nGo and see what has happened.",
    ),
];
/// Seconds for a line to appear and to go again.
const FADE: f32 = 0.7;

/// The picture is drawn in this many pixels and as large as the window.
const WIDTH: i32 = 320;
const HEIGHT: i32 = 180;
/// Where the grave is, and the ground in front of it.
const GRAVE: i32 = 150;
const GROUND: i32 = 141;
const HERO: (f32, f32) = (36.0, 50.0);
const WYRM: (i32, i32) = (176, 84);
/// Where the village burns, behind the hills, and how large the wyrm seems from here.
const FIRE: (f32, f32) = (280.0, 108.0);
const FAR: f32 = 0.5;
const GLOW: i32 = 96;
const FLAKES: usize = 56;

#[derive(Resource, Default)]
struct Elapsed(f32);

#[derive(Component)]
struct Line;

/// A part of the picture that changes as the story goes on.
#[derive(Component)]
enum Part {
    Wyrm([Handle<Image>; 2]),
    /// The dark before the first line and after the last one.
    Shadow,
    Hero(Poses),
    Earth,
    Glow,
    Village,
    /// The light of the fire over the village.
    Fire,
    Flake(usize),
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Elapsed>()
        .add_systems(OnEnter(Scene::Awakening), raise_the_curtain)
        .add_systems(Update, tell.run_if(in_state(Scene::Awakening)));
}

/// When a part of the story begins.
fn start_of(part: usize) -> f32 {
    STORY[..part].iter().map(|(seconds, _)| seconds).sum()
}

fn end() -> f32 {
    start_of(STORY.len())
}

/// How far something is that begins at a time and takes a while, from 0 to 1.
fn progress(now: f32, from: f32, seconds: f32) -> f32 {
    ((now - from) / seconds).clamp(0.0, 1.0)
}

/// The line that is told at a time, and how clearly it is seen.
fn line_at(now: f32) -> Option<(&'static str, f32)> {
    let part = (0..STORY.len()).rfind(|part| start_of(*part) <= now)?;
    let (seconds, text) = STORY[part];
    let since = now - start_of(part);
    let clarity = (since / FADE).min((seconds - since) / FADE);
    (since < seconds).then_some((text, clarity.clamp(0.0, 1.0)))
}

/// A place on the picture, given in its pixels.
fn place(x: f32, y: f32, width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(x / WIDTH as f32 * 100.0),
        top: percent(y / HEIGHT as f32 * 100.0),
        width: percent(width / WIDTH as f32 * 100.0),
        height: percent(height / HEIGHT as f32 * 100.0),
        ..default()
    }
}

fn whole() -> Node {
    place(0.0, 0.0, WIDTH as f32, HEIGHT as f32)
}

const HIDDEN: Color = Color::srgba(1.0, 1.0, 1.0, 0.0);

fn raise_the_curtain(
    mut commands: Commands,
    session: Res<Session>,
    mut menu: ResMut<Menu>,
    mut elapsed: ResMut<Elapsed>,
    mut images: ResMut<Assets<Image>>,
) {
    menu.close();
    elapsed.0 = 0.0;
    let hero = &session.hero;
    let poses = Poses::of(&Look::hero(hero.gender, hero.race, hero.class), &mut images);
    let wyrm = [false, true].map(|up| images.add(wyrm(up).into_image()));
    let mut add = |canvas: Canvas| ImageNode::new(images.add(canvas.into_image()));
    let (sky, hill, village) = (add(sky()), add(hill()), add(village()));
    let (snow, earth) = (add(grave(false)), add(grave(true)));
    let (glow, fire) = (add(glow()), add(glow()));
    commands
        .spawn((
            DespawnOnExit(Scene::Awakening),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::BLACK),
            GlobalZIndex(20),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: percent(100),
                aspect_ratio: Some(WIDTH as f32 / HEIGHT as f32),
                flex_shrink: 0.0,
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|picture| {
                picture.spawn((sky, whole()));
                picture.spawn((
                    fire.with_color(HIDDEN),
                    Part::Fire,
                    place(FIRE.0 - 90.0, FIRE.1 - 60.0, 180.0, 120.0),
                ));
                let shape = place(-400.0, 8.0, WYRM.0 as f32, WYRM.1 as f32);
                picture.spawn((
                    ImageNode {
                        flip_x: true,
                        ..ImageNode::new(wyrm[0].clone())
                    },
                    Part::Wyrm(wyrm.clone()),
                    shape,
                ));
                picture.spawn((hill, whole()));
                picture.spawn((village.with_color(HIDDEN), Part::Village, whole()));
                picture.spawn((
                    ImageNode::new(poses.pose(false, 0)),
                    Part::Hero(poses),
                    place(0.0, 400.0, HERO.0, HERO.1),
                ));
                picture.spawn((snow, whole()));
                picture.spawn((earth.with_color(HIDDEN), Part::Earth, whole()));
                picture.spawn((
                    glow.with_color(HIDDEN),
                    Part::Glow,
                    place(0.0, 0.0, GLOW as f32, GLOW as f32),
                ));
                for flake in 0..FLAKES {
                    picture.spawn((
                        Part::Flake(flake),
                        place(0.0, 0.0, 1.0, 1.0),
                        BackgroundColor(Color::srgba(0.85, 0.9, 1.0, 0.7)),
                    ));
                }
                picture.spawn((Part::Shadow, whole(), BackgroundColor(Color::NONE)));
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: percent(3),
                min_height: px(76),
                padding: UiRect::horizontal(px(40)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_child((
                Line,
                Text::default(),
                TextFont {
                    font_size: FontSize::Px(26.0),
                    ..default()
                },
                TextColor(Color::NONE),
                TextLayout {
                    justify: Justify::Center,
                    ..default()
                },
            ));
        });
}

fn tell(
    time: Res<Time>,
    mut elapsed: ResMut<Elapsed>,
    mut scene: ResMut<NextState<Scene>>,
    mut line: Single<(&mut Text, &mut TextColor), With<Line>>,
    mut parts: Query<(
        &Part,
        &mut Node,
        Option<&mut ImageNode>,
        Option<&mut BackgroundColor>,
    )>,
) {
    elapsed.0 += time.delta_secs();
    let now = elapsed.0;
    if now >= end() {
        scene.set(Scene::Loading);
        return;
    }
    let (text, clarity) = line_at(now).unwrap_or_default();
    if line.0.0 != text {
        line.0.0 = text.into();
    }
    line.1.0 = Color::srgba(0.93, 0.92, 0.88, clarity);

    for (part, mut node, image, background) in &mut parts {
        match part {
            Part::Wyrm(frames) => {
                // Far away, from the fire to the mountains. It does not come near the grave.
                let flight = progress(now, start_of(3) + 0.6, 7.5);
                let size = FAR * (1.0 - 0.45 * flight);
                let (width, height) = (WYRM.0 as f32 * size, WYRM.1 as f32 * size);
                let x = FIRE.0 - width / 2.0 - flight * 150.0;
                let y = FIRE.1 - 30.0 - flight * 52.0 + 2.0 * (now * 2.4).sin();
                *node = place(x, y, width, height);
                if let Some(mut image) = image {
                    let clarity =
                        progress(now, start_of(3) + 0.6, 0.8) - progress(flight, 0.9, 0.1);
                    image.color = Color::WHITE.with_alpha(clarity);
                    let beat = usize::from((now * 1.5).fract() < 0.5);
                    image.image = frames[beat].clone();
                }
            }
            Part::Shadow => {
                let begin = 1.0 - progress(now, 0.0, 2.0);
                let over = progress(now, end() - 1.4, 1.2);
                if let Some(mut shade) = background {
                    shade.0 = Color::srgba(0.0, 0.0, 0.01, begin.max(over));
                }
            }
            Part::Hero(poses) => {
                let risen = progress(now, start_of(1) + 2.4, 3.4);
                let way = progress(now, start_of(4), 7.5);
                let is_rising = risen > 0.0 && risen < 1.0;
                let tremble = if is_rising { (now * 31.0).sin() } else { 0.0 };
                let feet = GROUND as f32 + 2.0 + (1.0 - risen) * 64.0;
                let x = GRAVE as f32 + way * 124.0 + tremble;
                *node = place(x - HERO.0 / 2.0, feet - HERO.1, HERO.0, HERO.1);
                if let Some(mut image) = image {
                    let step = [1, 0, 2, 0][(now * 7.0) as usize % 4];
                    image.image = poses.pose(false, if way > 0.0 { step } else { 0 });
                }
            }
            // The earth that somebody has pushed up from below.
            Part::Earth => tint(image, Color::WHITE, progress(now, start_of(1) + 1.0, 2.4)),
            Part::Village => tint(image, Color::WHITE, progress(now, start_of(3), 2.0)),
            Part::Fire => {
                let flicker = 1.0 + 0.1 * (now * 7.0).sin() * (now * 4.1).cos();
                tint(
                    image,
                    Color::WHITE,
                    progress(now, start_of(3), 2.5) * 0.9 * flicker,
                );
            }
            Part::Glow => {
                // The lantern that somebody left on the grave, and later in the hero's hand.
                let warmth = progress(now, 1.0, 2.5);
                let way = progress(now, start_of(4), 7.5);
                let flicker = 1.0 + 0.08 * (now * 9.0).sin() * (now * 5.3).cos();
                let light = warmth * 0.5 * flicker;
                let edge = GLOW as f32;
                let x = GRAVE as f32 + way * 124.0;
                let y = GROUND as f32 - 20.0;
                *node = place(x - edge / 2.0, y - edge / 2.0, edge, edge);
                tint(image, Color::WHITE, light);
            }
            Part::Flake(number) => {
                let chance = |salt| hash_unit(0x5E0, *number as i32, salt);
                let speed = 7.0 + chance(1) * 9.0;
                let y = (chance(2) * HEIGHT as f32 + now * speed) % HEIGHT as f32;
                let drift = 4.0 * (now * 0.7 + chance(3) * TAU).sin();
                let x = (chance(4) * WIDTH as f32 + now * 3.0 + drift) % WIDTH as f32;
                *node = place(x, y, 1.0, 1.0);
            }
        }
    }
}

fn tint(image: Option<Mut<ImageNode>>, colour: Color, alpha: f32) {
    if let Some(mut image) = image {
        image.color = colour.with_alpha(alpha.clamp(0.0, 1.0));
    }
}

fn mix(from: Rgb, to: Rgb, share: f32) -> Rgb {
    std::array::from_fn(|i| {
        (from[i] as f32 + (to[i] as f32 - from[i] as f32) * share.clamp(0.0, 1.0)) as u8
    })
}

/// Stars, and the mountains that the wyrm flies back to.
fn sky() -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            // In steps, like everything else that is drawn with few colours.
            let height = (y / 8) as f32 / (126.0 / 8.0);
            c.set(x, y, mix([16, 20, 42], [62, 72, 108], height));
            let chance = hash_unit(0x57A2, x, y);
            if y < 110 && chance > 0.9945 {
                let brightness = 0.55 + 0.45 * hash_unit(0x57A3, x, y);
                c.set(x, y, shade([236, 238, 250], brightness));
            }
        }
    }
    for (peak, top, slope, colour) in [
        (52.0, 42.0, 1.15, [34, 40, 66]),
        (128.0, 78.0, 1.7, [34, 40, 66]),
        (236.0, 66.0, 1.5, [34, 40, 66]),
        (300.0, 84.0, 1.9, [28, 33, 56]),
        (182.0, 92.0, 2.4, [28, 33, 56]),
        (8.0, 86.0, 2.0, [28, 33, 56]),
    ] {
        for x in 0..WIDTH {
            let jag = hash_unit(peak as u64, x / 3, 0) * 4.0;
            let ridge = top + (x as f32 - peak).abs() / slope + jag;
            for y in ridge as i32..HEIGHT {
                let is_snow = (y as f32) < ridge + 9.0 - (x as f32 - peak).abs() / 4.0;
                let lit = if is_snow { [96, 106, 142] } else { colour };
                c.set(
                    x,
                    y,
                    if is_snow && x as f32 > peak {
                        shade(lit, 0.75)
                    } else {
                        lit
                    },
                );
            }
        }
    }
    c
}

/// Snow in the night, darker towards the front, where the words stand.
fn snow_at(x: i32, y: i32) -> Rgb {
    let depth = (y - 112) as f32 / (HEIGHT - 112) as f32;
    let grain = 1.0 + 0.06 * (hash_unit(0x510, x / 2, y / 2) - 0.5);
    shade(mix([128, 140, 172], [22, 25, 40], depth * 1.15), grain)
}

fn hill() -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    let crest = |x: i32| 120.0 + 4.0 * (x as f32 / 38.0).sin() + 2.0 * (x as f32 / 13.0).cos();
    for x in 0..WIDTH {
        for y in crest(x) as i32..HEIGHT {
            c.set(x, y, snow_at(x, y));
        }
    }
    for (x, size) in [
        (18, 26),
        (38, 18),
        (62, 22),
        (84, 14),
        (206, 16),
        (224, 24),
        (312, 28),
    ] {
        let foot = crest(x) + 6.0;
        for tier in 0..3 {
            let (base, half) = (
                foot - 3.0 - (tier * size / 4) as f32,
                (size / 3 - tier * 2) as f32,
            );
            let middle = x as f32;
            let tip = (middle, base - size as f32 / 2.0);
            c.triangle(
                (middle - half, base),
                (middle + half, base),
                tip,
                [20, 30, 42],
            );
            c.triangle(
                (middle - half / 3.0, tip.1 + 4.0),
                (middle + half / 3.0, tip.1 + 4.0),
                tip,
                [110, 122, 152],
            );
        }
        c.rect(x - 1, foot as i32 - 3, 2, 4, [34, 28, 32]);
    }
    c
}

/// A few houses far away, with light in them.
fn village() -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    for (x, y) in [(262, 112), (276, 109), (290, 113)] {
        for dy in -8..14 {
            for dx in -8..18 {
                let distance = ((dx - 5) as f32 / 12.0).hypot((dy - 4) as f32 / 9.0);
                let alpha = (1.0 - distance).max(0.0) * 90.0;
                if alpha > 4.0 {
                    c.set_alpha(x + dx, y + dy, [255, 176, 84], alpha as u8);
                }
            }
        }
    }
    for (x, y) in [(262, 112), (276, 109), (290, 113)] {
        let (left, top) = (x as f32, y as f32);
        c.rect(x + 1, y + 4, 9, 6, [44, 34, 36]);
        c.triangle(
            (left - 1.0, top + 5.0),
            (left + 12.0, top + 5.0),
            (left + 5.5, top - 3.0),
            [112, 122, 150],
        );
        c.rect(x + 3, y + 6, 2, 2, [255, 206, 110]);
        c.rect(x + 7, y + 6, 2, 2, [255, 206, 110]);
    }
    c
}

/// The mound, and all the ground in front of it. Whoever is not yet awake lies behind this.
fn grave(is_open: bool) -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    if !is_open {
        for y in GROUND..HEIGHT {
            for x in 0..WIDTH {
                c.set(x, y, snow_at(x, y));
            }
        }
        // A board with nothing written on it.
        c.rect(GRAVE - 41, GROUND - 28, 3, 30, [58, 44, 40]);
        c.rect(GRAVE - 48, GROUND - 24, 17, 7, [78, 60, 50]);
        c.rect(GRAVE - 48, GROUND - 24, 17, 1, [170, 180, 206]);
        c.rect(GRAVE - 48, GROUND - 18, 17, 1, [48, 36, 34]);
    }
    let middle = GRAVE as f32;
    for y in GROUND - 12..GROUND + 14 {
        for x in GRAVE - 40..GRAVE + 40 {
            let out = ((x as f32 - middle) / 34.0).hypot((y - GROUND) as f32 / 11.0);
            let ragged = out + 0.16 * (hash_unit(0x6A, x / 2, y / 2) - 0.5);
            if is_open && ragged < 1.0 {
                let earth = mix([92, 66, 48], [46, 34, 30], (y - GROUND + 12) as f32 / 26.0);
                let grain = 0.85 + 0.3 * hash_unit(0x6B, x, y);
                c.set(x, y, shade(earth, grain));
            } else if !is_open && out < 1.0 && y < GROUND + 4 {
                let light = mix(
                    [176, 188, 214],
                    [88, 98, 128],
                    (y - GROUND + 12) as f32 / 16.0,
                );
                c.set(x, y, light);
            }
        }
    }
    for (dx, dy, size) in [
        (-24, 1, 5),
        (-13, -6, 4),
        (12, -6, 5),
        (25, 0, 4),
        (1, 3, 6),
        (-6, 5, 4),
    ] {
        let centre = (middle + dx as f32, (GROUND + dy) as f32);
        let radii = (size as f32, size as f32 * 0.7);
        c.ellipse(centre, radii, [66, 70, 84]);
        let top = if is_open {
            [96, 98, 110]
        } else {
            [186, 196, 220]
        };
        c.ellipse(
            (centre.0 - 0.5, centre.1 - 1.2),
            (radii.0 * 0.75, radii.1 * 0.5),
            top,
        );
    }
    c
}

fn glow() -> Canvas {
    let mut c = Canvas::new(GLOW, GLOW);
    let middle = GLOW as f32 / 2.0;
    for y in 0..GLOW {
        for x in 0..GLOW {
            let distance = (x as f32 + 0.5 - middle).hypot(y as f32 + 0.5 - middle) / middle;
            let light = (1.0 - distance).max(0.0).powi(2);
            c.set_alpha(x, y, [255, 150, 70], (light * 190.0) as u8);
        }
    }
    c
}

/// Only its outline, and the fire in it. It is drawn flying to the right.
fn wyrm(wings_up: bool) -> Canvas {
    const BLACK: Rgb = [4, 4, 9];
    const EMBER: Rgb = [255, 120, 40];
    let mut c = Canvas::new(WYRM.0, WYRM.1);
    let flap = if wings_up { -1.0 } else { 1.0 };
    let middle = 44.0;
    // The far wing, the near wing and the fingers in it.
    for (root, tip, colour) in [
        (104.0, (84.0, middle + flap * 32.0), [10, 10, 18]),
        (92.0, (50.0, middle + flap * 42.0), BLACK),
    ] {
        c.triangle((root + 16.0, middle), (root - 22.0, middle), tip, colour);
        for finger in 1..4 {
            let share = finger as f32 / 4.0;
            let end = (
                tip.0 - 16.0 + share * 10.0,
                tip.1 - flap * (6.0 + share * 30.0),
            );
            c.triangle((root - 4.0, middle), tip, end, colour);
        }
    }
    c.ellipse((96.0, middle), (26.0, 7.5), BLACK);
    for step in 0..60 {
        let share = step as f32 / 60.0;
        // The tail thins out behind it, the neck reaches ahead.
        let tail = (78.0 - share * 74.0, middle + (share * 5.0).sin() * 5.0);
        c.ellipse(tail, (4.0, 5.5 * (1.0 - share) + 0.8), BLACK);
        let neck = (
            116.0 + share * 34.0,
            middle - 1.0 - (share * PI * 0.8).sin() * 7.0,
        );
        c.ellipse(neck, (4.0, 4.8 - share * 1.6), BLACK);
    }
    c.triangle(
        (2.0, middle - 11.0),
        (2.0, middle + 2.0),
        (12.0, middle - 5.0),
        BLACK,
    );
    c.ellipse((155.0, middle - 5.0), (7.5, 4.2), BLACK);
    c.triangle(
        (158.0, middle - 8.0),
        (158.0, middle - 1.0),
        (172.0, middle - 2.5),
        BLACK,
    );
    c.triangle(
        (150.0, middle - 8.0),
        (156.0, middle - 8.0),
        (144.0, middle - 16.0),
        BLACK,
    );
    c.rect(157, middle as i32 - 7, 2, 1, EMBER);
    for x in 120..150 {
        let share = (x - 116) as f32 / 34.0;
        let y = middle - (share * PI * 0.8).sin() * 7.0;
        if x % 3 != 0 {
            c.set_alpha(x, y as i32 + 1, EMBER, 130);
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_can_be_read_in_its_time_and_the_story_is_short() {
        for (seconds, text) in STORY {
            let a_second = text.len() as f32 / (seconds - FADE);
            assert!(a_second < 14.5, "{a_second} letters a second: {text}");
            // The built-in font only covers ASCII.
            assert!(text.is_ascii());
        }
        assert!(end() <= 32.0);
    }

    #[test]
    fn lines_follow_each_other_without_a_gap() {
        for (part, (seconds, text)) in STORY.into_iter().enumerate() {
            let middle = start_of(part) + seconds / 2.0;
            assert_eq!(line_at(middle), Some((text, 1.0)));
        }
        assert_eq!(line_at(end()), None);
    }
}
