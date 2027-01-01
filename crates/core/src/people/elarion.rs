//! People of Elarion and the country around it.

use super::prelude::*;

/// What people without a name say in the streets.
pub const SMALL_TALK: &[&str] = &[
    "You are very welcome here. It will be noted when you leave.",
    "The Mirror Pool lies north-west of the walls. It is honest. Few people go twice.",
    "A leaf fell on my sleeve this morning. I wonder who it was.",
    "We have nine white stags. Please do not go near them when it rains.",
    "My neighbour died in the spring of the long frost. Or was it the one before? One should have sent a note.",
    "There is a cave in the south-west, Whisperroot. The amber in it still drips. So do the spiders.",
    "The singer in the tavern always stops one verse too early. We are all very grateful.",
    "South of Silverbough lies a barrow that is not one of ours. We do not discuss whose it is.",
];

// In the city.
pub const SAELITH: Person = soul(
    "Saelith",
    "Warden of the gate",
    Female,
    Elf,
    Elarion,
    (3, -37),
    "Enter. Wipe the road off your boots, and off your manners.",
);
pub const VALENTIN: Person = soul(
    "Valentin",
    "Painter",
    Male,
    Human,
    Elarion,
    (-3, -37),
    "Stand still. No, stay as you are. You have a very honest shadow.",
);
pub const OSGOOD: Person = soul(
    "Osgood",
    "Gravedigger for humans",
    Male,
    Human,
    Elarion,
    (49, -35),
    "Mind where you step. They do not mind, but I do.",
)
.old();
pub const TIBBALD: Person = soul(
    "Tibbald",
    "Honey seller",
    Male,
    Human,
    Elarion,
    (8, -5),
    "Honey! I mean: no honey. I shout it from habit.",
);
pub const AERIN: Person = soul(
    "Aerin",
    "Faelin's mother",
    Female,
    Elf,
    Elarion,
    (-22, 2),
    "He learned to swim here. In a single morning. The others took years.",
);
pub const SYLVAINE: Person = soul(
    "Sylvaine",
    "Woman by the eastern pool",
    Female,
    Elf,
    Elarion,
    (22, 3),
    "I am expecting somebody. It cannot be long now.",
);
pub const WILMOT: Person = Person {
    potions: true,
    ..soul(
        "Wilmot",
        "Innkeeper of the Tolerated Guest",
        Male,
        Human,
        Elarion,
        (-5, 9),
        "Sit down. An elf takes a year to finish a glass, so there is always room.",
    )
    .inside(Tavern, 0)
};
pub const CAERWYN: Person = soul(
    "Caerwyn",
    "Singer",
    Female,
    Elf,
    Elarion,
    (6, 9),
    "Ninety-nine verses tonight. Bring a cushion.",
)
.inside(Tavern, 0);
pub const ORESSA: Person = Person {
    wares: &[
        HuntingBow,
        FrostwoodBow,
        SteelSword,
        GaleStaff,
        StormStaff,
        TempestStaff,
    ],
    ..soul(
        "Oressa",
        "Bowyer",
        Female,
        Elf,
        Elarion,
        (0, 5),
        "I made this bow for your grandfather's grandfather. He never collected it. Would you like it?",
    )
    .inside(Shop, 0)
};
pub const THALANOR: Person = soul(
    "Thalanor",
    "Keeper of the Count",
    Male,
    Elf,
    Elarion,
    (1, 3),
    "Nobody is forgotten here. It is exhausting.",
)
.inside(Tower, 0)
.old();
pub const VAELIS: Person = soul(
    "Vaelis",
    "Mother of the temple",
    Female,
    Elf,
    Elarion,
    (0, 6),
    "Light a candle if you like. Not one of those eleven. Those are taken.",
)
.inside(Temple, 0)
.old();
pub const ISERIEL: Person = soul(
    "Iseriel",
    "Judge of Elarion",
    Female,
    Elf,
    Elarion,
    (0, 10),
    "Speak slowly and do not swear any oaths. People here remember them.",
)
.inside(GreatHall, 0)
.present(Presence::UntilEnding(QuestId::TheJudgesOwnCase, 0));
pub const SINDAREL: Person = soul(
    "Sindarel",
    "Clerk of the council",
    Male,
    Elf,
    Elarion,
    (4, 8),
    "Your request will be considered. Do you have a request?",
)
.inside(GreatHall, 0);
pub const MAERION: Person = soul(
    "Maerion",
    "Master of the Hunt",
    Male,
    Elf,
    Elarion,
    (-4, 8),
    "Nine, this year. All nine of them in splendid health.",
)
.inside(GreatHall, 0);
pub const ITHIEL: Person = soul(
    "Ithiel",
    "Lady of the house",
    Female,
    Elf,
    Elarion,
    (-2, 4),
    "How kind of you to visit us. All four of us are at home.",
)
.inside(TownHouse, 47);
pub const ORODAN: Person = soul(
    "Orodan",
    "Lord of the house",
    Male,
    Elf,
    Elarion,
    (1, 3),
    "Not that chair, please. It is taken.",
)
.inside(TownHouse, 47);
pub const CELAN: Person = soul(
    "Celan",
    "Officer of the guard",
    Male,
    Elf,
    Elarion,
    (0, 5),
    "If it is about my family, then I am on duty.",
)
.inside(Barracks, 0);

// Around the city.
pub const NAERIS: Person = soul(
    "Naeris",
    "Widow of Dewfall Farm",
    Female,
    Elf,
    DewfallFarm,
    (0, 0),
    "Barley is over there. If you are from the city, you need not pretend that you did not see me.",
);
pub const ELLOWYN: Person = soul(
    "Ellowyn",
    "Keeper of the tree",
    Female,
    Elf,
    Silverbough,
    (3, 3),
    "Please do not shake the branches. Please do not even breathe on them.",
);
pub const DAERITH: Person = soul(
    "Daerith",
    "Ellowyn's husband",
    Male,
    Elf,
    Silverbough,
    (1, 3),
    "Come in, come in. I was just leaving.",
)
.inside(House, 2)
.old()
.present(Presence::UntilEnding(QuestId::TheTreeThatWouldNotLetGo, 0));
pub const RHOSYN: Person = soul(
    "Rhosyn",
    "Warden of the Amberwood",
    Female,
    Elf,
    WardensLodge,
    (-1, 4),
    "You came on foot? Good. Horses gossip.",
)
.inside(House, 0);
pub const MABYN: Person = soul(
    "Mabyn",
    "Grandmother of Hollowmere",
    Female,
    Human,
    Hollowmere,
    (3, 0),
    "We do not get many visitors. We do not lock the door either. We gave that up.",
)
.old();
pub const HALION: Person = soul(
    "Halion",
    "Exile",
    Male,
    Elf,
    HuntersLodge,
    (0, 3),
    "Leave the door open a little. I like to know that it opens.",
)
.inside(House, 1)
.old()
.present(Presence::Until(QuestId::TheJudgesOwnCase));

// Only to be met in the course of a quest.
pub const FAELIN: Person = soul(
    "Faelin",
    "Aerin's son",
    Male,
    Human,
    WhisperrootCave,
    (4, 2),
    "Quietly, please. I am trying to keep still.",
)
.present(Presence::During(QuestId::LateAutumn, 2, 2));
