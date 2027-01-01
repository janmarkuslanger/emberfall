//! People of the tales for experienced heroes.

use super::prelude::*;
use Presence::{At, Before, During};
use QuestId::*;

pub const JORGEN: Person = soul(
    "Jorgen",
    "Lamplighter, long dead",
    Male,
    Human,
    FrozenFalls,
    (-4, 0),
    "Two thousand and twelve.",
)
.old()
.present(During(TheDeadGoNorth, 2, 3));
pub const VESNA: Person = soul(
    "Vesna",
    "Woman in mourning",
    Female,
    Human,
    Reedham,
    (-1, -6),
    "You have lost somebody. One can hear it in the way you walk.",
)
.present(Before(ThoseWhoFetchThemHome, 8));
pub const LUKAN: Person = soul(
    "Lukan",
    "Vesna's son",
    Male,
    Human,
    Reedham,
    (2, -7),
    "It is a fine day.",
)
.present(At(ThoseWhoFetchThemHome, &[0, 1, 2, 3, 4, 5, 7, 8]));
pub const ITHMAR: Person = soul(
    "Ithmar",
    "The first mourner",
    Male,
    Elf,
    GravesOfTheFirst,
    (-1, -6),
    "Be quiet, please. She sleeps so lightly.",
)
.old()
.present(During(TheFirstMourner, 2, 6));
pub const DARIUSH: Person = soul(
    "Dariush",
    "Water merchant",
    Male,
    Human,
    OasisOfSalim,
    (-5, -5),
    "Water is the only thing worth owning. Ask anybody who has none.",
);
pub const LENZ: Person = soul(
    "Lenz",
    "Hewer, missing for thirty-eight years",
    Male,
    Human,
    DeepSeam,
    (1, -2),
    "Three, pause, two. You have to keep the pause, or it means something else.",
)
.old()
.present(During(TheSeamThatAnswers, 2, 6));
pub const BRANDT: Person = soul(
    "Colonel Brandt",
    "Officer of the crown",
    Male,
    Human,
    KestrelFord,
    (-4, 1),
    "Stand up straight when you talk to me. There. Is that not better?",
)
.present(Before(TheFortWithTheOpenDoor, 6));
pub const ILVA: Person = soul(
    "Captain Ilva",
    "Deserter",
    Female,
    Human,
    BrokenFort,
    (2, -6),
    "The gate is open. Wipe your feet, somebody has just mopped.",
)
.present(Presence::Until(TheFortWithTheOpenDoor));
pub const HESPER: Person = soul(
    "Hesper",
    "Assistant at the observatory",
    Female,
    Elf,
    OldObservatory,
    (2, -6),
    "I was never here. I have put it in writing.",
)
.present(Before(AStarInTheWrongPlace, 2));
pub const HESPER_IN_CAVE: Person = Person {
    home: EchoCaverns,
    offset: (1, -3),
    greeting: "I am holding it. Please do not make me laugh.",
    ..HESPER
}
.present(During(AStarInTheWrongPlace, 3, 4));
pub const SIGNILD: Person = soul(
    "Signild",
    "Painter of signs",
    Female,
    Human,
    LastLantern,
    (-4, 0),
    "Fresh paint. Everybody touches it, and then they look surprised.",
);
pub const ARNULF: Person = soul(
    "Arnulf",
    "Judge, retired",
    Male,
    Human,
    Cloudrest,
    (4, -2),
    "The air up here is so clean. One forgets everything.",
)
.old();
