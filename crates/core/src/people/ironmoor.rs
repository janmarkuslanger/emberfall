//! People of Ironmoor and the country around it.

use super::prelude::*;

/// What people without a name say in the streets.
pub const SMALL_TALK: &[&str] = &[
    "Whistle before you walk under a hoist. The ones who did not are in the yard behind the temple.",
    "The Deep Seam lies an hour east of the gate. They boarded it up two years ago. Boards do not stay up.",
    "Three bells means shut the doors. Two bells means soup. Learn the difference before you learn anything else.",
    "The herder in the hut west of here sells good cheese. He has a lodger now who never comes to town.",
    "There is a burial mound north-east of here, with a khan in it. He does not like visitors. Neither would I.",
    "South, past Longgrass Farm, the riders keep an altar with no roof. They say a roof would be rude.",
    "Somebody sits in the old fort down south again. Smoke every evening, and nobody sells them bread.",
    "My father coughed black, I cough grey. My son wants to be a shepherd. I have never been so proud.",
    "The mercenaries in the guild hall are looking for people. They read you the contract first. That is where most of them leave.",
];

pub const ORTRUN: Person = soul(
    "Ortrun",
    "Widow of Number Two",
    Female,
    Human,
    Ironmoor,
    (0, 3),
    "Put your ear to the floor, if you do not believe me. Everybody does it once.",
)
.inside(House, 2);

pub const OLD_WICK: Person = soul(
    "Old Wick",
    "Keeper of the lamps",
    Male,
    Human,
    Ironmoor,
    (-2, 2),
    "Every lamp has a number, and every number had a name. I polish the brass. The names I leave alone.",
)
.inside(Warehouse, 1)
.old();

pub const VOLKHARD: Person = soul(
    "Volkhard",
    "Shift master",
    Male,
    Human,
    Ironmoor,
    (6, 7),
    "If you want work, show me your hands. If you want to talk, show me somebody else.",
);

pub const IRMELA: Person = soul(
    "Irmela",
    "Clerk of the wages",
    Female,
    Human,
    Ironmoor,
    (-5, 8),
    "I count other people's money all day. It does not rub off. I have checked.",
)
.inside(GreatHall, 0);

pub const PANKRAZ: Person = soul(
    "Pankraz",
    "Treasurer of the guild",
    Male,
    Human,
    Ironmoor,
    (6, 8),
    "A sum is either right or wrong. I find that very restful. People are so seldom either.",
)
.inside(GreatHall, 0)
.old();

pub const WALBURGA: Person = soul(
    "Walburga",
    "Mistress of the guild",
    Female,
    Human,
    Ironmoor,
    (0, 10),
    "Four thousand people eat because these hammers fall. Speak quickly, and between two blows.",
)
.inside(GreatHall, 0);

pub const EKKEHART: Person = soul(
    "Ekkehart",
    "Landmaster of the guild",
    Male,
    Human,
    Ironmoor,
    (-5, 2),
    "On my map, everything beyond the wall is white. It is my trade to do something about that.",
)
.inside(GreatHall, 0)
.present(Presence::UntilEnding(QuestId::TheWhiteGrass, 0));

pub const HUMBERT: Person = soul(
    "Humbert",
    "Sexton",
    Male,
    Human,
    Ironmoor,
    (2, 7),
    "I dig shallower than the miners and get more thanks for it.",
)
.inside(Temple, 0);

pub const KUNHILD: Person = Person {
    wares: &[
        SteelSword,
        Greatsword,
        DragonboneGreatsword,
        MoonlitKatanas,
        FrostwoodBow,
        InfernoStaff,
    ],
    ..soul(
        "Kunhild",
        "Master of the sword smiths",
        Female,
        Human,
        Ironmoor,
        (-3, 4),
        "Everything on that wall has a mark and a name. If it breaks, you know whose door to kick in.",
    )
    .inside(Smithy, 0)
};

pub const RULAND: Person = soul(
    "Ruland",
    "Chain maker",
    Male,
    Human,
    Ironmoor,
    (1, 4),
    "Nobody sings about chains. They only notice them once.",
)
.inside(Smithy, 1);

pub const GESA: Person = soul(
    "Gesa",
    "Apprentice smith",
    Female,
    Human,
    Ironmoor,
    (-15, -6),
    "I am allowed to sweep, to fetch and to pump the bellows. In two years I may hit something.",
);

pub const DANKMAR: Person = soul(
    "Dankmar",
    "Sergeant of the gate",
    Male,
    Human,
    Ironmoor,
    (-3, -38),
    "Name, trade, and how long you mean to stay. The rest I will find out anyway.",
);

pub const EWERT: Person = soul(
    "Ewert",
    "Carter",
    Male,
    Human,
    Ironmoor,
    (-7, -34),
    "Ore out, bread in. Sometimes I think that the cart does it and I just come along.",
);

pub const RADOMIR: Person = soul(
    "Radomir",
    "Deserter",
    Male,
    Human,
    Ironmoor,
    (2, 4),
    "You did not see me. Most people manage that without being asked.",
)
.inside(Barn, 0)
.present(Presence::UntilEnding(QuestId::TheNeatDead, 0));

pub const WENDELIN: Person = soul(
    "Wendelin",
    "Slag tipper",
    Male,
    Human,
    Ironmoor,
    (35, -11),
    "Everything this city does not want goes through my hands. It is most of what there is.",
)
.old();

pub const JOCKEL: Person = soul(
    "Jockel",
    "Pony driver",
    Male,
    Human,
    Ironmoor,
    (-44, 27),
    "Up here they are just horses. Down there, they are the only ones who know the way home.",
);

pub const FALKO: Person = soul(
    "Falko",
    "Rider for the guild",
    Male,
    Human,
    Ironmoor,
    (-36, 29),
    "My father dug for coal, and I ride in circles. He says it is the same thing with more air.",
);

pub const MECHTHILD: Person = Person {
    potions: true,
    ..soul(
        "Mechthild",
        "Innkeeper",
        Female,
        Human,
        Ironmoor,
        (-5, 9),
        "Sit anywhere. Strikers on the left, guild on the right, and the soup in the middle belongs to everybody.",
    )
    .inside(Tavern, 0)
};

pub const RASK: Person = soul(
    "Rask",
    "Speaker of the strikers",
    Male,
    Human,
    Ironmoor,
    (-5, 1),
    "Nine weeks, and half the benches have put down their hammers. The other half is thinking about it.",
);

pub const EGIDIUS: Person = soul(
    "Egidius",
    "Retired hewer",
    Male,
    Human,
    Ironmoor,
    (1, 3),
    "Do not mind the cough. It has been here longer than the furniture.",
)
.inside(TownHouse, 36)
.old();

pub const VEIT: Person = soul(
    "Veit",
    "Farmhand",
    Male,
    Human,
    HerdersHut,
    (1, 3),
    "I mend harness. I do not go to the city. That is all there is to know about me.",
)
.inside(House, 0);

pub const TOGAN: Person = soul(
    "Togan",
    "Herder",
    Male,
    Human,
    HerdersHut,
    (3, 0),
    "Two hundred sheep, one dog, one guest. Only the dog talks.",
)
.old();

pub const OYUN: Person = soul(
    "Oyun",
    "Elder of Windhollow",
    Female,
    Human,
    Windhollow,
    (3, 3),
    "Come out of the wind. We were here before the wall, and there has always been a place by the fire.",
)
.old();

pub const NARAN: Person = soul(
    "Naran",
    "Rider of Windhollow",
    Female,
    Human,
    Windhollow,
    (0, -6),
    "You walked here? On your own feet? Who did you insult?",
);

pub const SWANTJE: Person = soul(
    "Swantje",
    "Farmer",
    Female,
    Human,
    LonggrassFarm,
    (0, 1),
    "Riders to the left, miners to the right, and my barley in between. Mind where you step.",
);

pub const MOTHER_QUILL: Person = soul(
    "Mother Quill",
    "Money changer",
    Female,
    Human,
    KestrelFord,
    (3, 0),
    "Guild tokens, half their worth in silver. Nobody makes you take it. Nobody offers you more, either.",
)
.old();
