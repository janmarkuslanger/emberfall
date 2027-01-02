use super::canvas::{Canvas, Rgb, shade};

/// A wolf in profile, facing right.
pub fn wolf(step: usize) -> Canvas {
    let fur: Rgb = [112, 116, 128];
    let dark = shade(fur, 0.65);
    let mut c = Canvas::new(26, 18);
    let stride: [i32; 4] = match step {
        1 => [-2, 1, -1, 2],
        2 => [1, -2, 2, -1],
        _ => [0, 0, 0, 0],
    };
    for (i, shift) in stride.into_iter().enumerate() {
        let x = [6, 8, 15, 17][i];
        let colour = if i % 2 == 0 { dark } else { fur };
        c.line((x, 10), (x + shift, 16), colour);
        c.line((x + 1, 10), (x + 1 + shift, 16), colour);
    }
    c.ellipse((12.0, 9.0), (7.5, 3.8), fur);
    c.ellipse((17.0, 7.5), (3.5, 3.5), shade(fur, 0.85));
    c.ellipse((11.0, 11.0), (5.0, 1.8), shade(fur, 1.3));
    c.triangle((5.0, 7.0), (0.5, 11.0), (6.5, 10.0), dark);
    c.ellipse((19.5, 5.5), (3.0, 2.8), fur);
    c.rect(21, 6, 4, 2, shade(fur, 1.2));
    c.set(24, 6, [20, 18, 22]);
    c.triangle((17.0, 4.0), (18.0, 0.8), (19.5, 3.5), dark);
    c.triangle((19.0, 3.5), (20.5, 0.8), (21.5, 4.0), dark);
    c.set(20, 5, [250, 210, 90]);
    c.outline()
}

/// The colours of horses: coat and mane.
pub const HORSES: [(Rgb, Rgb); 3] = [
    ([138, 84, 50], [62, 38, 28]),
    ([168, 168, 172], [226, 224, 216]),
    ([70, 58, 58], [34, 28, 32]),
];

/// A horse in profile, facing right.
pub fn horse((coat, mane): (Rgb, Rgb), step: usize) -> Canvas {
    let dark = shade(coat, 0.68);
    let mut c = Canvas::new(42, 34);
    let stride: [i32; 4] = match step {
        1 => [-2, 2, -2, 2],
        2 => [2, -2, 2, -2],
        _ => [0, 0, 0, 0],
    };
    for (i, shift) in stride.into_iter().enumerate() {
        let x = [9, 12, 23, 26][i];
        let colour = if i % 2 == 0 { dark } else { coat };
        for side in 0..3 {
            c.line((x + side, 20), (x + side + shift, 31), colour);
        }
        c.rect(x + shift, 31, 3, 2, [36, 30, 30]);
    }
    c.line((7, 14), (4, 24), mane);
    c.line((6, 14), (3, 23), mane);
    c.line((6, 13), (3, 20), mane);
    c.ellipse((18.0, 17.0), (11.5, 6.0), coat);
    c.ellipse((18.0, 20.5), (8.5, 2.2), dark);
    c.ellipse((16.0, 13.5), (7.0, 1.8), shade(coat, 1.18));
    // Neck and head.
    for shift in 0..7 {
        c.line((23 + shift, 17), (28 + shift / 2, 6), coat);
    }
    for shift in 0..3 {
        c.line((22 + shift, 13), (27 + shift, 4), mane);
    }
    c.ellipse((32.0, 7.0), (4.0, 3.2), coat);
    c.rect(33, 6, 6, 5, coat);
    c.rect(37, 7, 3, 4, shade(coat, 0.8));
    c.set(38, 8, [22, 18, 20]);
    c.triangle((29.0, 5.0), (30.0, 0.8), (32.0, 4.5), coat);
    c.rect(33, 5, 1, 2, [20, 18, 22]);
    c.outline()
}

pub fn bear(step: usize) -> Canvas {
    let fur: Rgb = [92, 66, 48];
    let dark = shade(fur, 0.65);
    let mut c = Canvas::new(36, 25);
    let stride: [i32; 4] = match step {
        1 => [-2, 1, -1, 2],
        2 => [1, -2, 2, -1],
        _ => [0, 0, 0, 0],
    };
    for (i, shift) in stride.into_iter().enumerate() {
        let x = [6, 10, 20, 24][i];
        c.rect(x + shift, 14, 4, 9, if i % 2 == 0 { dark } else { fur });
    }
    c.ellipse((15.0, 11.5), (12.0, 7.5), fur);
    c.ellipse((20.0, 8.5), (6.0, 5.5), shade(fur, 1.15));
    c.ellipse((13.0, 15.5), (8.0, 2.5), dark);
    c.ellipse((28.0, 10.0), (5.0, 4.8), fur);
    c.ellipse((25.5, 5.5), (1.8, 1.8), dark);
    c.ellipse((29.5, 5.0), (1.8, 1.8), dark);
    c.rect(31, 10, 4, 4, shade(fur, 1.35));
    c.set(34, 10, [20, 18, 22]);
    c.set(30, 8, [250, 210, 90]);
    c.outline()
}

pub fn scorpion(step: usize) -> Canvas {
    let shell: Rgb = [146, 92, 48];
    let mut c = Canvas::new(34, 24);
    let lift = [0, 1, -1][step];
    for i in 0..3 {
        let x = 11 + 4 * i;
        let shift = if i % 2 == 0 { lift } else { -lift };
        c.line((x, 14), (x - 3 + shift, 21), shade(shell, 0.7));
        c.line((x + 2, 14), (x + 4 - shift, 21), shade(shell, 0.85));
    }
    c.ellipse((15.0, 13.0), (8.0, 4.5), shell);
    for x in [10, 14, 18] {
        c.rect(x, 10, 1, 6, shade(shell, 0.7));
    }
    // The tail curls over the back.
    for (x, y) in [(6.0, 10.0), (4.0, 7.0), (5.0, 4.0), (8.0, 2.8)] {
        c.ellipse((x, y), (2.3, 2.3), shade(shell, 1.15));
    }
    c.triangle((9.0, 1.0), (9.0, 5.0), (14.0, 5.0), [70, 30, 34]);
    for y in [10, 15] {
        c.line((22, 13), (26, y), shade(shell, 0.9));
        c.ellipse((28.5, y as f32), (3.5, 2.2), shade(shell, 1.2));
        c.rect(30, y, 3, 1, [40, 26, 24]);
    }
    c.set(22, 11, [255, 80, 60]);
    c.outline()
}

pub fn spider(step: usize) -> Canvas {
    let shell: Rgb = [66, 54, 78];
    let mut c = Canvas::new(30, 20);
    let lift = [0, 1, -1][step];
    for (i, (knee, foot)) in [
        ((5, 4), (1, 9)),
        ((4, 7), (0, 13)),
        ((5, 9), (1, 17)),
        ((8, 10), (5, 18)),
    ]
    .into_iter()
    .enumerate()
    {
        let shift = if i % 2 == 0 { lift } else { -lift };
        c.line((12, 10), (knee.0, knee.1 + shift), shade(shell, 0.8));
        c.line(
            (knee.0, knee.1 + shift),
            (foot.0, foot.1 + shift),
            shade(shell, 1.3),
        );
    }
    c.ellipse((15.0, 7.0), (6.0, 5.5), shell);
    c.ellipse((15.0, 13.0), (4.0, 3.5), shade(shell, 1.25));
    c.rect(14, 3, 1, 5, [170, 60, 110]);
    c.set(13, 12, [255, 80, 90]);
    c.set(12, 14, [255, 80, 90]);
    c.rect(13, 16, 1, 2, [210, 200, 190]);
    c.mirror();
    c.outline()
}

pub fn troll(step: usize) -> Canvas {
    let fur: Rgb = [186, 204, 216];
    let dark = shade(fur, 0.72);
    let mut c = Canvas::new(36, 38);
    c.rect(9, 27, 6, 9, dark);
    c.ellipse((18.0, 20.0), (10.5, 11.0), fur);
    c.ellipse((5.5, 20.0), (3.5, 10.0), dark);
    c.ellipse((5.5, 29.0), (3.5, 3.0), [120, 130, 150]);
    c.ellipse((18.0, 24.0), (6.0, 6.0), shade(fur, 1.12));
    c.ellipse((18.0, 9.0), (6.5, 7.0), fur);
    c.rect(13, 8, 5, 5, [128, 140, 160]);
    c.rect(14, 8, 2, 2, [240, 90, 60]);
    c.rect(14, 12, 4, 2, [40, 34, 44]);
    c.set(15, 11, [240, 240, 220]);
    c.triangle((12.0, 5.0), (9.0, 0.5), (15.0, 3.0), [90, 84, 80]);
    c.mirror();
    match step {
        1 => c.rect(9, 33, 6, 3, [90, 100, 120]),
        2 => c.rect(21, 33, 6, 3, [90, 100, 120]),
        _ => {}
    }
    c.outline()
}

/// The dragon, seen from the front with spread wings that beat between steps.
pub fn dragon(step: usize) -> Canvas {
    let scale: Rgb = [58, 52, 70];
    let wing: Rgb = [96, 36, 44];
    let bone = shade(scale, 1.5);
    let mut c = Canvas::new(84, 60);
    let tip = [14.0, 5.0, 24.0][step];
    c.triangle((36.0, 24.0), (2.0, tip), (14.0, tip + 26.0), wing);
    c.triangle(
        (36.0, 24.0),
        (14.0, tip + 22.0),
        (26.0, 42.0),
        shade(wing, 0.85),
    );
    c.triangle((36.0, 24.0), (26.0, 36.0), (38.0, 44.0), shade(wing, 0.7));
    for end in [(2, tip as i32), (14, tip as i32 + 24), (26, 41)] {
        c.line((36, 24), end, bone);
        c.line((36, 25), (end.0, end.1 + 1), bone);
    }
    c.ellipse((42.0, 36.0), (10.0, 14.0), scale);
    c.ellipse((42.0, 38.0), (5.5, 11.0), [140, 104, 84]);
    for y in [30, 34, 38, 42, 46] {
        c.rect(37, y, 5, 1, [110, 78, 66]);
    }
    c.ellipse((34.0, 50.0), (4.5, 6.0), shade(scale, 0.85));
    for x in [30, 33, 36] {
        c.rect(x, 54, 2, 3, [214, 206, 186]);
    }
    c.ellipse((42.0, 20.0), (5.0, 10.0), scale);
    c.ellipse((42.0, 12.0), (7.0, 7.0), shade(scale, 1.15));
    c.ellipse((42.0, 18.0), (4.0, 5.0), shade(scale, 1.35));
    c.triangle((38.0, 8.0), (31.0, 0.5), (41.0, 6.0), [200, 190, 170]);
    c.rect(37, 11, 3, 2, [255, 176, 40]);
    c.set(39, 12, [60, 10, 10]);
    c.set(40, 20, [255, 120, 30]);
    c.mirror();
    c.outline()
}
