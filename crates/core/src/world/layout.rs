//! How each kind of place is furnished, as tile offsets from its centre.

use super::PropKind;
use crate::places::PlaceKind;

/// Fields of a farm: west, south, east and north edge.
pub(super) const FIELDS: [(i32, i32, i32, i32); 2] = [(-11, -9, -3, -3), (3, -9, 11, -3)];

type Layout = &'static [(PropKind, (i32, i32))];

pub(super) fn furniture(kind: PlaceKind) -> Layout {
    use PropKind::*;
    match kind {
        // Cities have a map and a plan of their own.
        PlaceKind::City => &[],
        PlaceKind::Farm => &[
            (House, (-9, 3)),
            (Barn, (3, 4)),
            (Well, (-3, 2)),
            (Haystack, (10, 3)),
            (Haystack, (11, 2)),
            (Haystack, (1, 6)),
            (Lamp, (-4, 4)),
            // The orchard behind the house.
            (AppleTree, (-7, 8)),
            (AppleTree, (-4, 7)),
            (AppleTree, (-1, 9)),
            (AppleTree, (-5, 11)),
            (Fence, (-11, -2)),
            (Fence, (-10, -2)),
            (Fence, (-9, -2)),
            (Fence, (-8, -2)),
            (Fence, (-7, -2)),
            (Fence, (-6, -2)),
            (Fence, (5, -2)),
            (Fence, (6, -2)),
            (Fence, (7, -2)),
            (Fence, (8, -2)),
            (Fence, (9, -2)),
            (Fence, (10, -2)),
        ],
        PlaceKind::Village => &[
            (House, (-9, 4)),
            (House, (-3, 6)),
            (House, (4, 5)),
            (House, (-10, -3)),
            (House, (6, -1)),
            (House, (-7, -8)),
            (House, (3, -8)),
            (Campfire, (1, -1)),
            (Lamp, (-5, 2)),
            (Lamp, (4, -4)),
            (AppleTree, (10, 4)),
        ],
        PlaceKind::Hamlet => &[
            (House, (-5, 2)),
            (House, (2, 3)),
            (Campfire, (-2, -2)),
            (Lamp, (1, 2)),
        ],
        PlaceKind::Harbour => &[
            (House, (-2, 3)),
            (Lamp, (4, 3)),
            (Lamp, (-4, -2)),
            (Barrel, (-4, 2)),
            (Barrel, (-5, 2)),
            (Crate, (3, 4)),
            (Crate, (3, -3)),
            (Campfire, (-1, -4)),
        ],
        PlaceKind::Den => &[
            (Boulder, (-4, 3)),
            (Boulder, (4, 3)),
            (Boulder, (-5, 1)),
            (Boulder, (5, 1)),
            (Boulder, (2, 5)),
            (DeadTree, (-5, -3)),
            (DeadTree, (5, -2)),
        ],
        PlaceKind::Camp => &[
            (Tent, (-6, 3)),
            (Tent, (6, 3)),
            (Tent, (-6, -4)),
            (Tent, (6, -4)),
            (Campfire, (0, -1)),
        ],
        PlaceKind::Barrow => &[
            (Tomb, (-6, 3)),
            (Tomb, (-3, 5)),
            (Tomb, (3, 5)),
            (Tomb, (6, 3)),
            (Tomb, (-7, -3)),
            (Tomb, (7, -3)),
        ],
        PlaceKind::Ruin => &[
            (Column, (-6, 5)),
            (Column, (-2, 6)),
            (Column, (2, 6)),
            (Column, (6, 5)),
            (Column, (-7, 0)),
            (Column, (7, 0)),
            (Column, (-6, -5)),
            (Column, (6, -5)),
            (Tomb, (-4, 2)),
            (Tomb, (4, 2)),
            (Campfire, (1, -2)),
        ],
        PlaceKind::Lair => &[
            (Boulder, (-8, 4)),
            (Boulder, (8, 4)),
            (Boulder, (-6, 7)),
            (Boulder, (6, 7)),
            (Boulder, (-9, -2)),
            (Boulder, (9, -2)),
        ],
        PlaceKind::Shrine => &[
            (Column, (-3, 2)),
            (Column, (3, 2)),
            (Column, (-3, -2)),
            (Column, (3, -2)),
        ],
        PlaceKind::Cabin => &[
            (House, (-2, 2)),
            (Campfire, (3, -2)),
            (Barrel, (3, 2)),
            (Crate, (-4, 2)),
            (Fence, (-5, -1)),
            (Fence, (-4, -1)),
        ],
        PlaceKind::Cave => &[
            (CaveMouth, (-1, 2)),
            (Boulder, (-3, 2)),
            (Boulder, (2, 3)),
            (Boulder, (3, 1)),
            (DeadTree, (-4, -2)),
        ],
        PlaceKind::Glade => &[
            (DeadTree, (0, 3)),
            (GlowShroom, (-3, 1)),
            (GlowShroom, (3, 2)),
            (GlowShroom, (2, -3)),
            (Boulder, (-4, -2)),
            (Boulder, (4, 4)),
        ],
        PlaceKind::StandingStone => &[(StandingStone, (0, 2))],
    }
}
