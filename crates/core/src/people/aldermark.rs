//! People of Aldermark and the country around it.

use super::prelude::*;

/// What people without a name say in the streets.
pub const SMALL_TALK: &[&str] = &[
    "There used to be houses where the new park is. Lark Row. Now there are birches, and nobody asks them for rent.",
    "Do not rest under the oak in the west. The branches are good, and so were the ropes.",
    "The woodcutter's cabin is empty again. That makes three woodcutters.",
    "My uncle looked for silver helmets on the old battlefield, north-east of here. He found one. Somebody was still using it.",
    "Half the noble quarter is built from Raven Keep. I would not want to sleep between stones that remember.",
    "In the war, they carried the city's books to a cave in the south, under the roots. Books first, then the people.",
    "North of here is a cave that weeps. My wife says it has every reason to.",
    "The highwaymen behind Oakhill eat better bread than we do. Ask yourself how.",
    "The mages have a hall of their own here now. They take in anybody who can light a candle. My broom can do that, if you hold it close enough to the stove.",
];

// The gate and the southern rows.

pub const FRIDE: Person = soul(
    "Fride",
    "Carter",
    Female,
    Human,
    Aldermark,
    (3, -38),
    "Easy. Easy. I was talking to the horse.",
);

pub const TIELE: Person = soul(
    "Tiele",
    "Fride's brother",
    Male,
    Human,
    WoodcuttersCabin,
    (-2, 4),
    "Is the mare all right?",
)
.inside(House, 0)
.present(Presence::During(QuestId::TheHorseCameHomeAlone, 0, 0));

pub const KUNNE: Person = soul(
    "Mother Kunne",
    "Cook for ninety",
    Female,
    Human,
    Aldermark,
    (-23, -42),
    "There is always one more bowl. It gets thinner, but there is one.",
)
.old();

pub const EKKEHARD: Person = soul(
    "Ekkehard",
    "Master of the granary",
    Male,
    Human,
    Aldermark,
    (0, 2),
    "Everything is accounted for. Please do not touch the sacks.",
)
.inside(Warehouse, 1)
.present(Presence::UntilEnding(QuestId::WhatTheGranaryAte, 1));

pub const NOTBURGA: Person = soul(
    "Notburga",
    "Potter",
    Female,
    Human,
    Aldermark,
    (0, 3),
    "Do not lean on anything. It is either wet or hot.",
)
.inside(House, 0)
.old();

// The registers, the court and the council.

pub const THEDA: Person = soul(
    "Theda",
    "Clerk, she says",
    Female,
    Human,
    Aldermark,
    (14, 15),
    "You are looking at me. People have stopped doing that.",
);

pub const BALDUIN: Person = soul(
    "Balduin",
    "Keeper of the registers",
    Male,
    Human,
    Aldermark,
    (2, 3),
    "Whoever is in these books was here. That is all the eternity we can offer.",
)
.inside(TownHouse, 3)
.old();

pub const ROSAMUND: Person = Person {
    potions: true,
    ..soul(
        "Rosamund",
        "Innkeeper by the western wall",
        Female,
        Human,
        Aldermark,
        (-5, 9),
        "Hedda has the music. I have the cheaper beer and the better memory.",
    )
    .inside(Tavern, 1)
};

pub const SIEVERT: Person = soul(
    "Sievert",
    "Notary",
    Male,
    Human,
    Aldermark,
    (0, 3),
    "Sit down. Sitting is free of charge.",
)
.inside(TownHouse, 15);

pub const IMMO: Person = soul(
    "Immo",
    "Judge, retired",
    Male,
    Human,
    Aldermark,
    (-8, 15),
    "I like to sit where I can see the door of the court. In case they need me. They do not.",
)
.old();

pub const AMALBERGA: Person = soul(
    "Amalberga",
    "Councillor",
    Female,
    Human,
    Aldermark,
    (5, 4),
    "If it is a complaint, form a line. If it is praise, you are in the wrong hall.",
)
.inside(GreatHall, 0);

pub const RUTHARD: Person = soul(
    "Ruthard",
    "Bailiff of the court",
    Male,
    Human,
    Aldermark,
    (0, 5),
    "The law is patient. I am not the law.",
)
.inside(Barracks, 1);

// The house of the glover.

pub const DETMAR: Person = soul(
    "Detmar",
    "Nephew of a dead glover",
    Male,
    Human,
    Aldermark,
    (-18, -23),
    "Do I look like somebody who inherits? Exactly.",
);

pub const IRMGARD: Person = soul(
    "Irmgard",
    "Glover",
    Female,
    Human,
    Aldermark,
    (2, 3),
    "Show me your hands. Hm. Somebody ought to look after those.",
)
.inside(TownHouse, 20);

pub const BERTHILD: Person = soul(
    "Berthild",
    "Housekeeper",
    Female,
    Human,
    Aldermark,
    (-2, 2),
    "I still lay a place for him. One does not stop after thirty-one years.",
)
.inside(TownHouse, 20)
.old();

pub const WUNIBALD: Person = soul(
    "Wunibald",
    "Journeyman without a master",
    Male,
    Human,
    Hearthvale,
    (0, 3),
    "With a W. People always get it wrong.",
)
.inside(House, 2);

// The noble quarter and the new park.

pub const BURKHART: Person = soul(
    "Burkhart",
    "Gardener of the new park",
    Male,
    Human,
    Aldermark,
    (-44, 30),
    "Keep off the grass. Not because of me. It is very young.",
);

pub const LUDGER: Person = soul(
    "Ludger",
    "Lamplighter",
    Male,
    Human,
    Aldermark,
    (-33, 31),
    "Eighty-four lamps. I know all of them by their cough.",
)
.old();

pub const PHILIPPA: Person = soul(
    "Lady Philippa",
    "Patron of the new park",
    Female,
    Human,
    Aldermark,
    (24, 24),
    "You may admire the house from here. It does not need to be any closer.",
);

pub const ANNELORE: Person = soul(
    "Annelore",
    "Mason's wife",
    Female,
    Human,
    Aldermark,
    (43, -11),
    "You do not happen to have seen a man with a chisel? No. Nobody has.",
);

pub const JOBST: Person = soul(
    "Jobst",
    "Mason",
    Male,
    Human,
    RavenKeep,
    (-3, -5),
    "Speak quietly. They are listening, and they are rather formal.",
)
.present(Presence::During(QuestId::ADoorstepFromRavenKeep, 0, 2));

pub const GISBERT: Person = soul(
    "Gisbert",
    "Keeper of the duelling swords",
    Male,
    Human,
    Aldermark,
    (6, 32),
    "I only carry them. What people do with them is between them and the grass.",
)
.old();

pub const RUPRECHT: Person = soul(
    "Lord Ruprecht",
    "Old soldier",
    Male,
    Human,
    Aldermark,
    (2, 3),
    "I sleep badly and get up early. It looks like discipline.",
)
.inside(TownHouse, 68)
.old();

pub const LEANDER: Person = soul(
    "Leander of Thann",
    "Heir of an empty chair",
    Male,
    Human,
    Aldermark,
    (0, 3),
    "Did you see my hand just now? It did not shake. Did it?",
)
.inside(TownHouse, 69);

pub const HILTRUD: Person = soul(
    "Hiltrud of Thann",
    "Leander's mother",
    Female,
    Human,
    Aldermark,
    (-3, 2),
    "In this house, we speak about the weather. It is safer.",
)
.inside(TownHouse, 69);

pub const WENDEL: Person = soul(
    "Wendel",
    "Farmhand, once a squire",
    Male,
    Human,
    SaltmeadowFarm,
    (-2, 3),
    "I learned my letters at fifty. I recommend it. One sleeps less.",
)
.inside(House, 0)
.old();
