//! Things found in the quests of Greywater.

use super::{Icon, Item, thing, writing};

pub const MENDED_TRAP: Item = thing(
    "Mended Eel Trap",
    Icon::Sack,
    "Willow and reed. Torn apart once, and put back together with great patience.",
);

pub const WET_SILK: Item = thing(
    "Sack of Grey Silk",
    Icon::Sack,
    "Keep it dry. You have seen what happens when it gets wet.",
);

pub const JAR_OF_LEECHES: Item = thing(
    "Jar of Leeches",
    Icon::Bottle,
    "Forty of them, living. The lid does not close as well as one would like.",
);

pub const HUNGRY_LEECH: Item = thing(
    "Hungry Leech",
    Icon::Bottle,
    "Her name is Agnes. She has not eaten since the new moon.",
);

pub const WRECKERS_TALLY: Item = writing(
    "Wreckers' Tally",
    Icon::Book,
    "Harl's accounts. The sums are all correct.",
    "HERON. 11 hands. Wool, wet.\n\nGOOD INTENT. 6 hands. Candles. Sold them to the temple.\n\nPATIENCE. 19 hands. Tin, lamp oil. One cook missing.\n\nThe horse: one coin a night.\nThe farmer has understood what the horse is for. He asked for two. Paid him two.\n\nM.Y.: her tenth, as always. She weeps, and she takes it.",
);

pub const ABBEY_HOURS: Item = writing(
    "Book of Hours",
    Icon::Book,
    "From the Sunken Abbey. The ink has outlived the brothers by three hundred years.",
    "The new bell hangs. Her sister went to the chapel in the Black Fen. One calls, the other answers, and whoever is lost between them walks home by ear.\n\nBrother Edern rings. He stood too close for too many years and hears nothing now. He says that he still hears her.\n\nThe water is in the cellar.\n\nThe water is on the stairs. We are leaving. Edern stays. There is fog, he says, and the boats are still out. We are to ring the sister when all of them are home, so that he knows that he may stop.\n\nWe were halfway to the hills before one of us remembered. Nobody wanted to go back.",
);

pub const CADOR_DRAFTS: Item = writing(
    "Cador's Drafts",
    Icon::Letter,
    "Letters that were never sent, and one sheet that is not a letter.",
    "To the innkeeper: ten silver a month.\nTo the goldsmith: twelve. She can afford it.\nTo the clerk in the barracks: no. He would recognise the hand. Clerks do.\nTo the harbour mistress: I do not dare.\n\nI did not take it for the silver. I want that written down somewhere.\n\nThree nights now I have looked for my own page. I am thirty-one. Everybody in this town knows what they ran away from, except for me.\n\nFound it. One line. I shall read it again in the cave, where the light is better.",
);

pub const BOOK_OF_OTHER_NAMES: Item = thing(
    "Book of Other Names",
    Icon::Book,
    "Six hundred people, as they were called before. You promised not to read it.",
);

pub const CRAKE_LETTER: Item = writing(
    "Letter in a Sea Chest",
    Icon::Letter,
    "It was buried with a coat, a cutlass and full honours.",
    "Cubert,\n\nif somebody digs this up, tell them that I am sorry about the coat. It has moths.\n\nI have found honest work. You will laugh. They needed a man who can write and who knows the smugglers. Nobody asked how I came to know them.\n\nI write the warrants now. I have written my own. One has to, or somebody more talented will do it. Every year I make the nose a little longer.\n\nThere was a watchman in that customs house. I did not know. I write him down every year as well.\n\nDrink one for me. I shall be sitting two streets away.\n\nT.",
);

pub const PROMISE_STONE: Item = writing(
    "Stone from the Bog",
    Icon::Tablet,
    "It lay by her feet. Generations of thumbs have worn the edges round.",
    "SHE WAS PROMISED AND WOULD NOT.\nSHE GAVE THE MIRE THE RING. THE MIRE KEPT HER TOO.\n\nYOU WHO ARE BOUND AND WILL NOT BE:\nLAY IT IN HER HAND.\n\nSHE HOLDS IT.\nSHE DOES NOT GIVE IT BACK.",
);

pub const LOVEDAY_LETTER: Item = writing(
    "Loveday's Letter",
    Icon::Letter,
    "To the harbour mistress. There is candle wax all over it.",
    "To Senara, at the harbour\n\nI am alive. You will know the hand, I have written letters for half the town, and two for you.\n\nNobody has killed me. I gave the ring to the woman in the peat, as the old stone says that one may. Colan has nothing to do with it. He was kind to me, and that is not a crime yet.\n\nPlease do not tell my father where I am. He is not a bad man. He only counted me in with the boats.\n\nL.\n\nP.S. Tell Colan that she does hold things. I can feel it.",
);

pub const BRANOK_LETTER: Item = writing(
    "Letter from the Ledge",
    Icon::Letter,
    "Two men in one letter: one who spoke, and one who wrote.",
    "Demelza,\n\nI cannot hold the pen, so he writes this. His name is Wella. He is nobody, but he has a good hand.\n\nI was not coming back. You should know that. I have your mother's silver in my bag, and there was a woman in Saltmere.\n\nNow we have sat here for forty days, and I talk of nothing but your kitchen. The blue jug. The third step, the one that creaks. He has heard it so often that he could find the salt in the dark.\n\nI have told him to bring you the silver, and to say that I was on my way home.\n\nHe says that he will not lie to you. We shall see.\n\nBranok",
);

pub const HYMN_TWIST: Item = writing(
    "Twist of Paper",
    Icon::Letter,
    "Five silver pieces were wrapped in it. It still smells of damp.",
    "FOR THE DARK.\n\n(On the back, in old ink, the end of a hymn:)\n\n...and for the ship that does not come,\nand for the door we did not open,\nforgive us what we chose to hear as wind.",
);

pub const HANGING_ORDER: Item = writing(
    "Order from Aldermark",
    Icon::Letter,
    "Parchment in a tube of lead, thirty years old. The seal is that of a castellan long dead.",
    "The harbour of Greywater now being lit and safe to enter, our three ships landed on the ninth night.\n\nFound: forty-one persons living under false names.\n\nNo time was lost in asking what they had fled from.\n\nForty-one ropes. The rope maker has been paid.\n\nThe light was of great help to us.\n\n(Below, in another hand:)\n\nPut it out. Put it out and never light it again. Y.",
);
