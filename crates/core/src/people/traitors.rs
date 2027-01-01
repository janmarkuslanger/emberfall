//! People of the tales of trust and treason. Those who travel have an entry for every place.

use super::prelude::*;
use crate::places::PlaceId;
use Presence::{At, Away, Before, During};
use QuestId::*;

const fn elsewhere(
    person: Person,
    home: PlaceId,
    offset: (i32, i32),
    greeting: &'static str,
) -> Person {
    Person {
        home,
        offset,
        greeting,
        indoors: None,
        door: 0,
        ..person
    }
}

// Six badges
pub const VOSS: Person = soul(
    "Voss",
    "Last of the Seventh Watch",
    Male,
    Human,
    Aldermark,
    (12, -24),
    "Have you eaten? One always has to ask that first.",
)
.present(Away(SixBadges, &[1, 2, 3, 4, 5, 6, 9, 10, 11]));
pub const VOSS_AT_FIELD: Person = elsewhere(VOSS, OldBattlefield, (-3, 4), "Careful, it is hot.")
    .present(During(SixBadges, 1, 1));
pub const VOSS_IN_CAVE: Person =
    elsewhere(VOSS, WeepingCave, (1, -3), "I have saved some for you.")
        .present(At(SixBadges, &[4, 5, 10, 11]));
pub const HESSE: Person = soul(
    "Hesse",
    "Widow",
    Female,
    Human,
    HighcroftFarm,
    (-5, -8),
    "If you want to buy seed, we have some left. For once.",
);

// The man with the white dog
pub const ISGRIM: Person = soul(
    "Isgrim",
    "Manhunter",
    Male,
    Human,
    Frosthold,
    (9, -26),
    "Look me in the face, please. Thank you. I like to remember people.",
)
.present(Before(TheManWithTheWhiteDog, 4));
pub const ISGRIM_IN_CAVE: Person = elsewhere(
    ISGRIM,
    FrostveinCavern,
    (1, 0),
    "What a good nose you have.",
)
.present(During(TheManWithTheWhiteDog, 4, 8));
pub const ISGRIM_AT_CROWS_REST: Person = elsewhere(
    ISGRIM,
    CrowsRest,
    (-1, -5),
    "Stand still. She is standing still, too.",
)
.present(During(TheManWithTheWhiteDog, 10, 11));
pub const ASHILD: Person = soul(
    "Ashild",
    "Baker",
    Female,
    Human,
    CrowsRest,
    (-4, -2),
    "Bread is out. Dog hair is free, I am afraid.",
);
pub const RUNOLF: Person = soul(
    "Runolf",
    "Trapper",
    Male,
    Human,
    FrostveinCavern,
    (3, -1),
    "You walk loudly for somebody who wants to kill me.",
)
.present(During(TheManWithTheWhiteDog, 2, 5));

pub const RUNOLF_AT_CROWS_REST: Person = elsewhere(
    RUNOLF,
    CrowsRest,
    (4, -3),
    "She sells good bread. I have never seen it by daylight.",
)
.present(At(TheManWithTheWhiteDog, &[6]));

// The seal and the candle
pub const ERHARD: Person = soul(
    "Erhard",
    "Councillor",
    Male,
    Human,
    Aldermark,
    (-14, -14),
    "Good morning. And how are you? No, really, I would like to know.",
)
.old()
.present(Away(TheSealAndTheCandle, &[5, 6, 7, 8]));
pub const ERHARD_AT_OAK: Person =
    elsewhere(ERHARD, HangmansOak, (3, 4), "Sit, sit. It is getting cold.")
        .present(At(TheSealAndTheCandle, &[5, 6, 8]));
pub const MATHILDA: Person = soul(
    "Mathilda",
    "Clerk of the council",
    Female,
    Human,
    Aldermark,
    (-19, -14),
    "If it is about the patrols, you need a form. If it is about the form, I am sorry.",
)
.present(During(TheSealAndTheCandle, 0, 2));
pub const MATHILDA_IN_CELL: Person = elsewhere(
    MATHILDA,
    Aldermark,
    (-3, 2),
    "It is quite dry in here. One must be fair.",
)
.inside(Barracks, 0)
.present(During(TheSealAndTheCandle, 3, 8));
pub const NICKEL: Person = soul(
    "Nickel",
    "Messenger",
    Male,
    Human,
    OakhillFarm,
    (7, -8),
    "I have delivered nothing, to nobody, and I was never there. Who is asking?",
);

// The last pupil
pub const ILMARIN: Person = soul(
    "Ilmarin",
    "Master of arms",
    Male,
    Elf,
    Silverbough,
    (7, -6),
    "Shoulders down. Good. And now breathe.",
)
.old()
.present(Away(TheLastPupil, &[5, 6, 7, 8, 9]));
pub const ILMARIN_AT_SANCTUM: Person = elsewhere(
    ILMARIN,
    FallenSanctum,
    (0, 7),
    "You have come. I did not sleep.",
)
.present(At(TheLastPupil, &[5, 6, 7, 9]));
pub const SIRAEL: Person = soul(
    "Sirael",
    "Weaver",
    Female,
    Elf,
    Hollowmere,
    (-4, -4),
    "The firewood? A friend brings it. Every autumn.",
)
.present(Away(TheLastPupil, &[7]));
pub const SIRAEL_AT_SANCTUM: Person =
    elsewhere(SIRAEL, FallenSanctum, (5, 2), "So this is where he lies.").present(During(
        TheLastPupil,
        7,
        7,
    ));

// The hands of Sister Clemence
pub const CLEMENCE: Person = soul(
    "Clemence",
    "Sister of mercy",
    Female,
    Human,
    Reedham,
    (7, -6),
    "Come closer. You are a little pale. Are you sleeping well?",
)
.present(Away(TheHandsOfSisterClemence, &[4, 5, 6, 7]));
pub const CLEMENCE_AT_ABBEY: Person =
    elsewhere(CLEMENCE, SunkenAbbey, (0, 7), "I have prayed for you, too.").present(During(
        TheHandsOfSisterClemence,
        4,
        5,
    ));
pub const BETTRIS: Person = soul(
    "Bettris",
    "Patient",
    Female,
    Human,
    Reedham,
    (-8, -7),
    "I am eighty. I am allowed to be difficult.",
)
.old();
pub const GARROW: Person = soul(
    "Garrow",
    "Farmer",
    Male,
    Human,
    SaltreedFarm,
    (-5, -8),
    "We are well. All of us who are left.",
);
pub const NOLWEN: Person = soul(
    "Nolwen",
    "Herbalist",
    Female,
    Human,
    EelersHut,
    (3, -4),
    "Do not touch that. Nor that. Actually, put your hands in your pockets.",
);

// A berth on the Marigold
pub const CARROW: Person = soul(
    "Ysolt Carrow",
    "Captain of the Marigold",
    Female,
    Human,
    Greywater,
    (12, -26),
    "Always room for one more, love!",
)
.present(Before(ABerthOnTheMarigold, 6));
pub const CARROW_AT_STONES: Person = elsewhere(
    CARROW,
    LeaningStones,
    (-2, 1),
    "Is it not a lovely evening?",
)
.present(At(ABerthOnTheMarigold, &[6, 7, 9, 10]));
pub const JENNET: Person = soul(
    "Jennet",
    "Widow",
    Female,
    Human,
    Reedham,
    (0, 10),
    "I mend things. Nets, shirts. Not people.",
)
.present(Away(ABerthOnTheMarigold, &[1, 2, 3, 4, 5, 6, 7, 9, 10]));
pub const PIRAN: Person = soul(
    "Piran",
    "Smith without a forge",
    Male,
    Human,
    Candlewick,
    (-4, -4),
    "Do you need a candle holder? Nobody ever says yes.",
)
.present(Away(ABerthOnTheMarigold, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]));
pub const PIRAN_IN_CHAINS: Person = elsewhere(
    PIRAN,
    SmugglersHole,
    (3, 3),
    "Is that you? Is it really you?",
)
.present(During(ABerthOnTheMarigold, 3, 3));

// A key for Yasmin
pub const FIROUZ: Person = soul(
    "Firouz",
    "Merchant",
    Male,
    Human,
    Qaresh,
    (-12, -25),
    "Is there any news? Tell me that there is news.",
)
.old();
pub const SHADI: Person = soul(
    "Shadi",
    "Maid",
    Female,
    Human,
    OasisOfSalim,
    (7, -6),
    "I do not wear the rings. I only look after them.",
);
pub const YASMIN_AT_BONES: Person = soul(
    "Yasmin",
    "Daughter of Firouz",
    Female,
    Human,
    BonesOfTheGiant,
    (3, 3),
    "Quickly, before they come back!",
)
.present(During(AKeyForYasmin, 2, 2));
pub const YASMIN_AT_TEMPLE: Person = elsewhere(
    YASMIN_AT_BONES,
    TempleOfTheBuriedSun,
    (-3, 5),
    "You did come back. People usually do, for me.",
)
.present(At(AKeyForYasmin, &[4, 5, 6, 9]));

// Three keys
pub const QUIRIN: Person = soul(
    "Quirin",
    "Doctor of dead languages",
    Male,
    Human,
    Cloudrest,
    (-5, -4),
    "Is that a person or a coat stand? Ah. Good day!",
)
.old()
.present(Before(ThreeKeys, 2));
pub const HARK: Person = soul("Hark", "Sellsword", Male, Human, Cloudrest, (-8, -7), "Hm.")
    .present(During(ThreeKeys, 0, 1));
pub const HARK_AT_FALLS: Person =
    elsewhere(HARK, FrozenFalls, (4, 2), "Hm.").present(During(ThreeKeys, 2, 2));
pub const HARK_AT_OSSUARY: Person =
    elsewhere(HARK, MonksOssuary, (-5, 4), "Hm.").present(During(ThreeKeys, 8, 8));
pub const TILLY: Person = soul(
    "Tilly",
    "Cook",
    Female,
    Human,
    Cloudrest,
    (-2, -8),
    "There you are! Have you eaten?",
)
.present(During(ThreeKeys, 0, 1));
pub const TILLY_AT_FALLS: Person = elsewhere(
    TILLY,
    FrozenFalls,
    (-1, -4),
    "I cannot stop crying, look at me.",
)
.present(During(ThreeKeys, 2, 2));
pub const TILLY_AT_OSSUARY: Person =
    elsewhere(TILLY, MonksOssuary, (0, -7), "Over here, sweetheart!")
        .present(During(ThreeKeys, 4, 6));

// Supper at the last lantern
pub const SEVERIN: Person = soul(
    "Severin",
    "Lute maker",
    Male,
    Human,
    Highspire,
    (-9, -26),
    "You came by the western road? Was there music?",
);
pub const ADELIND: Person = soul(
    "Adelind",
    "Innkeeper",
    Female,
    Human,
    LastLantern,
    (-4, -4),
    "Come in, come in! I can hear that you are cold.",
)
.old();
pub const POLDI: Person = soul(
    "Poldi",
    "Her husband",
    Male,
    Human,
    LastLantern,
    (4, -5),
    "Wipe your boots, please. She likes it tidy.",
)
.old()
.present(Away(SupperAtTheLastLantern, &[4, 5, 6, 7, 8, 9]));
pub const POLDI_AT_CELLAR: Person = elsewhere(
    POLDI,
    LastLantern,
    (0, 6),
    "Not so loud. She has very good ears.",
)
.present(During(SupperAtTheLastLantern, 4, 6));
pub const GILS: Person = soul(
    "Gils",
    "Former toll taker",
    Male,
    Human,
    MonksOssuary,
    (-6, -5),
    "I have nothing! And what I have is stolen, so it does not count.",
);

// One of them is lying
pub const THEKLA: Person = soul(
    "Thekla Brand",
    "Sergeant",
    Female,
    Human,
    Ironmoor,
    (9, -26),
    "State your business. Briefly.",
)
.present(Away(OneOfThemIsLying, &[3, 4, 5, 6, 7, 8, 9]));
pub const THEKLA_AT_HUT: Person =
    elsewhere(THEKLA, HerdersHut, (4, -4), "Well?").present(During(OneOfThemIsLying, 3, 9));
pub const LORCAN: Person = soul(
    "Lorcan Reed",
    "Prisoner",
    Male,
    Human,
    HerdersHut,
    (-4, -3),
    "I would get up, but there is this rope.",
)
.present(During(OneOfThemIsLying, 0, 6));
pub const LORCAN_AT_CAMP: Person = elsewhere(
    LORCAN,
    DesertersCamp,
    (4, 2),
    "You do look closely. Just always too late.",
)
.present(At(OneOfThemIsLying, &[9]));
pub const WOB: Person = soul(
    "Wob",
    "Former cook",
    Male,
    Human,
    LonggrassFarm,
    (-6, -8),
    "I do not cook. Please do not ask me to cook.",
);
