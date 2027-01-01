//! Things found in the quests of Ironmoor.

use super::{Icon, Item, thing, writing};

pub const LAMP_TALLY: Item = writing(
    "Lamp Tally",
    Icon::Book,
    "Two years of soot on the cover. One line has been read more often than the others.",
    "NUMBER TWO, NIGHT SHIFT\n\nOut: lamps 1 to 11.\nBack: none.\n\nBelow, squeezed in beside the margin:\n\n'Lamp 7 hung on its hook this morning. Cleaned, filled and trimmed. I did not hang it there. Seven was Veit's.\n\nI told the shift master. He said that I had miscounted. I have been counting lamps for thirty-one years.\n\nW.'",
);

pub const SHIFT_SLATE: Item = writing(
    "Slate of the Last Shift",
    Icon::Tablet,
    "It hung on a nail behind the storm door, where nobody could overlook it.",
    "Ten of us. All alive at second bell.\n\nVeit has shut the door. He had to, the gas is right behind us. He has not gone away. We hear him crying on the other side.\n\nWe have knocked for an hour. Jorun says that as long as we knock, the boy will sit there, until it gets him too. So we have agreed to stop.\n\nVeit: go home.\n\nOrtrun: the money is in the blue jug. I was on the left, next to Emil. It is not bad. It is like being tired.\n\nJorun",
);

pub const WAGE_BOOK: Item = writing(
    "Wage Book",
    Icon::Book,
    "The book of the seventh bench. Every man signs for his pay.",
    "BENCH SEVEN, FRIDAY\n\nEmil Brand . . . 6 tokens, received\nJorun Toller . . 6 tokens, received\nKuno Toller . . 6 tokens, received\nOld Mewes . . . 6 tokens, received\n\n... and so on, forty-one lines. Forty-one signatures with the same small hook on the R of 'received'.\n\nIn pencil, in Irmela's hand:\n\n'There is no bench seven. I went and looked. There is a wall.'",
);

pub const QUILL_SLIP: Item = writing(
    "Money Changer's Slip",
    Icon::Letter,
    "Mother Quill writes everything down twice. This is the second time.",
    "Thursdays, at the ford:\n\n246 tokens in, 123 silver out.\nGrey cuffs with ink on them. Always counts it himself. Always says thank you.\n\nAsks for small coins, in forty-one little bags. Brings his own socks.\n\nPut aside for him, as agreed: one in ten.\nHe says it is for his roof. I have seen worse reasons.",
);

pub const WIDOWS_LIST: Item = writing(
    "Widows' List",
    Icon::Letter,
    "It lay in a drawer full of single socks.",
    "Brand: 6. Three children. The youngest needs shoes.\nToller, Ortrun: 6. Will not ask. Leave it at the back door.\nToller, Kuno's mother: 6. Cannot see. Put it in her hand and say that it is the temple.\nMewes: no family. Give his to the Brands.\n\n... thirty-seven more.\n\nTaken from the living: 1 token in 10.\nKept for myself: 1 token in 10.\n\nRoof, 40. Firewood, 12. A goose, 3.\nThe goose was wrong.",
);

pub const FORT_CONTRACT: Item = writing(
    "Contract with the Fort",
    Icon::Letter,
    "It was buried among the offerings, where no rider would ever dig.",
    "To Captain Harm at the Broken Fort\n\nOur man will probably win the race for the White Grass. If he should lose, then the night after belongs to you.\n\nTen men are enough. The riders will be drunk, and they do not keep a watch after a race. It should look like a quarrel among themselves.\n\nHalf now, half when the valley is empty.\n\nE., Landmaster\n\nNobody in the hall knows of this, and it shall stay that way.",
);

pub const CHAIN_BILL: Item = writing(
    "Bill for a Chain",
    Icon::Letter,
    "It was tied to what is left of the cage of Number Four.",
    "To the guild, from Ruland\n\nOne hoist chain, sixty links.\nFIRST IRON, tested.\nTo be paid within ninety days.\n\nBelow, in a clerk's hand: 'Payment put off. Ask again in spring.'\n\nOn the back, in pencil: 'Counted after the fall: 57 links. Three missing, and among them the one that broke. Who takes a broken link?'",
);

pub const PAY_DAY_PLAN: Item = writing(
    "Plan for Pay Day",
    Icon::Map,
    "A sketch of Ironmoor, drawn by somebody who has stood guard on its walls.",
    "FRIDAY\n\nWage cart at the gate at third bell.\nFour men as beggars, two with a hay cart. Block the gate with the cart.\nWhoever reaches for the alarm bell, shoot him.\n\nUnderneath, angrier:\n\n'Radomir drew this for us, and then he ran. Since then, every man we send to look at the gate comes to lie in front of it.\n\nHe had hay on his coat and soup in his belly. He is not sleeping in the grass. He is INSIDE. Look for a barn.'",
);

pub const PIKE_ORDER: Item = writing(
    "Order for Fence Rails",
    Icon::Letter,
    "It was pinned under a lump of iron, face down.",
    "Forty fence rails, ash wood, with iron tips.\n\nShort enough for a staircase. To be ready on Thursday. Will be paid from the strike chest.\n\nR.\n\nBelow, in chalk: 'What sort of fence is that? Wait for the money before starting.'",
);

pub const BELL_BRIDLE: Item = thing(
    "Bridle with Bells",
    Icon::Cloth,
    "Nineteen little silver bells on leather that should have rotted long ago. They do not ring when you walk. Only when you stop.",
);

pub const WHELK_SHELL: Item = thing(
    "Large Sea Shell",
    Icon::Jewel,
    "Hold it to your ear, and something in there breathes.",
);
