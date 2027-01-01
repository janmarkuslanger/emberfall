//! Things found in the quests of Elarion.

use super::{Icon, Item, thing, writing};

pub const NAERIS_LETTER: Item = writing(
    "Letter to Ithiel",
    Icon::Letter,
    "It lay in the pocket of a folded cloak for nineteen autumns. The seal was never broken.",
    "Mother,\n\nCelan will give you this, because I am a coward and he owes me a favour.\n\nI am not ill, not lost and not bewitched. His name is Hannes, he grows barley, and in forty years he will be dead. You said that it is like falling in love with a candle. Yes. That is just what it is like.\n\nI shall be two hours from here, at Dewfall Farm. Come whenever you like. Bring Father. Bring a cake, he cannot bake.\n\nIf nobody comes, then I shall know that you have read this.\n\nNaeris",
);

pub const CROSSING_SONG: Item = writing(
    "The Crossing",
    Icon::Book,
    "The last leaves of a songbook. One page was cut out with a very good knife.",
    "98.\nThe snow came down on the last of the road,\nwe had buried the old and carried the young,\nand there were lamps in the amber wood,\nand somebody spoke in another tongue.\n\n99.\nThey opened the door and they gave us the bread,\nthey gave us the beds and lay on the stone,\nand we said: only until it thaws.\nAnd so we came into our own.\n\n100.\n(The page is missing. Some of its ink has come off on the page opposite, in mirror writing: '...the key...', '...barrow...', '...until it thaws.')",
);

pub const CRADLE_SONG: Item = writing(
    "Mabyn's Cradle Song",
    Icon::Letter,
    "Written down on the back of a seed list, in large and careful letters.",
    "HUSH, UNTIL IT THAWS\n(as my gran had it from her gran)\n\nHush, they were cold and we let them in,\nhush, they were many and we were few.\nThey asked for the winter, they asked for the wood,\nthey asked for the key, and we gave it too.\n\nHush, it is snowing outside of the door,\nhush, it was ours, with the lamp and the bed.\nThey said they would open as soon as it thaws.\nIt thawed, little one. And nobody said.",
);

pub const UNSIGNED_LETTER: Item = writing(
    "Unsigned Letter",
    Icon::Letter,
    "It lay on the judge's chair one morning. The writing leans to the wrong side.",
    "To the Judge\n\nA lamp that falls over burns the floor first. In the Sanctum, the floor is whole.\n\nA door that is shut can be opened. Ask why eleven people did not open it.\n\nThat morning, you had a paper in your hand. You put it in your sleeve. I was standing behind you. I have been standing behind you ever since.\n\nSomebody who listens",
);

pub const VIGIL_ORDER: Item = writing(
    "Order for the Vigil",
    Icon::Letter,
    "Worn soft along the folds. It has been taken out and put back many times.",
    "To the keeper of the lamps\n\nOn the night of the vigil, the door is to be barred from the outside. At the last one, two novices were found in the kitchen, eating cheese. The dignity of the house has suffered enough.\n\nYou will open at sunrise and not before, whatever you may hear.\n\nVaelis, Mother of the temple\n\n\nUnderneath, in another hand, in the ink of many different years:\n\nTomorrow.\nTomorrow.\nAfter the harvest.\nTomorrow.",
);

pub const SILVER_STRING: Item = thing(
    "Silver String",
    Icon::Cloth,
    "Thin, strong and cut off cleanly. It still has the shape of a knot.",
);

pub const FAELIN_DIARY: Item = writing(
    "Faelin's Diary",
    Icon::Book,
    "A tidy hand that is always in a little hurry.",
    "Spring. A grey hair. I have pulled it out.\n\nSpring. Three.\n\nSummer. Ilvar and I learned to walk in the same year. This week, he was allowed up on the wall alone for the first time. I have a bad back.\n\nSummer. I asked Mother whether I am dying. She said: 'Not today.' Then she salted the soup twice.\n\nAutumn. In Whisperroot Cave there is amber that still drips. There are flies in it that are a thousand years old, and not one of them is grey. Far down, they say, is a hollow as long as a man.\n\nI will only lie down in it and see.",
);

pub const RESIDENCE_PERMIT: Item = writing(
    "Permit of Residence",
    Icon::Letter,
    "Nine seals and a ribbon. Do not fold.",
    "THE COUNCIL OF ELARION\n\nregarding the request of the human WENDEL MARSH, stonemason, to live within the walls.\n\nReason given: 'My wife lives there.'\n\nFirst session: adjourned.\nSecond session: query whether 'wife' is meant in the legal sense.\nThird session: adjourned because of rain.\nFourth to sixty-seventh session: adjourned.\nSixty-eighth session: GRANTED, without objection.\n\nThe applicant is asked to present himself within seven days.",
);

pub const WENDEL_LETTERS: Item = writing(
    "Wendel's Letters",
    Icon::Letter,
    "A tin box full of them. None was ever sent. All of them begin with 'Sylvaine'.",
    "First spring. They say that it will take a little while. I have taken a room in the meantime.\n\nNinth spring. They asked whether I mean 'wife' in the legal sense. I said that I mean it every morning.\n\nTwentieth spring. I saw you on the wall. You have not changed. I stood behind a tree, because I have.\n\nThirty-eighth spring. My knees will not do the road any more. If they say yes now, somebody else will have to come and tell you. I hope that they wipe their feet. You will have just swept. I know you.",
);

pub const POACHERS_ACCOUNTS: Item = writing(
    "Poachers' Accounts",
    Icon::Book,
    "There are white thumbprints on every page.",
    "Stag, brown, caught alive: 12 gold\nLime, one barrel: 3 gold\nBrushes: 1 gold\nHay: 4 gold\n\nBrought to the meadow by night: 1 stag, white.\nReceived from M.: 60 gold\n\nNote: tell M. that it does not hold in the rain.\n\nNote: Osk was kicked again. M. pays nothing extra for that.",
);
