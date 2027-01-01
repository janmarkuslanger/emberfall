//! Things found in the quests of Aldermark.

use super::{Icon, Item, thing, writing};

pub const NOTICE_OF_SUCCESSION: Item = writing(
    "Notice of Succession",
    Icon::Letter,
    "Pushed under a door and trodden on by everybody who came to change the lock.",
    "To Theda Lorch, spinster, clerk.\n\nYour father Matz Lorch has died in the quarries, in the debt of his creditors. The sum, with interest, is 4112 in silver.\n\nBy the Law of Succession, the debt passes to those children who are entered in the registers of this city. As you have no means, you will take his place in the quarry for a term of nineteen years, beginning on Tuesday.\n\nBring sturdy shoes.\n\nSievert, Notary",
);

pub const CUT_PAGE: Item = thing(
    "Cut Page",
    Icon::Letter,
    "Births of one winter. The edge was cut with a ruler, by somebody who had never cut a page before.",
);

pub const BALDUIN_NOTE: Item = writing(
    "Note in a Tin Box",
    Icon::Letter,
    "Written in the most careful hand in Aldermark.",
    "To whoever finds the page:\n\nDo not burn it. I was going to. I have kept the archive for forty-one years and have never destroyed an entry, not even the wrong ones, and my hand would not do it.\n\nI taught her how to hold a pen. I cannot tell her what I have done. They would ask her, and she would answer them truthfully. She is a good clerk. I made her one, and now I could hit myself for it.\n\nLet her hate me for nineteen years. That is better than the quarry.\n\nB.",
);

pub const LETTER_TO_LEANDER: Item = writing(
    "Letter to Leander",
    Icon::Letter,
    "The writer pressed hard, like somebody who learned it late.",
    "To Leander of Thann\n\nYour father did not fall on the battlefield. You have been praying to an empty grave.\n\nIf you have any of his blood in you, then ask me about it. Not at table. In the open, under oath and with swords, as the old law allows. Then I shall have to answer.\n\nRuprecht of Falkenau",
);

pub const KONRAD_LETTER: Item = writing(
    "Konrad's Last Letter",
    Icon::Letter,
    "It was buried in a flask, under a cloak that did not belong to the dead man.",
    "Ruprecht,\n\nyou have to do it, and you have to do it where the others can see it. If I get away with it, they will all go, and then the line breaks. I would have done the same to you. I would have been sick afterwards, too.\n\nI only sat down in the wood. I heard the horns, and my legs sat down.\n\nTell Leander something else. Anything. You were always a bad liar, so practise. And see that he never gets my sword. Give him the chess board.\n\nIt is getting light. Do not be late.\n\nKonrad",
);

pub const GRANARY_BOOK: Item = writing(
    "Granary Book",
    Icon::Book,
    "Every line is ruled. The last ones are ruled twice.",
    "TITHE OF THE HARVEST\n\nGoldenfield: 210 sacks\nOakhill: 190 sacks\nSaltmeadow: 160 sacks\nHighcroft: 140 sacks\nTogether 700. Received in full. E.\n\nThe 9th: three carts out at night, for airing.\nThe 10th: three carts out at night, for airing.\nThe 11th: four carts out at night, for airing.\n\nThe 12th: counted. 389 sacks.\n\nBelow, in fresher ink: 'Mice.'\nBelow that, crossed out: 'Three hundred sacks of mice.'",
);

pub const EKKEHARD_LETTER: Item = writing(
    "Letter to the Camp",
    Icon::Letter,
    "It was used to light a pipe, but not for long enough.",
    "To the man who does the counting in your camp\n\nYou have had your 300 sacks and I have had your silver. All of it has gone to the watch. They had not been paid since spring, and some of them had begun to ask what a gate is worth. I wrote to the council four times. They answered once, to praise my handwriting.\n\nNow my bones tell me that the winter will be hard. Let me buy back forty sacks. I offer twice the price. I shall find it somewhere.\n\nI have told them that it was mice. Please.\n\nE.",
);

pub const CLAY_FACE: Item = thing(
    "Clay Face",
    Icon::Tablet,
    "An old woman. Everything is finished except for the mouth.",
);

pub const WILL_OF_GANTZ: Item = writing(
    "Will of Master Gantz",
    Icon::Letter,
    "A copy, with a stamp for every word.",
    "MY LAST WILL\n\nI, Gantz, glover, leave:\n\nto Berthild, who has kept my house for thirty-one years, the house, the shop and the money;\n\nto my daughter Irmgard nothing, at her own wish;\n\nto my nephew Detmar a glove, the left one.\n\nI have not been a warm man. I would have liked to be one. I did not know how one begins.\n\nGantz\n\nWitness: Wunibald, journeyman",
);

pub const WILL_IN_THE_HAND: Item = writing(
    "Will from the Wooden Hand",
    Icon::Letter,
    "Short, and in a hand that shakes.",
    "All to my daughter Irmgard.\n\nOn condition that Berthild is put out on the day of my burial. She is not to be told why. She knows why.\n\nIf Irmgard keeps her under a roof of mine, all goes to Detmar.\n\nThe girl is not to be told whose child she is. I have paid the woman thirty-one years of wages to say nothing. It would only make the girl soft.\n\nGantz\n\nWitness: Vunibald",
);

pub const UNREAD_STATEMENT: Item = writing(
    "Unread Statement",
    Icon::Letter,
    "Thirty years old. The seal was broken last week.",
    "To the court at Aldermark\n\nI cannot come myself, the brook is over the bridge. Lorenz, who works at Highcroft, cannot have burnt the barn there. He was with me in Millbrook that night. He mended the oven door, and then he did not go home.\n\nMy husband does not know it. I ask the court to read this quietly.\n\nPlease answer soon. People say it will be on Friday. If I have to come and say it out loud, I will come.\n\nGerda of Millbrook\n\nAt the edge, in another hand: 'Received Thursday. To be filed.'",
);

pub const HANGMANS_RECEIPT: Item = writing(
    "The Hangman's Receipt",
    Icon::Letter,
    "Written on the back of a bill for rope.",
    "Received from R. Kessler, for one rope, old, kept in the wet: 11 in silver. Another 11 if it breaks. If it holds, we are quits.\n\nOn the other side is a list:\n\nThe forger: 20. Broke.\nThe man with the two wives: 15. Held. I am sorry.\nThe widow's son: 4, it was all she had. Broke.\nThe boy with the bread: nothing. I cut it half through myself.\n\nNineteen years. I still do not sleep, but I sleep better.",
);

pub const GRAVE_SLAB: Item = thing(
    "Grave Slab",
    Icon::Tablet,
    "'Roderic, who held the gate'. The side with the name was facing down.",
);
