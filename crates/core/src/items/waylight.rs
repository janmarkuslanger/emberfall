//! Things that belong to the Office of Ways.

use super::{Icon, Item, thing, writing};

pub const WAY_REGISTER: Item = writing(
    "Register of Ways",
    Icon::Book,
    "Two hundred years of journeys, one line for each. The bow around it was tied by a child.",
    "DEPARTED - ARRIVED\n\nThe baker Ulm, to Saltmere, for eels. Arrived.\nA bride, to Elarion. Arrived.\nThe same bride, back again. Arrived.\nTwo scholars, to Highspire, arguing. Arrived, still arguing.\n\nNote: the warden for Highspire has a fever. Somebody has to take his letters up there. I have never been to Highspire, but it is only one step.\n\nAnsbert, warden, to Highspire. Back for supper.",
);
pub const CHIPPED_BOWL: Item = thing(
    "Chipped Bowl",
    Icon::Jewel,
    "It is brown and holds exactly one helping of lentils. Somebody has washed it very often.",
);
pub const WARDENS_LAMP: Item = thing(
    "Warden's Hand Lamp",
    Icon::Light,
    "The flame always leans a little to one side, towards wherever you have just come from.",
);
pub const WAYLIGHT_PERMIT: Item = writing(
    "Waylight Permit",
    Icon::Letter,
    "It is valid for life. Open the map to travel to a city that you have entered before.",
    "OFFICE OF WAYS, ALDERMARK\n\nPERMIT No. 1\n\nThe bearer may travel by waylight to every city that they have entered before.\n\n1. Nobody travels to a place where they have never been.\n2. Nobody travels from a boat.\n3. Nobody travels with something at their heels.\n4. Be back for supper.\n\nHedwig, Clerk\nAnsbert, Examiner",
);
