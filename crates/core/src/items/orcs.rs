//! Things found in the war with the orcs.

use super::{Icon, Item, thing, writing};

pub const WYRM_COLLAR: Item = thing(
    "Collar of the Wyrm",
    Icon::Ore,
    "As wide as a cartwheel. Nine small hammers are stamped into every link.",
);
pub const BARK_ORDERS: Item = writing(
    "Strip of Bark",
    Icon::Letter,
    "Large, careful letters. Somebody has learned them late.",
    "To all who sail.\n\nYou will find grass there. It is true, I have seen it. It goes up to the knee, and nobody guards it.\n\nYou will land, and you will break the oars. I know that it hurts. I broke mine first.\n\nYou will not come back, because there is nothing to come back to. The forest is in the ships. The iron is in your hands. What is left here is I, and I am coming last.\n\nWhoever talks of home is to be sent to me. I will show him the stumps.\n\nGhorrak",
);
pub const BARK_TO_THE_CALLER: Item = writing(
    "Bark for the One Who Calls",
    Icon::Letter,
    "The same large letters, but this time he has taken trouble with them.",
    "To the one who calls.\n\nI hear that you have people who do not eat and do not sleep.\n\nI have more than two hundred ships on your shore, and nobody to whom I can give an oar. Whoever gets one rows home. I know that, because I would.\n\nYours have no home. Lend them to me. They shall fetch the rest of us, all forty clans, in one night. Then you can have them back.\n\nFor that you get a place in the first ship. They say that she did not come when you called. It may be that she is on the other side of the water, and that nobody has fetched her.\n\nI had two. It was a long winter.\n\nGhorrak",
);
pub const TREE_TALLY: Item = writing(
    "Tally of the Shipwright",
    Icon::Map,
    "Ships on the left, trees on the right.",
    "Ships: 4. Trees: as many as there are stars.\nShips: 30. Trees: many.\nShips: 112. Trees: 9000.\nShips: 240. Trees: 800.\nShips: 251. Trees: 1.\n\nI have asked what we build the next ones from.\n\nHe said: there will be trees over there.\n\nI have asked what we do when those are gone.\n\nI am not the shipwright any more. This is my last entry. The new one cannot count, he says that it makes things easier.",
);
pub const PIT_KEY: Item = thing(
    "Key to the Pits",
    Icon::Coin,
    "It is small, for three hundred people.",
);
pub const HOMEWARD_HORN: Item = thing(
    "Horn of the Clans",
    Icon::Whistle,
    "Whoever hears it has to go home. So they say. Nobody alive has heard it.",
);
pub const LAST_ACORN: Item = thing(
    "Last Acorn",
    Icon::Herb,
    "It is heavier than it looks. They should be heavy.",
);
pub const FIELD_POST: Item = writing(
    "Field Post of Fort Farewell",
    Icon::Sack,
    "Sixty letters, sorted by street. The top one is not sealed.",
    "Hjordis,\n\nwhatever you do, do not come after me.\n\nIt is not so bad. We have a roof and a cook, and the cook has a cookbook. The flag is as ugly as on the first day. I have got used to it, and to the others. We laugh a lot. You would not believe what about.\n\nThey are not what we were told. Yesterday one of them stood in front of the gate and looked at our apple tree for an hour. Then he went away again. I could have shot him. I do not think I will mention it in the report.\n\nIf this gets to you, then somebody has come through after all. Give them something to eat.\n\nYour brother",
);
pub const ORACLE_SLATE: Item = writing(
    "Slate of the Oracle",
    Icon::Tablet,
    "It lay on the knees of a dead man.",
    "Before me sat my teacher, and before him his. It is only a funnel. We have always given good advice. Drink less. Go and see your mother. Marry the other one.\n\nToday the young one came, the strong one with the sad eyes. His village had starved. He asked: what must I do, so that my people never go hungry again?\n\nI was tired. I said: go where there is grass.\n\nI meant the next valley.",
);
