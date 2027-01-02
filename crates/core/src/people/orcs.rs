//! Those who keep watch on the eastern coast, and those who have got away overseas.

use super::prelude::*;
use Presence::{After, During};

pub const ASLAUG: Person = soul(
    "Aslaug",
    "Captain of the watch",
    Female,
    Human,
    Eastwatch,
    (1, -4),
    "I count sails. It used to be a quiet trade.",
);

/// An orc. Her race only decides what she would be if she were not.
pub const USHKA: Person = soul(
    "Ushka",
    "Orc who knocked",
    Female,
    Human,
    Eastwatch,
    (-5, -3),
    "Your soup is thin. I do not say it to complain. I say it because you look as if you could take it.",
)
.present(During(QuestId::TheOrcWhoKnocked, 0, 2));
pub const USHKA_AT_LASTANCHOR: Person = soul(
    "Ushka",
    "Shaman without a staff",
    Female,
    Human,
    Lastanchor,
    (3, -3),
    "I peel turnips. They talk less than trees, but they mean it.",
)
.present(After(QuestId::TheOrcWhoKnocked));

pub const HILDEGUND: Person = soul(
    "Hildegund",
    "Voice of the runaways",
    Female,
    Human,
    Lastanchor,
    (-1, 2),
    "We have one well, one lamp and forty opinions. Be welcome.",
)
.old();
pub const OTTOKAR: Person = soul(
    "Ottokar",
    "Forester without a forest",
    Male,
    Human,
    Lastanchor,
    (8, 2),
    "Do you hear that? No. That is just it. There ought to be leaves.",
)
.old();
pub const HJORDIS: Person = Person {
    wares: &[
        SteelSword,
        DragonboneGreatsword,
        MoonlitKatanas,
        FrostwoodBow,
        InfernoStaff,
        StormStaff,
    ],
    ..soul(
        "Hjordis",
        "Smith",
        Female,
        Human,
        Lastanchor,
        (-5, -2),
        "All of it is made from their iron. I find that it cuts better for it.",
    )
};
pub const REINMAR: Person = soul(
    "Reinmar",
    "First in the row",
    Male,
    Human,
    ThrallPits,
    (-4, -2),
    "Three hundred and four. Good. Nobody is missing.",
)
.present(During(QuestId::TheHandsInThePits, 1, 3));
