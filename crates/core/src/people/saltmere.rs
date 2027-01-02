//! People of Saltmere and the country around it.

use super::prelude::*;

/// What people without a name say in the streets.
pub const SMALL_TALK: &[&str] = &[
    "The tide took my hat and brought back a shoe. I call that a fair trade.",
    "When the lower lamp burns, turn your boat. My grandfather said that. He never said why.",
    "Count your change, count your fingers, count the crew. In that order.",
    "There is a grotto north-east of here. At low tide it is a cave. At high tide it is a grave.",
    "They found good oak on the beach below the wreck. Nobody asks what it was before.",
    "Brannoc's hut is west of here, by the water. He hears everything and repeats half of it.",
    "Far up the coast a stone stands that catches the first sun. My mother left bread there.",
    "Old Enno at the quay, east of here, lends his boat to anybody. He says it always comes back.",
    "The Hollow Tower has no door and no keeper. I would not go for the view.",
    "The ropemakers have a fine hall. In thirty years, I have never seen a rope come out of it. Nor anybody go in through the front.",
];

// The door in the net, and the yellow flag

pub const WILMET: Person = soul(
    "Wilmet",
    "Net fisher",
    Female,
    Human,
    Saltmere,
    (21, 8),
    "I pull, I sort, I throw half of it back. It works with people too.",
);

pub const COLL: Person = soul(
    "Coll",
    "Oarsman, retired",
    Male,
    Human,
    Saltmere,
    (1, 2),
    "Forty years with my back to where I was going. You miss very little that way.",
)
.inside(Tavern, 1)
.old();

pub const PASK: Person = soul(
    "Doctor Pask",
    "City physician",
    Male,
    Human,
    Saltmere,
    (1, 2),
    "The poor pay nothing here. Sit, and tell me where it hurts.",
)
.inside(TownHouse, 2)
.old()
.present(Presence::UntilEnding(QuestId::TheDoorInTheNet, 0));

pub const JOVETA: Person = soul(
    "Joveta",
    "Midwife",
    Female,
    Human,
    Saltmere,
    (1, 2),
    "If it is not coming tonight, it can wait until I have washed my hands.",
)
.inside(TownHouse, 16);

pub const EBBO: Person = soul(
    "Ebbo",
    "Farmhand",
    Male,
    Human,
    SaltmeadowFarm,
    (-7, 0),
    "Good soil, this. As long as you do not ask what the sea wants for it.",
);

pub const HAAS: Person = soul(
    "Lubbert Haas",
    "Captain of the Patience",
    Male,
    Human,
    Saltmere,
    (22, -31),
    "Keep your distance from my ship, friend. For your own good.",
)
.present(Presence::Until(QuestId::UnderTheYellowFlag));

// Nothing to declare

pub const CRISPIN: Person = soul(
    "Crispin Vane",
    "Customs officer",
    Male,
    Human,
    Saltmere,
    (-3, -38),
    "One loaf, one blade, no stamp missing. You may pass. So few may.",
)
.present(Presence::UntilEnding(QuestId::NothingToDeclare, 1));

pub const LIESE: Person = soul(
    "Liese Vane",
    "Laundress",
    Female,
    Human,
    Saltmere,
    (1, 2),
    "Mind the sheets. They belong to people who count them.",
)
.inside(TownHouse, 14)
.present(Presence::UntilEnding(QuestId::NothingToDeclare, 1));

pub const FENNA: Person = soul(
    "Fenna",
    "Lamplighter",
    Female,
    Human,
    Saltmere,
    (9, -13),
    "I see this city when it thinks that nobody is looking.",
);

pub const TRIJN: Person = soul(
    "Trijn",
    "Widow without a boat",
    Female,
    Human,
    Saltmere,
    (21, -20),
    "I used to fish. Now I watch others do it, and I am never satisfied.",
);

pub const DORN: Person = soul(
    "Adriaan Dorn",
    "Merchant in vinegar",
    Male,
    Human,
    Saltmere,
    (-3, 4),
    "Vinegar. It keeps things from going bad. So do I.",
)
.inside(Warehouse, 5)
.present(Presence::Until(QuestId::NothingToDeclare));

// Seven strokes

pub const IVO: Person = soul(
    "Ivo Marsh",
    "Gaoler",
    Male,
    Human,
    Saltmere,
    (0, 3),
    "One cell, one key, one blanket. We have never needed more, until now.",
)
.inside(Barracks, 1);

pub const STOWAWAY: Person = soul(
    "The stowaway",
    "Nobody knows her language",
    Female,
    Human,
    Saltmere,
    (4, 5),
    "Seth? Seth hava?",
)
.inside(Barracks, 1)
.present(Presence::Until(QuestId::SevenStrokes));

pub const CORNEEL: Person = soul(
    "Corneel",
    "Mate of the Heron",
    Male,
    Human,
    Saltmere,
    (4, 6),
    "You are standing in my light. Stand in somebody else's.",
)
.inside(Tavern, 1)
.present(Presence::Until(QuestId::SevenStrokes));

pub const PEPIJN: Person = soul(
    "Pepijn",
    "Cook of the Heron",
    Male,
    Human,
    Saltmere,
    (18, -14),
    "Stew. Do not ask what of. I do not ask either.",
);

pub const MAELIS: Person = soul(
    "Maelis",
    "Woman from beyond the Sound",
    Female,
    Human,
    TidewaterGrotto,
    (3, -2),
    "Hava. Hava, hava.",
)
.old()
.present(Presence::During(QuestId::SevenStrokes, 4, 4));

// The lower lamp

pub const SUNNIVA: Person = soul(
    "Sunniva",
    "Keeper of the harbour light",
    Female,
    Human,
    Saltmere,
    (1, 3),
    "Ninety-one steps. I say good evening to every one of them.",
)
.inside(Tower, 0);

pub const MATIS: Person = soul(
    "Matis",
    "Horse-breaker, once a pilot",
    Male,
    Human,
    KestrelFord,
    (-3, -5),
    "No sea for days in any direction. That is why I came.",
)
.present(Presence::Until(QuestId::TheLowerLamp));

// The tenant of the back room

pub const GUDULA: Person = Person {
    potions: true,
    ..soul(
        "Gudula",
        "Landlady of the Three Herrings",
        Female,
        Human,
        Saltmere,
        (-5, 9),
        "Pay first, drink second, cry outside. Those are the rules of the house.",
    )
    .inside(Tavern, 2)
};

pub const LAMBERT: Person = soul(
    "Lambert Wick",
    "Grieving nephew",
    Male,
    Human,
    Saltmere,
    (-38, -14),
    "I am in mourning. Do you know what a good black coat costs?",
);

// Presumed drowned

pub const WOLFERT: Person = soul(
    "Wolfert Pruys",
    "Dead, by the register",
    Male,
    Human,
    Saltmere,
    (-3, 7),
    "You did not see me. Nobody does. It is official.",
)
.inside(Tavern, 1);

pub const ANNEKE: Person = soul(
    "Anneke Pruys",
    "Sailor's widow",
    Female,
    Human,
    Saltmere,
    (-42, 23),
    "My husband was a good man. Is. Was.",
);

pub const GEERTE: Person = soul(
    "Geerte",
    "Old woman at the window",
    Female,
    Human,
    SaltmeadowFarm,
    (1, 2),
    "Tiede? No. The step is wrong. Come in all the same.",
)
.inside(House, 0)
.old();

// Smaller matters

pub const HINRIK: Person = soul(
    "Hinrik Zand",
    "Carver of figureheads",
    Male,
    Human,
    Saltmere,
    (-2, 2),
    "Stand still. I am looking at you. With the hands, yes. They are the better pair.",
)
.inside(Shop, 0)
.old();

pub const ANSGAR: Person = soul(
    "Ansgar Thole",
    "Captain of the harbour watch",
    Male,
    Human,
    Saltmere,
    (0, 5),
    "If it floats, it is the harbourmaster's. If it bleeds, it is mine.",
)
.inside(Barracks, 0);

pub const HILKE: Person = soul(
    "Hilke",
    "Salt carter",
    Female,
    Human,
    Saltmere,
    (-5, -34),
    "Salt to the farms, turnips back. Nobody has ever written a song about it.",
);

pub const WIM: Person = soul(
    "Wim",
    "Hilke's boy",
    Male,
    Human,
    Saltmere,
    (-10, -34),
    "There is nothing in the cart. Why does everybody ask about the cart?",
)
.young();
