//! People of the Office of Ways.

use super::prelude::*;
use Presence::{After, During};
use QuestId::*;

pub const HEDWIG: Person = soul(
    "Hedwig",
    "Clerk of the Office of Ways",
    Female,
    Human,
    Aldermark,
    (9, 5),
    "The office is open. It has no walls, so it can hardly be anything else.",
)
.old();
pub const ANSBERT_IN_RING: Person = soul(
    "Ansbert",
    "Warden of the ways",
    Male,
    Human,
    MoonlitRing,
    (1, 2),
    "One moment. I am still arriving.",
)
.present(During(BackForSupper, 4, 4));
pub const ANSBERT_AT_OFFICE: Person = Person {
    home: Aldermark,
    offset: (9, 8),
    greeting: "My daughter says that I am not to touch anything that glows.",
    ..ANSBERT_IN_RING
}
.present(After(BackForSupper));
