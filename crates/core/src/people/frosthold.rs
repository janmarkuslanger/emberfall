//! People of Frosthold and the country around it.

use super::prelude::*;

/// What people without a name say in the streets.
pub const SMALL_TALK: &[&str] = &[
    "Gravedigger counts his rows every morning. Lately he counts them twice.",
    "West of here, at the Frostfang Den, the wolves are fat this winter. Ask yourself what they eat.",
    "Nobody shakes hands with old Hallgrim. Nobody says why, either. You will work it out.",
    "In the Frostvein Cavern the walls glow a little. My brother licked one. He is fine. Mostly.",
    "World's End has two houses and one stove. And people stay there. On purpose!",
    "There are ships up in the ice, far to the north-west. Three of them. We do not sing nicely about them.",
    "If you see a light beside the road in a snowfall, stay on the road.",
    "The Graves of the First are older than the wall. Put nothing in there that you want back.",
    "Hallbera at the Hunters' Guild asks everybody how they walk. Not how they shoot. I have been walking differently since.",
];

// In the city.

pub const RAGNA: Person = Person {
    potions: true,
    ..soul(
        "Ragna",
        "Innkeeper",
        Female,
        Human,
        Frosthold,
        (-5, 9),
        "Knock the snow off outside. What comes in with you has to be mopped up by me.",
    )
    .inside(Tavern, 0)
};

pub const SVERRE: Person = soul(
    "Sverre",
    "Lamplighter",
    Male,
    Human,
    Frosthold,
    (5, -15),
    "Two hundred and six lamps. I know each of them by its cough.",
)
.old();

pub const HROLF: Person = soul(
    "Hrolf",
    "Gravedigger",
    Male,
    Human,
    Frosthold,
    (46, -28),
    "Stay on the path. The others here have no choice, but you do.",
);

pub const JORUNN: Person = soul(
    "Jorunn",
    "Sledge driver's wife",
    Female,
    Human,
    Frosthold,
    (-3, -35),
    "A dog never lies to you. That is why I prefer them.",
);

pub const VIGDIS: Person = soul(
    "Vigdis",
    "Scribe of the hall",
    Female,
    Human,
    Frosthold,
    (4, 8),
    "Everything that is said in this hall ends up with me. Most of it was not worth the ink.",
)
.inside(GreatHall, 0);

pub const ARNKEL: Person = soul(
    "Arnkel",
    "Law-speaker",
    Male,
    Human,
    Frosthold,
    (-26, 13),
    "The law is older than the city, and its feet are just as cold.",
)
.old();

pub const ULFHILD: Person = soul(
    "Ulfhild",
    "Daughter of Hroar",
    Female,
    Human,
    Frosthold,
    (-21, 13),
    "If you have come to bet on me, you are throwing your money away.",
);

pub const STEINAR: Person = soul(
    "Steinar",
    "Son of Hroar",
    Male,
    Human,
    Frosthold,
    (-32, 15),
    "My back hurts. My knees hurt. And it is not even evening yet.",
);

pub const HALLGRIM: Person = soul(
    "Hallgrim",
    "Headsman, retired",
    Male,
    Human,
    Frosthold,
    (0, 3),
    "You knocked. Nobody knocks here. Did you get the wrong door?",
)
.inside(House, 11)
.old();

pub const THORGERD: Person = soul(
    "Thorgerd",
    "Furrier",
    Female,
    Human,
    Frosthold,
    (0, 5),
    "Wolf, fox and seal. Do not ask for anything else.",
)
.inside(Shop, 1);

pub const EYVIND: Person = soul(
    "Eyvind",
    "Gambler",
    Male,
    Human,
    Frosthold,
    (2, 5),
    "Heads, I buy you a drink. Tails, you buy me one. It is a fair coin, I swear on yours.",
)
.inside(Tavern, 1);

pub const BOTHILD: Person = soul(
    "Bothild",
    "Last of the Fleetborn",
    Female,
    Human,
    Frosthold,
    (0, 3),
    "If you want to throw something at the window, it is over there. I have stopped replacing the pane.",
)
.inside(House, 3)
.old();

// The western barracks.

pub const BOTHVAR: Person = soul(
    "Bothvar",
    "Drillmaster of the western barracks",
    Male,
    Human,
    Frosthold,
    (0, 5),
    "Nineteen recruits. All accounted for. What else do you want to know?",
)
.inside(Barracks, 2)
// He does not stay after what he has to answer for, whoever hears it.
.present(Presence::Until(QuestId::OneGraveTooMany));

pub const TJORVI: Person = soul(
    "Tjorvi",
    "Recruit",
    Male,
    Human,
    Frosthold,
    (-44, -7),
    "I am on duty. I think. Nobody has told me to stop.",
);

pub const INGA: Person = soul(
    "Inga",
    "Recruit",
    Female,
    Human,
    Frosthold,
    (0, 5),
    "Shut the door. We have been cold enough.",
)
.inside(Barracks, 3);

// The country around it and the Pale Waste.

pub const ALFDIS: Person = soul(
    "Alfdis",
    "Widow of Crow's Rest",
    Female,
    Human,
    CrowsRest,
    (0, 3),
    "Not that chair, please. Take the crate.",
)
.inside(House, 1)
.old();

pub const HALLSTEIN: Person = soul(
    "Hallstein",
    "Sledge driver",
    Male,
    Human,
    FrostveinCavern,
    (0, 2),
    "Are the dogs home?",
)
.present(Presence::During(QuestId::TheEmptySledge, 2, 3));

pub const ORMAR: Person = soul(
    "Ormar",
    "The man in irons",
    Male,
    Human,
    FrostveinCavern,
    (0, -2),
    "I heard you coming. I stayed anyway. Do not ask me why.",
)
.present(Presence::During(QuestId::TheEmptySledge, 2, 3));

pub const GUDRID: Person = soul(
    "Gudrid",
    "Net-maker of World's End",
    Female,
    Human,
    WorldsEnd,
    (0, 3),
    "People only come here by mistake. Sit down by the stove until you have noticed yours.",
)
.inside(House, 0);

pub const AKI: Person = soul(
    "Aki",
    "Oldest man of World's End",
    Male,
    Human,
    WorldsEnd,
    (3, 0),
    "There is nothing behind me. I have looked.",
)
.old();

pub const OSSUR: Person = soul(
    "Ossur",
    "Whaler",
    Male,
    Human,
    WhalersHut,
    (-1, 4),
    "There is soup. It is for you. I am only keeping it warm.",
)
.inside(House, 0)
.old();
