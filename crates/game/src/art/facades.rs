//! Pictures of everything that looks different from place to place. There are too many of them to
//! draw them all at startup, so each is drawn when somebody first comes near it.

use std::collections::HashMap;

use bevy::prelude::*;
use emberfall_core::guild::GuildId;
use emberfall_core::noise::hash_unit;
use emberfall_core::trade::Trade;
use emberfall_core::world::{AreaId, AreaMap, Prop, PropKind};

use super::buildings::{Finish, LOOKS, building, unlit};
use super::guilds::hall;
use super::streets::{stall, street};

/// What a picture shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Facade {
    /// Houses of the same kind differ by a number.
    Building(PropKind, Option<Finish>, u32),
    Hall(GuildId, Option<Finish>),
    Stall(Trade),
    Street(PropKind, Option<Finish>),
}

#[derive(Clone)]
pub struct Picture {
    pub lit: Handle<Image>,
    /// The same without light in the windows, if there are any.
    pub unlit: Option<Handle<Image>>,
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
            PropKind::Hedge
            | PropKind::Bench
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
        let (canvas, has_windows) = match self {
            Self::Building(kind, finish, look) => (building(kind, finish, look)?, true),
            Self::Hall(guild, finish) => (hall(guild, finish)?, true),
            Self::Stall(trade) => (stall(trade), false),
            Self::Street(kind, finish) => (street(kind, finish)?, false),
        };
        let unlit = has_windows.then(|| images.add(unlit(canvas.clone()).into_image()));
        // What can be looked at more closely gets an outline, for which the picture is read again.
        let lit = images.add(canvas.into_figure());
        Some(Picture { lit, unlit })
    }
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
    use emberfall_core::world::CHUNK;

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
        assert_eq!(first.lit, again.lit);
        assert!(first.unlit.is_some_and(|unlit| unlit != first.lit));
    }
}
