//! Pictures of everything that looks different from place to place. There are too many of them to
//! draw them all at startup, so each is drawn when somebody first comes near it.

use std::collections::HashMap;

use bevy::prelude::*;
use emberfall_core::guild::GuildId;
use emberfall_core::noise::hash_unit;
use emberfall_core::trade::Trade;
use emberfall_core::world::{AreaId, AreaMap, CHUNK, Prop, PropKind};

use super::buildings::{Finish, LOOKS, building, unlit};
use super::canvas::Canvas;
use super::guilds::hall;
use super::streets::{Joints, hedge, stall, street};

/// What a picture shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Facade {
    /// Houses of the same kind differ by a number.
    Building(PropKind, Option<Finish>, u32),
    Hall(GuildId, Option<Finish>),
    Stall(Trade),
    Hedge(Option<Finish>, Joints),
    Street(PropKind, Option<Finish>),
}

#[derive(Clone)]
pub struct Picture {
    pub image: Handle<Image>,
    /// The same without light in the windows, or a stall that is closed.
    pub at_rest: Option<Handle<Image>>,
}

/// All pictures drawn so far.
#[derive(Resource, Default)]
pub struct Facades(HashMap<Facade, Picture>);

impl Facade {
    /// `None` for what looks the same everywhere.
    fn of(land: &AreaMap, prop: &Prop) -> Option<Self> {
        let city = match land.id() {
            AreaId::City(city) => Finish::of_city(city),
            _ => None,
        };
        let finish = city.or_else(|| land.region(prop.tile).and_then(Finish::of));
        if let Some(guild) = land.guild_at(prop) {
            return Some(Self::Hall(guild, finish));
        }
        match prop.kind {
            home if home.is_home() => {
                let look = hash_unit(0xFACE, prop.tile.0, prop.tile.1) * LOOKS as f32;
                Some(Self::Building(home, finish, look as u32))
            }
            other if other.is_building() => Some(Self::Building(other, finish, 0)),
            PropKind::Stall => land.trade_at(prop).map(Self::Stall),
            PropKind::Hedge => Some(Self::Hedge(finish, joints(land, prop))),
            PropKind::Bench
            | PropKind::Planter
            | PropKind::FlowerBed
            | PropKind::Woodpile
            | PropKind::Cart
            | PropKind::Brazier
            | PropKind::Nets
            | PropKind::Washing
            | PropKind::Nook => Some(Self::Street(prop.kind, finish)),
            _ => None,
        }
    }

    fn draw(self, images: &mut Assets<Image>) -> Option<Picture> {
        let with_windows = |canvas: Canvas| {
            let dark = unlit(canvas.clone());
            (canvas, Some(dark))
        };
        let (canvas, at_rest) = match self {
            Self::Building(kind, finish, look) => with_windows(building(kind, finish, look)?),
            Self::Hall(guild, finish) => with_windows(hall(guild, finish)?),
            Self::Stall(trade) => (stall(trade, true), Some(stall(trade, false))),
            Self::Hedge(finish, joints) => (hedge(finish, joints), None),
            Self::Street(kind, finish) => (street(kind, finish)?, None),
        };
        Some(Picture {
            // What can be looked at more closely gets an outline, for which it is read again.
            image: images.add(canvas.into_figure()),
            at_rest: at_rest.map(|canvas| images.add(canvas.into_image())),
        })
    }
}

/// On which sides of a prop there is another one of its kind.
fn joints(land: &AreaMap, prop: &Prop) -> Joints {
    let (x, y) = prop.tile;
    [(x - 1, y), (x + 1, y), (x, y + 1), (x, y - 1)].map(|(x, y)| {
        let chunk = (x.div_euclid(CHUNK), y.div_euclid(CHUNK));
        let mut others = land.props_in_chunk(chunk).iter();
        others.any(|other| other.kind == prop.kind && other.tile == (x, y))
    })
}

impl Facades {
    /// The picture of a prop, or `None` if it looks the same everywhere.
    pub fn of(
        &mut self,
        land: &AreaMap,
        prop: &Prop,
        images: &mut Assets<Image>,
    ) -> Option<Picture> {
        let facade = Facade::of(land, prop)?;
        if let Some(picture) = self.0.get(&facade) {
            return Some(picture.clone());
        }
        let picture = facade.draw(images)?;
        self.0.insert(facade, picture.clone());
        Some(picture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::places::PlaceId;

    fn props(land: &AreaMap) -> Vec<Prop> {
        let (width, height) = land.size();
        let chunks = (0..=height / CHUNK).flat_map(|y| (0..=width / CHUNK).map(move |x| (x, y)));
        chunks
            .flat_map(|chunk| land.props_in_chunk(chunk).to_vec())
            .collect()
    }

    #[test]
    fn no_two_cities_share_the_look_of_their_houses() {
        let mut seen: HashMap<Facade, PlaceId> = HashMap::new();
        for city in [
            PlaceId::Aldermark,
            PlaceId::Saltmere,
            PlaceId::Frosthold,
            PlaceId::Elarion,
            PlaceId::Greywater,
            PlaceId::Qaresh,
            PlaceId::Ironmoor,
            PlaceId::Highspire,
        ] {
            let land = AreaMap::generate(7, AreaId::City(city));
            for prop in props(&land).iter().filter(|prop| prop.kind.is_building()) {
                let facade = Facade::of(&land, prop).unwrap();
                let other = seen.insert(facade, city);
                assert!(other.is_none_or(|other| other == city), "{facade:?}");
            }
        }
    }

    #[test]
    fn every_stall_shows_what_is_sold_there() {
        let land = AreaMap::generate(7, AreaId::City(PlaceId::Qaresh));
        let all = props(&land);
        let stalls = all.iter().filter(|prop| prop.kind == PropKind::Stall);
        let shown: Vec<_> = stalls
            .map(|prop| Facade::of(&land, prop).unwrap())
            .collect();
        assert_eq!(shown.len(), land.stalls().len());
        for stall in land.stalls() {
            assert!(shown.contains(&Facade::Stall(stall.trade)), "{stall:?}");
        }
    }

    #[test]
    fn a_picture_is_only_drawn_once() {
        let mut images = Assets::default();
        let mut facades = Facades::default();
        let land = AreaMap::generate(7, AreaId::City(PlaceId::Saltmere));
        let all = props(&land);
        let house = all.iter().find(|prop| prop.kind.is_home()).unwrap();
        let first = facades.of(&land, house, &mut images).unwrap();
        let again = facades.of(&land, house, &mut images).unwrap();
        assert_eq!(first.image, again.image);
        assert!(first.at_rest.is_some_and(|dark| dark != first.image));
    }
}
