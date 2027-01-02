//! People whom the hero meets because of the islands.

use super::prelude::*;
use Presence::{During, Until, UntilEnding};
use QuestId::*;

// Under Heron Isle.

pub const LUBIN: Person = soul(
    "Lubin Quill",
    "Trader in feathers",
    Male,
    Human,
    ListeningCave,
    (4, -3),
    "I can explain everything. I would only like to have something to eat first.",
)
.present(During(FortyOneHerons, 0, 5));
pub const PELLE: Person = soul(
    "Pelle",
    "Boy with wet feet",
    Male,
    Human,
    ListeningCave,
    (5, -2),
    "I have to go again in a moment. There is always another one.",
)
.young()
.present(During(SomebodyRowsThemHome, 3, 5));

// By the Sunscar.

pub const NAVID: Person = soul(
    "Navid",
    "Fisherman in a good mood",
    Male,
    Human,
    DhowHarbour,
    (-5, -4),
    "What a morning! I have slept so well. Have you ever slept that well?",
)
.present(UntilEnding(WhatTheTideTook, 0));
pub const YALDA: Person = soul(
    "Yalda",
    "Keeper of the beds",
    Female,
    Human,
    Tidewake,
    (1, -4),
    "You look tired. Everybody looks tired when they come here. That passes.",
)
.old();
pub const BAHRAM: Person = soul(
    "Bahram",
    "Man without a past",
    Male,
    Human,
    Tidewake,
    (6, 1),
    "Excuse me. Do we know each other?",
)
.present(UntilEnding(CaptainNobody, 1));

// Among the Sea Kings.

pub const TORKEL: Person = soul(
    "Torkel",
    "First of twelve rowers",
    Male,
    Human,
    HallOfTheSeaKings,
    (4, -2),
    "Pull. And. Pull.",
)
.old()
.present(During(TheyAreStillRowing, 1, 5));
pub const GISELA: Person = soul(
    "Gisela",
    "Grave robber, retired",
    Female,
    Human,
    RowersRest,
    (1, -3),
    "Shut the door! Oh. We are outside. It makes no difference any more.",
)
.present(Until(TheSeventhRobber));
