//! Every place of the world with its kind and position.

mod garrison;
mod ways;

use PlaceKind::*;

use crate::catalogue::catalogue;
use crate::foe::FoeKind;
use crate::hero::Attribute;
use crate::weapon::Tier;
use crate::world::{SEA, Shore};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceKind {
    /// Walled, lit and full of trade.
    City,
    Village,
    /// A house or two far from everyone else.
    Hamlet,
    /// A pier, a boat and whoever looks after them.
    Harbour,
    /// Fields, a house and a barn beside a road.
    Farm,
    Den,
    Camp,
    /// Huts of orcs around a fire. They have come to stay.
    Warcamp,
    /// Where the orcs build what they come in.
    Shipyard,
    /// The seat of their warlord.
    Stronghold,
    Barrow,
    Ruin,
    Lair,
    /// Strengthens whoever prays there, once.
    Shrine,
    StandingStone,
    /// A lonely hut in the wilds.
    Cabin,
    /// A hole in the rock with a map of its own.
    Cave,
    /// A clearing that people tell stories about.
    Glade,
}

impl PlaceKind {
    /// Whether people live there. Foes keep away.
    pub fn is_settled(self) -> bool {
        matches!(
            self,
            Self::City | Self::Village | Self::Hamlet | Self::Harbour | Self::Farm
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub name: &'static str,
    pub kind: PlaceKind,
    /// Centre tile outdoors; `y` grows northwards.
    pub tile: (i32, i32),
    /// Radius of the clearing in tiles.
    pub radius: i32,
}

/// Contents of a chest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Treasure {
    pub gold: u32,
    pub health_potions: u32,
    pub mana_potions: u32,
    /// Whether it also holds the finder's class heirloom.
    pub heirloom: bool,
    pub ore: u32,
    /// How good the weapon in it is, if there is one. Which one depends on the finder.
    pub weapon: Option<Tier>,
}

/// Outdoors, chests stand this many tiles north of a place's centre.
pub const CHEST_OFFSET: (i32, i32) = (0, 4);

const fn place(name: &'static str, kind: PlaceKind, tile: (i32, i32), radius: i32) -> Place {
    Place {
        name,
        kind,
        // The table below counts from where the map began before there was a sea around the land.
        tile: (tile.0 + SEA, tile.1 + SEA),
        radius,
    }
}

catalogue! {
    PlaceId: Place {
        Hearthvale => place("Hearthvale", Village, (1160, 1090), 12),
        Pinehollow => place("Pinehollow", Village, (910, 1360), 12),
        Frosthold => place("Frosthold", City, (1380, 1760), 24),
        WolfDen => place("Wolf Den", Den, (1280, 990), 6),
        AshhandCamp => place("Ashhand Camp", Camp, (1640, 1170), 9),
        KingsBarrow => place("Barrow of Kings", Barrow, (820, 1680), 9),
        TrollPass => place("Troll Pass", Den, (1720, 1790), 7),
        WyrmsPeak => place("Wyrm's Peak", Lair, (1240, 1970), 11),
        SouthStone => place("Emberfall Stone", StandingStone, (1170, 780), 4),
        EastStone => place("Sunward Stone", StandingStone, (1880, 1560), 4),
        NorthStone => place("Starfall Stone", StandingStone, (650, 1880), 4),
        Aldermark => place("Aldermark", City, (1350, 1310), 24),
        Saltmere => place("Saltmere", City, (1810, 1360), 24),
        Millbrook => place("Millbrook", Hamlet, (1440, 1080), 7),
        CrowsRest => place("Crow's Rest", Hamlet, (1150, 1550), 7),
        FenHut => place("Fen Hut", Hamlet, (850, 940), 7),
        HuntersLodge => place("Hunter's Lodge", Hamlet, (700, 1230), 7),
        AshenWatch => place("Ashen Watch", Hamlet, (1600, 890), 7),
        SpiderHollow => place("Spider Hollow", Den, (610, 1380), 7),
        HagHollow => place("Hag Hollow", Den, (640, 800), 7),
        DrownedChapel => place("Drowned Chapel", Ruin, (940, 740), 9),
        CinderMaw => place("Cinder Maw", Lair, (1840, 740), 11),
        RavenKeep => place("Raven Keep", Ruin, (1560, 1510), 9),
        ShrineOfEndurance => place("Shrine of Endurance", Shrine, (1360, 800), 5),
        ShrineOfTheMind => place("Shrine of the Mind", Shrine, (960, 1880), 5),
        ShrineOfMight => place("Shrine of Might", Shrine, (1880, 970), 5),
        ShrineOfHaste => place("Shrine of Haste", Shrine, (580, 1090), 5),
        ShrineOfTheSoul => place("Shrine of the Soul", Shrine, (580, 650), 5),
        GoldenfieldFarm => place("Goldenfield Farm", Farm, (1245, 1195), 15),
        OakhillFarm => place("Oakhill Farm", Farm, (1440, 1210), 15),
        SaltmeadowFarm => place("Saltmeadow Farm", Farm, (1590, 1340), 15),
        MossbackFarm => place("Mossback Farm", Farm, (1055, 1220), 15),
        SouthmeadFarm => place("Southmead Farm", Farm, (1170, 940), 15),
        HighcroftFarm => place("Highcroft Farm", Farm, (1255, 1420), 15),
        GnarledHollow => place("Gnarled Hollow", Den, (770, 1480), 7),
        SunkenGraves => place("Sunken Graves", Barrow, (770, 790), 9),
        HighwaymensCamp => place("Highwaymen's Camp", Camp, (1540, 1250), 9),
        FrostfangDen => place("Frostfang Den", Den, (1080, 1740), 7),
        EmberPit => place("Ember Pit", Den, (1720, 820), 7),
        HollowTower => place("Hollow Tower", Ruin, (1760, 1660), 9),
        WoodcuttersCabin => place("Woodcutter's Cabin", Cabin, (1280, 1320), 6),
        FerrymansHut => place("Ferryman's Hut", Cabin, (1730, 1420), 6),
        TrappersCabin => place("Trapper's Cabin", Cabin, (1310, 1690), 6),
        HermitsCabin => place("Hermit's Cabin", Cabin, (780, 1340), 6),
        HollowrootCave => place("Hollowroot Cave", Cave, (1340, 1120), 6),
        TidewaterGrotto => place("Tidewater Grotto", Cave, (1880, 1450), 6),
        OldSilverMine => place("Old Silver Mine", Cave, (1540, 1010), 6),
        WeepingCave => place("Weeping Cave", Cave, (1440, 1580), 6),
        FrostveinCavern => place("Frostvein Cavern", Cave, (1520, 1860), 6),
        BlackrootBurrow => place("Blackroot Burrow", Cave, (810, 1160), 6),
        HangmansOak => place("Hangman's Oak", Glade, (1170, 1320), 6),
        MoonlitRing => place("Moonlit Ring", Glade, (1000, 1450), 6),
        OldBattlefield => place("Old Battlefield", Glade, (1450, 1430), 6),
        WreckOfTheGull => place("Wreck of the Gull", Glade, (1920, 1290), 6),
        BurntFarm => place("Burnt Farm", Glade, (1550, 1120), 6),
        Elarion => place("Elarion", City, (230, 1250), 24),
        Greywater => place("Greywater", City, (560, 260), 24),
        Qaresh => place("Qaresh", City, (1700, 270), 24),
        Ironmoor => place("Ironmoor", City, (2300, 1150), 24),
        Highspire => place("Highspire", City, (2280, 2050), 24),
        Silverbough => place("Silverbough", Village, (330, 1090), 12),
        DewfallFarm => place("Dewfall Farm", Farm, (300, 1370), 15),
        WhisperrootCave => place("Whisperroot Cave", Cave, (130, 1120), 6),
        WardensLodge => place("Warden's Lodge", Cabin, (390, 1240), 6),
        MirrorPool => place("Mirror Pool", Glade, (120, 1340), 6),
        FallenSanctum => place("Fallen Sanctum", Ruin, (200, 1530), 9),
        BearclawDen => place("Bearclaw Den", Den, (380, 1480), 7),
        AmberBarrow => place("Amber Barrow", Barrow, (240, 930), 9),
        PoachersCamp => place("Poachers' Camp", Camp, (390, 780), 9),
        Hollowmere => place("Hollowmere", Hamlet, (130, 740), 7),
        Reedham => place("Reedham", Village, (760, 380), 12),
        SaltreedFarm => place("Saltreed Farm", Farm, (430, 400), 15),
        SmugglersHole => place("Smugglers' Hole", Cave, (330, 190), 6),
        EelersHut => place("Eeler's Hut", Cabin, (690, 200), 6),
        LeaningStones => place("The Leaning Stones", Glade, (560, 450), 6),
        SunkenAbbey => place("Sunken Abbey", Ruin, (180, 330), 9),
        LeechHollow => place("Leech Hollow", Den, (870, 240), 7),
        WreckersCamp => place("Wreckers' Camp", Camp, (400, 90), 9),
        BogGraves => place("Bog Graves", Barrow, (240, 520), 9),
        Candlewick => place("Candlewick", Hamlet, (960, 420), 7),
        OasisOfSalim => place("Oasis of Salim", Village, (1480, 360), 12),
        DatepalmFarm => place("Datepalm Farm", Farm, (1830, 400), 15),
        SingingCaves => place("The Singing Caves", Cave, (1950, 220), 6),
        WellKeepersHouse => place("Well-Keeper's House", Cabin, (1600, 150), 6),
        BonesOfTheGiant => place("Bones of the Giant", Glade, (1350, 200), 6),
        TempleOfTheBuriedSun => place("Temple of the Buried Sun", Ruin, (2120, 380), 9),
        ScorpionNest => place("Scorpion Nest", Den, (1760, 110), 7),
        DuneRaidersCamp => place("Dune Raiders' Camp", Camp, (1500, 500), 9),
        TombsOfTheNine => place("Tombs of the Nine", Barrow, (2200, 130), 9),
        CaravansEnd => place("Caravan's End", Hamlet, (1230, 400), 7),
        Windhollow => place("Windhollow", Village, (2180, 950), 12),
        LonggrassFarm => place("Longgrass Farm", Farm, (2400, 1010), 15),
        DeepSeam => place("The Deep Seam", Cave, (2440, 1210), 6),
        HerdersHut => place("Herder's Hut", Cabin, (2180, 1240), 6),
        SkyAltar => place("Sky Altar", Glade, (2330, 840), 6),
        BrokenFort => place("Broken Fort", Ruin, (2440, 700), 9),
        GrizzlyHollow => place("Grizzly Hollow", Den, (2160, 740), 7),
        DesertersCamp => place("Deserters' Camp", Camp, (2250, 1400), 9),
        KhansMound => place("Khan's Mound", Barrow, (2430, 1400), 9),
        KestrelFord => place("Kestrel Ford", Hamlet, (2100, 1080), 7),
        Cloudrest => place("Cloudrest", Village, (2150, 1890), 12),
        TerraceFarm => place("Terrace Farm", Farm, (2380, 1900), 15),
        EchoCaverns => place("Echo Caverns", Cave, (2430, 2130), 6),
        AstronomersHut => place("Astronomer's Hut", Cabin, (2180, 2200), 6),
        FrozenFalls => place("Frozen Falls", Glade, (2330, 2250), 6),
        OldObservatory => place("Old Observatory", Ruin, (2450, 2330), 9),
        HowlingDen => place("Howling Den", Den, (2120, 2060), 7),
        TollTakersCamp => place("Toll Takers' Camp", Camp, (2230, 1740), 9),
        MonksOssuary => place("Monks' Ossuary", Barrow, (2420, 1720), 9),
        LastLantern => place("Last Lantern", Hamlet, (2080, 1660), 7),
        WorldsEnd => place("World's End", Hamlet, (1300, 2330), 7),
        BlueDepths => place("The Blue Depths", Cave, (900, 2280), 6),
        FrozenFleet => place("The Frozen Fleet", Glade, (600, 2400), 6),
        GravesOfTheFirst => place("Graves of the First", Barrow, (1650, 2250), 9),
        WhalersHut => place("Whaler's Hut", Cabin, (300, 2200), 6),
        WhiteMaw => place("White Maw", Den, (1000, 2450), 7),
        // Where boats lie, and where they lead.
        SaltmereQuay => place("Saltmere Quay", Harbour, (1925, 1370), 7),
        GullsLanding => place("Gull's Landing", Harbour, (270, 80), 7),
        DhowHarbour => place("Dhow Harbour", Harbour, (2320, 250), 7),
        IcebreakLanding => place("Icebreak Landing", Harbour, (230, 2330), 7),
        HeronIsle => place("Heron Isle", Hamlet, (2022, 1400), 7),
        DrownedLight => place("The Drowned Light", Ruin, (-250, -250), 9),
        ShrineOfTheTides => place("Shrine of the Tides", Shrine, (2810, -250), 5),
        SeaKingsBarrow => place("Barrow of the Sea Kings", Barrow, (-250, 2810), 9),
        // What else there is on the islands, and under them.
        HeronTree => place("The Heron Tree", Glade, (2070, 1428), 6),
        ListeningCave => place("The Listening Cave", Cave, (2070, 1372), 6),
        KeepersCottage => place("Keeper's Cottage", Cabin, (-188, -240), 6),
        Undertow => place("The Undertow", Cave, (-272, -190), 6),
        ShipGarden => place("The Ship Garden", Glade, (-205, -302), 6),
        Tidewake => place("Tidewake", Hamlet, (2750, -232), 7),
        SunkenCistern => place("The Sunken Cistern", Cave, (2832, -188), 6),
        GlassReef => place("The Glass Reef", Den, (2872, -262), 7),
        CorsairsCove => place("Corsairs' Cove", Camp, (2800, -316), 9),
        RowersRest => place("Rowers' Rest", Cabin, (-188, 2796), 6),
        HallOfTheSeaKings => place("Hall of the Sea Kings", Cave, (-262, 2873), 6),
        StoneShips => place("The Stone Ships", Glade, (-314, 2772), 6),
        GraveRobbersCamp => place("Grave Robbers' Camp", Camp, (-222, 2744), 9),
        // Where the orcs have got to on this side of the sea.
        BonefireCamp => place("Bonefire Camp", Warcamp, (1290, 870), 9),
        KeelhaulCamp => place("Keelhaul Camp", Warcamp, (2480, 860), 9),
        SplitkeelCamp => place("Splitkeel Camp", Warcamp, (2520, 1560), 9),
        BlacksailCamp => place("Blacksail Camp", Warcamp, (2480, 430), 9),
        GrimhookCamp => place("Grimhook Camp", Warcamp, (2540, 1990), 9),
        Eastwatch => place("Eastwatch", Harbour, (2540, 1110), 7),
        // And where they come from.
        Landfall => place("Landfall", Harbour, (3470, 1330), 7),
        Lastanchor => place("Lastanchor", Village, (3560, 1240), 12),
        BrokenOars => place("The Broken Oars", Warcamp, (3500, 1720), 9),
        BloodwaterCamp => place("Bloodwater Camp", Warcamp, (3480, 860), 9),
        Slipways => place("The Slipways", Shipyard, (3540, 480), 11),
        Stumpfield => place("Stumpfield", Warcamp, (3900, 420), 9),
        LastTree => place("The Last Tree", Glade, (4200, 300), 6),
        Grubdeep => place("Grubdeep", Cave, (4020, 640), 6),
        TheUnburied => place("The Unburied", Barrow, (4330, 560), 9),
        ThrallPits => place("The Thrall Pits", Warcamp, (4300, 1000), 9),
        NineHammers => place("Nine Hammers", Warcamp, (3860, 1060), 9),
        OarbreakHold => place("Oarbreak Hold", Stronghold, (4060, 1380), 14),
        Skullwatch => place("Skullwatch", Warcamp, (4420, 1480), 9),
        DirewolfRun => place("Direwolf Run", Den, (3760, 1900), 7),
        FortFarewell => place("Fort Farewell", Ruin, (4240, 1800), 9),
        OldThroat => place("The Old Throat", Cave, (4080, 2220), 6),
        ChiefsCairn => place("Cairn of the Chiefs", Barrow, (3700, 2280), 9),
    }
}

impl PlaceId {
    pub fn chest_tile(self) -> (i32, i32) {
        let (x, y) = self.info().tile;
        (x + CHEST_OFFSET.0, y + CHEST_OFFSET.1)
    }

    /// The attribute a shrine raises.
    pub fn blessing(self) -> Option<Attribute> {
        match self {
            Self::ShrineOfEndurance | Self::ShrineOfTheTides => Some(Attribute::Health),
            Self::ShrineOfTheMind => Some(Attribute::Mana),
            Self::ShrineOfMight => Some(Attribute::Strength),
            Self::ShrineOfHaste => Some(Attribute::Speed),
            Self::ShrineOfTheSoul => Some(Attribute::Spirit),
            _ => None,
        }
    }

    /// Where the altar of a shrine stands. It can be walked around and over.
    pub fn altar_tile(self) -> (i32, i32) {
        let (x, y) = self.info().tile;
        (x, y + 2)
    }

    fn lairs_of(foe: FoeKind) -> impl Iterator<Item = Self> {
        Self::ALL
            .into_iter()
            .filter(move |place| place.garrison().iter().any(|(kind, _)| *kind == foe))
    }

    /// The only place a unique foe can be found.
    pub fn lair_of(foe: FoeKind) -> Option<Self> {
        Self::lairs_of(foe).next()
    }

    /// The closest place to another where a kind of foe lives, without a boat if there is one.
    pub fn lair_near(foe: FoeKind, home: Self) -> Option<Self> {
        let shore = |place: Self| Shore::of(place.info().tile);
        let (x, y) = home.info().tile;
        Self::lairs_of(foe).min_by_key(|place| {
            let (to_x, to_y) = place.info().tile;
            let is_overseas = shore(*place) != shore(home);
            (is_overseas, (to_x - x).pow(2) + (to_y - y).pow(2))
        })
    }
}
