//! Things that change hands in the quests of the guilds.

use super::{Icon, Item, thing, writing};

// The mages.

pub const GUILD_CANDLE: Item = thing(
    "Candle of the Mages",
    Icon::Light,
    "A plain white candle. It is a little lighter than it should be.",
);
pub const VOLUME_NINE: Item = writing(
    "Volume Nine: On Waking",
    Icon::Book,
    "Someone has dried a tear off the margin with great care.",
    "ON WAKING\n\nWhoever reads this aloud wakes what lies nearest. It does not matter whom you mean by it.\n\nThey will get up. They will not know you. That is not their fault.\n\nDo not read this on a battlefield.\n\nIn the margin, in fresh ink: 'Father, third row, by the thorn bush.'",
);
pub const MINUTES_OF_THE_SEVEN: Item = writing(
    "Minutes of the Seven",
    Icon::Letter,
    "The page that is missing from the book of the guild.",
    "Present: all seven.\n\nThe flame is growing weaker. It asks again whether it may go home.\n\nFor keeping it: six.\nAgainst: Hadewin. He says that it is not a lamp, and that one can hear it crying if one puts out the candles first.\n\nResolved: the flame stays. Resolved: there have always been six of us.\n\nThe chair is too heavy to carry out.",
);
pub const HOME_COAL: Item = thing(
    "Coal from the Ember Pit",
    Icon::Ash,
    "It glows when it is carried towards Aldermark.",
);

// The hunters.

pub const WIRE_SNARE: Item = thing(
    "Wire Snare",
    Icon::Ore,
    "Thin, cheap and cruel. Somebody has wrapped the handle in a child's stocking.",
);
pub const BEAR_BELL: Item = thing(
    "The Bear's Bell",
    Icon::Whistle,
    "A goat bell on a collar that has been let out five times. The last hole is new.",
);
pub const KOLGRIMS_TALLY: Item = writing(
    "Kolgrim's Tally",
    Icon::Tablet,
    "Scratched into slate, one line for each winter.",
    "Arni. Up again on the first night. Laid down.\n\nArni and Sif. Laid down. Sif asked about her dogs.\n\nArni, Sif and old Brand. Laid down.\n\nThey do not remember that I was here last year. I do.\n\nNobody at home needs to know that their dead get up in there. I go ahead. I am fast.\n\nI am not as fast as I was.",
);

// The ropemakers.

pub const SILVER_SPOON: Item = thing(
    "Silver Spoon",
    Icon::Jewel,
    "From the high table of Saltmere. It is engraved: 'Do not take'.",
);
pub const MIES_PURSE: Item = thing(
    "Purse of the Widow Mies",
    Icon::Sack,
    "Three coins, and a small key that fits nothing she still owns.",
);
pub const MASTER_KEY: Item = thing(
    "The Key for Every Door",
    Icon::Ore,
    "It has no teeth. They come out when it is near a lock. It is better not to put it in a pocket.",
);
pub const WATCH_RECEIPTS: Item = writing(
    "Receipts of the Watch",
    Icon::Letter,
    "The watch of Saltmere pays badly, but it pays in writing.",
    "Received for one song: 40 gold.\n(a small drawing of a gull)\n\nReceived for one song, with the third floorboard from the left: 60 gold.\n(a gull)\n\nReceived in advance for the big one: 100 gold.\n(a gull, in very good spirits)\n\nNote of the captain: pays his own rope-tax out of this. An honest man.",
);
pub const FOUNDERS_NOTE: Item = writing(
    "Note of the Founder",
    Icon::Letter,
    "It was hidden inside the only rope in the house.",
    "To whoever finally picks up the rope:\n\nEleven masters have sat under it. Not one of them has touched it. We are a lazy trade.\n\nThe last lock is in the Hollow Tower, north of the city. There is no door. That is the lock.\n\nI have stolen something from every house in Saltmere, and I have never been able to spend it. See what you can do.",
);

// The mercenaries.

pub const MERCENARY_CONTRACT: Item = writing(
    "Contract of a Recruit",
    Icon::Letter,
    "Two lines are written in a very small hand.",
    "1. The recruit fights whoever is named, until told to stop.\n\n2. Three meals a day. Soup counts.\n\n3. Boots remain the property of the guild.\n\n(very small:)\n\n7. In the event of his death, the recruit pays for his own funeral, in advance.\n\n8. Whoever has read clause 7 and complains about it is paid double. We can teach anybody to fight.",
);
pub const PAINTED_STONES: Item = thing(
    "Very Old Porcelain",
    Icon::Sack,
    "Stones from the river. Somebody has taken the trouble to wrap each of them in straw.",
);
pub const ORDER_OF_THE_THIRD: Item = writing(
    "Order for the Third Company",
    Icon::Letter,
    "Thirty-one years old. The copy was never filed.",
    "To Captain Odila, Third Company.\n\nYou will hold the mound in the north-east until you are relieved.\n\nPassword: Plum.\n\nWe shall send somebody by Thursday.\n\n(Below, in another hand: 'Who is doing this? I am not. Is it you?')",
);
pub const RELIEF_ORDER: Item = thing(
    "Order of Relief",
    Icon::Letter,
    "Signed, sealed and thirty-one years late. Ilse has added the back pay and had to use a second sheet.",
);
pub const GATE_PLAN: Item = writing(
    "Plan for One Night",
    Icon::Map,
    "The south gate of Ironmoor, drawn by somebody with a ruler.",
    "First hour: the guild opens the gate. Nobody else has to be told.\n\nSecond hour: the granary. Burn nothing, we want to eat too.\n\nThird hour: the guild leaves by the same gate and is paid outside.\n\nFourth hour: the guild is not paid. See to it that there is enough room in the ditch.",
);

// The wayfinders.

pub const OLD_MAP_SHEET: Item = writing(
    "Sheet Nineteen of the Great Map",
    Icon::Map,
    "The far west, drawn eighty years ago.",
    "Here is sand.\nHere is sand.\nHere the giant lies.\nHere is sand.\n\nCARAVAN'S END. Two houses, a well, good people.\n\nOn the back, very small:\n'There is nothing there. I made it up. If you ever see it on another man's map, he has stolen mine. R. the Elder.'",
);
pub const LINE_OF_THE_COUNTER: Item = writing(
    "Notebook of the Counter",
    Icon::Book,
    "The first two hundred pages are numbers.",
    "Eight hundred and ninety-eight.\n\nEight hundred and ninety-nine.\n\nNine hundred.\n\nI have stopped. The steps have not.\n\nSomebody is walking below me, and whenever I write down a number, they say it a moment before.\n\nI shall call out and ask how far it goes.",
);
pub const RIVAL_MAP: Item = writing(
    "A Cheap Map",
    Icon::Map,
    "Sold at the gate for two silver coins. It is beautifully drawn.",
    "TO SALIM IN HALF THE TIME!\n\nLeave the way-stones at the third well and turn north. Shade! Water! Friendly people!\n\n(There is a small fig tree drawn in the corner. It has nothing to do with the road.)",
);
pub const LAST_CAIRN_NOTE: Item = writing(
    "Note from the Last Cairn",
    Icon::Letter,
    "It was folded into a tin, and the tin into a glove.",
    "Roshan,\n\nthis is as far as it goes. I have looked, and there is more, and it is very beautiful, and nobody is there.\n\nI have built a cairn so that you believe me. If you draw it, they will come. First with a compass, then with a wall, then with a tax.\n\nLeave a white spot for me. You always said that it is bad workmanship. Do it anyway.\n\nMahsa",
);
