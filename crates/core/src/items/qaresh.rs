//! Things found in the quests of Qaresh.

use super::{Icon, Item, thing, writing};

pub const SINGING_SAND: Item = thing(
    "Singing Sand",
    Icon::Sack,
    "White and very fine. It hums when the bag is shaken.",
);
pub const GIANT_SAND: Item = thing(
    "Sand of the Giant",
    Icon::Sack,
    "Coarse and grey. Some of it was never stone.",
);
pub const CAIRN_BOOK: Item = writing(
    "Zubin's Cairn Book",
    Icon::Book,
    "Every way-stone between Salim and Qaresh, in the hand of a man who measured everything twice.",
    "Stone 14. Moved ninety paces north.\nStone 15. Moved two hundred paces north.\nStone 16. Taken down. True place: in line with the split rock, forty paces from the dead palm.\n\nI write down the true place every time. When the city has paid me what it owes, I shall put them all back. It will take me one winter.\n\nYear three. They have not paid.\n\nYear six. A family followed stone 15. I found them too late. I have moved it back a little.\n\nYear nine. My men do not know that this book exists.",
);
pub const WAYS_OF_LALEH: Item = writing(
    "Laleh's Book of Ways",
    Icon::Book,
    "Four hundred journeys, and not one of them her own.",
    "To the Bones of the Giant. Told by a salt carrier, then by a nun, then by a thief. All three mention the smell. So the smell is true.\n\nTo the Scorpion Nest. Told by a man with one leg. I did not ask for more.\n\nTo the last water in the Singing Caves. Told by Ziyad, camel driver, drunk. After the second chamber go left, and keep to the left. Nobody else has ever told me of it. Asked only once. MUST ASK AGAIN.\n\nIn the margin, much later: Sold to the boy Munir, three silver. Did not ask again.",
);
pub const DEBT_SKIN: Item = thing(
    "A Full Skin",
    Icon::Bottle,
    "One skin of water from the deep pool of Qaresh. Sealed with Nadira's thumb.",
);
pub const NADIRA_LETTER: Item = writing(
    "The Thirtieth Letter",
    Icon::Letter,
    "From Nadira to Yusuf. There are twenty-nine others like it.",
    "Yusuf,\n\nI still owe you one skin of water. With what the law adds every year, it is now more than there is in the pool, and the clerk who works it out for me has asked me to die.\n\nMy knees are bad. The new cook at the inn puts cinnamon in everything. I thought of the night in the lee of the camels, when you said that you were not thirsty. You were a very poor liar for a man of twenty-six.\n\nI shall pay this year.\n\nN.",
);
pub const WASHERS_BOOK: Item = writing(
    "The Washer's Book",
    Icon::Book,
    "Two columns. What was taken from the dead, and what it bought.",
    "Silver comb, one tooth missing. Nine skins. The potter's house, four children.\n\nRing with a green stone. Thirty skins. Everyone in the lane behind the tannery, until the rains.\n\nSword of a captain. Would not sell. Put it back.\n\nEar-rings of the widow Mehri. Twelve skins. To the weaver Anahit, whose husband coughs and cannot work. Told her that the temple had some left over.\n\nOn the first page, very small: They are not cold, and they are not thirsty. I asked every one of them. Not one of them said no.",
);
pub const CARAVAN_DAYBOOK: Item = writing(
    "Caravan Daybook",
    Icon::Book,
    "It lay in the cook's lap, under both his hands.",
    "Storm, second day. Eleven skins split. We have water for half of us.\n\nBashir counted us this morning. He walked along the line twice. Then he took the seventeen who can walk fast. He says that Salim is three days away, and he will send water back from there. I believe him. He was crying.\n\nDay five. He must be there by now.\n\nDay six. He will have sent somebody yesterday.\n\nDay seven. Daoud gave his share to the boy and said that his knee hurt too much to drink.\n\nDay nine. Nobody is coming. Those who can stand will go tonight. Soraya carries the boy. I am staying, somebody has to keep Daoud company.\n\nIdris, cook",
);
pub const READERS_BOOK: Item = writing(
    "Jalil's Readings",
    Icon::Book,
    "The level of the pool, every dawn for twenty-six years.",
    "First year. Thirty-six fingers.\n\nSixth year. Thirty-six fingers. Good rains. It makes no difference.\n\nNinth year. Thirty-five.\n\nFifteenth year. Thirty-four. Terrible rains. It makes no difference.\n\nTwentieth year. Thirty-three. I have told the hall. They asked me whether I drink.\n\nTwenty-fifth year. Thirty-two. I drink.\n\nTwenty-sixth year. Last entry. I have shown this book to Zaynab. She did not say anything for a long time, and then she asked me how one cuts bronze.",
);
pub const LAST_READER: Item = writing(
    "Tablet of the Last Reader",
    Icon::Tablet,
    "From the stair of a dry well in the Temple of the Buried Sun.",
    "FOR A HUNDRED YEARS IT FELL A FINGER IN FIVE SUMMERS, AND I TOLD NOBODY.\n\nTHEN I TOLD EVERYBODY.\n\nEACH MAN SAID: IF IT WILL END, LET ME DRAW MY SHARE BEFORE MY NEIGHBOUR DRAWS HIS. THEY DREW BY DAY AND BY TORCHLIGHT. THEY FILLED TUBS, BOATS AND COFFINS.\n\nWHAT WOULD HAVE LASTED OUR GRANDCHILDREN WAS GONE BY HARVEST.\n\nI DO NOT KNOW WHETHER THE SILENCE WAS THE SIN OR THE SPEAKING.",
);
pub const NINTH_TABLET: Item = writing(
    "Clay from the Ninth Tomb",
    Icon::Tablet,
    "Pressed in haste, and laid under the head of a dead man.",
    "I am the ninth and the youngest, and I am the last who knows.\n\nWe were nine merchants, and we were dying. A woman with goats found us. She led us to the water, and she let us drink before the goats.\n\nWe asked her for the place. She sold it to us for one bucket in ten, for her and hers, for as long as anybody drinks. We cut it in stone, and she kept the stone.\n\nIn the third dry year, my brothers stopped counting her bucket. When she came to ask, they shut the gate. They had just built it.\n\nHer name was Samra. She hid the stone where the rock sings. I never went to look. I am telling you that I never went to look.",
);
pub const SAMRA_STONE: Item = writing(
    "Samra's Stone",
    Icon::Tablet,
    "A flat stone, as wide as two hands. Nine seals and one thumb print.",
    "WE NINE HAVE DRUNK.\n\nTHE WATER UNDER THIS PLACE WAS SHOWN TO US BY SAMRA, WHO HAD IT FROM HER MOTHER.\n\nOF EVERY TEN BUCKETS, ONE IS HERS AND HER CHILDREN'S, WITHOUT ASKING, FOR AS LONG AS ANYBODY DRINKS HERE.\n\nIF WE FORGET IT, MAY IT FORGET US.\n\n(Nine seals. Below them, a thumb.)",
);
