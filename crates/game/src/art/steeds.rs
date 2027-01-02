//! Horses with a saddle, seen from all sides, and with room for somebody on their back.

use super::canvas::{Canvas, Rgb, shade};
use super::creatures::{HORSES, horse};

const CLOTH: Rgb = [134, 44, 46];
const TRIM: Rgb = [222, 180, 84];
const LEATHER: Rgb = [96, 60, 38];
const BOOT: Rgb = [58, 42, 36];
const TROUSERS: Rgb = [74, 66, 72];
const HOOF: Rgb = [36, 30, 30];
const DARK: Rgb = [20, 18, 22];

const WIDTH: i32 = 52;
const HEIGHT: i32 = 42;
const MIDDLE: i32 = WIDTH / 2;
/// How much of the picture is closer to whoever looks at it than the point a horse stands on.
pub const APRON: f32 = 6.0;
/// How far above the ground the feet of a rider are.
pub const SADDLE: f32 = 13.0;

/// From where one looks at a horse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// From the side, heading east.
    Side,
    /// Heading south, towards whoever looks at it.
    Front,
    /// Heading north.
    Back,
}

/// Where the picture of a horse without a saddle goes.
const CORNER: (i32, i32) = (8, 2);

/// A saddled horse at a step of its gallop. From the side, it goes behind the rider; from the front
/// and from behind, it hides their legs and has boots of its own.
pub fn steed(number: usize, view: View, step: usize) -> Canvas {
    let (coat, mane) = HORSES[number % HORSES.len()];
    match view {
        View::Side => {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            let bare = horse((coat, mane), step);
            c.paste(&bare, (0, 0, bare.width, bare.height), CORNER);
            saddle(&mut c);
            c
        }
        View::Front => from_the_front(coat, mane, step),
        View::Back => from_behind(coat, mane, step),
    }
}

/// The near side of a horse that heads east, with the leg of the rider on it.
pub fn flank(number: usize) -> Canvas {
    let (coat, mane) = HORSES[number % HORSES.len()];
    let bare = horse((coat, mane), 0);
    let mut c = Canvas::new(WIDTH, HEIGHT);
    // Only the barrel: what moves is left to the picture behind the rider.
    let barrel = (12, 15, 13, 9);
    c.paste(&bare, barrel, (CORNER.0 + barrel.0, CORNER.1 + barrel.1));
    saddle(&mut c);
    c.rect(MIDDLE - 2, 16, 5, 8, TROUSERS);
    c.rect(MIDDLE - 2, 16, 1, 8, shade(TROUSERS, 0.7));
    c.rect(MIDDLE - 2, 23, 5, 5, BOOT);
    c.rect(MIDDLE + 2, 26, 3, 2, BOOT);
    c.rect(MIDDLE - 2, 23, 5, 1, shade(BOOT, 1.6));
    c.rect(MIDDLE - 1, 28, 5, 1, [150, 150, 160]);
    c
}

/// A cloth with a saddle on it, and the reins.
fn saddle(c: &mut Canvas) {
    c.rect(MIDDLE - 6, 15, 13, 9, CLOTH);
    c.rect(MIDDLE - 6, 23, 13, 1, TRIM);
    c.rect(MIDDLE - 6, 15, 1, 9, TRIM);
    c.rect(MIDDLE + 6, 15, 1, 9, TRIM);
    c.rect(MIDDLE - 5, 13, 11, 3, LEATHER);
    c.rect(MIDDLE - 6, 12, 3, 3, shade(LEATHER, 1.25));
    c.rect(MIDDLE + 4, 12, 2, 2, shade(LEATHER, 1.25));
    // From the bit to the hands.
    c.line((MIDDLE + 5, 13), (MIDDLE + 17, 12), LEATHER);
    c.line((MIDDLE + 15, 7), (MIDDLE + 17, 12), LEATHER);
}

/// Two legs close to whoever looks. In a gallop, one of them is in the air.
fn legs(c: &mut Canvas, coat: Rgb, step: usize) {
    let lifted = [0, 4, 0];
    for (i, x) in [MIDDLE - 7, MIDDLE + 3].into_iter().enumerate() {
        let up = lifted[(step + 3 * i - i) % 3];
        let colour = shade(coat, 0.9);
        c.rect(x, 28, 4, 11 - up, colour);
        c.rect(x, 28, 1, 11 - up, shade(coat, 0.65));
        c.rect(x, 39 - up, 4, 2, HOOF);
    }
}

fn from_the_front(coat: Rgb, mane: Rgb, step: usize) -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    let dark = shade(coat, 0.62);
    let middle = MIDDLE as f32;
    // The legs at the back.
    for x in [MIDDLE - 5, MIDDLE + 2] {
        c.rect(x, 24, 3, 11, dark);
        c.rect(x, 34, 3, 2, HOOF);
    }
    c.ellipse((middle, 22.0), (10.0, 7.5), dark);
    c.rect(MIDDLE - 9, 17, 18, 7, CLOTH);
    c.rect(MIDDLE - 9, 23, 18, 1, TRIM);
    legs(&mut c, coat, step);
    c.ellipse((middle, 24.0), (7.5, 7.5), shade(coat, 0.8));
    boots(&mut c);
    // The reins.
    for side in [-1, 1] {
        c.line((MIDDLE + 4 * side, 23), (MIDDLE + 7 * side, 15), LEATHER);
    }
    let mut c = c.outline();
    // Nods with every other step.
    let head = head(coat, mane);
    let corner = (MIDDLE - head.width / 2, 8 + (step == 1) as i32);
    c.paste(&head, (0, 0, head.width, head.height), corner);
    c
}

/// A head that looks at whoever looks at it, with an outline of its own.
fn head(coat: Rgb, mane: Rgb) -> Canvas {
    let mut c = Canvas::new(14, 23);
    let light = shade(coat, 1.15);
    for x in [2, 9] {
        c.rect(x, 1, 3, 5, coat);
        c.rect(x + 1, 2, 1, 3, shade(coat, 0.6));
    }
    c.rect(3, 5, 8, 7, coat);
    c.rect(4, 12, 6, 5, coat);
    c.rect(6, 7, 2, 10, light);
    c.rect(3, 17, 8, 4, shade(coat, 0.75));
    c.rect(4, 21, 6, 1, shade(coat, 0.6));
    c.rect(5, 3, 4, 6, mane);
    c.rect(6, 9, 2, 2, mane);
    for (x, eye) in [(3, 3), (10, 10)] {
        c.rect(x, 9, 1, 2, DARK);
        c.set(eye, 8, shade(coat, 0.6));
    }
    for x in [4, 8] {
        c.rect(x, 18, 2, 1, DARK);
    }
    c.rect(3, 15, 8, 1, LEATHER);
    c.outline()
}

fn from_behind(coat: Rgb, mane: Rgb, step: usize) -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    let middle = MIDDLE as f32;
    c.rect(MIDDLE - 9, 17, 18, 7, CLOTH);
    legs(&mut c, coat, step);
    c.ellipse((middle, 23.5), (8.5, 7.5), coat);
    c.ellipse((middle - 2.0, 20.0), (4.5, 2.6), shade(coat, 1.2));
    c.rect(MIDDLE - 9, 17, 18, 2, CLOTH);
    c.rect(MIDDLE - 9, 19, 18, 1, TRIM);
    boots(&mut c);
    // The tail swings.
    let swing = [0, -2, 2][step % 3];
    c.ellipse((middle, 21.0), (2.0, 2.5), mane);
    for x in -1..=1 {
        c.line((MIDDLE + x, 21), (MIDDLE + x + swing, 34 - x.abs()), mane);
    }
    c.line((MIDDLE, 22), (MIDDLE + swing, 33), shade(mane, 1.3));
    c.outline()
}

/// The feet of the rider on both sides, when one looks along the horse.
fn boots(c: &mut Canvas) {
    for x in [MIDDLE - 10, MIDDLE + 7] {
        c.rect(x, 15, 3, 7, TROUSERS);
        c.rect(x, 21, 3, 6, BOOT);
        c.rect(x, 27, 3, 1, [150, 150, 160]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_horse_looks_different_from_every_side_and_at_every_step() {
        let mut seen = HashSet::new();
        for number in 0..HORSES.len() {
            for view in [View::Side, View::Front, View::Back] {
                for step in 0..3 {
                    let picture = steed(number, view, step).into_figure();
                    assert!(
                        seen.insert(picture.data.unwrap()),
                        "{number} {view:?} {step}"
                    );
                }
            }
        }
    }
}
