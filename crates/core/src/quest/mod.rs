//! Quests: what they are made of and the list of them. Their texts are in `tales`.
//!
//! A quest is a sequence of stages, and a stage is a set of tasks that can be done in any order.
//! Decisions can lead to different stages and endings.

mod journal;
mod memory;
mod tales;

pub use journal::{Deed, Event, Journal, QuestState};
pub use memory::{Episode, Line, Scene};

use crate::catalogue::catalogue;
use crate::foe::FoeKind;
use crate::items::ItemId;
use crate::people::PersonId;
use crate::places::PlaceId;
use crate::weapon::WeaponId;
use crate::world::{
    AreaId, BuildingId, PropKind, chamber, distance, settlement_area, settlement_centre, tile_at,
    wayside,
};

/// What sort of story to expect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Genre {
    Hunt,
    Bounty,
    Gathering,
    Exploration,
    Treasure,
    Delivery,
    Mystery,
    Rescue,
    Intrigue,
}

impl Genre {
    pub fn label(self) -> &'static str {
        match self {
            Self::Hunt => "Hunt",
            Self::Bounty => "Bounty",
            Self::Gathering => "Gathering",
            Self::Exploration => "Exploration",
            Self::Treasure => "Treasure",
            Self::Delivery => "Delivery",
            Self::Mystery => "Mystery",
            Self::Rescue => "Rescue",
            Self::Intrigue => "Intrigue",
        }
    }
}

/// A line of a conversation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Say {
    /// The person the hero talks to.
    Them(&'static str),
    You(&'static str),
}

/// A place in the world where something of a quest is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    /// Under the open sky, as a tile offset from the centre of a place.
    At(PlaceId, (i32, i32)),
    /// Inside the n-th building of a kind, as a tile offset from the door.
    Room(PlaceId, PropKind, usize, (i32, i32)),
    /// In a chamber of a cave. 0 is the entrance, 5 the deepest.
    Cave(PlaceId, usize),
}

impl Spot {
    pub fn place(self) -> PlaceId {
        match self {
            Self::At(place, _) | Self::Room(place, ..) | Self::Cave(place, _) => place,
        }
    }

    pub fn area(self) -> AreaId {
        match self {
            Self::At(place, _) => settlement_area(place),
            Self::Room(place, kind, number, _) => BuildingId::nth(place, kind, number)
                .map_or(settlement_area(place), AreaId::Interior),
            Self::Cave(place, _) => AreaId::Cave(place),
        }
    }

    /// The tile in its area. Something may stand there; `AreaMap::free_near` finds room.
    pub fn tile(self) -> (i32, i32) {
        let ((x, y), by) = match self {
            Self::At(place, by) => (settlement_centre(place), by),
            Self::Room(place, kind, number, by) => (
                BuildingId::nth(place, kind, number)
                    .map_or(settlement_centre(place), crate::world::entry),
                by,
            ),
            Self::Cave(place, number) => (chamber(place, number), (0, 0)),
        };
        (x + by.0, y + by.1)
    }
}

/// What a clue looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Clue {
    Papers,
    Body,
    Bones,
    Blood,
    Tracks,
    Sack,
    Box,
    Glint,
    Plant,
    Ashes,
}

impl Clue {
    pub const ALL: [Self; 10] = [
        Self::Papers,
        Self::Body,
        Self::Bones,
        Self::Blood,
        Self::Tracks,
        Self::Sack,
        Self::Box,
        Self::Glint,
        Self::Plant,
        Self::Ashes,
    ];
}

/// Something to examine.
#[derive(Clone, Copy, Debug)]
pub struct Search {
    /// The task, such as "Search the cabin".
    pub what: &'static str,
    pub clue: Clue,
    pub spot: Spot,
    /// What the hero finds out.
    pub text: &'static str,
    pub item: Option<ItemId>,
}

/// Something nobody has asked the hero to look for, and that a quest begins with.
#[derive(Clone, Copy, Debug)]
pub struct Find {
    /// What it is, such as "A dead courier".
    pub what: &'static str,
    pub clue: Clue,
    pub source: Source,
    /// What the hero sees, and what is written there.
    pub text: &'static str,
    /// What the hero takes along when the quest begins.
    pub item: Option<ItemId>,
}

/// Where the hero comes across it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Lies(Spot),
    /// Along the road or trail between two places, at a share of the way in percent.
    Wayside(PlaceId, PlaceId, u32),
    /// On the first foe of a kind that falls around a place.
    Carried(FoeKind, PlaceId),
}

/// Foes that fall this close to a place, in tiles, have come from there.
const AROUND: f32 = 60.0;

impl Find {
    /// The place whose people would have heard of it first.
    pub fn place(&self) -> PlaceId {
        match self.source {
            Source::Lies(spot) => spot.place(),
            Source::Wayside(from, to, share) => {
                if share < 50 {
                    from
                } else {
                    to
                }
            }
            Source::Carried(_, place) => place,
        }
    }

    /// Where it lies, unless somebody carries it. `AreaMap::free_near` finds room there.
    pub fn lies_at(&self, seed: u64) -> Option<(AreaId, (i32, i32))> {
        match self.source {
            Source::Lies(spot) => Some((spot.area(), spot.tile())),
            Source::Wayside(from, to, share) => {
                Some((AreaId::Outdoors, wayside(seed, from, to, share)))
            }
            Source::Carried(..) => None,
        }
    }

    /// Whether a foe that falls somewhere has it, if nobody has found it yet.
    pub(crate) fn is_carried_by(&self, foe: FoeKind, area: AreaId, position: (f32, f32)) -> bool {
        let Source::Carried(carrier, place) = self.source else {
            return false;
        };
        let centre = settlement_centre(place);
        carrier == foe
            && area == settlement_area(place)
            && distance(centre, tile_at(position.0, position.1)) <= AROUND
    }
}

/// One possible answer of the hero and what follows from it.
#[derive(Clone, Copy, Debug)]
pub struct Reply {
    pub say: &'static str,
    pub answer: &'static str,
    pub to: To,
}

/// Where a quest goes on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum To {
    /// The stage after this one, or the first ending after the last stage.
    Next,
    Stage(usize),
    End(usize),
}

#[derive(Clone, Copy, Debug)]
pub enum Task {
    /// Kill a number of common foes anywhere.
    Kill(FoeKind, u32),
    /// Kill a unique foe.
    Defeat(FoeKind),
    /// Pick frost blooms.
    Gather(u32),
    /// Set foot in a place.
    Visit(PlaceId),
    /// Open the chest of a place.
    Loot(PlaceId),
    Talk(PersonId, &'static [Say]),
    /// A conversation in which the hero is given something.
    Receive(PersonId, &'static [Say], ItemId),
    /// A conversation in which the hero gives something away.
    Hand(PersonId, &'static [Say], ItemId),
    /// A conversation that ends with a choice.
    Decide(PersonId, &'static [Say], &'static [Reply]),
    Search(Search),
    /// Something to examine that leaves the hero with a choice, and nobody there to ask.
    Choose(Search, &'static [Reply]),
    /// Defeat foes that wait at a spot for this quest alone.
    Fight(&'static str, Spot, &'static [FoeKind]),
    /// Somebody turns on the hero where they stand, alone or with others, and is never met again.
    Betrayal(PersonId, FoeKind, &'static [FoeKind], Outcome),
}

/// How a fight against somebody the hero knows ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Death,
    /// They run once it goes badly for them, to be met again elsewhere.
    Flight,
    /// They give up and can be talked to where they turned.
    Surrender,
}

impl Outcome {
    /// The share of their health at which the fight is over.
    pub fn threshold(self) -> f32 {
        match self {
            Self::Death => 0.0,
            Self::Flight => 0.4,
            Self::Surrender => 0.25,
        }
    }
}

/// Somebody who travels with the hero between two stages, both included.
#[derive(Clone, Copy, Debug)]
pub struct Companion {
    pub person: PersonId,
    pub from: usize,
    pub to: usize,
    pub fights: bool,
    /// What they say on the way, one after the other.
    pub lines: &'static [&'static str],
}

/// Something that happens on the road during a stage, once, if the hero walks far enough.
#[derive(Clone, Copy, Debug)]
pub struct Encounter {
    pub stage: usize,
    pub meeting: Meeting,
}

#[derive(Clone, Copy, Debug)]
pub enum Meeting {
    /// Foes, and what the hero notices as they come.
    Attack(&'static str, &'static [FoeKind]),
    /// Somebody who has run after the hero to say something.
    Runner(PersonId, &'static [Say]),
}

/// Who waits for the hero because of a task, and where.
#[derive(Clone, Copy, Debug)]
pub struct Ambush {
    pub area: AreaId,
    pub tile: (i32, i32),
    /// Somebody the hero knows, and how they fight.
    pub leader: Option<(PersonId, FoeKind, Outcome)>,
    pub foes: &'static [FoeKind],
}

/// Where a task can be done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal {
    pub place: PlaceId,
    pub area: AreaId,
    pub tile: (i32, i32),
}

impl Goal {
    fn middle_of(place: PlaceId) -> Self {
        Self {
            place,
            area: settlement_area(place),
            tile: settlement_centre(place),
        }
    }
}

impl Task {
    /// The person to talk to and what is said.
    pub fn conversation(&self) -> Option<(PersonId, &'static [Say])> {
        match *self {
            Self::Talk(person, says)
            | Self::Receive(person, says, _)
            | Self::Hand(person, says, _)
            | Self::Decide(person, says, _) => Some((person, says)),
            _ => None,
        }
    }

    pub fn replies(&self) -> &'static [Reply] {
        match *self {
            Self::Decide(_, _, replies) | Self::Choose(_, replies) => replies,
            _ => &[],
        }
    }

    /// What there is to examine.
    pub fn search(&self) -> Option<&Search> {
        match self {
            Self::Search(search) | Self::Choose(search, _) => Some(search),
            _ => None,
        }
    }

    /// Whether only deeds count towards it, and how many.
    pub fn count(&self) -> Option<u32> {
        match *self {
            Self::Kill(_, count) | Self::Gather(count) => Some(count),
            _ => None,
        }
    }

    pub fn ambush(&self) -> Option<Ambush> {
        match *self {
            Self::Fight(_, spot, foes) => Some(Ambush {
                area: spot.area(),
                tile: spot.tile(),
                leader: None,
                foes,
            }),
            Self::Betrayal(person, manner, foes, outcome) => Some(Ambush {
                area: person.area(),
                tile: person.tile(),
                leader: Some((person, manner, outcome)),
                foes,
            }),
            _ => None,
        }
    }

    /// `None` when it can be done anywhere.
    pub fn goal(&self) -> Option<Goal> {
        let at = |spot: Spot| Goal {
            place: spot.place(),
            area: spot.area(),
            tile: spot.tile(),
        };
        match *self {
            Self::Defeat(foe) => PlaceId::lair_of(foe).map(Goal::middle_of),
            Self::Kill(..) | Self::Gather(_) => None,
            Self::Visit(place) => Some(Goal {
                area: AreaId::Outdoors,
                tile: place.info().tile,
                place,
            }),
            Self::Loot(place) => {
                let (area, tile) = crate::world::chest(place);
                Some(Goal { place, area, tile })
            }
            Self::Search(search) | Self::Choose(search, _) => Some(at(search.spot)),
            Self::Fight(_, spot, _) => Some(at(spot)),
            Self::Talk(person, _)
            | Self::Receive(person, ..)
            | Self::Hand(person, ..)
            | Self::Decide(person, ..)
            | Self::Betrayal(person, ..) => Some(Goal {
                place: person.info().home,
                area: person.area(),
                tile: person.tile(),
            }),
        }
    }

    /// What the hero is given.
    pub fn gives(&self) -> Option<ItemId> {
        match *self {
            Self::Receive(_, _, item) => Some(item),
            Self::Search(search) | Self::Choose(search, _) => search.item,
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Stage {
    /// What the quest log says about it.
    pub log: &'static str,
    pub tasks: &'static [Task],
    pub next: To,
}

#[derive(Clone, Copy, Debug)]
pub struct Ending {
    /// What came of it, if there is more to say than that the quest is finished.
    pub epilogue: &'static str,
    pub gold: u32,
    pub xp: u32,
    pub weapon: Option<WeaponId>,
}

impl Ending {
    pub const fn with(self, weapon: WeaponId) -> Self {
        Self {
            weapon: Some(weapon),
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Quest {
    pub title: &'static str,
    pub genre: Genre,
    /// Who asks for it. Nobody has asked for a quest that begins with a find: here it is whoever
    /// has most to do with it.
    pub giver: PersonId,
    pub find: Option<Find>,
    /// Whether the giver calls out to the hero instead of waiting to be asked.
    pub hails: bool,
    pub requires: &'static [QuestId],
    /// The level a hero needs to be trusted with it.
    pub level: u32,
    pub offer: &'static [Say],
    /// How the hero agrees.
    pub accept: &'static str,
    pub stages: &'static [Stage],
    pub endings: &'static [Ending],
    /// What can be seen from before the quest is accepted until it is done.
    pub scene: &'static [(Clue, Spot)],
    pub company: &'static [Companion],
    pub road: &'static [Encounter],
}

impl Quest {
    /// Where it begins.
    pub fn origin(&self) -> PlaceId {
        match self.find {
            Some(find) => find.place(),
            None => self.giver.info().home,
        }
    }
}

use tales::{
    aldermark, cities, country, finds, frosthold, guilds, islands, late, orcs, saltmere, traitors,
    waylight, wilds, wyrm,
};

catalogue! {
    QuestId: Quest {
        TheNightItFlewOver => wyrm::THE_NIGHT_IT_FLEW_OVER,
        WolvesAtTheGate => wyrm::WOLVES_AT_THE_GATE,
        FrostBlooms => wyrm::FROST_BLOOMS,
        LetterToTheNorth => wyrm::LETTER_TO_THE_NORTH,
        AshhandBounty => wyrm::ASHHAND_BOUNTY,
        WhisperingStones => wyrm::WHISPERING_STONES,
        TrollOfThePass => wyrm::TROLL_OF_THE_PASS,
        CrownOfTheBarrow => wyrm::CROWN_OF_THE_BARROW,
        TheBlackWyrm => wyrm::THE_BLACK_WYRM,
        SilkAndVenom => wyrm::SILK_AND_VENOM,
        WitchOfTheFen => wyrm::WITCH_OF_THE_FEN,
        SongOfTheDrowned => wyrm::SONG_OF_THE_DROWNED,
        TheCinderLord => wyrm::THE_CINDER_LORD,
        TheExilesSignet => wyrm::THE_EXILES_SIGNET,
        ThePilgrimsWay => wyrm::THE_PILGRIMS_WAY,
        BloodOnTheCobbles => aldermark::BLOOD_ON_THE_COBBLES,
        TheQuietPoison => aldermark::THE_QUIET_POISON,
        TheFalseRelic => aldermark::THE_FALSE_RELIC,
        TheMoneylendersLedger => aldermark::THE_MONEYLENDERS_LEDGER,
        TheSleeplessTower => aldermark::THE_SLEEPLESS_TOWER,
        AnHonestBlade => aldermark::AN_HONEST_BLADE,
        PipsTreasure => aldermark::PIPS_TREASURE,
        SpidersInTheWarehouse => aldermark::SPIDERS_IN_THE_WAREHOUSE,
        RosesForTheDead => aldermark::ROSES_FOR_THE_DEAD,
        WantedHighwaymen => aldermark::WANTED_HIGHWAYMEN,
        TheGullsLastVoyage => saltmere::THE_GULLS_LAST_VOYAGE,
        TheSingerAndTheSea => saltmere::THE_SINGER_AND_THE_SEA,
        NightCargo => saltmere::NIGHT_CARGO,
        TheFerrymansToll => saltmere::THE_FERRYMANS_TOLL,
        NetsFullOfTeeth => saltmere::NETS_FULL_OF_TEETH,
        SomethingUnderThePier => saltmere::SOMETHING_UNDER_THE_PIER,
        MedicineForSaltmere => saltmere::MEDICINE_FOR_SALTMERE,
        TheChildInTheSnow => frosthold::THE_CHILD_IN_THE_SNOW,
        TheTraitorOfFrosthold => frosthold::THE_TRAITOR_OF_FROSTHOLD,
        ThawedSecrets => frosthold::THAWED_SECRETS,
        TheWeaversDebt => frosthold::THE_WEAVERS_DEBT,
        TheOathStone => frosthold::THE_OATH_STONE,
        WolvesOfTheNorth => frosthold::WOLVES_OF_THE_NORTH,
        EmbersForTheForge => frosthold::EMBERS_FOR_THE_FORGE,
        TheRestlessDead => frosthold::THE_RESTLESS_DEAD,
        TheWitchOfMillbrook => country::THE_WITCH_OF_MILLBROOK,
        TheHermitsRiddles => country::THE_HERMITS_RIDDLES,
        TheScarecrowsEyes => country::THE_SCARECROWS_EYES,
        TheBitterWell => country::THE_BITTER_WELL,
        WhatTheFireLeft => country::WHAT_THE_FIRE_LEFT,
        JonasAndTheWolf => country::JONAS_AND_THE_WOLF,
        TheSilentMill => country::THE_SILENT_MILL,
        TheMapWithoutANorth => country::THE_MAP_WITHOUT_A_NORTH,
        TheQuarrelOfPinehollow => country::THE_QUARREL_OF_PINEHOLLOW,
        SheepAndTeeth => country::SHEEP_AND_TEETH,
        WhatLivesInTheHay => country::WHAT_LIVES_IN_THE_HAY,
        SeedForSouthmead => country::SEED_FOR_SOUTHMEAD,
        HerbsByMoonlight => country::HERBS_BY_MOONLIGHT,
        TomasLastRound => country::TOMAS_LAST_ROUND,
        TheRootThatSpeaks => wilds::THE_ROOT_THAT_SPEAKS,
        FalseCoins => wilds::FALSE_COINS,
        TheKingsShadow => wilds::THE_KINGS_SHADOW,
        DeadMensNames => wilds::DEAD_MENS_NAMES,
        TheBrickedUpForeman => wilds::THE_BRICKED_UP_FOREMAN,
        ThePrisonerOfRavenKeep => wilds::THE_PRISONER_OF_RAVEN_KEEP,
        TheLightInTheHollowTower => wilds::THE_LIGHT_IN_THE_HOLLOW_TOWER,
        TheHungryCave => wilds::THE_HUNGRY_CAVE,
        ANestInTheGloom => wilds::A_NEST_IN_THE_GLOOM,
        GraveGoods => wilds::GRAVE_GOODS,
        AshesForTheScholar => wilds::ASHES_FOR_THE_SCHOLAR,
        // Aldermark.
        TheHorseCameHomeAlone => cities::aldermark::THE_HORSE_CAME_HOME_ALONE,
        TheKingWithManyFaces => cities::aldermark::THE_KING_WITH_MANY_FACES,
        TheUnreadLetter => cities::aldermark::THE_UNREAD_LETTER,
        TheManWhoHangedTwice => cities::aldermark::THE_MAN_WHO_HANGED_TWICE,
        TheSecondCellarDoor => cities::aldermark::THE_SECOND_CELLAR_DOOR,
        TheWomanInNoRegister => cities::aldermark::THE_WOMAN_IN_NO_REGISTER,
        TheKinderWill => cities::aldermark::THE_KINDER_WILL,
        SwordsAtFirstLight => cities::aldermark::SWORDS_AT_FIRST_LIGHT,
        ADoorstepFromRavenKeep => cities::aldermark::A_DOORSTEP_FROM_RAVEN_KEEP,
        WhatTheGranaryAte => cities::aldermark::WHAT_THE_GRANARY_ATE,
        // Saltmere.
        EyesForTheLady => cities::saltmere::EYES_FOR_THE_LADY,
        TheLanternThatWalked => cities::saltmere::THE_LANTERN_THAT_WALKED,
        WolvesOnTheSaltRoad => cities::saltmere::WOLVES_ON_THE_SALT_ROAD,
        PresumedDrowned => cities::saltmere::PRESUMED_DROWNED,
        TheTenantOfTheBackRoom => cities::saltmere::THE_TENANT_OF_THE_BACK_ROOM,
        TheLowerLamp => cities::saltmere::THE_LOWER_LAMP,
        TheDoorInTheNet => cities::saltmere::THE_DOOR_IN_THE_NET,
        UnderTheYellowFlag => cities::saltmere::UNDER_THE_YELLOW_FLAG,
        NothingToDeclare => cities::saltmere::NOTHING_TO_DECLARE,
        SevenStrokes => cities::saltmere::SEVEN_STROKES,
        // Frosthold.
        TheEmptySledge => cities::frosthold::THE_EMPTY_SLEDGE,
        TheLanternAtTheFork => cities::frosthold::THE_LANTERN_AT_THE_FORK,
        OneGraveTooMany => cities::frosthold::ONE_GRAVE_TOO_MANY,
        AllQuietInTheNorth => cities::frosthold::ALL_QUIET_IN_THE_NORTH,
        TheLampInTheIce => cities::frosthold::THE_LAMP_IN_THE_ICE,
        NobodyFalls => cities::frosthold::NOBODY_FALLS,
        WhatTheHeadsmanKept => cities::frosthold::WHAT_THE_HEADSMAN_KEPT,
        TheThirtiethTime => cities::frosthold::THE_THIRTIETH_TIME,
        TheBestCoat => cities::frosthold::THE_BEST_COAT,
        EyvindsWinnings => cities::frosthold::EYVINDS_WINNINGS,
        // Elarion.
        FourAtThePool => cities::elarion::FOUR_AT_THE_POOL,
        SilkForTheUncounted => cities::elarion::SILK_FOR_THE_UNCOUNTED,
        TheHundredthVerse => cities::elarion::THE_HUNDREDTH_VERSE,
        TheJudgesOwnCase => cities::elarion::THE_JUDGES_OWN_CASE,
        TheTreeThatWouldNotLetGo => cities::elarion::THE_TREE_THAT_WOULD_NOT_LET_GO,
        LateAutumn => cities::elarion::LATE_AUTUMN,
        AnAnswerInDueTime => cities::elarion::AN_ANSWER_IN_DUE_TIME,
        ThePoachersPaint => cities::elarion::THE_POACHERS_PAINT,
        Whitewash => cities::elarion::WHITEWASH,
        PlumButtonAndMagistrate => cities::elarion::PLUM_BUTTON_AND_MAGISTRATE,
        // Greywater.
        TheKnotThatHeld => cities::greywater::THE_KNOT_THAT_HELD,
        ARopeThatBreaks => cities::greywater::A_ROPE_THAT_BREAKS,
        FortyLeeches => cities::greywater::FORTY_LEECHES,
        FalseLights => cities::greywater::FALSE_LIGHTS,
        TheBookOfOtherNames => cities::greywater::THE_BOOK_OF_OTHER_NAMES,
        TheBellBelow => cities::greywater::THE_BELL_BELOW,
        TheLateTobinCrake => cities::greywater::THE_LATE_TOBIN_CRAKE,
        YesterdaysRing => cities::greywater::YESTERDAYS_RING,
        TheManTheTideReturned => cities::greywater::THE_MAN_THE_TIDE_RETURNED,
        WhiteStoneBlackStone => cities::greywater::WHITE_STONE_BLACK_STONE,
        // Qaresh.
        SixNotSeven => cities::qaresh::SIX_NOT_SEVEN,
        TheManWhoMovedTheCairns => cities::qaresh::THE_MAN_WHO_MOVED_THE_CAIRNS,
        AnHourThatRunsLong => cities::qaresh::AN_HOUR_THAT_RUNS_LONG,
        TheGuideWhoStayedHome => cities::qaresh::THE_GUIDE_WHO_STAYED_HOME,
        OneSkinOfWater => cities::qaresh::ONE_SKIN_OF_WATER,
        TheStarThatCameLate => cities::qaresh::THE_STAR_THAT_CAME_LATE,
        NothingGoesIntoTheGround => cities::qaresh::NOTHING_GOES_INTO_THE_GROUND,
        TheCaravanThatCameTwice => cities::qaresh::THE_CARAVAN_THAT_CAME_TWICE,
        ShortByAFinger => cities::qaresh::SHORT_BY_A_FINGER,
        NineTombsTenNames => cities::qaresh::NINE_TOMBS_TEN_NAMES,
        // Ironmoor.
        BearSoup => cities::ironmoor::BEAR_SOUP,
        TheDarkHeKnows => cities::ironmoor::THE_DARK_HE_KNOWS,
        WhatTheSeaSays => cities::ironmoor::WHAT_THE_SEA_SAYS,
        TheNeatDead => cities::ironmoor::THE_NEAT_DEAD,
        BellsInTheSlag => cities::ironmoor::BELLS_IN_THE_SLAG,
        TheStrikeChest => cities::ironmoor::THE_STRIKE_CHEST,
        TheUnsignedSword => cities::ironmoor::THE_UNSIGNED_SWORD,
        TwoYearsOfKnocking => cities::ironmoor::TWO_YEARS_OF_KNOCKING,
        WagesForTheDead => cities::ironmoor::WAGES_FOR_THE_DEAD,
        TheWhiteGrass => cities::ironmoor::THE_WHITE_GRASS,
        // Highspire.
        WhatThePortersCarry => cities::highspire::WHAT_THE_PORTERS_CARRY,
        OneStarShort => cities::highspire::ONE_STAR_SHORT,
        NinetyYearsOverdue => cities::highspire::NINETY_YEARS_OVERDUE,
        NobodyPassesTwice => cities::highspire::NOBODY_PASSES_TWICE,
        TheEchoComesFirst => cities::highspire::THE_ECHO_COMES_FIRST,
        AGrudgeInTwoVolumes => cities::highspire::A_GRUDGE_IN_TWO_VOLUMES,
        FortyYearsInThePost => cities::highspire::FORTY_YEARS_IN_THE_POST,
        SixWolvesTooMany => cities::highspire::SIX_WOLVES_TOO_MANY,
        ATollInGoodVerse => cities::highspire::A_TOLL_IN_GOOD_VERSE,
        SleepForTheExaminers => cities::highspire::SLEEP_FOR_THE_EXAMINERS,
        // End of the cities.
        // Trust and treason.
        SixBadges => traitors::SIX_BADGES,
        TheManWithTheWhiteDog => traitors::THE_MAN_WITH_THE_WHITE_DOG,
        TheSealAndTheCandle => traitors::THE_SEAL_AND_THE_CANDLE,
        TheLastPupil => traitors::THE_LAST_PUPIL,
        TheHandsOfSisterClemence => traitors::THE_HANDS_OF_SISTER_CLEMENCE,
        ABerthOnTheMarigold => traitors::A_BERTH_ON_THE_MARIGOLD,
        AKeyForYasmin => traitors::A_KEY_FOR_YASMIN,
        ThreeKeys => traitors::THREE_KEYS,
        SupperAtTheLastLantern => traitors::SUPPER_AT_THE_LAST_LANTERN,
        OneOfThemIsLying => traitors::ONE_OF_THEM_IS_LYING,
        // For experienced heroes.
        WhatTheWyrmWasFor => late::WHAT_THE_WYRM_WAS_FOR,
        TheDeadGoNorth => late::THE_DEAD_GO_NORTH,
        TheBellUnderTheIce => late::THE_BELL_UNDER_THE_ICE,
        TheNameTheyStruckOut => late::THE_NAME_THEY_STRUCK_OUT,
        ThoseWhoFetchThemHome => late::THOSE_WHO_FETCH_THEM_HOME,
        TheFirstMourner => late::THE_FIRST_MOURNER,
        FortyPalms => late::FORTY_PALMS,
        AHorseForTheKhan => late::A_HORSE_FOR_THE_KHAN,
        TheSeamThatAnswers => late::THE_SEAM_THAT_ANSWERS,
        TheFortWithTheOpenDoor => late::THE_FORT_WITH_THE_OPEN_DOOR,
        AStarInTheWrongPlace => late::A_STAR_IN_THE_WRONG_PLACE,
        TheOneIGotWrong => late::THE_ONE_I_GOT_WRONG,
        // What is found in the far countries.
        DoNotDrinkTheWine => finds::amberwood::DO_NOT_DRINK_THE_WINE,
        AnEyeForTheBear => finds::amberwood::AN_EYE_FOR_THE_BEAR,
        MustBeLaughing => finds::amberwood::MUST_BE_LAUGHING,
        IfFoundReturn => finds::drowned_coast::IF_FOUND_RETURN,
        NineBottles => finds::drowned_coast::NINE_BOTTLES,
        DoNotBeLate => finds::drowned_coast::DO_NOT_BE_LATE,
        AVeryGoodLikeness => finds::drowned_coast::A_VERY_GOOD_LIKENESS,
        BeGentleWithTheGlass => finds::sunscar::BE_GENTLE_WITH_THE_GLASS,
        AFullSkin => finds::sunscar::A_FULL_SKIN,
        TrapsInOrder => finds::sunscar::TRAPS_IN_ORDER,
        NumberFortyOne => finds::sunscar::NUMBER_FORTY_ONE,
        NotOneStone => finds::windplains::NOT_ONE_STONE,
        TheFoodIsGood => finds::windplains::THE_FOOD_IS_GOOD,
        WeWereTen => finds::windplains::WE_WERE_TEN,
        SomebodyHasToCome => finds::windplains::SOMEBODY_HAS_TO_COME,
        OttoWasFirst => finds::shattered_peaks::OTTO_WAS_FIRST,
        Stitches => finds::shattered_peaks::STITCHES,
        IAmNotBrotherEgmont => finds::shattered_peaks::I_AM_NOT_BROTHER_EGMONT,
        DoNotThaw => finds::pale_waste::DO_NOT_THAW,
        TheManInTheSummerShirt => finds::pale_waste::THE_MAN_IN_THE_SUMMER_SHIRT,
        // The islands, and what is under them.
        FortyOneHerons => islands::FORTY_ONE_HERONS,
        SomebodyRowsThemHome => islands::SOMEBODY_ROWS_THEM_HOME,
        WhoPutOutTheLight => islands::WHO_PUT_OUT_THE_LIGHT,
        AnHonestPirate => islands::AN_HONEST_PIRATE,
        WhatTheTideTook => islands::WHAT_THE_TIDE_TOOK,
        CaptainNobody => islands::CAPTAIN_NOBODY,
        TheyAreStillRowing => islands::THEY_ARE_STILL_ROWING,
        TheSeventhRobber => islands::THE_SEVENTH_ROBBER,
        // The waylights.
        TheOfficeOfWays => waylight::THE_OFFICE_OF_WAYS,
        BackForSupper => waylight::BACK_FOR_SUPPER,
        PermitNumberOne => waylight::PERMIT_NUMBER_ONE,
        // The guilds.
        ACandleThatStaysLit => guilds::mages::A_CANDLE_THAT_STAYS_LIT,
        WordsThatBite => guilds::mages::WORDS_THAT_BITE,
        ThePupilWhoWasTooGood => guilds::mages::THE_PUPIL_WHO_WAS_TOO_GOOD,
        TheSeventhChair => guilds::mages::THE_SEVENTH_CHAIR,
        WhatTheFlameWants => guilds::mages::WHAT_THE_FLAME_WANTS,
        SevenPaces => guilds::hunters::SEVEN_PACES,
        SomebodyElsesSnares => guilds::hunters::SOMEBODY_ELSES_SNARES,
        TheBearWithTheBell => guilds::hunters::THE_BEAR_WITH_THE_BELL,
        TheManWhoWentAhead => guilds::hunters::THE_MAN_WHO_WENT_AHEAD,
        TheOldGrey => guilds::hunters::THE_OLD_GREY,
        AnHonestDaysWork => guilds::thieves::AN_HONEST_DAYS_WORK,
        ThePurseOfWidowMies => guilds::thieves::THE_PURSE_OF_WIDOW_MIES,
        AKeyForEveryDoor => guilds::thieves::A_KEY_FOR_EVERY_DOOR,
        SomebodySings => guilds::thieves::SOMEBODY_SINGS,
        TheLastLock => guilds::thieves::THE_LAST_LOCK,
        SignHere => guilds::mercenaries::SIGN_HERE,
        TheWrongSideOfTheBridge => guilds::mercenaries::THE_WRONG_SIDE_OF_THE_BRIDGE,
        BothSidesPaid => guilds::mercenaries::BOTH_SIDES_PAID,
        TheCompanyThatDidNotComeBack => guilds::mercenaries::THE_COMPANY_THAT_DID_NOT_COME_BACK,
        ThePriceOfIronmoor => guilds::mercenaries::THE_PRICE_OF_IRONMOOR,
        WhitePaper => guilds::wayfinders::WHITE_PAPER,
        TheVillageThatWasALie => guilds::wayfinders::THE_VILLAGE_THAT_WAS_A_LIE,
        NineHundredStepsDown => guilds::wayfinders::NINE_HUNDRED_STEPS_DOWN,
        TheRivalMap => guilds::wayfinders::THE_RIVAL_MAP,
        TheEdgeOfThePaper => guilds::wayfinders::THE_EDGE_OF_THE_PAPER,
        // The war with the orcs.
        IronInTheSurf => orcs::IRON_IN_THE_SURF,
        NineteenBoats => orcs::NINETEEN_BOATS,
        TheOrcWhoKnocked => orcs::THE_ORC_WHO_KNOCKED,
        TomasRingsTwice => orcs::TOMAS_RINGS_TWICE,
        TheOtherShore => orcs::THE_OTHER_SHORE,
        NothingThatFloats => orcs::NOTHING_THAT_FLOATS,
        TheHandsInThePits => orcs::THE_HANDS_IN_THE_PITS,
        TheOarbreaker => orcs::THE_OARBREAKER,
        OneAcorn => orcs::ONE_ACORN,
        SignedFarewell => orcs::SIGNED_FAREWELL,
        WhatTheThroatSays => orcs::WHAT_THE_THROAT_SAYS,
    }
}

/// The level from which quests bring their own, stronger foes.
const VETERAN: u32 = 12;

impl QuestId {
    /// How many times stronger than usual the foes are that wait for the hero because of it. The
    /// land decides in the tales for beginners.
    pub fn peril(self) -> f32 {
        match self.info().level {
            level if level < VETERAN => 1.0,
            level => 1.0 + 0.08 * (level - 1) as f32,
        }
    }

    /// Whether the quest is part of the story that runs from the night the orcs came to Hearthvale to
    /// the end of their warlord. The dead belong to it, because he would like them to row for him.
    pub fn is_main_story(self) -> bool {
        fn leads_to(quest: QuestId, goal: QuestId) -> bool {
            quest == goal || goal.info().requires.iter().any(|q| leads_to(quest, *q))
        }
        leads_to(self, Self::TheOarbreaker)
    }

    /// How many times as much those foes endure on top of that. By then, heroes carry weapons that
    /// would fell them at a stroke.
    pub fn vigour(self) -> f32 {
        match self.info().level {
            level if level < VETERAN => 1.0,
            level => 1.0 + 0.09 * (level - 1) as f32,
        }
    }

    /// Everything the hero can be given in the course of it.
    pub fn items(self) -> impl Iterator<Item = ItemId> {
        let info = self.info();
        let tasks = info.stages.iter().flat_map(|stage| stage.tasks);
        let found = info.find.and_then(|find| find.item);
        tasks.filter_map(Task::gives).chain(found)
    }
}

#[cfg(test)]
mod tests;
