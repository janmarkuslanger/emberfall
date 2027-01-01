//! Things found in the quests of Saltmere.

use super::{Icon, Item, thing, writing};

pub const CHAPEL_BOOK: Item = writing(
    "Accounts of the Seamen's Chapel",
    Icon::Book,
    "One year of candles, ropes and coffins, in the hand of a sexton long dead.",
    "3rd of Reaping. Candles, two dozen.\n\n9th. A new rope for the small bell.\n\n11th. From Doctor Pask, for the fever house on the Spit: eleven coffins, plain, paid in advance. I asked him whether all eleven had died. He said: not yet.\n\n13th. Great storm tide. The Spit is gone, and the fever house with it. The doctor says that it stood empty, thank the gods.\n\n14th. Eleven coffins returned to the joiner, unused. Money NOT asked back.",
);

pub const FEVER_HOUSE_KEY: Item = thing(
    "Key with a Brass Four",
    Icon::Jewel,
    "It fitted a door that the sea has given back. Somebody wore it on a cord for a long time.",
);

pub const GRAIN_CONTRACT: Item = writing(
    "A Contract in Two Hands",
    Icon::Letter,
    "It was folded into an empty sack in a warehouse on the south quay.",
    "Between L. Haas, master of the Patience, and the house of Molenaar, dealers in corn.\n\nThe Patience carries nine hundred sacks of wheat. She will lie off the south pier under the yellow flag for forty days. Nobody goes aboard, nobody comes off.\n\nWheat today: 4 silver the sack.\nWheat on the fortieth day, if no other ship comes in: 15, at the least.\n\nThe difference is shared in halves.\n\nIf the city should riot before then: thirds, and the captain leaves first.",
);

pub const BASKET_NOTE: Item = writing(
    "Note from the Basket",
    Icon::Letter,
    "It was pushed under the cloth of the basket, where the captain would not look.",
    "to who ever packs the bred\n\nthere was no fever. we was to play sick and get dubble pay.\n\nnow there is one. old Gillis the cook. he is hot as his stove and dos not know us. it is the real one, I saw it in Greywater.\n\nthe captain says no docter can come up becaus then the docter wuld see the rest of us.\n\nplese. he makes good soup",
);

pub const DORNS_ORDER: Item = writing(
    "Dorn's Order",
    Icon::Letter,
    "Unsigned, but it smells of vinegar.",
    "To the men at the stone.\n\nThe officer Vane has held back fourteen barrels, and on Friday he will open them. He cannot be bought. I have tried it politely.\n\nIf he still sits at his desk on Friday, he goes off the pier at night, with stones in his pockets, like a man who was tired.\n\nShould he lose his post before then, leave him be. When an honest officer dies, people ask questions. When a thief is sent away, nobody even asks where to.\n\nThe barrels wait with you until then.",
);

pub const STONE_RUBBING: Item = thing(
    "Rubbing of the Stone",
    Icon::Tablet,
    "Coal on sailcloth. Hooks and strokes, the same that the stowaway scratched into her wall.",
);

pub const SALT_BILL: Item = writing(
    "Bill for Eight",
    Icon::Letter,
    "Wrapped in oilcloth, in a grotto that fills with water.",
    "Delivered to the salt pans by C., mate of the Heron:\n\nmen: 3\nwomen: 4\nage and teeth as agreed\n\nTo be fetched at the spring tide. Kept in the grotto until then, above the third step. Feed them every other day.\n\nThe eighth, a young woman, went over the side by night and came aboard the Heron again by the anchor chain. She is being held in Saltmere. Nobody can understand her, so nothing needs to be done about it.\n\nSubtract her from the sum.",
);

pub const PILOTS_CARD: Item = writing(
    "The Pilots' Card",
    Icon::Book,
    "It hung beside the door of the old pilots' house. Every pilot of the Sound knew it by heart.",
    "LIGHTS OF SALTMERE\n\nOne light, high: the harbour is open. Come in.\n\nNo light: the harbour is closed. Wait for the day.\n\nTwo lights, side by side: there is a wreck in the channel. Keep north.\n\nTwo lights, one BELOW the other: fever or fire in the harbour. Nobody lands. Turn around, whoever you are, and whoever is waiting for you.",
);

pub const TWELVE_TOKENS: Item = thing(
    "Twelve Ferry Tokens",
    Icon::Coin,
    "On a string. One for every autumn, and every one of them for the way back.",
);

pub const WICKS_WILL: Item = writing(
    "Barnaby Wick's Will",
    Icon::Letter,
    "Written on the back of a tavern bill.",
    "I, Barnabas Wick, being of sound mind and one leg, leave the following:\n\nTo my nephew Lambert my good name. He can use one.\n\nTo Gudula of the Three Herrings I leave my other leg, the wooden one. For nineteen years she has threatened to throw it out of the window, and me after it. She should look inside first.\n\nAs to what I owe her: it lies in the Hollow Tower, where the keepers had their stove. I climbed up there once, when I had had too much to drink, and I have been too sober ever since to fetch it.\n\nNo priest. No flute.",
);

pub const TAVERN_DEED: Item = writing(
    "Deed of the Three Herrings",
    Icon::Letter,
    "Nineteen years old, with the seal of the city. The ink of the last line is younger.",
    "The house called the Three Herrings, in the west of Saltmere, with cellar, yard and debts, pledged by the late husband of Gudula at the gaming table and lost there,\n\nis sold this day to BARNABAS WICK, sailor, for nine hundred in silver, being all that he has.\n\nAdded below:\n\nShe does not know that he lost it. She thinks that the house is hers, and she runs it like that. Let it stay so.\n\nShe wants rent from me. I find that I like to be shouted at by somebody who means well.\n\nB. W.",
);

pub const TOBACCO_LETTER: Item = writing(
    "Letter in a Tobacco Tin",
    Icon::Letter,
    "The tin kept it dry. The man who carried it was less lucky.",
    "Mother,\n\nI have a berth on the Swan! It was another man's, but he wanted one more night ashore, and he has given me his place and even his good coat. It has his name in the collar. I shall unpick it when I have a needle.\n\nTell Hanno at the farm that I will be back for the second hay. Leave the door on the latch, you know that I always come home late.\n\nYou need not wait up.\n\nTiede",
);

pub const GREEN_GLASS: Item = thing(
    "Green Sea Glass",
    Icon::Jewel,
    "A bottle once. The sea needed fifty years to make it kind.",
);

pub const GULLS_EYE: Item = thing(
    "Eye of the Gull",
    Icon::Jewel,
    "A bead of amber glass from the figurehead of a dead ship. It has seen how it ends.",
);
