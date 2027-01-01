use crate::hero::{Attribute, Gender, Race};
use crate::places::PlaceId;
use crate::weapon::WeaponId;
use crate::world::{AreaId, BuildingId, PropKind, entry, refuge, settlement_centre};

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
    /// The kind of building they stay in, or `None` for under the open sky.
    pub indoors: Option<PropKind>,
    /// Tile offset from the centre of the home, or from the door when indoors.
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

/// What people without a name have to say. `pick` chooses among the lines that fit the area.
pub fn small_talk(area: AreaId, pick: usize) -> &'static str {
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
    let lines: &[&str] = match area {
        AreaId::City(_) => &CITY,
        AreaId::Interior(_) => &INDOORS,
        AreaId::Outdoors => &FARM,
    };
    lines[pick % lines.len()]
}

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
            indoors: None,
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
                offset: (-4, 2),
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
                indoors: Some(PropKind::GreatHall),
                offset: (0, 10),
                greeting: "You came this far north and still have all your fingers. Good. I can use you.",
                ..someone
            },
            Self::Torvald => Person {
                name: "Torvald",
                role: "Blacksmith",
                gender: Male,
                race: Human,
                home: Frosthold,
                indoors: Some(PropKind::Smithy),
                offset: (-3, 4),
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
                indoors: Some(PropKind::Tavern),
                offset: (-5, 9),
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
                indoors: Some(PropKind::Barracks),
                offset: (0, 5),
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
                indoors: Some(PropKind::Tower),
                offset: (1, 3),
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
                indoors: Some(PropKind::GreatHall),
                offset: (0, 10),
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
                indoors: Some(PropKind::Barracks),
                offset: (0, 5),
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
                indoors: Some(PropKind::Tavern),
                offset: (2, 5),
                greeting: "I had a crew of twelve. I still hear them singing when the fog is thick.",
                ..someone
            },
            Self::Kaya => Person {
                name: "Kaya",
                role: "Courier of the Long Coast",
                gender: Female,
                race: Elf,
                home: Saltmere,
                offset: (6, 0),
                greeting: "You walk like someone carrying a house. Let me show you how to run.",
                teaches: Some(Attribute::Speed),
                ..someone
            },
        }
    }

    /// The building they stay in, if any.
    pub fn building(self) -> Option<BuildingId> {
        let person = self.info();
        BuildingId::find(person.home, person.indoors?)
    }

    pub fn area(self) -> AreaId {
        match self.building() {
            Some(building) => AreaId::Interior(building),
            None => refuge(self.info().home).0,
        }
    }

    /// Where they stand in their area.
    pub fn tile(self) -> (i32, i32) {
        let person = self.info();
        let (x, y) = match self.building() {
            Some(building) => entry(building),
            None => settlement_centre(person.home),
        };
        (x + person.offset.0, y + person.offset.1)
    }
}
