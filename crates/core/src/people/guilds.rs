//! People of the guilds, and whoever their quests lead to.

use super::prelude::*;
use Presence::{At, Away, Before, During};
use QuestId::*;

// The mages of Aldermark.

pub const THEODRUN: Person = soul(
    "Theodrun",
    "Mistress of the Mages' Guild",
    Female,
    Human,
    Aldermark,
    (0, 8),
    "You are standing in a draught. People who stand there either want to learn something or get out of the rain.",
)
.inside(GuildHall, 0)
.old();
pub const BERTOLF: Person = soul(
    "Bertolf",
    "Librarian of the mages",
    Male,
    Human,
    Aldermark,
    (-5, 6),
    "Clean hands? Show me. Both sides.",
)
.inside(GuildHall, 0);
pub const JUTTA: Person = soul(
    "Jutta",
    "Apprentice",
    Female,
    Human,
    Aldermark,
    (5, 6),
    "I have swept the whole hall with one word. Then I had to sweep up the broom.",
)
.inside(GuildHall, 0);
pub const WIDO: Person = soul(
    "Wido",
    "Gifted pupil",
    Male,
    Elf,
    WeepingCave,
    (4, 2),
    "Please do not sneeze.",
)
.present(During(ThePupilWhoWasTooGood, 2, 2));
pub const HADEWIN: Person = soul(
    "Hadewin",
    "Beekeeper",
    Male,
    Human,
    Pinehollow,
    (-4, 2),
    "Walk slowly. They do not mind strangers, but they mind hurry.",
)
.old();

// The hunters of Frosthold.

pub const HALLBERA: Person = soul(
    "Hallbera",
    "Mistress of the Hunters' Guild",
    Female,
    Human,
    Frosthold,
    (0, 8),
    "I have one eye left, and it has been on you since the gate. You put your feet down like a tax collector.",
)
.inside(GuildHall, 0)
.old();
pub const KOLGRIM: Person = soul(
    "Kolgrim",
    "The one who goes ahead",
    Male,
    Human,
    Frosthold,
    (-5, 6),
    "Somebody has to be the first one through the snow. Then the others have it easier.",
)
.inside(GuildHall, 0)
.present(Away(TheManWhoWentAhead, &[0, 1, 2, 3]));
pub const KOLGRIM_IN_CAVE: Person = Person {
    home: FrostveinCavern,
    indoors: None,
    offset: (5, -1),
    greeting: "You were not meant to see this.",
    ..KOLGRIM
}
.present(During(TheManWhoWentAhead, 2, 2));
pub const TOVE: Person = soul(
    "Tove",
    "Tracker",
    Female,
    Human,
    Frosthold,
    (5, 6),
    "Left foot heavier than the right. An old wound, or a full purse. I do not ask, I only read.",
)
.inside(GuildHall, 0);
pub const IVAR: Person = soul(
    "Ivar",
    "Man with cold hands",
    Male,
    Human,
    HighcroftFarm,
    (2, 3),
    "The farmer knows that I am here. Well. He knows that somebody is.",
)
.inside(Barn, 0)
.present(During(SomebodyElsesSnares, 2, 2));

// The ropemakers of Saltmere.

pub const ALEIT: Person = soul(
    "Aleit",
    "Mistress of the ropemakers",
    Female,
    Human,
    Saltmere,
    (0, 8),
    "We are closed. We have been closed for eleven years. And yet here you are, and I did not hear the door.",
)
.inside(GuildHall, 0);
pub const JOOST: Person = soul(
    "Joost",
    "Ropemaker",
    Male,
    Human,
    Saltmere,
    (-5, 6),
    "I keep the books here. Somebody has to write down how much rope we do not sell.",
)
.inside(GuildHall, 0)
.present(Before(SomebodySings, 7));
pub const MIES: Person = soul(
    "Mies",
    "Locksmith's widow",
    Female,
    Human,
    Saltmere,
    (1, 2),
    "The door was open? It is always open. There is nothing in here but me, and I am too heavy to carry.",
)
.inside(TownHouse, 5)
.old();

// The mercenaries of Ironmoor.

pub const HAUKE: Person = soul(
    "Captain Hauke",
    "Head of the Mercenaries' Guild",
    Male,
    Human,
    Ironmoor,
    (0, 8),
    "Before you say anything: I do not fight for honour, for love or on credit.",
)
.inside(GuildHall, 0);
pub const ILSE: Person = soul(
    "Ilse",
    "Quartermaster",
    Female,
    Human,
    Ironmoor,
    (5, 6),
    "Forty-one pairs of boots, and forty people. Somebody in here is not telling me something.",
)
.inside(GuildHall, 0);
pub const GERHILD: Person = soul(
    "Gerhild",
    "Banner bearer",
    Female,
    Human,
    Ironmoor,
    (-5, 6),
    "A banner is a long stick that everybody aims at. Somebody thought that this was an honour.",
)
.inside(GuildHall, 0);
pub const WERNHER: Person = soul(
    "Wernher",
    "Merchant with a heavy chest",
    Male,
    Human,
    Ironmoor,
    (6, 2),
    "Porcelain. Very old. Very fragile. Please write that down somewhere.",
)
.inside(GuildHall, 0)
.present(Before(TheWrongSideOfTheBridge, 1));
pub const WERNHER_AT_FORD: Person = Person {
    home: KestrelFord,
    indoors: None,
    offset: (1, -3),
    greeting: "I can explain that. Give me a moment to think how.",
    ..WERNHER
}
.present(At(TheWrongSideOfTheBridge, &[3]));
pub const ODILA: Person = soul(
    "Captain Odila",
    "Commander of the Third Company",
    Female,
    Human,
    KhansMound,
    (0, -6),
    "Halt. Password.",
)
.present(During(TheCompanyThatDidNotComeBack, 2, 5));
pub const ISHILD: Person = soul(
    "Ishild",
    "Lady in travelling clothes",
    Female,
    Human,
    Ironmoor,
    (5, 3),
    "Sit down. I have already paid for your drink, so that we can skip that part.",
)
.inside(Tavern, 0)
.present(During(ThePriceOfIronmoor, 0, 0));

// The wayfinders of Qaresh.

pub const ROSHAN: Person = soul(
    "Roshan",
    "Keeper of the great map",
    Male,
    Human,
    Qaresh,
    (0, 8),
    "Come closer. I have been blind for twenty years, so you will have to be interesting.",
)
.inside(GuildHall, 0)
.old();
pub const NASRIN: Person = soul(
    "Nasrin",
    "Surveyor",
    Female,
    Human,
    Qaresh,
    (5, 6),
    "Two thousand and six. Two thousand and seven. Good day. Now I have to go back to the gate and start again.",
)
.inside(GuildHall, 0);
pub const FARROKH: Person = soul(
    "Farrokh",
    "Copyist",
    Male,
    Human,
    Qaresh,
    (-5, 6),
    "I have drawn every road in the country, and I have never been further than the fig tree at the gate.",
)
.inside(GuildHall, 0)
.present(Presence::UntilEnding(TheRivalMap, 1));
