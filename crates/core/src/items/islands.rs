//! Things from the islands, and from under them.

use super::{Icon, Item, thing, writing};

// The Drowned Light.

pub const KEEPERS_LOG: Item = writing(
    "Log of the Light",
    Icon::Book,
    "Every evening for nine years, in the same calm hand.",
    "Lit at the fifth hour. Wind from the north-west, getting stronger.\n\nEighth hour. A ship too close to the land. The Constance, I think. I have swung the lamp. She does not turn.\n\nNinth hour. She has struck.\n\nTenth hour. Somebody is knocking. It comes from below, through the floor. Some of them must have been washed into the cave. I called down through the crack, and somebody called back. There are children with them. They say that they cannot see anything.\n\nThere is no other ship out there tonight. Nobody needs the light up here.\n\nI am taking it down.\n\nJory: the boots have to dry by the stove, and not ON the stove.",
);
pub const PERRANS_LETTER: Item = writing(
    "Perran's Letter",
    Icon::Letter,
    "Written by good light.",
    "Jory,\n\nthere are eleven of them, and it is so dark down there. The water has closed the way out. Somebody will have noticed by now that the light is gone, so they will come soon and ask what is wrong with it.\n\nI have told the little ones that the lamp never goes out as long as somebody tells it stories. I thought that one up because I had run out of oil.\n\nIt has been four days now. I have got as far as the one about your boots.\n\nI know that you do not like it when it is dark. But you have got a stove and a mother, and they only have me.\n\nYour Papa",
);
pub const GREAT_LAMP: Item = thing(
    "The Great Lamp",
    Icon::Light,
    "It burns without oil. If you hold it to your ear, you can hear somebody telling a story.",
);
pub const MOLLS_WILL: Item = writing(
    "Will of Honest Moll",
    Icon::Letter,
    "Wrapped in oilcloth. It is hardly damp.",
    "I, Captain Moll Tregarth, called Honest Moll, have robbed eleven ships. I have written down everything. Nothing has been spent, apart from some of it on beans.\n\nIt is to go back. I wanted to do it myself, but my crew is of the opinion that I have gone mad. They have voted, and they have put me ashore here. It was a fair vote. I counted it twice.\n\nAsk Cubert of Greywater. He voted against it. He was the only one who cried.\n\nThe chest is where nobody looks for a treasure: under somebody who looks at nothing but birds.\n\nDo not leave out the spoon.",
);
pub const MOLLS_ACCOUNTS: Item = writing(
    "Accounts of Honest Moll",
    Icon::Book,
    "Eleven ships, and not a single mistake.",
    "THE PATIENT BRIDE: 40 in gold, 1 clock (stopped. Has been stopped before.)\n\nGOOD HOPE: 112 in silver, 1 christening spoon, slightly bent.\n\nTHE SECOND HOPE: 15 in gold. Captain was sick. Left him the medicine, and 2 in gold. So 13.\n\nLADY OF REEDHAM: 1 wedding ring. I should not have taken that.\n\nI should not have taken that.\n\nSHEARWATER: 60 in gold, 1 parrot. Parrot has died. Put in 5 in gold for parrot.\n\n(It goes on like this for six more ships.)\n\nTotal: too much.",
);

// The Shrine of the Tides.

pub const NAVIDS_PEARL: Item = thing(
    "Navid's Pearl",
    Icon::Jewel,
    "Four, five, six. It is so heavy that your bag hangs crooked.",
);
pub const BAHRAMS_NOTE: Item = writing(
    "Bahram's Note to Bahram",
    Icon::Letter,
    "From a bottle on the Glass Reef.",
    "So you have come after all. I knew it. I know you.\n\nThere is nothing here. I wrote 'reef' so that you would look in the wrong place, and get tired, and go home.\n\nYou have a headache because you are beginning to remember. Go and sleep by the altar. It helps. It has helped every time.\n\nDo not go to the cove in the south. The people there know your face. They are friendly to you. That is the worst thing about it.\n\nIf you have sent somebody else to read this: please be kind to him. He really does not know.",
);
pub const CREW_LETTER: Item = writing(
    "Letter to the Captain",
    Icon::Letter,
    "It was pinned to a silk cushion.",
    "Captain,\n\nit has been two years now. You said: 'I will hide it where not even I can find it.' We laughed at that. We do not laugh any more.\n\nEvery week one of us goes up to the village and asks you where it is. Every week you ask him whether you know each other.\n\nWe do not hurt you. You are the only map that we have.\n\nIt was the forty, was it not? You have not been the same since. We did not want to either, but you said it so calmly.\n\nYour hammock is made.\n\nThe Crew",
);
pub const CAPTAINS_PEARL: Item = thing(
    "The Captain's Pearl",
    Icon::Jewel,
    "It is one of a hundred and four. Nobody would want to hold it for long.",
);

// The Barrow of the Sea Kings.

pub const ROWERS_TABLET: Item = writing(
    "Tablet of the Rowers",
    Icon::Tablet,
    "Old runes, and a child could read them. That was probably the idea.",
    "HERE THE TWELVE ATE THEIR LAST BREAD BEFORE THEY WENT DOWN WITH THE KING.\n\nTORKEL. ASMUND. FROSTI. THE OTHER FROSTI. GRIM. HALLE. IVAR. KETIL. ODD. SKULI. TRYGVE. ULF.\n\nTHE KING HAS SAID: ROW UNTIL I GIVE THE WORD.\n\nTHE BREAD WAS GOOD.",
);
pub const HORN_RECEIPT: Item = writing(
    "Receipt for a Horn",
    Icon::Letter,
    "It smells of fish.",
    "SOLD: 1 horn. Old, large, ugly. Makes a horrible noise.\n\nTO: the whaler at Icebreak Landing.\n\nFOR: 6 tins of fish, and he has not seen us.\n\nREMARK: asked him what he wants it for. He says that it is exactly the right size.",
);
pub const KINGS_HORN: Item = thing(
    "Horn of the Sea Kings",
    Icon::Whistle,
    "In two pieces. It smells of lamp oil at one end, and of egg at the other.",
);
pub const GRAVE_GOODS_SACK: Item = thing(
    "Frozen Sack",
    Icon::Sack,
    "A ring, a comb and a sledge. It gets heavier the further you carry it from the graves.",
);
