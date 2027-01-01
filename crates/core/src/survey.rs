//! Which parts of the country the hero has seen.

use serde::{Deserialize, Serialize};

use crate::world::SIZE;

/// Edge length in tiles of the squares in which the country is uncovered.
const SQUARE: i32 = 32;
/// Number of squares from one coast to the other.
pub const SQUARES: i32 = SIZE / SQUARE;
/// How far one can see, in squares.
const SIGHT: i32 = 2;

/// One bit per square, a pair of numbers per row from south to north.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Survey(Vec<[u64; 2]>);

impl Default for Survey {
    fn default() -> Self {
        Self(vec![[0; 2]; SQUARES as usize])
    }
}

/// The squares in sight of a tile. Who knows how to look sees some squares farther.
fn in_sight((x, y): (i32, i32), farther: i32) -> impl Iterator<Item = (i32, i32)> {
    let sight = SIGHT + farther;
    let (x, y) = (x.div_euclid(SQUARE), y.div_euclid(SQUARE));
    (-sight..=sight)
        .flat_map(move |dy| (-sight..=sight).map(move |dx| (dx, dy)))
        .filter(move |(dx, dy)| dx * dx + dy * dy <= sight * sight + 1)
        .map(move |(dx, dy)| (x + dx, y + dy))
        .filter(|(x, y)| (0..SQUARES).contains(x) && (0..SQUARES).contains(y))
}

impl Survey {
    /// Whether a square has been seen.
    pub fn knows(&self, (x, y): (i32, i32)) -> bool {
        // A row can only be missing from an edited save.
        (0..SQUARES).contains(&x)
            && self
                .0
                .get(y as usize)
                .is_some_and(|row| row[x as usize / 64] >> (x % 64) & 1 == 1)
    }

    /// Whether everything in sight of a tile is known already.
    pub fn covers(&self, tile: (i32, i32), farther: i32) -> bool {
        in_sight(tile, farther).all(|square| self.knows(square))
    }

    pub fn uncover(&mut self, tile: (i32, i32), farther: i32) {
        for (x, y) in in_sight(tile, farther) {
            if let Some(row) = self.0.get_mut(y as usize) {
                row[x as usize / 64] |= 1 << (x % 64);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_in_sight_is_uncovered() {
        let mut survey = Survey::default();
        for tile in [(0, 0), (1300, 700), (SIZE - 1, SIZE - 1)] {
            assert!(!survey.covers(tile, 0));
            survey.uncover(tile, 0);
            assert!(survey.covers(tile, 0));
        }
        assert!(survey.knows((1300 / SQUARE, 700 / SQUARE)));
        assert!(!survey.knows((1300 / SQUARE + SIGHT + 1, 700 / SQUARE)));
        assert!(!survey.knows((-1, 0)) && !survey.knows((0, SQUARES)));
    }
}
