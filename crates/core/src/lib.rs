//! Rules of Emberfall: characters, weapons, foes, world generation, quests and the save schema.
//!
//! This crate is pure: no engine, no clock, no filesystem. The `emberfall` crate drives it.

pub mod adventure;
mod catalogue;
pub mod foe;
pub mod hero;
pub mod items;
pub mod noise;
pub mod people;
pub mod places;
pub mod quest;
pub mod save;
pub mod survey;
pub mod weapon;
pub mod world;
