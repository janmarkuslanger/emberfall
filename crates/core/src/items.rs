//! What the hero carries for quests. Letters can be read.

mod aldermark;
mod elarion;
mod frosthold;
mod greywater;
mod highspire;
mod ironmoor;
mod qaresh;
mod saltmere;

use crate::catalogue::catalogue;

/// What an item looks like in the bag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Letter,
    Book,
    Map,
    Coin,
    Jewel,
    Bottle,
    Sack,
    Cloth,
    Herb,
    Ore,
    Light,
    Tablet,
    Whistle,
    Ash,
}

impl Icon {
    pub const ALL: [Self; 14] = [
        Self::Letter,
        Self::Book,
        Self::Map,
        Self::Coin,
        Self::Jewel,
        Self::Bottle,
        Self::Sack,
        Self::Cloth,
        Self::Herb,
        Self::Ore,
        Self::Light,
        Self::Tablet,
        Self::Whistle,
        Self::Ash,
    ];
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub name: &'static str,
    pub icon: Icon,
    pub about: &'static str,
    /// What it says, if there is something to read.
    pub text: Option<&'static str>,
}

const fn thing(name: &'static str, icon: Icon, about: &'static str) -> Item {
    Item {
        name,
        icon,
        about,
        text: None,
    }
}

const fn writing(name: &'static str, icon: Icon, about: &'static str, text: &'static str) -> Item {
    Item {
        name,
        icon,
        about,
        text: Some(text),
    }
}

catalogue! {
    ItemId: Item {
        JossLetter => writing("Letter to Joren", Icon::Letter, "Found under a floorboard in the woodcutter's cabin. Folded so often that it is falling apart.",
            "Joren,\n\nyou changed your name, your town and your trade. You did not change your walk. I have been behind you since the thaw. In the market. On the stairs. Outside this window.\n\nYou wear something that is not yours. Put it under the oak where they hang thieves, and ask yourself whether you should not hang there with it.\n\nI can wait. I have been waiting since the bridge.\n\nD."),
        ListOfNames => writing("List of Names", Icon::Letter, "Thirteen names, written in a careful hand over many years.",
            "TANNER'S BRIDGE\n\nAlbrecht - struck out\nBoas - struck out\nCuno - struck out\nDietmar - struck out\nEwald - struck out\nFolkert - struck out\nGero - struck out\nHartwig - struck out\nIvo - struck out\nKonrad - struck out\nLutz - struck out\nJoren - struck out, the ink still fresh\n\nCorvin"),
        GreyPowder => thing("Grey Powder", Icon::Ash, "A little box labelled 'silver polish' in a very tidy hand."),
        LeofricLetter => writing("Leofric's Letter", Icon::Letter, "Sealed, but never sent.",
            "Dear O.,\n\nthe dose is small enough that nobody will call it anything but age. His niece applies it herself, every evening, with such care that I can hardly watch.\n\nI must ask you again for the second half of the sum. I did not study for eleven years to be paid in promises, least of all by the man who owns every promise in this city.\n\nAnd I would like to know when it is enough. You said that he should only sleep.\n\nL."),
        LanternHeart => thing("Lantern Heart", Icon::Light, "The true relic of Aldermark. Warm as a living hand."),
        CorinNotes => writing("Corin's Notes", Icon::Book, "Numbers, page after page. Only the last sheet has words on it.",
            "It began at ten thousand. I thought that it was my own pulse.\n\nIt is not in the tower. It gets louder at the north gate, and louder still on the road. There is a cave up there where the stone weeps.\n\nIt is at four hundred now. Nobody counts down to nothing.\n\nI will only go and look. If Ilvane asks: I have fed the cat."),
        MoonSilver => thing("Moon Silver", Icon::Ore, "It shines even in your bag. Dagmar will know what to do with it."),
        PipsMap => writing("Pip's Map", Icon::Map, "It smells of fish.",
            "A child's drawing of a farm with golden fields. From there, a dotted line runs to the south-east, up to a hill with a hole in it. Roots hang over the hole like hair.\n\nDeep inside the hole is a cross, and next to it, in tiny letters:\n\n'so that I will find it again'"),
        MagpieLetter => writing("Letter to a Magpie", Icon::Letter, "It lay in a box with a wooden horse and a child's shoe.",
            "My little magpie,\n\nthe men your father owed are at the door, and they must not find you with me. The baker's wife will take you in tonight. I have told her nothing.\n\nI am hiding what I still have of you where they will not look, and I will come back for both, for the box and for you.\n\nIf you are reading this on your own, then something has held me up. It was not that I did not want to. Never believe that.\n\nYour mother"),
        GullLog => writing("Log of the Gull", Icon::Book, "The last page has been torn out. The one before is pressed through with writing.",
            "Day 1. Left Saltmere. Clear sky. Twelve chests on board. The boy Nils says they are light. I have told him to shut up.\n\nDay 2. Calm. The men are singing.\n\nDay 3. Calm. Light wind from the west. I have inspected the boats. They look new. They look very new.\n\nPressed through from the missing page: '...at low tide, as agreed. Nobody will be hurt.'"),
        RurikReceipt => writing("Receipt", Icon::Letter, "Found in the house of the merchant Valerian.",
            "Received from V.:\n\n200 in silver\n\nFor the rocks, half now.\nHalf when she is under.\n\nRurik, Captain of the Gull\n\nBelow, in another hand: 'Boats: painted. Saves another 40.'"),
        TamlinLetter => writing("Letter from the Sea", Icon::Letter, "The paper is stiff with salt.",
            "Isolde,\n\nit is quiet here. I am not cold, and nothing hurts. You must not leave the lamp in the window any longer. The oil is dear, and I can find my way without it.\n\nDo you remember the red shoes that you lost on the pier? I laughed, and you did not speak to me for two days. I would give everything for those two days.\n\nSing something else. You always sing the one about the drowned.\n\nT."),
        BrownBottle => thing("Brown Bottles", Icon::Bottle, "Fever medicine in straw. Every bottle carries the seal of the temple."),
        OldCoin => thing("Cold Coin", Icon::Coin, "A coin of the old kingdom. It never gets warm."),
        FeverRecipe => writing("Ysolde's Recipe", Icon::Letter, "Stained with things that are better left alone.",
            "AGAINST THE GREY FEVER\n\nSix frost blooms, petals only\nOne cup of fen water, boiled twice\nHoney, if you have any. If not, apologise to the patient.\n\nStir to the LEFT until it turns blue.\nNot to the right. NOT TO THE RIGHT.\n\nCosts nothing. Should cost nothing.\n\nY."),
        RedMitten => thing("Red Mitten", Icon::Cloth, "Small, knitted with love, and frozen stiff."),
        GunnarLetter => writing("Letter to Gunnar", Icon::Letter, "Found under a mattress, with a bag of gold that was never opened.",
            "Quartermaster,\n\nthe third patrol was where you said it would be. You are a man of your word, and so are we. The boy has eaten.\n\nHere is another button. He asks whether you are angry with him because of the coat.\n\nNext time we want the supply sledges. The gold is for you. We do not want you to think that we are robbers.\n\nRaven Keep knows how to wait."),
        FrozenLetter => writing("The Letter from the Ice", Icon::Letter, "A hundred years old. The ink has crept into the frost.",
            "To the Mother of the temple in Frosthold\n\nThe avalanche was no accident. Thane Ulfar had it set off himself, when the company refused to lay down its arms. He had already promised the pass to the enemy. Sixty of us were below it.\n\nI got out. I do not know why it was me.\n\nI am only going to sit down for a moment, then I will go on.\n\nLeif, son of Arne"),
        GuardWhistle => thing("Guard's Whistle", Icon::Whistle, "Einar did not blow it that day."),
        NoteToHob => writing("Note to Hob", Icon::Letter, "It was pinned to a basket for spiders.",
            "H.,\n\none more week of soot, then a night on the roof with the wig. Make sure that the child sees you. She tells everybody everything.\n\nMeet me at the burnt farm in the east for the rest of the money. Nobody goes there.\n\nAnd do not be rough with her. She used to bake for me.\n\nBurn this."),
        FirstRiddle => writing("The First Riddle", Icon::Letter, "In the wobbly hand of Aldous.",
            "I dance every night and have no feet.\nMy floor is moss, and my lamps are alive.\n\n(A hint, because you look tired: look to the north-east of Pinehollow. And do not eat the lamps.)"),
        SecondRiddle => writing("The Second Riddle", Icon::Letter, "It smells of mushrooms.",
            "I have carried many and bear none of their weight.\nThey came with crimes and left with rope.\n\n(Between the big city and the villages in the west. I find this one a bit gloomy myself.)"),
        ThirdRiddle => writing("The Third Riddle", Icon::Letter, "It hung in the branches at just the height of a neck.",
            "I weep without eyes,\nand whoever comforts me goes deeper.\n\n(North of Aldermark. Take a light with you. And warm socks.)"),
        WeddingRing => thing("Wedding Ring", Icon::Jewel, "'Ingrid and Ingmar' is engraved on the inside."),
        IngridLetter => writing("Ingrid's Letter", Icon::Letter, "Written in the dark, in very large letters.",
            "INGMAR\n\nTHE ROCK WILL NOT MOVE. I HAVE TRIED.\n\nI WAS ON MY WAY BACK. YOU HAVE TO KNOW THAT. I WAS ALREADY LAUGHING ABOUT THE THING WITH THE GOAT.\n\nIT IS NOT BAD HERE. THERE IS WATER. I DRINK IT AND PRETEND IT IS FROM OUR WELL.\n\nPLANT SOMETHING NICE THERE.\n\nINGRID"),
        BrothersLetters => writing("Bundle of Letters", Icon::Letter, "Scorched at the edges. All of them are addressed to Korga Ashhand.",
            "Korga,\n\nthe third winter without you. I have repaired the roof, and it still leaks at the spot that you always complained about.\n\nEirik talks about you as if you were a wolf. I let him talk. One day I shall tell him. He will shout, and then he will fetch the good cider.\n\nCome home. Whatever you have done. I mean it.\n\nYour side of the bed is cold, and the dog does not count."),
        MapWest => thing("Western Map Piece", Icon::Map, "Strange holes have been pricked into it."),
        MapMiddle => thing("Middle Map Piece", Icon::Map, "The mushrooms have nibbled at one corner."),
        MapEast => thing("Eastern Map Piece", Icon::Map, "The mapmaker held on to it until the end."),
        SeedSack => thing("Sack of Seed", Icon::Sack, "For Pell of Southmead Farm. With carrots."),
        Nightbell => thing("Nightbell", Icon::Herb, "It wilts if you talk about it. You are not talking about it."),
        CultBook => writing("Book of the Root", Icon::Book, "The handwriting gets happier and less legible with every page.",
            "First moon. I came because I was hungry. They gave me soup, and a mask.\n\nSecond moon. The Gardener says that the root is listening. I told it about my wife. It remembered her better than I do.\n\nThird moon. I have forgotten what my name was. How easy it is now.\n\nFourth moon. Tonight I may go down. Deeper. They are singing for me. I do not think that there is a fifth moon."),
        FalseCoin => thing("False Coin", Icon::Coin, "Lead with a skin of silver. There is fine ash in the edge."),
        OrderBook => writing("Book of Orders", Icon::Book, "Found in Sable's workshop at the Ember Pit.",
            "A tavern keeper, 40 pieces. Paid in beer.\n\nA gentleman with a mask, 100 pieces. Paid in false coins. Mine, even. I was touched.\n\nThe Council of Aldermark, 30000 pieces. Monthly. Sealed and signed: Odric, Castellan. Delivered with the salt carts.\n\nNote: more silver in the skin for the council. They have a reputation to lose."),
        StoneTablet => writing("Stone Tablet", Icon::Tablet, "Polished by centuries of scales.",
            "HERE LIES THE BEAST THAT BINDS THE CROWN.\n\nTHE KING GAVE AWAY HIS BODY AND KEPT HIS SHADOW. NO BLADE CUTS IT, NO GRAVE HOLDS IT.\n\nWE WOKE THE OLD FIRE AND LAID IT DOWN UPON HIS NAME. AS LONG AS IT SLEEPS HERE, HE CANNOT RISE.\n\nYOU WHO READ THIS: WHERE IS THE BEAST?"),
        DeadLight => thing("Light of the Dead", Icon::Light, "A small flame that is waiting for something."),
        DeepLight => thing("Light of the Deep", Icon::Light, "A splinter of ice that does not melt."),
        NameTags => thing("Name Tags", Icon::Jewel, "Runolf, Signy and Anders."),
        ShiftBook => writing("Shift Book", Icon::Book, "The last page is written in a different hand on every line.",
            "We all have the black cough. All fourteen. We have children up there.\n\nWe have asked the foreman to close the wall. He says no. We have asked again.\n\nHe is crying, but he is laying the bricks straight. He always did.\n\nThank you, Gregor.\nThank you, foreman.\nTell my Berit that the good knife is behind the stove.\nIt is not as dark as one thinks.\nThank you."),
        BeetNote => writing("The Crow's Note", Icon::Letter, "Written in red. Probably beetroot.",
            "HELP!\n\nI am being held captive in the ruins of Raven Keep by at least three extraordinarily stupid men.\n\nThey snore. They cannot cook. One of them is called Detlev.\n\nPlease come soon and bring something to read.\n\nO.\n\nP.S. Give the crow something. She is called Duchess."),
        KeepersJournal => writing("The Keeper's Journal", Icon::Book, "Eighty years of entries, and the last one is from yesterday.",
            "Light lit at dusk. Wind from the west. No ships.\n\nLight lit at dusk. My hands are getting thin. No ships.\n\nLight lit at dusk. I no longer need the stairs. No ships.\n\nYesterday: Light lit at dusk. A ship! It is heading straight for me. They can see me. After all this time, they can see me.\n\nWhy do they not turn?"),
        GraveBrooch => thing("Grave Brooch", Icon::Jewel, "Do not put it on."),
        WarmAsh => thing("Warm Ash", Icon::Ash, "In an iron box. It remembers what was burnt."),
        // Aldermark.
        NoticeOfSuccession => aldermark::NOTICE_OF_SUCCESSION,
        CutPage => aldermark::CUT_PAGE,
        BalduinNote => aldermark::BALDUIN_NOTE,
        LetterToLeander => aldermark::LETTER_TO_LEANDER,
        KonradLetter => aldermark::KONRAD_LETTER,
        GranaryBook => aldermark::GRANARY_BOOK,
        EkkehardLetter => aldermark::EKKEHARD_LETTER,
        ClayFace => aldermark::CLAY_FACE,
        WillOfGantz => aldermark::WILL_OF_GANTZ,
        WillInTheHand => aldermark::WILL_IN_THE_HAND,
        UnreadStatement => aldermark::UNREAD_STATEMENT,
        HangmansReceipt => aldermark::HANGMANS_RECEIPT,
        GraveSlab => aldermark::GRAVE_SLAB,
        // Saltmere.
        ChapelBook => saltmere::CHAPEL_BOOK,
        FeverHouseKey => saltmere::FEVER_HOUSE_KEY,
        GrainContract => saltmere::GRAIN_CONTRACT,
        BasketNote => saltmere::BASKET_NOTE,
        DornsOrder => saltmere::DORNS_ORDER,
        StoneRubbing => saltmere::STONE_RUBBING,
        SaltBill => saltmere::SALT_BILL,
        PilotsCard => saltmere::PILOTS_CARD,
        TwelveTokens => saltmere::TWELVE_TOKENS,
        WicksWill => saltmere::WICKS_WILL,
        TavernDeed => saltmere::TAVERN_DEED,
        TobaccoLetter => saltmere::TOBACCO_LETTER,
        GreenGlass => saltmere::GREEN_GLASS,
        GullsEye => saltmere::GULLS_EYE,
        // Frosthold.
        SkuliTally => frosthold::SKULI_TALLY,
        HroarPaper => frosthold::HROAR_PAPER,
        BoneComb => frosthold::BONE_COMB,
        BirchFlute => frosthold::BIRCH_FLUTE,
        FoldedPaper => frosthold::FOLDED_PAPER,
        DicePurse => frosthold::DICE_PURSE,
        WoodenNine => frosthold::WOODEN_NINE,
        KolbeinLetter => frosthold::KOLBEIN_LETTER,
        OutpostReports => frosthold::OUTPOST_REPORTS,
        AslakBook => frosthold::ASLAK_BOOK,
        ShipLog => frosthold::SHIP_LOG,
        HakonLetter => frosthold::HAKON_LETTER,
        // Elarion.
        NaerisLetter => elarion::NAERIS_LETTER,
        CrossingSong => elarion::CROSSING_SONG,
        CradleSong => elarion::CRADLE_SONG,
        UnsignedLetter => elarion::UNSIGNED_LETTER,
        VigilOrder => elarion::VIGIL_ORDER,
        SilverString => elarion::SILVER_STRING,
        FaelinDiary => elarion::FAELIN_DIARY,
        ResidencePermit => elarion::RESIDENCE_PERMIT,
        WendelLetters => elarion::WENDEL_LETTERS,
        PoachersAccounts => elarion::POACHERS_ACCOUNTS,
        // Greywater.
        MendedTrap => greywater::MENDED_TRAP,
        WetSilk => greywater::WET_SILK,
        JarOfLeeches => greywater::JAR_OF_LEECHES,
        HungryLeech => greywater::HUNGRY_LEECH,
        WreckersTally => greywater::WRECKERS_TALLY,
        AbbeyHours => greywater::ABBEY_HOURS,
        CadorDrafts => greywater::CADOR_DRAFTS,
        BookOfOtherNames => greywater::BOOK_OF_OTHER_NAMES,
        CrakeLetter => greywater::CRAKE_LETTER,
        PromiseStone => greywater::PROMISE_STONE,
        LovedayLetter => greywater::LOVEDAY_LETTER,
        BranokLetter => greywater::BRANOK_LETTER,
        HymnTwist => greywater::HYMN_TWIST,
        HangingOrder => greywater::HANGING_ORDER,
        // Qaresh.
        SingingSand => qaresh::SINGING_SAND,
        GiantSand => qaresh::GIANT_SAND,
        CairnBook => qaresh::CAIRN_BOOK,
        WaysOfLaleh => qaresh::WAYS_OF_LALEH,
        DebtSkin => qaresh::DEBT_SKIN,
        NadiraLetter => qaresh::NADIRA_LETTER,
        WashersBook => qaresh::WASHERS_BOOK,
        CaravanDaybook => qaresh::CARAVAN_DAYBOOK,
        ReadersBook => qaresh::READERS_BOOK,
        LastReader => qaresh::LAST_READER,
        NinthTablet => qaresh::NINTH_TABLET,
        SamraStone => qaresh::SAMRA_STONE,
        // Ironmoor.
        LampTally => ironmoor::LAMP_TALLY,
        ShiftSlate => ironmoor::SHIFT_SLATE,
        WageBook => ironmoor::WAGE_BOOK,
        QuillSlip => ironmoor::QUILL_SLIP,
        WidowsList => ironmoor::WIDOWS_LIST,
        FortContract => ironmoor::FORT_CONTRACT,
        ChainBill => ironmoor::CHAIN_BILL,
        PayDayPlan => ironmoor::PAY_DAY_PLAN,
        PikeOrder => ironmoor::PIKE_ORDER,
        BellBridle => ironmoor::BELL_BRIDLE,
        WhelkShell => ironmoor::WHELK_SHELL,
        // Highspire.
        PorterWaybill => highspire::PORTER_WAYBILL,
        PlumWine => highspire::PLUM_WINE,
        OrderForTheBoard => highspire::ORDER_FOR_THE_BOARD,
        MelchiorNightBook => highspire::MELCHIOR_NIGHT_BOOK,
        AdelhardDraft => highspire::ADELHARD_DRAFT,
        OverdueBook => highspire::OVERDUE_BOOK,
        RollOfNinetyOne => highspire::ROLL_OF_NINETY_ONE,
        IgnaceOldPaper => highspire::IGNACE_OLD_PAPER,
        ListeningNotes => highspire::LISTENING_NOTES,
        InsultsOfBertram => highspire::INSULTS_OF_BERTRAM,
        InsultsOfOdalys => highspire::INSULTS_OF_ODALYS,
        OdalysLastLetter => highspire::ODALYS_LAST_LETTER,
        GerwinLedger => highspire::GERWIN_LEDGER,
        LateAdmission => highspire::LATE_ADMISSION,
        // End of the cities.
    }
}
