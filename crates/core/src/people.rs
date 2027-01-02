mod aldermark;
mod elarion;
mod finds;
mod frosthold;
mod greywater;
mod guilds;
mod habits;
mod highspire;
mod ironmoor;
mod islands;
mod late;
mod orcs;
mod qaresh;
mod saltmere;
mod traitors;
mod waylight;

pub use habits::{Berth, absence, spare_beds};

use crate::catalogue::catalogue;
use crate::daytime::Daytime;
use crate::guild::GuildId;
use crate::hero::{Attribute, Gender, Race};
use crate::places::{PlaceId, PlaceKind};
use crate::quest::{Journal, QuestId};
use crate::weapon::WeaponId;
use crate::world::{
    AreaId, BuildingId, PropKind, chamber, entry, settlement_area, settlement_centre,
};
use Gender::{Female, Male};
use PlaceId::*;
use PropKind::{Barn, GreatHall, House, Smithy, Tavern, Temple, Warehouse};
use Race::{Elf, Human};
use WeaponId::*;

/// When someone can be met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Presence {
    Always,
    /// Only while a quest is between two of its stages, both included.
    During(QuestId, usize, usize),
    /// Only while a quest is at one of these stages.
    At(QuestId, &'static [usize]),
    /// Except while a quest is at one of these stages.
    Away(QuestId, &'static [usize]),
    /// Until a quest reaches a stage.
    Before(QuestId, usize),
    /// Until a quest is done.
    Until(QuestId),
    /// Once a quest is done.
    After(QuestId),
    /// Until a quest is done in a certain way.
    UntilEnding(QuestId, usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Person {
    pub name: &'static str,
    pub role: &'static str,
    pub gender: Gender,
    pub race: Race,
    pub home: PlaceId,
    /// The kind of building they stay in, or `None` for under the open sky.
    pub indoors: Option<PropKind>,
    /// Tile offset from the centre of the home, or from the door when indoors.
    pub offset: (i32, i32),
    /// Which of several buildings of that kind, counted from 0.
    pub door: usize,
    pub presence: Presence,
    pub is_child: bool,
    pub is_old: bool,
    pub greeting: &'static str,
    /// Weapons for sale. Anyone with wares also sells potions.
    pub wares: &'static [WeaponId],
    /// Whether they sell potions even without weapons.
    pub potions: bool,
    /// The attribute they train for gold.
    pub teaches: Option<Attribute>,
}

pub const HEALTH_POTION_PRICE: u32 = 18;
pub const MANA_POTION_PRICE: u32 = 15;

/// What people without a name have to say. `pick` chooses among the lines that fit the area.
pub fn small_talk(area: AreaId, pick: usize, daytime: Daytime) -> &'static str {
    const NIGHT: [&str; 6] = [
        "Everybody decent is asleep. I do not know what that makes the two of us.",
        "Knock all you like. Until it is light there is the inn, and there is the cold.",
        "I do not sleep. I have tried it. It was full of people.",
        "Something howled by the gate just now. I have decided that it was a dog.",
        "If you are looking for somebody, come back when it is light. They will not thank you now.",
        "The wolves come closer by night, and so do the ones that are not wolves.",
    ];
    if daytime == Daytime::Night && !matches!(area, AreaId::Interior(_)) {
        return NIGHT[pick / 7 % NIGHT.len()];
    }
    const EVENING: [&str; 5] = [
        "I am on my way home. So should you be, if you have one.",
        "Once it is dark, nobody here opens a door. Not even to me, and I live here.",
        "The traders are packing up. They do not like to count coins by candle.",
        "Ask at the inn if you need a bed. They never close. I think they have lost the key.",
        "Whatever you want from people, want it before they go to bed.",
    ];
    if daytime == Daytime::Evening && pick % 3 == 1 {
        return EVENING[pick / 3 % EVENING.len()];
    }
    const CITY: [&str; 6] = [
        "Stay inside the walls after dark. That is all the wisdom I have.",
        "They say the roads are worse than last winter. They say that every winter.",
        "You smell of the road. Good. Means you came back from it.",
        "The lamps burn all night now. Nobody asks what the oil costs.",
        "My cousin went into the Gloomwood for firewood. We do not speak of it.",
        "Watch your purse at the market, traveller.",
    ];
    const INDOORS: [&str; 4] = [
        "Close the door, will you? You are letting the night in.",
        "Warm your hands first, then tell me what you want.",
        "Not much to see here. That is what I like about it.",
        "Mind the floor. I just swept it.",
    ];
    const FARM: [&str; 4] = [
        "The wolves took two sheep this week. They are getting bolder.",
        "Grain does not care about wars. It wants rain and somebody to cut it.",
        "We bar the barn at dusk, and ourselves with it.",
        "Long way to the city from here. Longer at night.",
    ];
    let local = area.place().map_or(&[][..], city_talk);
    let (local, common): (_, &[&str]) = match area {
        AreaId::City(_) => (local, &CITY),
        AreaId::Interior(building) => {
            let guild = GuildId::in_hall(building);
            (guild.map_or(&[][..], |guild| guild.info().talk), &INDOORS)
        }
        AreaId::Outdoors | AreaId::Cave(_) => (&[][..], &FARM),
    };
    let pick = pick % (local.len() + common.len());
    let common = || common[pick - local.len()];
    local.get(pick).copied().unwrap_or_else(common)
}

/// What is only said in one city.
pub(crate) fn city_talk(city: PlaceId) -> &'static [&'static str] {
    match city {
        Aldermark => aldermark::SMALL_TALK,
        Saltmere => saltmere::SMALL_TALK,
        Frosthold => frosthold::SMALL_TALK,
        Elarion => elarion::SMALL_TALK,
        Greywater => greywater::SMALL_TALK,
        Qaresh => qaresh::SMALL_TALK,
        Ironmoor => ironmoor::SMALL_TALK,
        Highspire => highspire::SMALL_TALK,
        _ => &[],
    }
}

/// Shorthand for people without a trade that matters.
pub(crate) const fn soul(
    name: &'static str,
    role: &'static str,
    gender: Gender,
    race: Race,
    home: PlaceId,
    offset: (i32, i32),
    greeting: &'static str,
) -> Person {
    Person {
        name,
        role,
        gender,
        race,
        home,
        offset,
        greeting,
        ..SOMEONE
    }
}

impl Person {
    const fn inside(self, building: PropKind, door: usize) -> Self {
        Self {
            indoors: Some(building),
            door,
            ..self
        }
    }

    const fn old(self) -> Self {
        Self {
            is_old: true,
            ..self
        }
    }

    const fn young(self) -> Self {
        Self {
            is_child: true,
            ..self
        }
    }

    const fn present(self, presence: Presence) -> Self {
        Self { presence, ..self }
    }
}

/// Someone ordinary: in the open, always there, with nothing to sell.
pub(crate) const SOMEONE: Person = Person {
    name: "",
    role: "",
    gender: Male,
    race: Human,
    home: Hearthvale,
    indoors: None,
    offset: (0, 0),
    door: 0,
    presence: Presence::Always,
    is_child: false,
    is_old: false,
    greeting: "",
    wares: &[],
    potions: false,
    teaches: None,
};

/// What the tables of the cities need.
mod prelude {
    pub(crate) use super::{Person, Presence, soul};
    pub use crate::hero::{
        Gender::{Female, Male},
        Race::{Elf, Human},
    };
    pub use crate::places::PlaceId::*;
    pub use crate::quest::QuestId;
    pub use crate::weapon::WeaponId::*;
    pub use crate::world::PropKind::{
        Barn, Barracks, GreatHall, GuildHall, House, Shop, Smithy, Tavern, Temple, Tower,
        TownHouse, Warehouse,
    };
}

catalogue! {
    PersonId: Person {
        Maren => Person {
            is_old: true,
            name: "Maren",
            role: "Village elder",
            gender: Female,
            race: Human,
            home: Hearthvale,
            offset: (-2, 3),
            greeting: "The fires of Hearthvale burn for every traveller. Sit, and tell me what you have seen.",
            ..SOMEONE
        },
    Ysolde => Person {
            name: "Ysolde",
            role: "Healer",
            gender: Female,
            race: Elf,
            home: FenHut,
            offset: (-3, 0),
            greeting: "Mind your wounds. Snow hides many things, but not blood.",
            ..SOMEONE
        },
    Tomas => Person {
            is_old: true,
            name: "Tomas",
            role: "Courier",
            gender: Male,
            race: Human,
            home: Hearthvale,
            offset: (8, -6),
            greeting: "The roads were safer when I was young. Or perhaps I was only faster.",
            ..SOMEONE
        },
    Bram => Person {
            name: "Bram",
            role: "Trader",
            gender: Male,
            race: Human,
            home: Aldermark,
            offset: (-4, 2),
            greeting: "Steel, strings and sparks. If it keeps you alive, I sell it.",
            wares: &[
                IronSword, Greatsword, HuntingBow, EmberStaff, SparkStaff, GaleStaff,
            ],
            ..SOMEONE
        },
    Eirik => Person {
            name: "Eirik",
            role: "Hunter",
            gender: Male,
            race: Human,
            home: HuntersLodge,
            offset: (3, 0),
            greeting: "Walk softly. In these woods something is always listening.",
            ..SOMEONE
        },
    Liora => Person {
            name: "Liora",
            role: "Scholar of the old stones",
            gender: Female,
            race: Elf,
            home: Pinehollow,
            offset: (3, 3),
            greeting: "My people raised stones here before yours raised walls. Few still care to read them.",
            ..SOMEONE
        },
    Fenn => Person {
            name: "Fenn",
            role: "Fletcher and staff carver",
            gender: Male,
            race: Elf,
            home: Pinehollow,
            offset: (-5, -3),
            greeting: "Good wood remembers the wind. Hold this one. Feel it?",
            wares: &[HuntingBow, FrostwoodBow, StormStaff, TempestStaff],
            ..SOMEONE
        },
    Sigrun => Person {
            name: "Sigrun",
            role: "Thane of Frosthold",
            gender: Female,
            race: Human,
            home: Frosthold,
            indoors: Some(GreatHall),
            offset: (0, 10),
            greeting: "You came this far north and still have all your fingers. Good. I can use you.",
            ..SOMEONE
        },
    Torvald => Person {
            name: "Torvald",
            role: "Blacksmith",
            gender: Male,
            race: Human,
            home: Frosthold,
            indoors: Some(Smithy),
            offset: (-3, 4),
            greeting: "Cold makes honest steel. Look all you like, but pay before you swing.",
            wares: &[
                SteelSword,
                Greatsword,
                DragonboneGreatsword,
                MoonlitKatanas,
                InfernoStaff,
            ],
            ..SOMEONE
        },
    Greta => Person {
            name: "Greta",
            role: "Miller",
            gender: Female,
            race: Human,
            home: Millbrook,
            offset: (3, 0),
            greeting: "The wheel turns, the flour falls, and every night something scratches at the door.",
            ..SOMEONE
        },
    Hedda => Person {
            name: "Hedda",
            role: "Innkeeper and brewer",
            gender: Female,
            race: Human,
            home: Aldermark,
            indoors: Some(Tavern),
            offset: (-5, 9),
            greeting: "Warm soup, cold ale and something stronger for the road. What will it be?",
            potions: true,
            ..SOMEONE
        },
    Corvin => Person {
            name: "Corvin",
            role: "Master-at-arms",
            gender: Male,
            race: Human,
            home: Aldermark,
            indoors: Some(PropKind::Barracks),
            offset: (0, 5),
            greeting: "Your stance is a mess. I can fix that. It will hurt, and it will cost you.",
            teaches: Some(Attribute::Strength),
            ..SOMEONE
        },
    Ilvane => Person {
            name: "Ilvane",
            role: "Archmage of the Lantern Tower",
            gender: Female,
            race: Elf,
            home: Aldermark,
            indoors: Some(PropKind::Tower),
            offset: (1, 3),
            greeting: "Most people are cups. I teach them to become wells.",
            teaches: Some(Attribute::Mana),
            ..SOMEONE
        },
    Aurel => Person {
            name: "Aurel",
            role: "Keeper of silence",
            gender: Male,
            race: Elf,
            home: Pinehollow,
            offset: (0, -6),
            greeting: "Breathe. What you spend will return to you, if you learn to be still.",
            teaches: Some(Attribute::Spirit),
            ..SOMEONE
        },
    Odric => Person {
            name: "Odric",
            role: "Castellan of Aldermark",
            gender: Male,
            race: Human,
            home: Aldermark,
            indoors: Some(GreatHall),
            offset: (0, 10),
            greeting: "These walls keep the dark out. Lately the dark has started to knock.",
            ..SOMEONE
        },
    Halvar => Person {
            is_old: true,
            name: "Halvar",
            role: "Hermit",
            gender: Male,
            race: Human,
            home: CrowsRest,
            offset: (3, 0),
            greeting: "Forty winters with nobody but the crows. They told me you were coming.",
            ..SOMEONE
        },
    Varro => Person {
            name: "Varro",
            role: "Exile",
            gender: Male,
            race: Human,
            home: AshenWatch,
            offset: (3, 0),
            greeting: "Ash in the bread, ash in the water. You grow used to it. You do not grow fond of it.",
            ..SOMEONE
        },
    Brynja => Person {
            name: "Brynja",
            role: "Shield-maiden",
            gender: Female,
            race: Human,
            home: Frosthold,
            indoors: Some(PropKind::Barracks),
            offset: (0, 5),
            greeting: "Stand in the snow until you stop shivering. Then we begin.",
            teaches: Some(Attribute::Health),
            ..SOMEONE
        },
    Nerys => Person {
            name: "Nerys",
            role: "Harbour merchant",
            gender: Female,
            race: Human,
            home: Saltmere,
            offset: (-4, 1),
            greeting: "Everything here came by ship, and some of it was even paid for.",
            wares: &[
                SteelSword,
                MoonlitKatanas,
                FrostwoodBow,
                TempestStaff,
                InfernoStaff,
            ],
            ..SOMEONE
        },
    Joran => Person {
            is_old: true,
            name: "Joran",
            role: "Captain without a ship",
            gender: Male,
            race: Human,
            home: Saltmere,
            indoors: Some(Tavern),
            offset: (2, 5),
            greeting: "I had a crew of twelve. I still hear them singing when the fog is thick.",
            ..SOMEONE
        },
    Kaya => Person {
            name: "Kaya",
            role: "Courier of the Long Coast",
            gender: Female,
            race: Elf,
            home: Saltmere,
            offset: (6, 0),
            greeting: "You walk like someone carrying a house. Let me show you how to run.",
            teaches: Some(Attribute::Speed),
            ..SOMEONE
        },
        // Aldermark
        Runa => soul("Runa", "Sergeant of the gate", Female, Human, Aldermark, (-2, -37), "Keep your weapon in its sheath and your eyes open. In that order."),
        Elsbeth => soul("Elsbeth", "Flower seller", Female, Human, Aldermark, (3, -33), "White for the dead, red for the living. Most people buy white.").old(),
        Pip => soul("Pip", "Street child", Male, Human, Aldermark, (-3, -30), "I did not take it. What is it, anyway?").young(),
        Matthis => soul("Matthis", "Baker", Male, Human, Aldermark, (4, -30), "Fresh bread! Well. Bread."),
        Dagny => soul("Dagny", "Leatherworker", Female, Human, Aldermark, (7, -1), "Good leather remembers every cut.").present(Presence::Until(QuestId::BloodOnTheCobbles)),
        Leofric => soul("Leofric", "Physician", Male, Human, Aldermark, (-4, 8), "You look pale. Everybody does, in this light.").inside(GreatHall, 0).present(Presence::Until(QuestId::TheQuietPoison)),
        Adela => soul("Adela", "Niece of the castellan", Female, Human, Aldermark, (4, 8), "If you are looking for my uncle, follow the sighing.").inside(GreatHall, 0),
        Osric => soul("Osric", "Moneylender", Male, Human, Aldermark, (-7, -1), "Money is only trust that one can count.").present(Presence::UntilEnding(QuestId::TheQuietPoison, 0)).old(),
        Lioba => soul("Lioba", "High priestess", Female, Elf, Aldermark, (0, 6), "The lantern burns for everybody. Wipe your feet.").inside(Temple, 0),
        Emmerich => soul("Emmerich", "Acolyte", Male, Human, Aldermark, (5, 0), "I was. I was just about to sweep.").inside(Temple, 0),
        Hollis => soul("Hollis", "Beggar", Male, Human, Aldermark, (-9, 6), "A coin for an old man? I shall give you an opinion in return.").old(),
        Dagmar => soul("Dagmar", "Smith", Female, Human, Aldermark, (-2, 2), "Speak up. Thirty years of hammering.").inside(Smithy, 0),
        // Saltmere
        Marisol => soul("Marisol", "Harbourmaster", Female, Human, Saltmere, (1, -37), "Every ship, every wind, every lie. It is all in my book."),
        Rurik => soul("Rurik", "Captain of the Gull", Male, Human, Saltmere, (-2, 3), "Leave me alone with my glass.").inside(Tavern, 0).present(Presence::UntilEnding(QuestId::TheGullsLastVoyage, 0)),
        Nils => soul("Nils", "Dock boy", Male, Human, Saltmere, (21, -9), "I am carrying something. I am always carrying something.").young(),
        Isolde => soul("Isolde", "Singer", Female, Elf, Saltmere, (6, 9), "The next song is a sad one. They all are.").inside(Tavern, 0),
        Odo => soul("Odo", "Fishmonger", Male, Human, Saltmere, (-3, -4), "Fresh this morning! Some morning."),
        Tamsin => soul("Tamsin", "Merchant without a sign", Female, Human, Saltmere, (-3, 4), "We are closed. Unless you have been recommended.").inside(Warehouse, 1),
        Anselm => soul("Anselm", "Temple brother", Male, Human, Saltmere, (0, 6), "The collection box is on your left.").inside(Temple, 0),
        Brannoc => soul("Brannoc", "Ferryman", Male, Human, FerrymansHut, (2, -1), "One coin. No matter which direction.").old(),
        // Frosthold
        Asta => soul("Asta", "Yrsa's mother", Female, Human, Frosthold, (1, -37), "May your fire never go out."),
        Einar => soul("Einar", "Gate guard", Male, Human, Frosthold, (-2, -39), "Nobody goes out after dark. Nobody should."),
        Gunnar => soul("Gunnar", "Quartermaster", Male, Human, Frosthold, (-4, 3), "Everything is on a list. Even you.").inside(Warehouse, 0).present(Presence::Until(QuestId::TheTraitorOfFrosthold)),
        Halla => soul("Halla", "Weaver", Female, Human, Frosthold, (6, -5), "Mind the yarn. And the other yarn."),
        Solveig => soul("Solveig", "Mother of the temple", Female, Human, Frosthold, (0, 6), "Quietly, please. Some of them are light sleepers.").inside(Temple, 0).old(),
        Kettil => soul("Kettil", "Trapper", Male, Human, TrappersCabin, (-1, 4), "The snow writes everything down. You only have to read it.").inside(House, 0),
        // The country
        Gerda => soul("Gerda", "Old woman", Female, Human, Millbrook, (4, -4), "If you are going to stare, you may as well carry something.").old(),
        Tilda => soul("Tilda", "Girl with a loose tongue", Female, Human, Millbrook, (-5, -4), "I know something that you do not know!").young(),
        Wystan => soul("Wystan", "Owner of the lower mill", Male, Human, Millbrook, (-3, 0), "Flour, flour, nothing but flour."),
        Jonas => soul("Jonas", "Farmer's boy", Male, Human, Hearthvale, (-3, -3), "When I grow up, I shall have a sword as well.").young(),
        Berta => soul("Berta", "Farmer", Female, Human, OakhillFarm, (-1, 1), "Wipe your feet, even if we are outside."),
        Alric => soul("Alric", "Shepherd", Male, Human, GoldenfieldFarm, (0, 0), "Seven, eight. Now I have lost count."),
        Hanno => soul("Hanno", "Farmer", Male, Human, SaltmeadowFarm, (0, 0), "The salt is in everything here. Even in the jokes."),
        Pell => soul("Pell", "Farmer", Female, Human, SouthmeadFarm, (0, 0), "The soil is good. The rest is difficult."),
        Ingmar => soul("Ingmar", "Farmer", Male, Human, HighcroftFarm, (0, 0), "If you are thirsty, drink from the brook."),
        Sorrel => soul("Sorrel", "Herbalist", Female, Elf, Pinehollow, (5, -2), "Do not step on that! Or that. Just hover, if you can."),
        Aldous => soul("Aldous", "Hermit of the Gloomwood", Male, Human, HermitsCabin, (1, -1), "I have been expecting you. I expect everybody, it saves time.").old(),
        // People who can only be met in the course of a quest
        Wenna => soul("Wenna", "Runaway clerk", Female, Human, OakhillFarm, (2, 3), "Not so loud.").inside(Barn, 0).present(Presence::During(QuestId::TheMoneylendersLedger, 1, 1)),
        Corin => soul("Corin", "Apprentice of the Lantern Tower", Male, Elf, WeepingCave, (5, 2), "Shh.").present(Presence::During(QuestId::TheSleeplessTower, 1, 1)),
        Lis => soul("Lis", "Emmerich's sister", Female, Human, TidewaterGrotto, (5, -2), "I can breathe.").present(Presence::During(QuestId::TheFalseRelic, 3, 3)),
        Tamlin => soul("Tamlin", "The drowned man", Male, Human, TidewaterGrotto, (3, 2), "Not with the light, please.").present(Presence::During(QuestId::TheSingerAndTheSea, 3, 3)),
        Yrsa => soul("Yrsa", "Girl in the snow", Female, Human, FrostfangDen, (-2, 2), "Shh.").young().present(Presence::During(QuestId::TheChildInTheSnow, 2, 2)),
        LittleEirik => soul("Eirik Gunnarson", "Gunnar's son", Male, Human, RavenKeep, (-3, 1), "I am not crying.").young().present(Presence::During(QuestId::TheTraitorOfFrosthold, 3, 3)),
        Skarde => soul("Skarde", "Moss gatherer", Male, Human, FrostveinCavern, (3, 2), "Hm. Hm hm.").present(Presence::During(QuestId::TheWeaversDebt, 0, 0)),
        Hob => soul("Hob", "Man for odd jobs", Male, Human, BurntFarm, (-2, 0), "I was never here.").present(Presence::During(QuestId::TheWitchOfMillbrook, 2, 2)),
        Torben => soul("Torben", "Scarecrow", Male, Human, OakhillFarm, (7, -5), "...").present(Presence::During(QuestId::TheScarecrowsEyes, 1, 2)),
        Gardener => soul("The Gardener", "Voice of the root", Female, Elf, BlackrootBurrow, (5, 0), "Deeper.").present(Presence::During(QuestId::TheRootThatSpeaks, 2, 2)),
        Sable => soul("Sable", "Former master of the mint", Male, Human, EmberPit, (0, -3), "Do not touch that. It is hot, and it is illegal.").present(Presence::During(QuestId::FalseCoins, 3, 3)),
        Ottilie => soul("Ottilie", "Captive of good family", Female, Human, RavenKeep, (4, 0), "Finally!").present(Presence::During(QuestId::ThePrisonerOfRavenKeep, 1, 2)),
        // Aldermark.
        Fride => aldermark::FRIDE,
        Tiele => aldermark::TIELE,
        Kunne => aldermark::KUNNE,
        Ekkehard => aldermark::EKKEHARD,
        Notburga => aldermark::NOTBURGA,
        Theda => aldermark::THEDA,
        Balduin => aldermark::BALDUIN,
        Rosamund => aldermark::ROSAMUND,
        Sievert => aldermark::SIEVERT,
        Immo => aldermark::IMMO,
        Amalberga => aldermark::AMALBERGA,
        Ruthard => aldermark::RUTHARD,
        Detmar => aldermark::DETMAR,
        Irmgard => aldermark::IRMGARD,
        Berthild => aldermark::BERTHILD,
        Wunibald => aldermark::WUNIBALD,
        Burkhart => aldermark::BURKHART,
        Ludger => aldermark::LUDGER,
        Philippa => aldermark::PHILIPPA,
        Annelore => aldermark::ANNELORE,
        Jobst => aldermark::JOBST,
        Gisbert => aldermark::GISBERT,
        Ruprecht => aldermark::RUPRECHT,
        Leander => aldermark::LEANDER,
        Hiltrud => aldermark::HILTRUD,
        Wendel => aldermark::WENDEL,
        // Saltmere.
        Wilmet => saltmere::WILMET,
        Coll => saltmere::COLL,
        Pask => saltmere::PASK,
        Joveta => saltmere::JOVETA,
        Ebbo => saltmere::EBBO,
        Haas => saltmere::HAAS,
        Crispin => saltmere::CRISPIN,
        Liese => saltmere::LIESE,
        Fenna => saltmere::FENNA,
        Trijn => saltmere::TRIJN,
        Dorn => saltmere::DORN,
        Ivo => saltmere::IVO,
        Stowaway => saltmere::STOWAWAY,
        Corneel => saltmere::CORNEEL,
        Pepijn => saltmere::PEPIJN,
        Maelis => saltmere::MAELIS,
        Sunniva => saltmere::SUNNIVA,
        Matis => saltmere::MATIS,
        Gudula => saltmere::GUDULA,
        Lambert => saltmere::LAMBERT,
        Wolfert => saltmere::WOLFERT,
        Anneke => saltmere::ANNEKE,
        Geerte => saltmere::GEERTE,
        Hinrik => saltmere::HINRIK,
        Ansgar => saltmere::ANSGAR,
        Hilke => saltmere::HILKE,
        Wim => saltmere::WIM,
        // Frosthold.
        Ragna => frosthold::RAGNA,
        Sverre => frosthold::SVERRE,
        Hrolf => frosthold::HROLF,
        Jorunn => frosthold::JORUNN,
        Vigdis => frosthold::VIGDIS,
        Arnkel => frosthold::ARNKEL,
        Ulfhild => frosthold::ULFHILD,
        Steinar => frosthold::STEINAR,
        Hallgrim => frosthold::HALLGRIM,
        Thorgerd => frosthold::THORGERD,
        Eyvind => frosthold::EYVIND,
        Bothild => frosthold::BOTHILD,
        Bothvar => frosthold::BOTHVAR,
        Tjorvi => frosthold::TJORVI,
        Inga => frosthold::INGA,
        Alfdis => frosthold::ALFDIS,
        Hallstein => frosthold::HALLSTEIN,
        Ormar => frosthold::ORMAR,
        Gudrid => frosthold::GUDRID,
        Aki => frosthold::AKI,
        Ossur => frosthold::OSSUR,
        // Elarion.
        Saelith => elarion::SAELITH,
        Valentin => elarion::VALENTIN,
        Osgood => elarion::OSGOOD,
        Tibbald => elarion::TIBBALD,
        Aerin => elarion::AERIN,
        Sylvaine => elarion::SYLVAINE,
        Wilmot => elarion::WILMOT,
        Caerwyn => elarion::CAERWYN,
        Oressa => elarion::ORESSA,
        Thalanor => elarion::THALANOR,
        Vaelis => elarion::VAELIS,
        Iseriel => elarion::ISERIEL,
        Sindarel => elarion::SINDAREL,
        Maerion => elarion::MAERION,
        Ithiel => elarion::ITHIEL,
        Orodan => elarion::ORODAN,
        Celan => elarion::CELAN,
        Naeris => elarion::NAERIS,
        Ellowyn => elarion::ELLOWYN,
        Daerith => elarion::DAERITH,
        Rhosyn => elarion::RHOSYN,
        Mabyn => elarion::MABYN,
        Halion => elarion::HALION,
        Faelin => elarion::FAELIN,
        // Greywater.
        Senara => greywater::SENARA,
        Merryn => greywater::MERRYN,
        Gryff => greywater::GRYFF,
        Kerensa => greywater::KERENSA,
        Gwenora => greywater::GWENORA,
        Isott => greywater::ISOTT,
        Ysella => greywater::YSELLA,
        Hedrek => greywater::HEDREK,
        Cubert => greywater::CUBERT,
        Lowen => greywater::LOWEN,
        Hedra => greywater::HEDRA,
        Jago => greywater::JAGO,
        Petrok => greywater::PETROK,
        Tegen => greywater::TEGEN,
        Colan => greywater::COLAN,
        Gerren => greywater::GERREN,
        Ruan => greywater::RUAN,
        Massen => greywater::MASSEN,
        Talek => greywater::TALEK,
        Demelza => greywater::DEMELZA,
        Branok => greywater::BRANOK,
        Loveday => greywater::LOVEDAY,
        // Qaresh.
        Rustam => qaresh::RUSTAM,
        Delara => qaresh::DELARA,
        Goli => qaresh::GOLI,
        Jamshid => qaresh::JAMSHID,
        Nouri => qaresh::NOURI,
        Kaveh => qaresh::KAVEH,
        Laleh => qaresh::LALEH,
        Ziyad => qaresh::ZIYAD,
        Tahmina => qaresh::TAHMINA,
        Farid => qaresh::FARID,
        Behnam => qaresh::BEHNAM,
        Zaynab => qaresh::ZAYNAB,
        Omid => qaresh::OMID,
        Nadira => qaresh::NADIRA,
        Sohrab => qaresh::SOHRAB,
        Mahin => qaresh::MAHIN,
        Hormoz => qaresh::HORMOZ,
        Shirin => qaresh::SHIRIN,
        Qasim => qaresh::QASIM,
        Anahit => qaresh::ANAHIT,
        Kamila => qaresh::KAMILA,
        Soraya => qaresh::SORAYA,
        Bashir => qaresh::BASHIR,
        Mansur => qaresh::MANSUR,
        Ruqaya => qaresh::RUQAYA,
        Yusuf => qaresh::YUSUF,
        Parvin => qaresh::PARVIN,
        Jalil => qaresh::JALIL,
        Tala => qaresh::TALA,
        Munir => qaresh::MUNIR,
        // Ironmoor.
        Ortrun => ironmoor::ORTRUN,
        OldWick => ironmoor::OLD_WICK,
        Volkhard => ironmoor::VOLKHARD,
        Irmela => ironmoor::IRMELA,
        Pankraz => ironmoor::PANKRAZ,
        Walburga => ironmoor::WALBURGA,
        Ekkehart => ironmoor::EKKEHART,
        Humbert => ironmoor::HUMBERT,
        Kunhild => ironmoor::KUNHILD,
        Ruland => ironmoor::RULAND,
        Gesa => ironmoor::GESA,
        Dankmar => ironmoor::DANKMAR,
        Ewert => ironmoor::EWERT,
        Radomir => ironmoor::RADOMIR,
        Wendelin => ironmoor::WENDELIN,
        Jockel => ironmoor::JOCKEL,
        Falko => ironmoor::FALKO,
        Mechthild => ironmoor::MECHTHILD,
        Rask => ironmoor::RASK,
        Egidius => ironmoor::EGIDIUS,
        Veit => ironmoor::VEIT,
        Togan => ironmoor::TOGAN,
        Oyun => ironmoor::OYUN,
        Naran => ironmoor::NARAN,
        Swantje => ironmoor::SWANTJE,
        MotherQuill => ironmoor::MOTHER_QUILL,
        // Highspire.
        Jorunda => highspire::JORUNDA,
        Osk => highspire::OSK,
        Pennick => highspire::PENNICK,
        Quintilla => highspire::QUINTILLA,
        Crispian => highspire::CRISPIAN,
        Benedikta => highspire::BENEDIKTA,
        Seraphine => highspire::SERAPHINE,
        Hieronymus => highspire::HIERONYMUS,
        Pellegrin => highspire::PELLEGRIN,
        Adelhard => highspire::ADELHARD,
        Corisande => highspire::CORISANDE,
        Ignace => highspire::IGNACE,
        Wolfhart => highspire::WOLFHART,
        Saelwyn => highspire::SAELWYN,
        Odilo => highspire::ODILO,
        Tiburtius => highspire::TIBURTIUS,
        Ermengard => highspire::ERMENGARD,
        Irmhild => highspire::IRMHILD,
        Fridolin => highspire::FRIDOLIN,
        Ubbe => highspire::UBBE,
        Mirte => highspire::MIRTE,
        Wiebka => highspire::WIEBKA,
        Melchior => highspire::MELCHIOR,
        Torhild => highspire::TORHILD,
        Jostein => highspire::JOSTEIN,
        // End of the cities.
        // Trust and treason.
        Voss => traitors::VOSS,
        VossAtField => traitors::VOSS_AT_FIELD,
        VossInCave => traitors::VOSS_IN_CAVE,
        Hesse => traitors::HESSE,
        Isgrim => traitors::ISGRIM,
        IsgrimInCave => traitors::ISGRIM_IN_CAVE,
        IsgrimAtCrowsRest => traitors::ISGRIM_AT_CROWS_REST,
        Ashild => traitors::ASHILD,
        Runolf => traitors::RUNOLF,
        RunolfAtCrowsRest => traitors::RUNOLF_AT_CROWS_REST,
        Erhard => traitors::ERHARD,
        ErhardAtOak => traitors::ERHARD_AT_OAK,
        Mathilda => traitors::MATHILDA,
        MathildaInCell => traitors::MATHILDA_IN_CELL,
        Nickel => traitors::NICKEL,
        Ilmarin => traitors::ILMARIN,
        IlmarinAtSanctum => traitors::ILMARIN_AT_SANCTUM,
        Sirael => traitors::SIRAEL,
        SiraelAtSanctum => traitors::SIRAEL_AT_SANCTUM,
        Clemence => traitors::CLEMENCE,
        ClemenceAtAbbey => traitors::CLEMENCE_AT_ABBEY,
        Bettris => traitors::BETTRIS,
        Garrow => traitors::GARROW,
        Nolwen => traitors::NOLWEN,
        Carrow => traitors::CARROW,
        CarrowAtStones => traitors::CARROW_AT_STONES,
        Jennet => traitors::JENNET,
        Piran => traitors::PIRAN,
        PiranInChains => traitors::PIRAN_IN_CHAINS,
        Firouz => traitors::FIROUZ,
        Shadi => traitors::SHADI,
        YasminAtBones => traitors::YASMIN_AT_BONES,
        YasminAtTemple => traitors::YASMIN_AT_TEMPLE,
        Quirin => traitors::QUIRIN,
        Hark => traitors::HARK,
        HarkAtFalls => traitors::HARK_AT_FALLS,
        HarkAtOssuary => traitors::HARK_AT_OSSUARY,
        Tilly => traitors::TILLY,
        TillyAtFalls => traitors::TILLY_AT_FALLS,
        TillyAtOssuary => traitors::TILLY_AT_OSSUARY,
        Severin => traitors::SEVERIN,
        Adelind => traitors::ADELIND,
        Poldi => traitors::POLDI,
        PoldiAtCellar => traitors::POLDI_AT_CELLAR,
        Gils => traitors::GILS,
        Thekla => traitors::THEKLA,
        TheklaAtHut => traitors::THEKLA_AT_HUT,
        Lorcan => traitors::LORCAN,
        LorcanAtCamp => traitors::LORCAN_AT_CAMP,
        Wob => traitors::WOB,
        // For experienced heroes.
        Jorgen => late::JORGEN,
        Vesna => late::VESNA,
        Lukan => late::LUKAN,
        Ithmar => late::ITHMAR,
        Dariush => late::DARIUSH,
        Lenz => late::LENZ,
        Brandt => late::BRANDT,
        Ilva => late::ILVA,
        Hesper => late::HESPER,
        HesperInCave => late::HESPER_IN_CAVE,
        Signild => late::SIGNILD,
        Arnulf => late::ARNULF,
        Liriel => finds::LIRIEL,
        LirielAtLodge => finds::LIRIEL_AT_LODGE,
        Evander => finds::EVANDER,
        Ottoline => finds::OTTOLINE,
        Wenzel => finds::WENZEL,
        Dietmar => finds::DIETMAR,
        Oswin => finds::OSWIN,
        Amadis => finds::AMADIS,
        AmadisAtBarrow => finds::AMADIS_AT_BARROW,
        AmadisInCave => finds::AMADIS_IN_CAVE,
        Pim => finds::PIM,
        Treleaven => finds::TRELEAVEN,
        Endelyn => finds::ENDELYN,
        Kitto => finds::KITTO,
        Tressa => finds::TRESSA,
        Silvan => finds::SILVAN,
        Morwenna => finds::MORWENNA,
        MorwennaInTemple => finds::MORWENNA_IN_TEMPLE,
        Pascoe => finds::PASCOE,
        Digory => finds::DIGORY,
        Mehri => finds::MEHRI,
        MehriAtBones => finds::MEHRI_AT_BONES,
        Zal => finds::ZAL,
        Sidonie => finds::SIDONIE,
        Taraneh => finds::TARANEH,
        Kianoush => finds::KIANOUSH,
        KianoushAtNest => finds::KIANOUSH_AT_NEST,
        Rainald => finds::RAINALD,
        RainaldAtAltar => finds::RAINALD_AT_ALTAR,
        Gunda => finds::GUNDA,
        Alrun => finds::ALRUN,
        Frauke => finds::FRAUKE,
        Emmo => finds::EMMO,
        Wiltrud => finds::WILTRUD,
        Leberecht => finds::LEBERECHT,
        LeberechtAtHut => finds::LEBERECHT_AT_HUT,
        Hartmut => finds::HARTMUT,
        Wolfram => finds::WOLFRAM,
        Saran => finds::SARAN,
        Otto => finds::OTTO,
        Siv => finds::SIV,
        Leontine => finds::LEONTINE,
        LeontineInTemple => finds::LEONTINE_IN_TEMPLE,
        Theobald => finds::THEOBALD,
        Annika => finds::ANNIKA,
        Walda => finds::WALDA,
        WaldaInCloudrest => finds::WALDA_IN_CLOUDREST,
        Ambros => finds::AMBROS,
        Ragnfrid => finds::RAGNFRID,
        Ermanric => finds::ERMANRIC,
        ErmanricAtMaw => finds::ERMANRIC_AT_MAW,
        ErmanricAtWorldsEnd => finds::ERMANRIC_AT_WORLDS_END,
        Milena => finds::MILENA,
        MilenaAtWorldsEnd => finds::MILENA_AT_WORLDS_END,
        Radka => finds::RADKA,
        // Those who live by the boats.
        Enno => soul("Enno", "Boatman", Male, Human, SaltmereQuay, (2, -2), "The boat at the pier? Take it. Get in, go where you like, and step out wherever there is land. If you leave it somewhere, I row it back before you are home.").old(),
        Jory => soul("Jory", "Boatman", Female, Human, GullsLanding, (1, -2), "Everybody here looks out to sea, and nobody goes. My father kept the light on the rock out there, south-west of here. If you want to see it, my boat is at the pier."),
        Samira => soul("Samira", "Boat builder", Female, Human, DhowHarbour, (-2, -2), "I built it for fishing, but the fish are afraid of it. Take it. An island lies to the south-east, and the sailors say that they feel better after they have slept there."),
        Hakon => soul("Hakon", "Whaler", Male, Human, IcebreakLanding, (2, -2), "They buried their kings out there, north-west, where nobody can rob them without a boat. I have a boat. I am not stupid. You can have it."),
        Aldith => soul("Aldith", "Keeper of herons", Female, Elf, HeronIsle, (1, -4), "A visitor! And dry up to the knees. The herons told me that somebody would come. They tell me that every day, but still."),
        Lubin => islands::LUBIN,
        Pelle => islands::PELLE,
        Navid => islands::NAVID,
        Yalda => islands::YALDA,
        Bahram => islands::BAHRAM,
        Torkel => islands::TORKEL,
        Gisela => islands::GISELA,
        // The Office of Ways.
        Hedwig => waylight::HEDWIG,
        AnsbertInRing => waylight::ANSBERT_IN_RING,
        AnsbertAtOffice => waylight::ANSBERT_AT_OFFICE,
        // The guilds.
        Theodrun => guilds::THEODRUN,
        Bertolf => guilds::BERTOLF,
        Jutta => guilds::JUTTA,
        Wido => guilds::WIDO,
        Hadewin => guilds::HADEWIN,
        Hallbera => guilds::HALLBERA,
        Kolgrim => guilds::KOLGRIM,
        KolgrimInCave => guilds::KOLGRIM_IN_CAVE,
        Tove => guilds::TOVE,
        Ivar => guilds::IVAR,
        Aleit => guilds::ALEIT,
        Joost => guilds::JOOST,
        Mies => guilds::MIES,
        Hauke => guilds::HAUKE,
        Ilse => guilds::ILSE,
        Gerhild => guilds::GERHILD,
        Wernher => guilds::WERNHER,
        WernherAtFord => guilds::WERNHER_AT_FORD,
        Odila => guilds::ODILA,
        Ishild => guilds::ISHILD,
        Roshan => guilds::ROSHAN,
        Nasrin => guilds::NASRIN,
        Farrokh => guilds::FARROKH,
        // The war with the orcs.
        Aslaug => orcs::ASLAUG,
        Ushka => orcs::USHKA,
        UshkaAtLastanchor => orcs::USHKA_AT_LASTANCHOR,
        Hildegund => orcs::HILDEGUND,
        Ottokar => orcs::OTTOKAR,
        Hjordis => orcs::HJORDIS,
        Reinmar => orcs::REINMAR,
    }
}

impl PersonId {
    /// The building they stay in, if any.
    pub fn building(self) -> Option<BuildingId> {
        let person = self.info();
        BuildingId::nth(person.home, person.indoors?, person.door)
    }

    pub fn area(self) -> AreaId {
        match self.building() {
            Some(building) => AreaId::Interior(building),
            None => settlement_area(self.info().home),
        }
    }

    /// Where they stand in their area.
    pub fn tile(self) -> (i32, i32) {
        let person = self.info();
        let (dx, dy) = person.offset;
        if person.home.info().kind == PlaceKind::Cave {
            let (x, y) = chamber(person.home, dx as usize);
            return (x + dy, y);
        }
        let (x, y) = match self.building() {
            Some(building) => entry(building),
            None => settlement_centre(person.home),
        };
        (x + dx, y + dy)
    }

    /// Who they are. Some are met in several places; those entries share a name.
    pub fn identity(self) -> Self {
        let name = self.info().name;
        let mut all = Self::ALL.into_iter();
        all.find(|other| other.info().name == name).unwrap_or(self)
    }

    /// Whether they can be met right now.
    pub fn is_present(self, journal: &Journal) -> bool {
        let is_around = match self.info().presence {
            Presence::Always => true,
            Presence::During(quest, from, to) => journal
                .stage(quest)
                .is_some_and(|stage| (from..=to).contains(&stage)),
            Presence::At(quest, stages) => journal
                .stage(quest)
                .is_some_and(|stage| stages.contains(&stage)),
            Presence::Away(quest, stages) => !journal
                .stage(quest)
                .is_some_and(|stage| stages.contains(&stage)),
            Presence::Before(quest, end) => {
                !journal.is_done(quest) && journal.stage(quest).is_none_or(|stage| stage < end)
            }
            Presence::Until(quest) => !journal.is_done(quest),
            Presence::After(quest) => journal.is_done(quest),
            Presence::UntilEnding(quest, ending) => journal.ending_of(quest) != Some(ending),
        };
        let travels = |journal: &Journal| {
            let mut company = journal.company();
            company.any(|(_, companion)| companion.person.identity() == self.identity())
        };
        is_around && !travels(journal) && !journal.has_turned(self)
    }
}
