use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub type Rgb = [u8; 3];

/// Scales the brightness of a colour.
pub fn shade(colour: Rgb, factor: f32) -> Rgb {
    colour.map(|channel| (channel as f32 * factor).clamp(0.0, 255.0) as u8)
}

/// A small transparent pixel drawing. The origin is the top left corner.
#[derive(Clone)]
pub struct Canvas {
    pub width: i32,
    pub height: i32,
    pixels: Vec<[u8; 4]>,
}

impl Canvas {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0; 4]; (width * height) as usize],
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        ((0..self.width).contains(&x) && (0..self.height).contains(&y))
            .then(|| (y * self.width + x) as usize)
    }

    pub fn set_alpha(&mut self, x: i32, y: i32, [r, g, b]: Rgb, alpha: u8) {
        if let Some(i) = self.index(x, y) {
            self.pixels[i] = [r, g, b, alpha];
        }
    }

    pub fn set(&mut self, x: i32, y: i32, colour: Rgb) {
        self.set_alpha(x, y, colour, 255);
    }

    pub fn rect(&mut self, x: i32, y: i32, width: i32, height: i32, colour: Rgb) {
        for py in y..y + height {
            for px in x..x + width {
                self.set(px, py, colour);
            }
        }
    }

    pub fn ellipse(&mut self, centre: (f32, f32), radii: (f32, f32), colour: Rgb) {
        for y in 0..self.height {
            for x in 0..self.width {
                let dx = (x as f32 + 0.5 - centre.0) / radii.0;
                let dy = (y as f32 + 0.5 - centre.1) / radii.1;
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, colour);
                }
            }
        }
    }

    pub fn triangle(&mut self, a: (f32, f32), b: (f32, f32), c: (f32, f32), colour: Rgb) {
        let side = |p: (f32, f32), q: (f32, f32), x: f32, y: f32| {
            (q.0 - p.0) * (y - p.1) - (q.1 - p.1) * (x - p.0)
        };
        for y in 0..self.height {
            for x in 0..self.width {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let signs = [side(a, b, px, py), side(b, c, px, py), side(c, a, px, py)];
                if signs.iter().all(|s| *s >= 0.0) || signs.iter().all(|s| *s <= 0.0) {
                    self.set(x, y, colour);
                }
            }
        }
    }

    pub fn line(&mut self, from: (i32, i32), to: (i32, i32), colour: Rgb) {
        let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
        for step in 0..=steps {
            let x = from.0 + (to.0 - from.0) * step / steps;
            let y = from.1 + (to.1 - from.1) * step / steps;
            self.set(x, y, colour);
        }
    }

    /// Somebody on their side, with their head to the left.
    pub fn lying_down(&self, blood: Rgb) -> Self {
        self.turned().lifeless(blood)
    }

    /// A quarter turn that brings the top to the left.
    pub fn turned(&self) -> Self {
        let mut turned = Self::new(self.height, self.width);
        for y in 0..turned.height {
            for x in 0..turned.width {
                let from = (x * self.width + self.width - 1 - y) as usize;
                turned.pixels[(y * turned.width + x) as usize] = self.pixels[from];
            }
        }
        turned
    }

    /// With some colours replaced by another one.
    pub fn recoloured(mut self, from: &[Rgb], [r, g, b]: Rgb) -> Self {
        for pixel in &mut self.pixels {
            if pixel[3] > 0 && from.contains(&[pixel[0], pixel[1], pixel[2]]) {
                *pixel = [r, g, b, pixel[3]];
            }
        }
        self
    }

    /// Copies a part of another picture, given by its corner and size, to a place on this one.
    pub fn paste(
        &mut self,
        from: &Self,
        (x, y, width, height): (i32, i32, i32, i32),
        to: (i32, i32),
    ) {
        for dy in 0..height {
            for dx in 0..width {
                let pixel = from.index(x + dx, y + dy).map(|i| from.pixels[i]);
                if let Some([r, g, b, alpha @ (1..)]) = pixel {
                    self.set_alpha(to.0 + dx, to.1 + dy, [r, g, b], alpha);
                }
            }
        }
    }

    /// Something with its legs in the air.
    pub fn on_its_back(&self, blood: Rgb) -> Self {
        let rows = self.pixels.chunks(self.width as usize).rev();
        let turned = Self {
            pixels: rows.flatten().copied().collect(),
            ..*self
        };
        turned.lifeless(blood)
    }

    /// Without any colour left in it, and in a puddle.
    fn lifeless(self, blood: Rgb) -> Self {
        let mut c = Self::new(self.width, self.height + 2);
        let (width, height) = (c.width as f32, c.height as f32);
        for (x, y, rx, ry) in [(0.45, 0.8, 0.4, 0.17), (0.66, 0.84, 0.3, 0.13)] {
            c.ellipse(
                (width * x, height * y),
                (width * rx, (height * ry).max(2.0)),
                blood,
            );
        }
        for (i, pixel) in self.pixels.iter().enumerate() {
            if pixel[3] > 0 {
                let [r, g, b, alpha] = *pixel;
                let grey = (r as f32 + g as f32 + b as f32) / 3.0;
                let pale = [r, g, b].map(|channel| ((channel as f32 * 2.0 + grey) * 0.25) as u8);
                let i = i as i32;
                c.set_alpha(i % self.width, i / self.width, pale, alpha);
            }
        }
        c
    }

    /// Copies the left half onto the right half, flipped.
    pub fn mirror(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width / 2 {
                let (from, to) = (y * self.width + x, y * self.width + self.width - 1 - x);
                self.pixels[to as usize] = self.pixels[from as usize];
            }
        }
    }

    /// Draws a dark border around everything opaque so sprites stand out from the ground.
    pub fn outline(mut self) -> Self {
        let source = self.clone();
        let filled = |x: i32, y: i32| source.index(x, y).is_some_and(|i| source.pixels[i][3] > 0);
        for y in 0..self.height {
            for x in 0..self.width {
                let touches =
                    filled(x - 1, y) || filled(x + 1, y) || filled(x, y - 1) || filled(x, y + 1);
                if touches && !filled(x, y) {
                    self.set_alpha(x, y, [16, 15, 22], 230);
                }
            }
        }
        self
    }

    /// Reads a picture back that was made with `into_figure`.
    pub fn from_image(image: &Image) -> Option<Self> {
        Some(Self {
            width: image.width() as i32,
            height: image.height() as i32,
            pixels: image.data.as_ref()?.as_chunks().0.to_vec(),
        })
    }

    /// Only the bright line around everything in the picture, which is a pixel larger on all sides.
    pub fn halo(&self) -> Self {
        let filled = |x, y| self.index(x, y).is_some_and(|i| self.pixels[i][3] > 0);
        let mut halo = Self::new(self.width + 2, self.height + 2);
        for y in 0..halo.height {
            for x in 0..halo.width {
                let (px, py) = (x - 1, y - 1);
                let touches = filled(px - 1, py)
                    || filled(px + 1, py)
                    || filled(px, py - 1)
                    || filled(px, py + 1);
                if touches && !filled(px, py) {
                    halo.set(x, y, [255, 224, 140]);
                }
            }
        }
        halo
    }

    /// A picture that can be read again after it has gone to the graphics card.
    pub fn into_figure(self) -> Image {
        Image {
            asset_usage: RenderAssetUsages::default(),
            ..self.into_image()
        }
    }

    pub fn into_image(self) -> Image {
        Image::new(
            Extent3d {
                width: self.width as u32,
                height: self.height as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.pixels.into_flattened(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_halo_surrounds_the_figure_without_covering_it() {
        let mut dot = Canvas::new(1, 1);
        dot.set(0, 0, [9, 9, 9]);
        let read = Canvas::from_image(&dot.into_figure()).unwrap();
        let halo = read.halo();
        assert_eq!((halo.width, halo.height), (3, 3));
        let lit: Vec<_> = halo.pixels.iter().map(|pixel| pixel[3] > 0).collect();
        let (on, off) = (true, false);
        assert_eq!(lit, [off, on, off, on, off, on, off, on, off]);
    }
}
