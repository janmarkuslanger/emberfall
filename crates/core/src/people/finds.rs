//! People of the far countries, whom the hero meets because of something found.

use super::prelude::*;
use Presence::{At, Away, Before, During};
use QuestId::*;

// The Amberwood.

pub const LIRIEL: Person = soul(
    "Liriel",
    "Bride",
    Female,
    Elf,
    Silverbough,
    (-2, 2),
    "Is the wreath straight? It feels as if I had worn it before.",
)
.present(At(DoNotDrinkTheWine, &[0, 1, 2, 3, 4, 7]));
pub const LIRIEL_AT_LODGE: Person = Person {
    home: WardensLodge,
    offset: (-1, -3),
    indoors: None,
    greeting: "Good morning. I have just found out that I do not like mornings.",
    ..LIRIEL
}
.present(At(DoNotDrinkTheWine, &[6]));
pub const EVANDER: Person = soul(
    "Evander",
    "Gentleman of Silverbough",
    Male,
    Elf,
    Silverbough,
    (-5, -4),
    "It is going to be a beautiful evening. It always is.",
);
pub const OTTOLINE: Person = soul(
    "Ottoline",
    "Maker of honey wine",
    Female,
    Human,
    Hollowmere,
    (1, -4),
    "The pale one is for drinking. The dark one is for other things.",
);
pub const WENZEL: Person = soul(
    "Wenzel",
    "Goatherd with one eye",
    Male,
    Human,
    Hollowmere,
    (6, -3),
    "Come round to this side. On the other one, I do not know that you are there.",
)
.old();
pub const DIETMAR: Person = soul(
    "Dietmar",
    "Man with a long memory",
    Male,
    Human,
    PoachersCamp,
    (1, -6),
    "Twenty-two years. Do you know how many hedges that is?",
)
.present(At(AnEyeForTheBear, &[7]))
.old();
pub const OSWIN: Person = soul(
    "Oswin",
    "Charcoal burner",
    Male,
    Human,
    WardensLodge,
    (5, 0),
    "Do you hear anything? I keep thinking that I hear something.",
)
.present(During(MustBeLaughing, 0, 11));
pub const AMADIS: Person = soul(
    "Doctor Amadis",
    "Scholar of natural history",
    Male,
    Human,
    WardensLodge,
    (2, -5),
    "Hold still for a moment. What a remarkable expression.",
)
.present(At(MustBeLaughing, &[0, 1]));
pub const AMADIS_AT_BARROW: Person = Person {
    home: AmberBarrow,
    offset: (6, -6),
    indoors: None,
    greeting: "You have gone quite pale. It suits you.",
    ..AMADIS
}
.present(During(MustBeLaughing, 4, 6));
pub const AMADIS_IN_CAVE: Person = Person {
    home: WhisperrootCave,
    offset: (4, -2),
    indoors: None,
    greeting: "Quiet, please. The resin is listening.",
    ..AMADIS
}
.present(At(MustBeLaughing, &[7]));
pub const PIM: Person = soul(
    "Pim",
    "Girl without shoes",
    Female,
    Human,
    WardensLodge,
    (-4, 0),
    "Do you want to hear a joke? It is about a beetle.",
)
.young()
.present(At(MustBeLaughing, &[10, 11]));

// The Drowned Coast.

pub const TRELEAVEN: Person = soul(
    "Treleaven",
    "Owner of a salvage company",
    Male,
    Human,
    SaltreedFarm,
    (8, 1),
    "Silver, lead, bells! Everything that the sea has no use for!",
)
.old();
pub const ENDELYN: Person = soul(
    "Endelyn",
    "Bookkeeper",
    Female,
    Human,
    SaltreedFarm,
    (1, 4),
    "Mind the ledgers. They are damp. Everything that comes in here is damp.",
)
.inside(Barn, 0);
pub const KITTO: Person = soul(
    "Kitto Penrose",
    "Diver number one",
    Male,
    Human,
    SunkenAbbey,
    (6, -6),
    "Here.",
)
.present(At(IfFoundReturn, &[3]));
pub const TRESSA: Person = soul(
    "Tressa",
    "Prisoner of the cave",
    Female,
    Human,
    SmugglersHole,
    (5, -4),
    "If you have brought a rope, turn round. If you have brought a sword, sit down.",
)
.present(At(NineBottles, &[4, 5, 7]));
pub const SILVAN: Person = soul(
    "Silvan",
    "Writer of letters",
    Male,
    Human,
    SmugglersHole,
    (4, -3),
    "Did you weep? You may say so. One weeps at the candle.",
)
.present(At(NineBottles, &[5, 7]));
pub const MORWENNA: Person = soul(
    "Morwenna",
    "Dead since Tuesday",
    Female,
    Human,
    BogGraves,
    (-6, -6),
    "Do not say that I am pale. I know that I am pale.",
)
.present(At(DoNotBeLate, &[1]));
pub const MORWENNA_IN_TEMPLE: Person = Person {
    home: Greywater,
    offset: (-4, 4),
    indoors: None,
    greeting: "Not so loud. The dead have no business in here on a weekday.",
    ..MORWENNA
}
.inside(Temple, 0)
.present(At(DoNotBeLate, &[4, 7]));
pub const PASCOE: Person = soul(
    "Pascoe",
    "Widower, three times over",
    Male,
    Human,
    Greywater,
    (1, 3),
    "Forgive the black. I have hardly had the time to wear anything else.",
)
.inside(House, 24)
.present(Presence::UntilEnding(DoNotBeLate, 0));
pub const DIGORY: Person = soul(
    "Digory",
    "Somebody else",
    Male,
    Human,
    LeaningStones,
    (5, -2),
    "Is there... no. I was not going to ask that any more.",
)
.present(At(AVeryGoodLikeness, &[2, 3]));

// The Sunscar.

pub const MEHRI: Person = soul(
    "Mehri",
    "Mother of seven",
    Female,
    Human,
    Qaresh,
    (7, -37),
    "Sit down, child. You are thin.",
)
.old()
.present(Away(BeGentleWithTheGlass, &[5]));
pub const MEHRI_AT_BONES: Person = Person {
    home: BonesOfTheGiant,
    offset: (3, -3),
    indoors: None,
    greeting: "Careful, the tea is hot.",
    ..MEHRI
}
.present(At(BeGentleWithTheGlass, &[5]));
pub const ZAL: Person = soul(
    "Zal",
    "Keeper of the last well",
    Male,
    Human,
    SingingCaves,
    (5, -4),
    "I am not thirsty. I have not been thirsty for sixty years.",
)
.old()
.present(During(AFullSkin, 2, 7));
pub const SIDONIE: Person = soul(
    "Sidonie",
    "Widow with a folding chair",
    Female,
    Human,
    TempleOfTheBuriedSun,
    (5, -6),
    "Everything I say is true. Except for that.",
)
.old()
.present(At(TrapsInOrder, &[7]));
pub const TARANEH: Person = soul(
    "Taraneh",
    "Jeweller's wife",
    Female,
    Human,
    Qaresh,
    (1, 8),
    "Rings, chains, apologies. My husband makes all three in gold.",
);
pub const KIANOUSH: Person = soul(
    "Kianoush",
    "Physician",
    Male,
    Human,
    Qaresh,
    (1, 3),
    "Where does it hurt? And how much is it worth to you?",
)
.inside(TownHouse, 44)
.present(At(NumberFortyOne, &[0, 1, 2, 3, 4, 6, 7]));
pub const KIANOUSH_AT_NEST: Person = Person {
    home: ScorpionNest,
    offset: (0, -6),
    indoors: None,
    greeting: "Mind the jars. Oh, never mind the jars.",
    ..KIANOUSH
}
.present(At(NumberFortyOne, &[5]));

// The Windplains.

pub const RAINALD: Person = soul(
    "Rainald",
    "Arms dealer",
    Male,
    Human,
    KestrelFord,
    (5, -4),
    "Lovely quiet day. Dreadful, is it not?",
)
.present(Before(NotOneStone, 4));
pub const RAINALD_AT_ALTAR: Person = Person {
    home: SkyAltar,
    offset: (3, -1),
    indoors: None,
    greeting: "Gentlemen, please. One after the other.",
    ..RAINALD
}
.present(At(NotOneStone, &[6]));
pub const GUNDA: Person = soul(
    "Gunda",
    "Rupert's mother",
    Female,
    Human,
    Ironmoor,
    (2, -27),
    "Have you got a minute? I will read something to you.",
);
pub const ALRUN: Person = soul(
    "Alrun",
    "Otmar's mother",
    Female,
    Human,
    KestrelFord,
    (0, 5),
    "There used to be a dog here. He would have barked at you now.",
)
.old();
pub const FRAUKE: Person = soul(
    "Frauke",
    "Kuno's mother",
    Female,
    Human,
    LonggrassFarm,
    (8, 1),
    "Wipe your feet, sit down, and tell me when you last ate.",
)
.old();
pub const EMMO: Person = soul(
    "Emmo",
    "Writer of letters",
    Male,
    Human,
    KhansMound,
    (5, -6),
    "How do you spell dumplings?",
)
.present(At(TheFoodIsGood, &[3, 4, 6]));
pub const WILTRUD: Person = soul(
    "Wiltrud",
    "Miller",
    Female,
    Human,
    Windhollow,
    (-5, -4),
    "If one listens to the mill for long enough, it sings. I try not to listen.",
)
.present(Presence::UntilEnding(WeWereTen, 2));
pub const LEBERECHT: Person = soul(
    "Leberecht",
    "Newcomer with gloves",
    Male,
    Human,
    Windhollow,
    (-2, 2),
    "Is there room by the fire? No, do not get up. I only ever ask.",
)
.present(Before(WeWereTen, 1));
pub const LEBERECHT_AT_HUT: Person = Person {
    home: HerdersHut,
    offset: (0, -6),
    indoors: None,
    greeting: "One moment.",
    ..LEBERECHT
}
.present(During(WeWereTen, 4, 6));
pub const HARTMUT: Person = soul(
    "Hartmut",
    "Hermit in a good coat",
    Male,
    Human,
    HerdersHut,
    (-5, 1),
    "I do not take anything from anybody. Not any more.",
)
.old()
.present(Presence::UntilEnding(WeWereTen, 2));
pub const WOLFRAM: Person = soul(
    "Wolfram",
    "Squire",
    Male,
    Human,
    BrokenFort,
    (-3, -7),
    "He will be with you shortly. I mean. Forgive me. Forty years of saying that.",
)
.old()
.present(During(SomebodyHasToCome, 0, 7));
pub const SARAN: Person = soul(
    "Saran",
    "Champion of the riders",
    Female,
    Human,
    SkyAltar,
    (0, -3),
    "The sun is up. So somebody ought to begin.",
)
.old()
.present(During(SomebodyHasToCome, 3, 7));

// The Shattered Peaks.

pub const OTTO: Person = soul(
    "Otto",
    "Professor of a faculty that he forgets",
    Male,
    Human,
    Highspire,
    (-2, 12),
    "It is pulling to the left. The sky, I mean. It will snow by four.",
)
.old();
pub const SIV: Person = soul(
    "Siv",
    "Hjalmar's daughter",
    Female,
    Human,
    Cloudrest,
    (-8, 1),
    "You have been up there? People who have been up there look upwards when they sit down.",
);
pub const LEONTINE: Person = soul(
    "Leontine",
    "Surgeon",
    Female,
    Human,
    Cloudrest,
    (-2, 4),
    "Hands. Show me your hands. Good. You may hold something.",
)
.inside(House, 1)
.present(During(Stitches, 3, 6));
pub const LEONTINE_IN_TEMPLE: Person = Person {
    home: Highspire,
    offset: (4, 4),
    indoors: None,
    greeting: "Is the door open? Good. I only wanted to know.",
    ..LEONTINE
}
.inside(Temple, 0)
.present(At(Stitches, &[8]));
pub const THEOBALD: Person = soul(
    "Theobald",
    "Teacher of law",
    Male,
    Human,
    Cloudrest,
    (1, 3),
    "We are not receiving visitors. There is illness in the house.",
)
.inside(House, 1)
.present(During(Stitches, 2, 6));
pub const ANNIKA: Person = soul(
    "Annika",
    "Theobald's daughter",
    Female,
    Human,
    Cloudrest,
    (8, -4),
    "I can do eleven steps. Then I have to look at a flower for a while.",
)
.young()
.present(Presence::UntilEnding(Stitches, 1));
pub const WALDA: Person = soul(
    "Walda",
    "Painter of skulls",
    Female,
    Human,
    TerraceFarm,
    (6, -6),
    "You have a good forehead. Plenty of room for a name.",
)
.old()
.present(Away(IAmNotBrotherEgmont, &[5]));
pub const WALDA_IN_CLOUDREST: Person = Person {
    home: Cloudrest,
    offset: (8, 3),
    indoors: None,
    greeting: "I have brought my brushes. One never knows.",
    ..WALDA
}
.present(At(IAmNotBrotherEgmont, &[5]));
pub const AMBROS: Person = soul(
    "Father Ambros",
    "Prior of the hospice",
    Male,
    Human,
    Cloudrest,
    (1, 3),
    "Come in, come in. Boots off, soup is over there.",
)
.inside(House, 2)
.old()
.present(Presence::UntilEnding(IAmNotBrotherEgmont, 2));

// The Pale Waste.

pub const RAGNFRID: Person = soul(
    "Ragnfrid",
    "Ice cutter",
    Female,
    Human,
    WorldsEnd,
    (-1, -5),
    "Mind the hole. And that one. That one is new.",
);
pub const ERMANRIC: Person = soul(
    "Ermanric",
    "King from the ice to the sea",
    Male,
    Human,
    FrozenFleet,
    (-1, -4),
    "You may kneel. You may also fetch a blanket.",
)
.old()
.present(At(DoNotThaw, &[2]));
pub const ERMANRIC_AT_MAW: Person = Person {
    home: WhiteMaw,
    offset: (1, -5),
    indoors: None,
    greeting: "There used to be curtains.",
    ..ERMANRIC
}
.present(At(DoNotThaw, &[4]));
pub const ERMANRIC_AT_WORLDS_END: Person = Person {
    home: WorldsEnd,
    offset: (-5, -3),
    indoors: None,
    greeting: "Please take a sack. Please. That was an order.",
    ..ERMANRIC
}
.present(At(DoNotThaw, &[6]));
pub const MILENA: Person = soul(
    "Milena",
    "Gardener under the ice",
    Female,
    Human,
    BlueDepths,
    (5, -4),
    "Shut the door, or the beans will notice.",
)
.present(At(TheManInTheSummerShirt, &[1, 2, 3, 6]));
pub const MILENA_AT_WORLDS_END: Person = Person {
    home: WorldsEnd,
    offset: (4, -5),
    indoors: None,
    greeting: "Where does it stop?",
    ..MILENA
}
.present(At(TheManInTheSummerShirt, &[5]));
pub const RADKA: Person = soul(
    "Mother Radka",
    "Mother of the warm valley",
    Female,
    Human,
    BlueDepths,
    (5, 4),
    "Nothing is up there, child. It is very quiet, and very sad.",
)
.old()
.present(At(TheManInTheSummerShirt, &[1, 2, 3, 4, 6]));
