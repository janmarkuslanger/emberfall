//! People of Greywater and the country around it.

use super::prelude::*;

/// What people without a name say in the streets.
pub const SMALL_TALK: &[&str] = &[
    "What was I called before? Wet. Same as now.",
    "We have no lord here. We have a harbour mistress and a tide, and only one of them listens.",
    "Count your fingers after you shake hands with a wrecker. Their camp is south-west, by the rocks.",
    "The eeler east of here talks to his traps. Lately he says that something talks back.",
    "There are stones to the north that lean a little further every year. Nobody has seen them do it.",
    "An abbey went under in the west, in one night, monks and all. The roof still shows at low tide.",
    "West of the smugglers there is a landing with a boat that nobody wants. Ask yourself why.",
    "Peat keeps everything. Butter, boots, people. Ask at the Bog Graves, they will not interrupt you.",
    "If you hear voices in the Smugglers' Hole, they are discussing the price of you.",
];

pub const SENARA: Person = soul(
    "Senara",
    "Harbour mistress of Greywater",
    Female,
    Human,
    Greywater,
    (0, 10),
    "No lord has ever sat in this chair. It is too damp for them. What do you want?",
)
.inside(GreatHall, 0);

pub const MERRYN: Person = soul(
    "Merryn",
    "Warden of the gate",
    Female,
    Human,
    Greywater,
    (-2, -37),
    "Give me a name. It does not have to be yours.",
);

pub const GRYFF: Person = soul(
    "Gryff",
    "Ship's cook without a ship",
    Male,
    Human,
    Greywater,
    (3, -31),
    "I keep making soup for nineteen. I cannot get the amounts right anymore.",
);

pub const KERENSA: Person = Person {
    potions: true,
    ..soul(
        "Kerensa",
        "Innkeeper",
        Female,
        Human,
        Greywater,
        (-5, 9),
        "Eel stew, eel pie, or hungry. If you want to forget something, that is the top shelf.",
    )
    .inside(Tavern, 0)
};

pub const GWENORA: Person = Person {
    wares: &[
        SteelSword,
        Greatsword,
        MoonlitKatanas,
        FrostwoodBow,
        StormStaff,
        TempestStaff,
    ],
    ..soul(
        "Gwenora",
        "Smith and weapon trader",
        Female,
        Human,
        Greywater,
        (-3, 4),
        "I grease everything twice. Rust is the only thief in this town who works every night.",
    )
    .inside(Smithy, 0)
};

pub const ISOTT: Person = soul(
    "Isott",
    "Goldsmith",
    Female,
    Human,
    Greywater,
    (0, 5),
    "I do not ask where the gold comes from. I only ask it to sit still.",
)
.inside(Shop, 0);

pub const YSELLA: Person = soul(
    "Ysella",
    "Mother of the temple",
    Female,
    Human,
    Greywater,
    (0, 6),
    "Mind the buckets. The roof and I are having a disagreement.",
)
.inside(Temple, 0)
.old();

pub const HEDREK: Person = soul(
    "Hedrek",
    "Clerk of warrants",
    Male,
    Human,
    Greywater,
    (0, 5),
    "Dead is one form. Alive is three. Please keep that in mind out there.",
)
.inside(Barracks, 0)
.old();

pub const CUBERT: Person = soul(
    "Cubert",
    "Sailor, retired by the sea",
    Male,
    Human,
    Greywater,
    (2, 7),
    "Sit down. Not there, that is where I fall.",
)
.inside(Tavern, 1)
.old();

pub const LOWEN: Person = soul(
    "Lowen",
    "Rope maker",
    Female,
    Human,
    Greywater,
    (-4, -15),
    "Everything in this town hangs on me. Some of it means that very literally.",
);

pub const HEDRA: Person = soul(
    "Hedra",
    "Leech gatherer",
    Female,
    Human,
    Greywater,
    (-16, -30),
    "I stand in the pond until they come. It is the only trade where one is the bait and the boss.",
)
.old();

pub const JAGO: Person = soul(
    "Jago",
    "Deaf old man",
    Male,
    Human,
    Greywater,
    (19, -6),
    "Look at me when you talk. And take that hand away from your mouth.",
)
.old();

pub const PETROK: Person = soul(
    "Petrok",
    "Fisherman without a boat",
    Male,
    Human,
    Greywater,
    (-18, 2),
    "Four children, no boat. You would be surprised how loud that is at breakfast.",
);

pub const TEGEN: Person = soul(
    "Tegen",
    "Peat seller",
    Female,
    Human,
    Greywater,
    (4, -9),
    "Peat! Burns slow, smells worse. My brother cuts it. He used to.",
);

pub const COLAN: Person = soul(
    "Colan",
    "Peat cutter",
    Male,
    Human,
    Greywater,
    (5, 1),
    "They are polite to me here. I do not think that it is a good sign.",
)
.inside(Barracks, 0);

pub const GERREN: Person = soul(
    "Gerren",
    "Owner of nine boats",
    Male,
    Human,
    Greywater,
    (18, 2),
    "Nine boats, and every one of them leaks money.",
);

pub const RUAN: Person = soul(
    "Ruan",
    "Ship owner",
    Male,
    Human,
    Greywater,
    (-3, 2),
    "Forgive me if I do not get up. The foot, you understand. And the cough. And the company.",
)
.inside(Warehouse, 0)
.old();

pub const MASSEN: Person = soul(
    "Massen",
    "Eeler",
    Male,
    Human,
    EelersHut,
    (1, -1),
    "Quiet. They can hear you being hungry.",
);

/// Nobody else may need him: one ending takes him away.
pub const TALEK: Person = soul(
    "Talek",
    "Farmer",
    Male,
    Human,
    SaltreedFarm,
    (0, 0),
    "Salt in the soil, salt in the well. The horse is the only sweet thing on this farm.",
)
.present(Presence::UntilEnding(QuestId::FalseLights, 0));

pub const DEMELZA: Person = soul(
    "Demelza",
    "Fisherman's wife",
    Female,
    Human,
    Reedham,
    (-2, 2),
    "If you are selling something, no. If you are hungry, sit.",
)
.present(Presence::UntilEnding(QuestId::TheManTheTideReturned, 1));

pub const BRANOK: Person = soul(
    "Branok",
    "The man who came back",
    Male,
    Human,
    Reedham,
    (3, 2),
    "Good day. Do we know each other? You would have to tell me.",
)
.present(Presence::UntilEnding(QuestId::TheManTheTideReturned, 1));

pub const LOVEDAY: Person = soul(
    "Ann",
    "Candle maker, recently",
    Female,
    Human,
    Candlewick,
    (1, 0),
    "My name is Ann. I have always been called Ann. Why do you ask?",
)
.present(Presence::During(QuestId::YesterdaysRing, 3, 3));
