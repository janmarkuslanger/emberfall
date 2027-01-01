//! People of Highspire and the country around it.

use super::prelude::*;

/// What people without a name say in the streets.
pub const SMALL_TALK: &[&str] = &[
    "Thirteen towers. If you counted more, count again, and more quietly.",
    "The Faculty of Law has not greeted the Faculty of Numbers since my grandfather's day. Nobody has asked why. It would take years.",
    "Everything up here was carried up by somebody. Even the stones. Even the scholars' breakfast.",
    "If you hear the bell from Cloudrest, do not run. Stand still and listen for where the mountain is going.",
    "There is smoke above the Old Observatory some nights. The university says that it is mist.",
    "West of here they take a toll for the road. The man who counts the coins does it in verse, I am told.",
    "The caves in the east answer you before you call. People pay good money to be ignored like that.",
    "On a clear night you can see a lamp far down in the south-west. Last Lantern. After that, it is only snow.",
];

pub const JORUNDA: Person = soul(
    "Jorunda",
    "Speaker of the porters",
    Female,
    Human,
    Highspire,
    (3, -38),
    "We carry it up. They write down who sent it. That is how this city works.",
);
pub const OSK: Person = soul(
    "Osk",
    "Porter who keeps the store",
    Male,
    Human,
    Highspire,
    (0, 4),
    "Forty-one years on the steps. My knees can tell you the weight of anything.",
)
.inside(Warehouse, 0)
.old();
pub const PENNICK: Person = soul(
    "Pennick",
    "Clerk of the bursary",
    Male,
    Human,
    Highspire,
    (0, 3),
    "If it is about a form, it is the wrong form.",
)
.inside(TownHouse, 11);
pub const QUINTILLA: Person = soul(
    "Quintilla",
    "Rector of Highspire",
    Female,
    Human,
    Highspire,
    (0, 10),
    "Thirteen deans under one roof. I have seen wolves share a sheep with better manners.",
)
.inside(GreatHall, 0)
.old();
pub const CRISPIAN: Person = soul(
    "Crispian",
    "Bursar",
    Male,
    Human,
    Highspire,
    (-4, 8),
    "Wisdom is free. Candles, firewood and roofs are not.",
)
.inside(GreatHall, 0);
pub const BENEDIKTA: Person = soul(
    "Benedikta",
    "Registrar",
    Female,
    Human,
    Highspire,
    (4, 8),
    "Name, place of birth, purpose of visit. I ask everybody. I asked my husband.",
)
.inside(GreatHall, 0);
pub const SERAPHINE: Person = soul(
    "Seraphine",
    "Maker of star charts",
    Female,
    Human,
    Highspire,
    (1, 4),
    "Mind the ink. That puddle was the Southern Crown.",
)
.inside(Tower, 0);
pub const HIERONYMUS: Person = soul(
    "Hieronymus",
    "Librarian",
    Male,
    Human,
    Highspire,
    (1, 4),
    "You may touch the books. I shall watch your hands while you do.",
)
.inside(Tower, 11)
.old();
pub const PELLEGRIN: Person = soul(
    "Pellegrin",
    "Sworn copyist",
    Male,
    Human,
    Highspire,
    (-3, 2),
    "I copy. I do not read. People confuse the two.",
)
.inside(Tower, 11);
pub const ADELHARD: Person = soul(
    "Adelhard",
    "Dean of the Faculty of Stars",
    Male,
    Human,
    Highspire,
    (1, 4),
    "The sky is in excellent order. I would know if it were not.",
)
.inside(Tower, 2)
.old();
pub const CORISANDE: Person = soul(
    "Corisande",
    "Dean of the Faculty of Numbers",
    Female,
    Elf,
    Highspire,
    (1, 4),
    "You took sixty-two steps to get up here. The Faculty of Stone says sixty. Now you know what I live with.",
)
.inside(Tower, 3);
pub const IGNACE: Person = soul(
    "Ignace",
    "Master of examinations",
    Male,
    Human,
    Highspire,
    (1, 4),
    "Sit. Everybody who comes in here should sit. I have made grown men faint.",
)
.inside(Tower, 4)
.old();
pub const WOLFHART: Person = soul(
    "Wolfhart",
    "Dean of the Faculty of Stone",
    Male,
    Human,
    Highspire,
    (1, 4),
    "Granite does not argue. I have always respected that in it.",
)
.inside(Tower, 5);
pub const SAELWYN: Person = soul(
    "Saelwyn",
    "Reader in echoes",
    Female,
    Elf,
    Highspire,
    (1, 4),
    "Speak. No, a little to the left. This room has opinions.",
)
.inside(Tower, 12);
pub const ODILO: Person = soul(
    "Brother Odilo",
    "Monk and infirmarian",
    Male,
    Human,
    Highspire,
    (0, 6),
    "Pray if you like. If it is a cough, I have something better.",
)
.inside(Temple, 0);
pub const TIBURTIUS: Person = soul(
    "Tiburtius",
    "Reader in beasts",
    Male,
    Human,
    Highspire,
    (5, 1),
    "Do not move. There is a sparrow behind you that I have not counted yet.",
);
pub const ERMENGARD: Person = soul(
    "Ermengard",
    "Captain of the guard",
    Female,
    Human,
    Highspire,
    (0, 5),
    "We guard the scholars from the wilds. Most days it is the other way round.",
)
.inside(Barracks, 0);
pub const IRMHILD: Person = Person {
    wares: &[
        SteelSword,
        DragonboneGreatsword,
        MoonlitKatanas,
        FrostwoodBow,
        InfernoStaff,
        StormStaff,
    ],
    ..soul(
        "Irmhild",
        "Smith and grinder of lenses",
        Female,
        Human,
        Highspire,
        (-3, 4),
        "Lenses on the left, blades on the right. Both are for seeing things end.",
    )
    .inside(Smithy, 0)
};
pub const FRIDOLIN: Person = Person {
    potions: true,
    ..soul(
        "Fridolin",
        "Innkeeper",
        Male,
        Human,
        Highspire,
        (-5, 9),
        "Scholars at the long table, porters by the door. Sit wherever you like and annoy everybody.",
    )
    .inside(Tavern, 0)
};

// The country around the city.
pub const UBBE: Person = soul(
    "Ubbe",
    "Snow warden",
    Male,
    Human,
    Cloudrest,
    (-2, 2),
    "Talk softly. She is carrying a lot of snow today.",
)
.old();
pub const MIRTE: Person = soul(
    "Mirte",
    "Cheesemonger",
    Female,
    Human,
    Cloudrest,
    (3, 2),
    "Above the clouds we have sun, goats and no news. What did you bring?",
);
pub const WIEBKA: Person = soul(
    "Wiebka",
    "Farmer on the terraces",
    Female,
    Human,
    TerraceFarm,
    (0, 0),
    "Mind the wall. I have built it nine times, and I am fond of this one.",
)
.old();
pub const MELCHIOR: Person = soul(
    "Melchior",
    "Dismissed astronomer",
    Male,
    Human,
    AstronomersHut,
    (1, -1),
    "Put that torch down. You are ruining a perfectly good dark.",
);
pub const TORHILD: Person = soul(
    "Torhild",
    "Keeper of the lantern",
    Female,
    Human,
    LastLantern,
    (3, 0),
    "I am ninety-four. Ask quickly.",
)
.old();
pub const JOSTEIN: Person = soul(
    "Jostein",
    "Goatherd",
    Male,
    Human,
    EchoCaverns,
    (5, 0),
    "You are not an echo.",
)
.present(Presence::During(QuestId::TheEchoComesFirst, 1, 1));
