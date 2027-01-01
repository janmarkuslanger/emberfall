//! Things found in the quests of Highspire.

use super::{Icon, Item, thing, writing};

pub const PORTER_WAYBILL: Item = writing(
    "Waybill from the Porters' Store",
    Icon::Letter,
    "It hung on a nail between two hundred others.",
    "WAYBILL 4411\n\nGoods: one crate, lenses. Faculty of Stars.\nHandling: gently.\nPath: by the Frozen Falls.\nState of the path: OPEN.\nTo arrive: before Thursday.\nPay: double.\nCarriers: one.\n\nAllotted at the gate by: J.\n\nAdded in red ink: 'Not arrived. Loss to be charged.'",
);
pub const PLUM_WINE: Item = thing(
    "Bottle of Plum Wine",
    Icon::Bottle,
    "One of twelve. Not even cracked. The crate says that they are lenses.",
);
pub const ORDER_FOR_THE_BOARD: Item = writing(
    "Order from the Bursary",
    Icon::Letter,
    "Small, neat and initialled. Pennick kept it under his mattress.",
    "P.,\n\nthe red board at the falls is to come down until Thursday. The feast cannot be moved. The snow can, it seems, and has not done so all week.\n\nEnter the crate as lenses. The Faculty of Stars never checks, and the Faculty of Law always does.\n\nHang the board up again afterwards. We are not monsters.\n\nC.",
);
pub const MELCHIOR_NIGHT_BOOK: Item = writing(
    "Melchior's Night Book",
    Icon::Book,
    "The entries are written in the dark and lean to one side.",
    "Night 1. The Widow's Candle, left hand of the Ploughman. Faint, steady.\n\nNight 40. Brighter. I have wiped the lens. I have wiped my eyes.\n\nNight 41. Reported it to the Dean. He asked how I was sleeping.\n\nNight 43. Dismissed, for reasons of health. I feel very well.\n\nNight 90. I can see it without the glass.\n\nNight 112. It throws a shadow. I held up my hand, and there were two hands on the snow.\n\nIt was seen before. Somebody at the Old Observatory scratched it into the wall. I have no right to enter there any more. I go on Tuesdays.",
);
pub const ADELHARD_DRAFT: Item = writing(
    "Draft of a Letter to the Rector",
    Icon::Letter,
    "Crossed out, begun again and never sent.",
    "Madam Rector,\n\nI have taken a star from the chart. I had a speck ground into the great lens, to cover it. The smith believes that it is for taking aim. The copyists have sworn. They will swear to anything that is short.\n\nYou know what happened the last time it came. Eighty-one of them walked out onto the ice with their arms open. My grandmother ran after them as far as the last lamp, in her slippers.\n\nI would rather be a liar than count to eighty-one.\n\nDo not answer this. I shall not send it.\n\nA.",
);
pub const OVERDUE_BOOK: Item = writing(
    "On Falling Lights",
    Icon::Book,
    "Lent ninety years ago with forty pages. It now has sixty-one.",
    "Page 41. They have struck me from the rolls, and my tower with me. I still have this book. It is due on the first of the month.\n\nPage 44. The last house on the road has a lantern. The woman who kept it is gone. There is a child here. She does not speak.\n\nPage 52. I have been out to them. It took all summer. I have begun to build.\n\nPage 58. The university says that the light drove them mad. A mad person does not pack a measuring chain. Ask who opened the gate that night. Ask who stood there and counted them out.\n\nPage 61. My hands are finished. The child is seventy and talks without stopping. She has promised to take the book back. I have never in my life returned a book late.\n\nIthriel, Fourteenth Tower",
);
pub const ROLL_OF_NINETY_ONE: Item = writing(
    "Roll of Those Sent Out",
    Icon::Tablet,
    "Scratched into slate, so that no damp could get at it.",
    "SENT OUT BY ORDER OF THE RECTOR\nTO MEASURE THE LIGHT FROM THE OPEN ICE\nIN THE ELEVENTH MONTH, IN AUTUMN COATS\n\nEighty-one students. Their names are on the stones.\n\nNine porters: Hakke, Old Berin, Young Berin, Tuva, Sten, Ymke, Lame Ott, Tuva's brother, and one whom nobody could tell me the name of. I asked everybody.\n\nOne cook: Dalla. Her daughter lives.\n\nThey were not mad. They were obedient.\n\nI said before the whole hall that it would kill them. I was struck from the rolls the same evening, for shouting.",
);
pub const IGNACE_OLD_PAPER: Item = writing(
    "Ignace's Examination Paper",
    Icon::Letter,
    "Thirty years old, with a gold star in the corner.",
    "QUESTION: WHAT STANDS THERE?\n\nFirst station, the terraces. Fourteen of them, well kept. A young woman at the wall, laughing.\n\nSecond station, the falls. Frozen through. Nothing moves.\n\nThird station, the observatory. Empty. Nobody comes here any more.\n\n\nIn another hand: 'Clear, brief, without doubt. Passed. The candidate will go far.'",
);
pub const LISTENING_NOTES: Item = writing(
    "Notes on the Echo",
    Icon::Book,
    "Kept by two assistants of the Faculty of Sound. Very tidy.",
    "Day 1. We enter and prepare to call. Before we have opened our mouths, the echo says: 'Hello? Is somebody there?' Extraordinary.\n\nDay 2. The echo says: 'I am down here.' We had been about to say something similar.\n\nDay 3. 'Please.' We did not answer, so as not to spoil the result.\n\nDay 5. The echo is growing weaker. We suspect the weather.\n\nDay 6. It sang a little. A song about goats.\n\nDay 7. Nothing so far. We shall go home and write it up.",
);
pub const INSULTS_OF_BERTRAM: Item = writing(
    "A Grudge, Volume One",
    Icon::Book,
    "Notices that Master Bertram of Stone nailed to the door of the Great Hall two hundred years ago.",
    "Four times I have explained granite to Magistra Odalys of Numbers. She asked me for the root of it.\n\nA mind like hers is rare. One hopes that it stays rare.\n\nLet her keep my ladder. She needs it, to look down on people.\n\nLast night her lamp burned until three. One wonders what there was to count.\n\nSo I shall not greet her at the midwinter feast. Let everybody take note of it.\n\nBertram",
);
pub const INSULTS_OF_ODALYS: Item = writing(
    "A Grudge, Volume Two",
    Icon::Book,
    "The answers of Magistra Odalys of Numbers, in a much better hand.",
    "No answer is due to a man who talks to rocks. Here it is.\n\nOn the matter of the ladder: it is crooked, like its owner, and it stays with me.\n\nOnce he sang beneath the wrong window. The Dean of Law has not recovered.\n\nNobody shall claim that I look up when he crosses the square. I have counted. It was only nine times.\n\nOdalys",
);
pub const ODALYS_LAST_LETTER: Item = writing(
    "Letter from under the Falls",
    Icon::Letter,
    "It lay in a tin box, on the topmost rung of a very short piece of ladder.",
    "Bertram,\n\nit has gone too far. Today one of my students threw a stone at one of yours. He was defending my honour. I did not know where to look.\n\nWe should have told them. You always said: in spring. It was such a good joke, and it kept the deans from asking who we ate supper with.\n\nYou died on Tuesday. I was not asked to the burial. I am your enemy, you see. I heard the bell and went on teaching fractions.\n\nI am leaving the ladder here. I never needed it. I only wanted you to have to come and ask for it.\n\nOdalys",
);
pub const GERWIN_LEDGER: Item = writing(
    "Ledger of the Toll Takers",
    Icon::Book,
    "Two columns. The left one is much shorter.",
    "TAKEN\nA merchant of salt, 12\nA canon of the temple, 30. He wept.\nTwo deans, 9 together. They argued over who should pay.\n\nGIVEN\nFees for the baker's girl, Faculty of Law, 20\nFees for the two from Cloudrest, 40\nFees for the porter's son, Numbers, 20. He thinks that it is a prize.\nBoots, 3\n\nI was sent down in my last year for eleven silver. I know to the coin what a person is worth up there.\n\nGerwin, once of the Faculty of Law",
);
pub const LATE_ADMISSION: Item = writing(
    "Letter of Admission",
    Icon::Letter,
    "It spent forty years behind a cabinet. The seal is whole.",
    "To W. Larkstone, at Last Lantern\n\nThe Registry of Highspire has the honour to inform you that you have passed the entrance examination, with distinction, as the first of your year.\n\nA place is being kept for you in the Faculty of Numbers, together with a bed, a gown and candles.\n\nKindly reply before the first snow. If we do not hear from you, we shall assume that you have found something better.",
);
