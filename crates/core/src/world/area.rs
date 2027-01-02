//! The separate maps of the world and the doors between them.

use serde::{Deserialize, Serialize};

use crate::guild::GuildId;

use super::{PropKind, cave, city, city_plans, interior, layout, outdoors};
use crate::places::{PlaceId, PlaceKind};

/// One connected map. Only doors and gates lead from one to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AreaId {
    Outdoors,
    City(PlaceId),
    Interior(BuildingId),
    Cave(PlaceId),
}

/// A building that can be entered: the place it belongs to and its number there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BuildingId {
    pub place: PlaceId,
    pub number: usize,
}

/// A way into another area, used from the tile in front of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Portal {
    pub tile: (i32, i32),
    pub to: AreaId,
    /// Where one comes out.
    pub arrival: (i32, i32),
}

impl AreaId {
    /// Whether the area exists, which an edited save file cannot be trusted with.
    pub fn is_valid(self) -> bool {
        match self {
            Self::Outdoors => true,
            Self::City(place) => place.info().kind == PlaceKind::City,
            Self::Interior(building) => building.site().is_some(),
            Self::Cave(place) => place.info().kind == PlaceKind::Cave,
        }
    }

    /// The area its way out leads to.
    pub fn parent(self) -> Option<Self> {
        match self {
            Self::Outdoors => None,
            Self::City(_) | Self::Cave(_) => Some(Self::Outdoors),
            Self::Interior(building) => Some(building.surroundings()),
        }
    }

    /// Where one stands outside of its entrance, in the parent area.
    pub fn doorstep(self) -> (i32, i32) {
        match self {
            Self::Outdoors => (0, 0),
            Self::City(place) => outdoors::approach(place),
            Self::Cave(place) => cave::mouth(place),
            Self::Interior(building) => building.doorstep(),
        }
    }

    /// The place this area belongs to.
    pub fn place(self) -> Option<PlaceId> {
        match self {
            Self::Outdoors => None,
            Self::City(place) | Self::Cave(place) | Self::Interior(BuildingId { place, .. }) => {
                Some(place)
            }
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Outdoors => "the wilds",
            Self::City(place) | Self::Cave(place) => place.info().name,
            Self::Interior(building) => building.name(),
        }
    }
}

impl BuildingId {
    /// Every building of a place with its kind and its tile in the area it stands in.
    pub fn all_in(place: PlaceId) -> Vec<(Self, PropKind, (i32, i32))> {
        let info = place.info();
        let (centre, layout) = match info.kind {
            PlaceKind::City => (city::CENTRE, city_plans::plan(place).buildings),
            kind => (info.tile, layout::furniture(kind)),
        };
        layout
            .iter()
            .filter(|(kind, _)| kind.is_building())
            .enumerate()
            .map(|(number, (kind, offset))| {
                let tile = (centre.0 + offset.0, centre.1 + offset.1);
                (Self { place, number }, *kind, tile)
            })
            .collect()
    }

    /// The first building of a kind in a place. Houses of every shape count as houses.
    pub fn find(place: PlaceId, kind: PropKind) -> Option<Self> {
        Self::nth(place, kind, 0)
    }

    /// One of several buildings of a kind in a place, counted from 0.
    pub fn nth(place: PlaceId, kind: PropKind, number: usize) -> Option<Self> {
        Self::all_in(place)
            .into_iter()
            .filter(|(_, other, _)| other.family() == kind)
            .nth(number)
            .map(|(id, ..)| id)
    }

    fn site(self) -> Option<(PropKind, (i32, i32))> {
        Self::all_in(self.place)
            .get(self.number)
            .map(|(_, kind, tile)| (*kind, *tile))
    }

    /// What kind of building it is. Falls back to a house for a building that does not exist.
    pub fn kind(self) -> PropKind {
        self.site().map_or(PropKind::House, |(kind, _)| kind)
    }

    /// What people call it. A guild hall goes by what its sign says.
    pub fn name(self) -> &'static str {
        match GuildId::in_hall(self) {
            Some(guild) => guild.info().sign,
            None => self.kind().label(),
        }
    }

    /// The area its front door opens to.
    pub fn surroundings(self) -> AreaId {
        match self.place.info().kind {
            PlaceKind::City => AreaId::City(self.place),
            _ => AreaId::Outdoors,
        }
    }

    /// The tile in front of its door.
    pub fn doorstep(self) -> (i32, i32) {
        self.site()
            .map_or(self.place.info().tile, |(kind, tile)| doorstep(kind, tile))
    }

    pub(super) fn front_door(self) -> Portal {
        Portal {
            tile: self.doorstep(),
            to: AreaId::Interior(self),
            arrival: interior::entry(self),
        }
    }

    pub(super) fn way_out(self) -> Portal {
        Portal {
            tile: interior::entry(self),
            to: self.surroundings(),
            arrival: self.doorstep(),
        }
    }
}

/// Doors are in the middle of the south wall.
pub(super) fn doorstep(kind: PropKind, tile: (i32, i32)) -> (i32, i32) {
    (tile.0 + kind.footprint().0 / 2, tile.1 - 1)
}
