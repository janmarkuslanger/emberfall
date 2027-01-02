//! Which parts of the country the hero has seen.

use serde::{Deserialize, Serialize};

use crate::world::{HEIGHT, SEA, WIDTH};

/// Edge length in tiles of the squares in which the country is uncovered.
pub const SQUARE: i32 = 32;
/// Number of squares from the western edge of the map to the eastern one, and from the southern to
/// the northern one.
pub const ACROSS: i32 = WIDTH / SQUARE;
pub const UP: i32 = HEIGHT / SQUARE;
/// Squares in one of the numbers that they are kept in.
const BITS: i32 = u64::BITS as i32;
/// How far one can see, in squares.
const SIGHT: i32 = 2;

/// One bit per square, and as many numbers as that takes per row from south to north. Rows in older
/// saves are shorter, because the map was not as wide.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Survey(Vec<Vec<u64>>);

impl Default for Survey {
    fn default() -> Self {
        Self(vec![blank_row(); UP as usize])
    }
}

fn blank_row() -> Vec<u64> {
    vec![0; (ACROSS as usize).div_ceil(BITS as usize)]
}

/// The squares in sight of a tile. Who knows how to look sees some squares farther.
fn in_sight((x, y): (i32, i32), farther: i32) -> impl Iterator<Item = (i32, i32)> {
    let sight = SIGHT + farther;
    let (x, y) = (x.div_euclid(SQUARE), y.div_euclid(SQUARE));
    (-sight..=sight)
        .flat_map(move |dy| (-sight..=sight).map(move |dx| (dx, dy)))
        .filter(move |(dx, dy)| dx * dx + dy * dy <= sight * sight + 1)
        .map(move |(dx, dy)| (x + dx, y + dy))
        .filter(|(x, y)| (0..ACROSS).contains(x) && (0..UP).contains(y))
}

impl Survey {
    /// Whether a square has been seen.
    pub fn knows(&self, (x, y): (i32, i32)) -> bool {
        // A row can only be missing from an edited save.
        let row = usize::try_from(y).ok().and_then(|y| self.0.get(y));
        let part = (0..ACROSS).contains(&x).then_some((x / BITS) as usize);
        let bits = row.zip(part).and_then(|(row, part)| row.get(part));
        bits.is_some_and(|bits| bits >> (x % BITS) & 1 == 1)
    }

    /// Whether everything in sight of a tile is known already.
    pub fn covers(&self, tile: (i32, i32), farther: i32) -> bool {
        in_sight(tile, farther).all(|square| self.knows(square))
    }

    /// What was seen when the map still ended at the coast and had no sea around it.
    pub(crate) fn put_to_sea(&mut self) {
        let margin = (SEA / SQUARE) as usize;
        let mut rows = vec![blank_row(); UP as usize];
        for (row, seen) in rows.iter_mut().skip(margin).zip(&self.0) {
            let part = |number: usize| seen.get(number).copied().unwrap_or(0) as u128;
            let seen = (part(0) | part(1) << 64) << margin;
            (row[0], row[1]) = (seen as u64, (seen >> 64) as u64);
        }
        self.0 = rows;
    }

    pub fn uncover(&mut self, tile: (i32, i32), farther: i32) {
        for (x, y) in in_sight(tile, farther) {
            if let Some(row) = self.0.get_mut(y as usize) {
                let part = (x / BITS) as usize;
                if row.len() <= part {
                    row.resize(part + 1, 0);
                }
                row[part] |= 1 << (x % BITS);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_seen_before_there_was_a_sea_stays_where_it_was() {
        let mut survey = Survey::default();
        let old = [(0, 0), (63, 5), (64, 40), (79, 79)];
        for (x, y) in old {
            survey.0[y as usize][x as usize / 64] |= 1 << (x % 64);
        }
        survey.0.truncate(80);
        survey.0.iter_mut().for_each(|row| row.truncate(2));
        survey.put_to_sea();
        let squares = (0..UP).flat_map(|y| (0..ACROSS).map(move |x| (x, y)));
        let known: Vec<_> = squares.filter(|square| survey.knows(*square)).collect();
        assert_eq!(
            known,
            old.map(|(x, y)| (x + SEA / SQUARE, y + SEA / SQUARE))
        );
    }

    #[test]
    fn only_what_is_in_sight_is_uncovered() {
        let mut survey = Survey::default();
        for tile in [(0, 0), (1300, 700), (WIDTH - 1, HEIGHT - 1)] {
            assert!(!survey.covers(tile, 0));
            survey.uncover(tile, 0);
            assert!(survey.covers(tile, 0));
        }
        assert!(survey.knows((1300 / SQUARE, 700 / SQUARE)));
        assert!(!survey.knows((1300 / SQUARE + SIGHT + 1, 700 / SQUARE)));
        assert!(!survey.knows((-1, 0)) && !survey.knows((0, UP)));
    }

    #[test]
    fn a_map_from_before_the_orcs_had_a_country_grows_with_the_world() {
        let mut survey: Survey =
            serde_json::from_value(serde_json::json!(vec![[1_u64, 1 << 47]; UP as usize])).unwrap();
        assert!(survey.knows((0, 5)) && survey.knows((111, 5)));
        let overseas = (WIDTH - 200, 900);
        assert!(!survey.covers(overseas, 0));
        survey.uncover(overseas, 0);
        assert!(survey.covers(overseas, 0) && survey.knows((111, 5)));
    }
}
