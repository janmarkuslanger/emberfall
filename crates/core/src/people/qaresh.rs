//! People of Qaresh and the country around it.

use super::prelude::*;

/// What people without a name say in the streets.
pub const SMALL_TALK: &[&str] = &[
    "Spill ale and you buy another. Spill water and you explain yourself in the hall.",
    "The Reader said twenty-nine fingers this morning. My father never heard her teacher say less than thirty-five.",
    "The caves in the east sing when the wind turns. If they stop, turn around as well.",
    "South of the walls the sand moves without any wind. That is the scorpions. Leave it alone.",
    "My uncle says that the giant in the west died of thirst. Look at the size of him, and learn.",
    "There was a city before this one. Its temple still sticks out of the sand, far to the east. Nobody asks where the people went.",
    "Count the way-stones on the road to Salim. If you count one too many, somebody has put it there for you.",
    "The old Reader lives south-west of here, next to a well with nothing in it. He says that he prefers it.",
    "The Wayfinders' Guild pays for a good pair of eyes. Roshan, who keeps the map, has none left himself. He says that it makes him picky.",
];

// Trade and lodging.
pub const RUSTAM: Person = Person {
    wares: &[
        SteelSword,
        Greatsword,
        DragonboneGreatsword,
        MoonlitKatanas,
        InfernoStaff,
    ],
    ..soul(
        "Rustam",
        "Smith",
        Male,
        Human,
        Qaresh,
        (-3, 4),
        "I quench in oil. A smith who quenches in water here is either very rich or about to be arrested.",
    )
    .inside(Smithy, 0)
};
pub const DELARA: Person = Person {
    wares: &[HuntingBow, FrostwoodBow, StormStaff, TempestStaff],
    ..soul(
        "Delara",
        "Bowyer",
        Female,
        Elf,
        Qaresh,
        (0, 5),
        "Dry air is kind to wood and cruel to strings. Buy two strings.",
    )
    .inside(Shop, 2)
};
pub const GOLI: Person = Person {
    potions: true,
    ..soul(
        "Goli",
        "Innkeeper",
        Female,
        Human,
        Qaresh,
        (-5, 9),
        "Wine is cheap, water is dear, and advice is included. Sit down.",
    )
    .inside(Tavern, 0)
};
pub const JAMSHID: Person = soul(
    "Jamshid",
    "Bootmaker",
    Male,
    Human,
    Qaresh,
    (6, -5),
    "Show me your soles. Oh. Oh dear. Sit down before you fall through them.",
);
pub const NOURI: Person = soul(
    "Nouri",
    "Glassblower",
    Female,
    Human,
    Qaresh,
    (-7, 0),
    "Look, but breathe the other way.",
);
pub const KAVEH: Person = soul(
    "Kaveh",
    "Dealer in old things",
    Male,
    Human,
    Qaresh,
    (8, 5),
    "Everything here belonged to somebody. That is why it has a price.",
);
pub const LALEH: Person = soul(
    "Laleh",
    "Guide",
    Female,
    Human,
    Qaresh,
    (-6, 5),
    "Tell me where you want to go, and I will tell you which hand to hold towards the sun.",
);
pub const ZIYAD: Person = soul(
    "Ziyad",
    "Camel driver between two journeys",
    Male,
    Human,
    Qaresh,
    (4, 3),
    "Buy me a cup and I will tell you a true story. Buy me two and it will be a good one.",
)
.inside(Tavern, 0);

// The hall and the water.
pub const TAHMINA: Person = soul(
    "Tahmina",
    "Mistress of the Measure",
    Female,
    Human,
    Qaresh,
    (0, 10),
    "In this hall, a word weighs as much as a skin of water. Do not spill any.",
)
.inside(GreatHall, 0);
pub const FARID: Person = soul(
    "Farid",
    "Advocate for water rights",
    Male,
    Human,
    Qaresh,
    (4, 8),
    "I have never lost a case. I have sometimes been given the wrong verdict.",
)
.inside(GreatHall, 0);
pub const BEHNAM: Person = soul(
    "Behnam",
    "Head of the First House",
    Male,
    Human,
    Qaresh,
    (-4, 8),
    "My family dug the first step down to the water. You are welcome.",
)
.inside(GreatHall, 0)
.old();
pub const ZAYNAB: Person = soul(
    "Zaynab",
    "Reader of the Mark",
    Female,
    Human,
    Qaresh,
    (-6, 15),
    "Stand back from the edge. Your shadow confuses the fish, and the fish confuse the water.",
)
.old();
pub const OMID: Person = soul(
    "Omid",
    "Apprentice of the Reader",
    Male,
    Human,
    Qaresh,
    (5, 15),
    "I have carried her cloth for six years. One day I may be allowed to get it wet.",
);
pub const NADIRA: Person = soul(
    "Nadira",
    "Retired caravan cook",
    Female,
    Human,
    Qaresh,
    (7, 12),
    "I have crossed this desert forty times. Now I cross the square, and it takes as long.",
)
.old();
pub const SOHRAB: Person = soul(
    "Sohrab",
    "Captain of the road wardens",
    Male,
    Human,
    Qaresh,
    (0, 5),
    "We guard nine hundred miles of road with thirty men. Work it out, and then feel sorry for us.",
)
.inside(Barracks, 0);

// The towers and the temples.
pub const MAHIN: Person = soul(
    "Mahin",
    "Astronomer of the east tower",
    Female,
    Human,
    Qaresh,
    (1, 3),
    "Speak softly. I have been awake since the day before yesterday.",
)
.inside(Tower, 1);
pub const HORMOZ: Person = soul(
    "Hormoz",
    "Astronomer of the west tower",
    Male,
    Human,
    Qaresh,
    (1, 3),
    "If the other tower sent you, the answer is no. If she sent you with an apology, sit down.",
)
.inside(Tower, 0)
.old();
pub const SHIRIN: Person = soul(
    "Shirin",
    "Scribe of walls",
    Female,
    Human,
    Qaresh,
    (0, 6),
    "Do not lean on that. It took me two years to get it to say anything.",
)
.inside(Temple, 0);
pub const QASIM: Person = soul(
    "Qasim",
    "Washer of the dead",
    Male,
    Human,
    Qaresh,
    (0, 6),
    "I have time for you. My other guests are patient.",
)
.inside(Temple, 1)
.present(Presence::UntilEnding(QuestId::NothingGoesIntoTheGround, 1));
pub const ANAHIT: Person = soul(
    "Anahit",
    "Weaver and widow",
    Female,
    Human,
    Qaresh,
    (8, 0),
    "I am only looking. I have been only looking for an hour.",
);

// The caravan that came twice.
pub const KAMILA: Person = soul(
    "Kamila",
    "Clerk of the gate",
    Female,
    Human,
    Qaresh,
    (2, -38),
    "Name, trade, number of animals, number of skins. In that order, and without the life story.",
);
pub const SORAYA: Person = soul(
    "Soraya",
    "Caravan hand",
    Female,
    Human,
    Qaresh,
    (-6, -35),
    "We are on the list. That seems to be the trouble.",
)
.present(Presence::Until(QuestId::TheCaravanThatCameTwice));
pub const BASHIR: Person = soul(
    "Bashir",
    "Caravan master",
    Male,
    Human,
    Qaresh,
    (-3, 2),
    "Thirty-one went out and thirty-one came in. Put that on my gravestone.",
)
.inside(Warehouse, 1)
.present(Presence::Until(QuestId::TheCaravanThatCameTwice));
pub const MANSUR: Person = soul(
    "Mansur",
    "Man with money for once",
    Male,
    Human,
    Qaresh,
    (4, 3),
    "Daoud. I mean Mansur. Who is asking?",
)
.inside(Tavern, 1)
.present(Presence::Until(QuestId::TheCaravanThatCameTwice));

// The country.
pub const RUQAYA: Person = soul(
    "Ruqaya",
    "Well-wife of the oasis",
    Female,
    Human,
    OasisOfSalim,
    (3, 2),
    "Drink first. Names later. That is the whole law here.",
);
pub const YUSUF: Person = soul(
    "Yusuf",
    "Gardener",
    Male,
    Human,
    OasisOfSalim,
    (-2, 3),
    "Mind the seedlings. They are older than they look, and so am I.",
)
.old();
pub const PARVIN: Person = soul(
    "Parvin",
    "Date farmer",
    Female,
    Human,
    DatepalmFarm,
    (0, 0),
    "Those stumps over there were forty palms. Good morning.",
);
pub const JALIL: Person = soul(
    "Jalil",
    "Keeper of a dry well",
    Male,
    Human,
    WellKeepersHouse,
    (2, -1),
    "I guard this well against thieves. It is easy work. There has been nothing in it for thirty years.",
)
.old();
pub const TALA: Person = soul(
    "Tala",
    "Goatherd",
    Female,
    Human,
    CaravansEnd,
    (3, 0),
    "The goats have the shade. You may ask them for a corner of it.",
);
pub const MUNIR: Person = soul(
    "Munir",
    "Young surveyor",
    Male,
    Human,
    SingingCaves,
    (4, -2),
    "Is that a lamp? Please say that it is a lamp.",
)
.present(Presence::During(QuestId::TheGuideWhoStayedHome, 1, 1));
