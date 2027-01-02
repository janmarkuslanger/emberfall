//! The small animals of the streets. All of them look to the right.

use super::canvas::{Canvas, Rgb, shade};

const EYE: Rgb = [24, 20, 24];
const BEAK: Rgb = [226, 160, 62];

/// Fur and belly of cats: a red one, a grey one and a black one.
pub const CATS: [(Rgb, Rgb); 3] = [
    ([196, 122, 62], [232, 196, 150]),
    ([132, 132, 142], [200, 200, 206]),
    ([56, 52, 62], [92, 88, 98]),
];

/// Fur and ears of dogs.
pub const DOGS: [(Rgb, Rgb); 3] = [
    ([172, 128, 82], [110, 74, 48]),
    ([206, 198, 184], [120, 88, 62]),
    ([84, 72, 66], [52, 44, 42]),
];

/// Feathers of hens.
pub const HENS: [Rgb; 2] = [[232, 226, 214], [170, 92, 52]];

pub fn cat((fur, belly): (Rgb, Rgb), step: usize) -> Canvas {
    let mut c = Canvas::new(20, 15);
    let shift = [0, 1, -1][step];
    for (x, by) in [(5, shift), (7, -shift), (12, shift), (14, -shift)] {
        c.rect(x + by, 10, 1, 4, shade(fur, 0.8));
    }
    c.rect(4, 7, 11, 4, fur);
    c.rect(6, 10, 7, 1, belly);
    // The tail stands up when it is in a good mood.
    c.line((4, 8), (2, 3), fur);
    c.set(3, 2, shade(fur, 1.25));
    c.rect(13, 4, 5, 5, fur);
    c.set(13, 3, fur);
    c.set(17, 3, fur);
    c.set(16, 6, EYE);
    c.set(18, 7, belly);
    for x in [6, 9, 11] {
        c.rect(x, 7, 1, 2, shade(fur, 0.75));
    }
    c.outline()
}

pub fn dog((fur, ear): (Rgb, Rgb), step: usize) -> Canvas {
    let mut c = Canvas::new(25, 19);
    let shift = [0, 2, -2][step];
    for (x, by) in [(6, shift), (8, -shift), (15, shift), (17, -shift)] {
        c.line((x, 11), (x + by, 17), shade(fur, 0.8));
        c.line((x + 1, 11), (x + 1 + by, 17), shade(fur, 0.8));
    }
    c.ellipse((11.5, 10.0), (7.5, 3.6), fur);
    c.line((4, 8), (1, 4 + step as i32 % 2), fur);
    c.line((5, 8), (2, 4 + step as i32 % 2), fur);
    c.ellipse((18.5, 6.5), (3.6, 3.4), fur);
    c.rect(20, 6, 4, 3, shade(fur, 1.15));
    c.set(23, 6, EYE);
    c.set(20, 5, EYE);
    c.rect(16, 4, 2, 5, ear);
    c.rect(14, 9, 3, 1, [170, 52, 46]);
    c.outline()
}

pub fn hen(feathers: Rgb, step: usize) -> Canvas {
    let mut c = Canvas::new(14, 14);
    let shift = [0, 1, -1][step];
    c.rect(5 + shift, 10, 1, 3, BEAK);
    c.rect(8 - shift, 10, 1, 3, BEAK);
    c.ellipse((6.5, 7.5), (4.5, 3.5), feathers);
    c.triangle((1.0, 2.5), (1.5, 8.0), (5.0, 7.0), shade(feathers, 0.8));
    c.ellipse((7.0, 8.0), (2.5, 1.5), shade(feathers, 0.8));
    c.rect(9, 3, 3, 4, feathers);
    c.rect(9, 1, 2, 2, [200, 48, 44]);
    c.set(12, 5, BEAK);
    c.set(11, 4, EYE);
    c.outline()
}

/// What a pigeon can be seen doing.
#[derive(Clone, Copy, PartialEq)]
pub enum Pigeon {
    Looking,
    Pecking,
    WingsUp,
    WingsDown,
}

pub fn pigeon(pose: Pigeon) -> Canvas {
    let (grey, dark): (Rgb, Rgb) = ([138, 142, 158], [84, 88, 106]);
    let neck = [88, 134, 122];
    let mut c = Canvas::new(13, 12);
    match pose {
        Pigeon::Looking | Pigeon::Pecking => {
            c.rect(5, 9, 1, 2, [196, 96, 84]);
            c.rect(7, 9, 1, 2, [196, 96, 84]);
            c.ellipse((5.5, 7.0), (3.8, 2.2), grey);
            c.rect(1, 6, 3, 2, dark);
            c.rect(4, 6, 3, 1, dark);
            let (x, y) = if pose == Pigeon::Looking {
                (8, 3)
            } else {
                (9, 7)
            };
            c.rect(x - 1, y + 1, 2, 3, neck);
            c.rect(x, y, 2, 2, grey);
            c.set(x + 2, y + 1, BEAK);
            c.set(x + 1, y, EYE);
        }
        Pigeon::WingsUp | Pigeon::WingsDown => {
            c.ellipse((6.0, 6.5), (4.0, 1.6), grey);
            c.rect(9, 5, 2, 2, neck);
            c.set(11, 6, BEAK);
            let tip = if pose == Pigeon::WingsUp { 1.0 } else { 11.0 };
            c.triangle((4.0, 6.5), (8.0, 6.5), (3.0, tip), [196, 200, 212]);
            c.rect(1, 6, 2, 1, dark);
        }
    }
    c.outline()
}

/// What people carry through the streets on their shoulders.
pub fn loads() -> [Canvas; 3] {
    let mut sack = Canvas::new(11, 10);
    sack.ellipse((5.5, 5.5), (4.5, 3.5), [186, 160, 112]);
    sack.ellipse((4.5, 4.5), (2.0, 1.4), [212, 188, 142]);
    sack.rect(8, 2, 2, 2, [140, 112, 74]);
    let mut basket = Canvas::new(12, 11);
    for (x, fruit) in [(2, [198, 60, 48]), (5, [226, 168, 58]), (7, [122, 160, 66])] {
        basket.rect(x, 2, 3, 3, fruit);
    }
    basket.rect(1, 5, 10, 5, [150, 108, 62]);
    basket.rect(1, 5, 10, 1, [194, 150, 94]);
    basket.rect(1, 7, 10, 1, [112, 78, 46]);
    let mut crate_ = Canvas::new(12, 10);
    crate_.rect(1, 1, 10, 8, [140, 102, 64]);
    crate_.rect(1, 1, 10, 1, [184, 142, 92]);
    crate_.line((1, 8), (10, 1), [98, 68, 42]);
    crate_.rect(1, 8, 10, 1, [98, 68, 42]);
    [sack.outline(), basket.outline(), crate_.outline()]
}
