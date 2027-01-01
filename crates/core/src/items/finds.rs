//! Things found in the far countries, and what began with them.

use super::{Icon, Item, thing, writing};

// The Amberwood.

pub const WINE_LETTER: Item = writing(
    "Letter to the Bride",
    Icon::Letter,
    "To be delivered before the evening.",
    "Do not drink the wine.\n\nYou will ask why. You asked last time, too. Then you laughed, and then you drank.\n\nGo to the Amber Barrow, in the south-west. In front of the slab on the right, one hand deep, there is a tin box. Nobody put it there but you.\n\nDo not show him this letter. He will be very nice about it.",
);
pub const LIRIELS_NOTES: Item = writing(
    "Notes from the Tin Box",
    Icon::Book,
    "All of it is in Liriel's hand.",
    "I have compared the writing with my shopping list. It is mine.\n\nFirst wedding: I do not remember it. I have found the ribbon.\n\nSecond wedding: in the twelfth autumn I told him that I am leaving. He was very calm and poured me a glass. Then there is a gap. And after the gap, there is a charming stranger by the well, who knows all of my favourite songs.\n\nHe is wonderful in the first years. He has had practice.\n\nThe wine comes from Ottoline in Hollowmere. I have paid her to warn me if he buys another bottle.\n\nIf you are reading this: hello. You like pears. He will tell you that you do not.",
);
pub const SECOND_CUP: Item = thing(
    "Small Bottle of Honey Wine",
    Icon::Bottle,
    "It smells of honey, and then of nothing at all. What was it that you wanted to do with it?",
);
pub const GLASS_EYE: Item = writing(
    "Glass Eye",
    Icon::Jewel,
    "It can be unscrewed. A strip of paper is rolled up in it.",
    "HALF OF IT IS YOURS, DIETMAR. I KEEP MY WORD.\n\nWhere the water has two moons, under the stone that looks like a sheep.\n\n(It does not look very much like a sheep.)",
);
pub const HALF_COIN: Item = writing(
    "Half a Coin",
    Icon::Coin,
    "Cut through with a chisel. A strip of paper was wrapped around it.",
    "Not here, of course. Did you think that I would write it down and carry it around in my head?\n\nThe Fallen Sanctum. The saint who has lost her head. Put your arm in up to the shoulder.\n\nBring your half of the coin.\n\nW.",
);
pub const COLLECTORS_ORDER: Item = writing(
    "The Collector's Order",
    Icon::Letter,
    "Good paper, a beautiful hand, and a smell of resin.",
    "1 stag, white. (Received with thanks.)\n1 lynx, standing. (The ears were wrong. Half price.)\n1 pair of doves. (Received.)\n\n1 girl, about seven years old. MUST BE LAUGHING.\n\nPayment as always, under the arch of the Fallen Sanctum.\n\nPlease do not damage the face.",
);
pub const COLLECTORS_CATALOGUE: Item = writing(
    "Catalogue of Feelings",
    Icon::Book,
    "Thirty entries. The thirty-first has only been started.",
    "No. 1: Mayfly. Delight.\n\nNo. 7: Fox, asleep. Peace.\n\nNo. 19: Novice of the temple. Hope. (The mouth is excellent.)\n\nNo. 26: Two lovers. Surprise. I was a breath too early. I shall never forgive myself.\n\nNo. 30: Old woman with bread. Contentment.\n\nNo. 31: Laughter. (Reserved.)\n\nKeep the fire low. It must not boil, it must only breathe.",
);

// The Drowned Coast.

pub const BRASS_TAG: Item = writing(
    "Polished Brass Tag",
    Icon::Tablet,
    "It hung from the neck of a drowned man.",
    "PROPERTY OF\nTRELEAVEN & DAUGHTER, SALVAGE\n\nDIVER No. 12\n\nIf found, please return to the yard at Saltreed Farm.\n\nA reward will be paid. (Not to the diver.)",
);
pub const DIVERS_CONTRACT: Item = writing(
    "Contract of the Divers",
    Icon::Letter,
    "Ten clauses. Nobody reads the last ones.",
    "1. The diver dives.\n\n4. The diver shall be paid when the work is done.\n\n9. The employment does not end with the breath.\n\n10. The work is done when the golden altar of the abbey has been brought ashore.\n\nSigned: Kitto Penrose, diver No. 1, and twenty-two others.\n\n(In the margin, in another hand: There is no golden altar, Father. You have made it up, so that you would not have to pay them.)",
);
pub const DIVERS_ROLL: Item = thing(
    "Roll of the Divers",
    Icon::Letter,
    "Twenty-three names, and three more in red. Better not to read it aloud.",
);
pub const BOTTLE_FOUR: Item = writing(
    "Bottle Number Four",
    Icon::Bottle,
    "A letter from somebody who has eaten his candle.",
    "I am still alive. There is water dripping from the wall, and I have eaten the candle.\n\nThe cave is west of the town. At low tide, you can see the hole. I hear gulls above me, and I have given them names.\n\nPlease hurry. Bring a rope. Come in by the front, it is the only way.\n\nIf it is too late: tell somebody that I was not afraid. It is not true, but tell them.",
);
pub const BOTTLE_TWO: Item = writing(
    "Bottle Number Two",
    Icon::Bottle,
    "An earlier letter. It is not quite as good.",
    "I have fallen into a cave, and my leg is broken. It is a pity about the leg, and it is a pity about me.\n\nBring a rope, and something of value: there is a man at the top who wants to be paid for the ladder.\n\nCome alone. The rock is not very firm.\n\nI once had a dog. He would have come.",
);
pub const BOTTLE_SEVEN: Item = writing(
    "Bottle Number Seven",
    Icon::Bottle,
    "Written in a hurry, and by somebody else.",
    "WHOEVER FINDS THIS: DO NOT COME.\n\nThere is nobody here with a broken leg. There is a man who writes. He sits at a table with a good lamp, and reads it out to the others, and they laugh at the sad parts.\n\nI came with a rope. That was nineteen days ago.\n\nIf you are coming all the same, and I know that you will, then not by the front. There is a sea door at the back.\n\nTressa",
);
pub const THURSDAY_NOTE: Item = writing(
    "Note from the Coat",
    Icon::Letter,
    "It was pinned where he could not miss it.",
    "THURSDAY. At dusk. To the left of the crooked stone.\n\nBring the spade, the bread and the dry dress.\n\nDo not be late, Jory. I mean it. You are always late.\n\nM.",
);
pub const SILK_HANDKERCHIEF: Item = thing(
    "Silk Handkerchief",
    Icon::Cloth,
    "It was wrapped around a bell. A P is embroidered in one corner, and it has been ironed.",
);
pub const PASCOES_PURSE: Item = thing(
    "Pascoe's Purse",
    Icon::Coin,
    "It is as heavy as three dowries.",
);
pub const OWN_WARRANT: Item = writing(
    "Warrant with Your Face",
    Icon::Letter,
    "It really is a very good likeness.",
    "WANTED\nalive, if possible\n\nIs known everywhere as a hero. Asks strangers whether there is anything that needs doing. Opens chests. Is said to be very polite.\n\nFor robbery at the toll of Candlewick, and for a barn in Reedham.\n\nSeven hundred in gold, from the town of Greywater.\n\n(Below, in pencil: Looks harmless. They all say that.)",
);
pub const HERO_NOTEBOOK: Item = writing(
    "How to Be a Hero",
    Icon::Book,
    "A notebook. The author has done a great deal of research.",
    "1. Ask whether anything needs doing. Something always does.\n\n2. Listen to the whole story, even if it is long.\n\n3. Always go into the cave.\n\n4. Look at the floor and say, 'hm'.\n\n5. People will give you things. Say that it was nothing. Take them all the same.\n\n6. You do not have to be brave. You only have to go first.\n\n(Number six has been underlined. After it, somebody has written: Crowe says that I go first because they like me.)",
);

// The Sunscar.

pub const MOTHERS_LETTER: Item = writing(
    "A Mother's Letter",
    Icon::Letter,
    "It smells of cloves.",
    "My dear boys,\n\nOn the fourth day after the new moon, eleven camels will leave with glass for Salim. There are two guards, and one of them drinks.\n\nBe gentle with the glass. People have to live.\n\nAre you eating? Firuz, wear the scarf. Nobody is to be hurt, you know how I feel about that.\n\nYour mother\n\nP.S. You write so seldom, and your writing has become so ugly.",
);
pub const SONS_LETTERS: Item = writing(
    "Letters from Seven Sons",
    Icon::Letter,
    "A tin full of them. The newest are on top.",
    "(The oldest:)\nDear Mother, this is Firuz. Babak says I must write that we are well. We are well. Babak has eaten my dates.\n\n(Three years ago, in seven different hands:)\nThe scarves have come! Bijan looks like a parrot.\n\n(The newest, all in the same hand:)\ndear mother. we are fine. all seven of us are fine. when is the next caravan. are you eating enough. your sons",
);
pub const UNSENT_LETTER: Item = writing(
    "A Letter That Was Never Sent",
    Icon::Letter,
    "He has begun it eleven times.",
    "dear mother\n\ni have to tell you something\n\ndear mother\n\nyou do not know me but\n\ndear mother\n\nthe soup that you wrote about i have made it. it was good. i had never\n\ndear mother\n\nhow does one",
);
pub const TWELFTH_SKIN: Item = writing(
    "Waterskin of the Twelfth",
    Icon::Sack,
    "It is full. A tag has been sewn on to it.",
    "I carry it, and I do not drink.\n\nWhoever arrives with a full skin shall have the well that never runs dry.\n\nI am the twelfth.",
);
pub const TRAP_LIST: Item = writing(
    "Traps, in Order",
    Icon::Letter,
    "It was pinned on with a hatpin.",
    "TRAPS, IN ORDER\n\n1. The floor. Walk on the faces, never on the hands.\n\n2. The cups. Take the clay one.\n\n3. The voice. When it asks you something, lie.\n\n4. The sun. Do not look up.\n\nOne of these is wrong. I thought that you ought to know.\n\nGood luck, Bertil.\nS.",
);
pub const SIDONIES_DIARY: Item = writing(
    "Sidonie's Diary",
    Icon::Book,
    "It stops in the middle of a page.",
    "Day 9. I have been through it, all the way to the last door. I could have taken everything. But it is no fun without him.\n\nDay 10. I have written him a list, and I have changed one thing. He will notice. We have been playing this for forty years, and I always put it in the same place.\n\nDay 11. He has gone in. He waved.\n\nDay 12. He has come out again. He is sitting in front of the temple, and he does not wave.\n\nDay 13. I thought that he would notice",
);
pub const SCORPION_TAG: Item = writing(
    "Tag of Number Forty-One",
    Icon::Letter,
    "A tiny tag on a silk thread.",
    "No. 41\n\nTemper: excellent.\nHas not eaten since: Monday.\n\nFor: the jeweller's wife.\nIn the blue box, under the ring.",
);
pub const STING_LIST: Item = writing(
    "List of the Stung",
    Icon::Letter,
    "Sohrab has written down everything and noticed nothing.",
    "The potter: stung on the 3rd. Antidote paid on the 3rd. Alive.\n\nThe widow by the gate: stung on the 9th. Paid on the 9th, with a field. Alive.\n\nThe cloth merchant: stung on the 12th. Did not pay. Dead.\n\nThe miller: stung on the 20th. Antidote paid on the 19th. Alive.\n\n(Somebody has put a large circle around the 19th. It was you.)",
);
pub const BIRTHDAY_TAG: Item = writing(
    "Tag of Number Forty-Two",
    Icon::Letter,
    "It was lying next to an empty jar.",
    "No. 42\n\nTemper: lively.\nSmall, but it is a small hand.\n\nFor: the granddaughter of the First House, six years old today.\nYellow ribbon.\n\n(Have the bottle ready. He will pay anything.)",
);

// The Windplains.

pub const WAR_LETTER: Item = writing(
    "A Declaration of War",
    Icon::Letter,
    "The seal has been broken, and mended again with warm wax.",
    "To the guild of Ironmoor.\n\nAt the new moon we will come. Not one stone will be left on top of another.\n\nOyun, for the riders of Windhollow\n\n(A cord is wrapped around it. It has a great many knots in it, large and small, and one that looks like a flower.)",
);
pub const PRACTISED_LETTER: Item = writing(
    "Practice Sheets from a Stove",
    Icon::Letter,
    "Only the edges have burnt.",
    "Not one stone\nNot one stone will\nNot one stone will be\nNot one stone will be left\nNot one stone will be left on\n\n(And so on, nineteen times. In the margin: more shaky. She is old.)\n\n4000 arrows, at 2 = 8000\nspears?\nhelmets: ask cousin",
);
pub const NINETEEN_LETTERS: Item = writing(
    "Nineteen Letters Home",
    Icon::Letter,
    "To nineteen mothers, in one hand.",
    "Dear Mother,\n\nI am well. The food is good. It rained, but it is dry now. The boots are holding.\n\nI have a friend here. He is a good fellow, and we share everything.\n\nDo not worry about me.\n\nYour son\n\n(There are nineteen of these. Only the names are different. In one of them it says: 'Kiss the dog for me.' In another: 'Has there been thunder?')",
);
pub const TRUE_LETTERS: Item = writing(
    "The True Letters",
    Icon::Letter,
    "They are shorter than the others.",
    "Dear Gunda,\n\nRupert died three years ago, in the first winter. I was with him.\n\nHe snored so loudly that we put him outside, tent and all, and he laughed about it until he cried. He was afraid of thunder himself. That is why he always asked you about it.\n\nI have written you thirty-six letters that were not true. I did not know how to stop. I am sorry.\n\nHe was the best of us at cards.\n\nEmmo",
);
pub const FIGURE_WITH_APRON: Item = writing(
    "Figure with an Apron",
    Icon::Cloth,
    "Clay, straw and real hair. There is a stain on the apron.",
    "(Something has been scratched into the sole of its foot:)\n\nWILTRUD, MILLER. THE SEVENTH.\n\n(The others had names on their feet, too. The eighth: LEBERECHT. The ninth: HARTMUT.\n\nAnd on the stone, below all nine of them:)\n\nWE WERE TEN",
);
pub const TENTH_FIGURE: Item = thing(
    "The Tenth Figure",
    Icon::Cloth,
    "It is sitting down and holds one of its boots. It has the friendliest face of them all.",
);
pub const DUEL_LETTER: Item = writing(
    "An Appointment at Sunrise",
    Icon::Letter,
    "Carried in a gauntlet.",
    "Sir Gernot,\n\nanother ten years have passed. I will be at the Sky Altar at sunrise, as always.\n\nYou won the first time and I the second, you the third and I the fourth. I have been practising.\n\nYou know what is at stake. Whoever loses gives up the meadows for ten years.\n\nSomebody has to come. If nobody comes, they will settle it as they did before us.\n\nSaran",
);
pub const GERNOTS_NOTES: Item = writing(
    "Gernot's Notes on the Duels",
    Icon::Book,
    "A thin book. One page for every ten years.",
    "First duel. Won. She drops her left shoulder before she strikes. I shall not mention it to her.\n\nSecond duel. Lost. She has cut her hair. I was not paying attention.\n\nThird duel. Won. I believe that she let me.\n\nFourth duel. Lost. Her son had died that spring. I let her. I hope that she has not noticed.\n\nWe have spoken to each other for about an hour, all in all. I would give them the meadows for a second one.\n\nRemember the comb.",
);

// The Shattered Peaks.

pub const TIN_FROM_THE_ICE: Item = writing(
    "Tin from the Ice",
    Icon::Letter,
    "The writing is small and very exact.",
    "14th of August, shortly after noon.\n\nWe have been up there. One can see the sea. Nobody will believe us.\n\nOtto was first. I want that to be written down. I was holding the rope, and he went on ahead, and he cried like a child.\n\nThe weather is changing. If only one of us gets down: be kind to him.\n\nHjalmar",
);
pub const HJALMARS_KNIFE: Item = thing(
    "Hjalmar's Little Knife",
    Icon::Ore,
    "A folding knife. There are fibres of rope between the blade and the handle, and it still smells of cheese.",
);
pub const FACULTY_MINUTES: Item = writing(
    "Minutes of the Faculties",
    Icon::Book,
    "Forty years old, and never opened since.",
    "Item 4. The peak.\n\nThe porter O. states that he himself was first. He further states that he cut the rope.\n\nIt is pointed out that the university has paid for the expedition, and that it cannot have been climbed by luggage.\n\nResolved, with seven votes to six: Hjalmar was first. He fell.\n\nThe porter O. is to be given a chair. Of any faculty.\n\nItem 5. The price of candles.",
);
pub const CAPSULE_NOTE: Item = writing(
    "Note from a Silver Capsule",
    Icon::Letter,
    "It was sewn up in a wolf.",
    "I am alive. I am under the ground, and I do not know where. I can hear my own voice come back.\n\nHe brings me animals, so that my hands do not forget. I am sending this with the fourth one. He is strong, he will get far.\n\nThe man is very polite. Do not believe it.\n\nL.\n\n(Tell Odilo that I still cannot make soup.)",
);
pub const PATIENT_RECORD: Item = writing(
    "Record of the Patients",
    Icon::Book,
    "Eleven patients, all of them wolves.",
    "Wolf 1. Lived for two days. I am sorry.\n\nWolf 3. Nine days. He let me scratch him at the end.\n\nWolf 4. LIVES. Sent off with a letter.\n\nWolf 9. Lives. Hole in the left chamber, as big as a lentil. Seven stitches.\n\nWolf 11. Lives. Nine stitches. No echo.\n\nT. says that it is time. We are moving to Cloudrest, so that she does not have to travel. He says that she likes frogs. I did not ask.",
);
pub const PAINTED_SKULL: Item = writing(
    "Skull with Fresh Paint",
    Icon::Tablet,
    "There are no flowers on it.",
    "I AM NOT BROTHER EGMONT.\n\nASK WHERE HE IS.",
);
pub const BISHOPS_LETTER: Item = writing(
    "Copy of a Bishop's Letter",
    Icon::Letter,
    "From the Registry of Highspire. They make a copy of everything.",
    "The bearer of this is Father Ambros, whom we are sending to the abbey as its new prior.\n\nHe is to check the accounts. We have been told that money for the bell has gone missing.\n\nSo that there can be no mistake: he is uncommonly tall, has red hair, and holds the pen in his left hand.\n\nHe is a just man. We advise you not to offer him any excuses.",
);
pub const EGMONTS_CONFESSION: Item = writing(
    "Paper from the Cellar Steps",
    Icon::Letter,
    "Taken out and put back a great many times.",
    "He fell. I pushed him, and he fell. Both of it is true.\n\nI have put on his hood for tonight, because forty people are on the pass, and somebody has to open the door to them as the prior.\n\n(Below, in the same hand, but older each time:)\n\nIt was forty.\nIt is a hundred and ten now.\nA thousand.\nIt does not get less. I thought that it would get less.",
);

// The Pale Waste.

pub const FREIGHT_PAPER: Item = writing(
    "Freight Paper for a King",
    Icon::Letter,
    "It was nailed to the crate.",
    "From: World's End\nTo: Highspire, Faculty of Stone, the cellar\n\nContents: 1 king\n\nTHIS SIDE UP. DO NOT THAW.\n\nRemarks: Talks in the evening, if the lamp is too close. Do not answer him. He only wants to know where his horse is.",
);
pub const LETTER_FROM_BELOW: Item = writing(
    "Letter to Anybody",
    Icon::Letter,
    "From the pocket of a summer shirt.",
    "If somebody is still alive out there:\n\nThere are a hundred and four of us. We have light and water and strawberries. We have been told that the sky has fallen down, and that nobody is left but us.\n\nI do not believe it any more. A feather came down the shaft.\n\nI am going up to have a look. Milena says that there is nothing. I say that there is at least one city. We have made a bet.\n\nIf I do not come back, then it is further than I thought.\n\nJaromir",
);
pub const BOOK_OF_THE_MOTHERS: Item = writing(
    "Book of the Mothers",
    Icon::Book,
    "One line for every year.",
    "I have not told them. The harvest was good.\n\nI have not told them. Three children, all of them healthy.\n\nI have not told them. Somebody asked. I said, next year.\n\nI have not told them. They have forgotten the word for 'sword'.\n\n(Eleven hands further on:)\n\nI have not told them. The garden is four steps shorter.\n\nFive steps.\n\nI have not told them. A feather. Jaromir has seen it. God help me, I said that it was from a pillow.",
);
