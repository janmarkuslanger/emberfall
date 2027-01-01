//! Deterministic randomness: a position hash for world generation and a small stream generator.

/// Hashes a lattice point to a uniformly distributed value (SplitMix64 finalizer).
pub fn hash(seed: u64, x: i32, y: i32) -> u64 {
    let point = ((x as u32 as u64) << 32) | y as u32 as u64;
    mix(seed ^ mix(point.wrapping_add(0x9E37_79B9_7F4A_7C15)))
}

/// Like [`hash`], mapped to `0.0..1.0`.
pub fn hash_unit(seed: u64, x: i32, y: i32) -> f32 {
    unit(hash(seed, x, y))
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Keeps the top 24 bits, which an `f32` represents exactly, so the result never rounds up to 1.
fn unit(bits: u64) -> f32 {
    (bits >> 40) as f32 / (1u64 << 24) as f32
}

fn value_noise(seed: u64, x: f32, y: f32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (smooth(x - x0), smooth(y - y0));
    let (ix, iy) = (x0 as i32, y0 as i32);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let bottom = lerp(hash_unit(seed, ix, iy), hash_unit(seed, ix + 1, iy), tx);
    let top = lerp(
        hash_unit(seed, ix, iy + 1),
        hash_unit(seed, ix + 1, iy + 1),
        tx,
    );
    lerp(bottom, top, ty)
}

/// Four octaves of value noise in `0.0..1.0`, centred on 0.5.
pub fn fbm(seed: u64, x: f32, y: f32) -> f32 {
    let (mut sum, mut amplitude, mut frequency) = (0.0, 0.5, 1.0);
    for octave in 0..4 {
        sum += amplitude * value_noise(seed.wrapping_add(octave), x * frequency, y * frequency);
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    sum / 0.9375
}

/// Sequential random numbers for moment-to-moment events such as spawns and loot.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        unit(mix(self.0))
    }

    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    pub fn chance(&mut self, probability: f32) -> bool {
        self.unit() < probability
    }
}
