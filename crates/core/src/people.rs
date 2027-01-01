use crate::hero::{Attribute, Gender, Race};
use crate::places::PlaceId;
use crate::weapon::WeaponId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PersonId {
    Maren,
    Ysolde,
    Tomas,
    Bram,
    Eirik,
    Liora,
    Fenn,
    Sigrun,
    Torvald,
    Greta,
    Hedda,
    Corvin,
    Ilvane,
    Aurel,
    Odric,
    Halvar,
    Varro,
    Brynja,
    Nerys,
    Joran,
    Kaya,
}

#[derive(Clone, Copy, Debug)]
pub struct Person {
    pub name: &'static str,
    pub role: &'static str,
    pub gender: Gender,
    pub race: Race,
    pub home: PlaceId,
    /// Tile offset from the centre of the home village.
    pub offset: (i32, i32),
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

impl PersonId {
    pub const ALL: [Self; 21] = [
        Self::Maren,
        Self::Ysolde,
        Self::Tomas,
        Self::Bram,
        Self::Eirik,
        Self::Liora,
        Self::Fenn,
        Self::Sigrun,
        Self::Torvald,
        Self::Greta,
        Self::Hedda,
        Self::Corvin,
        Self::Ilvane,
        Self::Aurel,
        Self::Odric,
        Self::Halvar,
        Self::Varro,
        Self::Brynja,
        Self::Nerys,
        Self::Joran,
        Self::Kaya,
    ];

    pub fn info(self) -> Person {
        use Gender::*;
        use PlaceId::*;
        use Race::*;
        use WeaponId::*;
        let someone = Person {
            name: "",
            role: "",
            gender: Male,
            race: Human,
            home: Hearthvale,
            offset: (0, 0),
            greeting: "",
            wares: &[],
            potions: false,
            teaches: None,
        };
        match self {
            Self::Maren => Person {
                name: "Maren",
                role: "Village elder",
                gender: Female,
                race: Human,
                home: Hearthvale,
                offset: (-2, 3),
                greeting: "The fires of Hearthvale burn for every traveller. Sit, and tell me what you have seen.",
                ..someone
            },
            Self::Ysolde => Person {
                name: "Ysolde",
                role: "Healer",
                gender: Female,
                race: Elf,
                home: FenHut,
                offset: (-3, 0),
                greeting: "Mind your wounds. Snow hides many things, but not blood.",
                ..someone
            },
            Self::Tomas => Person {
                name: "Tomas",
                role: "Courier",
                gender: Male,
                race: Human,
                home: Hearthvale,
                offset: (8, -4),
                greeting: "The roads were safer when I was young. Or perhaps I was only faster.",
                ..someone
            },
            Self::Bram => Person {
                name: "Bram",
                role: "Trader",
                gender: Male,
                race: Human,
                home: Aldermark,
                offset: (-4, 1),
                greeting: "Steel, strings and sparks. If it keeps you alive, I sell it.",
                wares: &[
                    IronSword, Greatsword, HuntingBow, EmberStaff, SparkStaff, GaleStaff,
                ],
                ..someone
            },
            Self::Eirik => Person {
                name: "Eirik",
                role: "Hunter",
                gender: Male,
                race: Human,
                home: HuntersLodge,
                offset: (3, 0),
                greeting: "Walk softly. In these woods something is always listening.",
                ..someone
            },
            Self::Liora => Person {
                name: "Liora",
                role: "Scholar of the old stones",
                gender: Female,
                race: Elf,
                home: Pinehollow,
                offset: (3, 3),
                greeting: "My people raised stones here before yours raised walls. Few still care to read them.",
                ..someone
            },
            Self::Fenn => Person {
                name: "Fenn",
                role: "Fletcher and staff carver",
                gender: Male,
                race: Elf,
                home: Pinehollow,
                offset: (-5, -3),
                greeting: "Good wood remembers the wind. Hold this one. Feel it?",
                wares: &[HuntingBow, FrostwoodBow, StormStaff, TempestStaff],
                ..someone
            },
            Self::Sigrun => Person {
                name: "Sigrun",
                role: "Thane of Frosthold",
                gender: Female,
                race: Human,
                home: Frosthold,
                offset: (0, 8),
                greeting: "You came this far north and still have all your fingers. Good. I can use you.",
                ..someone
            },
            Self::Torvald => Person {
                name: "Torvald",
                role: "Blacksmith",
                gender: Male,
                race: Human,
                home: Frosthold,
                offset: (-4, 1),
                greeting: "Cold makes honest steel. Look all you like, but pay before you swing.",
                wares: &[
                    SteelSword,
                    Greatsword,
                    DragonboneGreatsword,
                    MoonlitKatanas,
                    InfernoStaff,
                ],
                ..someone
            },
            Self::Greta => Person {
                name: "Greta",
                role: "Miller",
                gender: Female,
                race: Human,
                home: Millbrook,
                offset: (3, 0),
                greeting: "The wheel turns, the flour falls, and every night something scratches at the door.",
                ..someone
            },
            Self::Hedda => Person {
                name: "Hedda",
                role: "Innkeeper and brewer",
                gender: Female,
                race: Human,
                home: Aldermark,
                offset: (10, 8),
                greeting: "Warm soup, cold ale and something stronger for the road. What will it be?",
                potions: true,
                ..someone
            },
            Self::Corvin => Person {
                name: "Corvin",
                role: "Master-at-arms",
                gender: Male,
                race: Human,
                home: Aldermark,
                offset: (-13, -8),
                greeting: "Your stance is a mess. I can fix that. It will hurt, and it will cost you.",
                teaches: Some(Attribute::Strength),
                ..someone
            },
            Self::Ilvane => Person {
                name: "Ilvane",
                role: "Archmage of the Lantern Tower",
                gender: Female,
                race: Elf,
                home: Aldermark,
                offset: (11, -9),
                greeting: "Most people are cups. I teach them to become wells.",
                teaches: Some(Attribute::Mana),
                ..someone
            },
            Self::Aurel => Person {
                name: "Aurel",
                role: "Keeper of silence",
                gender: Male,
                race: Elf,
                home: Pinehollow,
                offset: (0, -6),
                greeting: "Breathe. What you spend will return to you, if you learn to be still.",
                teaches: Some(Attribute::Spirit),
                ..someone
            },
            Self::Odric => Person {
                name: "Odric",
                role: "Castellan of Aldermark",
                gender: Male,
                race: Human,
                home: Aldermark,
                offset: (0, 8),
                greeting: "These walls keep the dark out. Lately the dark has started to knock.",
                ..someone
            },
            Self::Halvar => Person {
                name: "Halvar",
                role: "Hermit",
                gender: Male,
                race: Human,
                home: CrowsRest,
                offset: (3, 0),
                greeting: "Forty winters with nobody but the crows. They told me you were coming.",
                ..someone
            },
            Self::Varro => Person {
                name: "Varro",
                role: "Exile",
                gender: Male,
                race: Human,
                home: AshenWatch,
                offset: (3, 0),
                greeting: "Ash in the bread, ash in the water. You grow used to it. You do not grow fond of it.",
                ..someone
            },
            Self::Brynja => Person {
                name: "Brynja",
                role: "Shield-maiden",
                gender: Female,
                race: Human,
                home: Frosthold,
                offset: (11, -9),
                greeting: "Stand in the snow until you stop shivering. Then we begin.",
                teaches: Some(Attribute::Health),
                ..someone
            },
            Self::Nerys => Person {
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
                ..someone
            },
            Self::Joran => Person {
                name: "Joran",
                role: "Captain without a ship",
                gender: Male,
                race: Human,
                home: Saltmere,
                offset: (11, -9),
                greeting: "I had a crew of twelve. I still hear them singing when the fog is thick.",
                ..someone
            },
            Self::Kaya => Person {
                name: "Kaya",
                role: "Courier of the Long Coast",
                gender: Female,
                race: Elf,
                home: Saltmere,
                offset: (-13, -8),
                greeting: "You walk like someone carrying a house. Let me show you how to run.",
                teaches: Some(Attribute::Speed),
                ..someone
            },
        }
    }

    pub fn tile(self) -> (i32, i32) {
        let person = self.info();
        let (x, y) = person.home.info().tile;
        (x + person.offset.0, y + person.offset.1)
    }
}
