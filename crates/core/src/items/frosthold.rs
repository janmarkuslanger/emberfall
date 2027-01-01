//! Things found in the quests of Frosthold.

use super::{Icon, Item, thing, writing};

pub const SKULI_TALLY: Item = writing(
    "Skuli's Tally",
    Icon::Book,
    "A driver's log, as every sledge carries one. The first half is honest work.",
    "First big snow: 1 sledge. 2 pairs of boots, 1 fur, tea. Dogs let go.\n\nSecond snow: 1 sledge. 1 pair of boots, too small for any of us.\n\nWe do not touch anybody who is still warm. I want that written down. We only move a lamp.\n\nYou ask how one can do that? We lay at the pass ourselves, three winters ago, with a broken runner. Fourteen sledges drove past us. I counted the lanterns. Not one of them stopped. We were five then.\n\nIt is not murder if nobody stops. That is what I learnt from them.",
);

pub const HROAR_PAPER: Item = writing(
    "Hroar's Confession",
    Icon::Letter,
    "It lay under a loose board. Two people have read it and put it back.",
    "To whichever of my children gets the house.\n\nI won it at dice from Ulf Crowfoot, in the winter of the red moon. The dice were very good to me. I had made them myself.\n\nHe went out into the snow with his wife and one chair. He was dead before the thaw. She lives at Crow's Rest. I have seen her twice at the market, and both times I crossed the street.\n\nI never had the courage to put it right. Whoever lives here now will have to have it instead.\n\nForgive me. I put in a new floor.\n\nHroar",
);

pub const BONE_COMB: Item = thing(
    "Bone Comb",
    Icon::Jewel,
    "From a woman of World's End. Two teeth are missing, and a grey hair is still in it.",
);

pub const BIRCH_FLUTE: Item = thing(
    "Birch Flute",
    Icon::Whistle,
    "It belonged to a player who used to travel with the singer Isolde of Saltmere.",
);

pub const FOLDED_PAPER: Item = thing(
    "Folded Paper",
    Icon::Letter,
    "For Vigdis, his daughter. Hallgrim has never unfolded it, and neither should you.",
);

pub const DICE_PURSE: Item = thing(
    "Eyvind's Purse",
    Icon::Coin,
    "Heavier than it ought to be. Something rattles in it that is not a coin.",
);

pub const WOODEN_NINE: Item = thing(
    "Wooden Tag",
    Icon::Tablet,
    "A bunk number, nine, and a name: Kolbein. It lay in a closed hand.",
);

pub const KOLBEIN_LETTER: Item = writing(
    "Letter from Home",
    Icon::Letter,
    "It was in the left boot, where nobody would look who was not meant to.",
    "Kolbein,\n\nyour mother says that you are to wear the thick ones and not to give them away again.\n\nYour pay has arrived. We have bought a goat with it and named it after you. Do not be angry. It is a good goat.\n\nYou write that you are bad at everything except standing still. You have that from me. It is worth more than people think.\n\nThe gate is broken. I am leaving it for you, so that you have something to grumble about when you come.\n\nFather",
);

pub const OUTPOST_REPORTS: Item = writing(
    "Reports from the North",
    Icon::Letter,
    "Vigdis has tied a red thread around those that matter to her.",
    "All quiet in the north. Two men, one stove. Send oil and flour.\nTore, Aslak\n\nAll quiet in the north. Two men, one stove. Send oil and flour.\nAslak\n(The line is smeared, as if by a sleeve.)\n\nAll quiet in the north. Two men, one stove. Send oil and flour.\nA cough, nothing more.\nAslak\n(Smeared as well.)\n\nAll quiet in the north. Two men, one stove. Send oil and flour.\n(Not smeared. And from here on, the same sheet a hundred and sixty times.)",
);

pub const ASLAK_BOOK: Item = writing(
    "Aslak's Watch Book",
    Icon::Book,
    "Wrapped in oilcloth and laid between two cairns. Almost every line is smeared.",
    "Tore has gone to the White Maw. A bear has been at the nets, and the people here have nothing else. He took my good knife.\n\nFound Tore. Did not find the knife.\n\nI cough. Gudrid brings me soup, although they have none to give away. There are eleven of them.\n\nI have done the sum. When I am dead, nobody will send flour to a post without soldiers. One sledge, eleven people. It would just about work out.\n\nI am teaching Gudrid my handwriting. She smears less than I do.\n\nAll quiet in the north.",
);

pub const SHIP_LOG: Item = writing(
    "Log of the Grain Fleet",
    Icon::Book,
    "The seal of Frosthold is on the cover. Nobody has asked for it in eighty years.",
    "Day 3 in the ice. Four hundred sacks of seed on board, all dry. Three days to the coast, if there were a way.\n\nDay 12. The biscuit is finished. The men asked about the grain. I let them vote. 4 for it, 61 against. It is not ours.\n\nDay 20. Voted again. Nobody for it.\n\nDay 31. The cook has made soup out of belts. He apologised for the salt.\n\nDay 33. I am going to look for a way through the Blue Depths with three men. Bjarni offered me the key to the hold. I did not want to have it on me.\n\nDay 40, in another hand: There are nine of us left. We have put the sacks where it is driest. It is very quiet. Bjarni.",
);

pub const HAKON_LETTER: Item = writing(
    "Hakon's Last Letter",
    Icon::Letter,
    "From inside a captain's coat. The writing gets larger towards the end.",
    "To Frosthold, or to whoever comes.\n\nI must be brief, it is the hands.\n\nThe seed lies in three ships in the ice. It is for sowing. My men know that, and they are better at it than I am. If I had been alone with it, I would not swear to anything.\n\nSo nobody is to be blamed who opens a sack after us. Let him eat, and let him carry the rest home.\n\nTell my son that I was on my way.\n\nHakon",
);
