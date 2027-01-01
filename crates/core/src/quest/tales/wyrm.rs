//! The first quests: the story of the wyrm and the troubles around it.

use super::prelude::*;

pub const WOLVES_AT_THE_GATE: Quest = Quest {
    title: "Wolves at the Gate",
    genre: Genre::Hunt,
    giver: Maren,
    requires: &[],
    level: 1,
    offer: &[Them(
        "Three sheep gone this week, and last night they came for the dog. The pack dens to the south-east. Thin it out before they come for the children.",
    )],
    stages: &[
        stage(
            "Kill 5 wolves. The pack dens south-east of Hearthvale.",
            &[Kill(Wolf, 5)],
        ),
        stage(
            "The work is done. Time to tell Maren about it.",
            &[Talk(
                Maren,
                &[
                    You("The pack is broken. Five wolves will not come back."),
                    Them(
                        "I slept tonight without hearing them. Take this, with the thanks of the village.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(50, 60)],
    ..SIMPLE
};

pub const FROST_BLOOMS: Quest = Quest {
    title: "Frost Blooms",
    genre: Genre::Gathering,
    giver: Ysolde,
    requires: &[],
    level: 1,
    offer: &[Them(
        "The fever needs frost blooms, and my stores are empty. They glow pale blue and grow in the forests and up on the tundra. Nothing so clean grows in this fen. Bring me six.",
    )],
    stages: &[
        stage(
            "Gather 6 frost blooms in the wild, in forests and on the tundra.",
            &[Gather(6)],
        ),
        stage(
            "The work is done. Time to tell Ysolde about it.",
            &[Talk(
                Ysolde,
                &[
                    You("Six frost blooms, as you asked. They have not lost their glow."),
                    Them(
                        "Still cold to the touch. Perfect. Three lives will owe you their spring.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(40, 60)],
    ..SIMPLE
};

pub const LETTER_TO_THE_NORTH: Quest = Quest {
    title: "A Letter to the North",
    genre: Genre::Delivery,
    giver: Tomas,
    requires: &[],
    level: 1,
    offer: &[Them(
        "This letter must reach Thane Sigrun in Frosthold, and my knee will not carry me past the tundra. Follow the north road. She pays on delivery.",
    )],
    stages: &[stage(
        "Carry Tomas' letter to Thane Sigrun in Frosthold.",
        &[Talk(
            Sigrun,
            &[
                You("A letter from Tomas in Hearthvale. His knee sends its apologies."),
                Them(
                    "From Tomas? Hm. So the south has heard the wings as well. You have earned your coin, courier.",
                ),
            ],
        )],
    )],
    endings: &[reward(60, 70)],
    ..SIMPLE
};

pub const ASHHAND_BOUNTY: Quest = Quest {
    title: "The Ashhand Bounty",
    genre: Genre::Bounty,
    giver: Eirik,
    requires: &[],
    level: 1,
    offer: &[Them(
        "Korga Ashhand burned my brother's farm and laughed about it. Their camp lies far to the east, beyond Millbrook. I want to hear that the laughing has stopped.",
    )],
    stages: &[
        stage(
            "Defeat Korga Ashhand in the bandit camp east of Millbrook.",
            &[Defeat(BanditChief)],
        ),
        stage(
            "The work is done. Time to tell Eirik about it.",
            &[Talk(
                Eirik,
                &[
                    You("Korga Ashhand is dead. Nobody is laughing in that camp now."),
                    Them("Then it is done. Steel for steel, take this sword. It was my brother's."),
                ],
            )],
        ),
    ],
    endings: &[reward(100, 140).with(WeaponId::SteelSword)],
    ..SIMPLE
};

pub const WHISPERING_STONES: Quest = Quest {
    title: "Whispering Stones",
    genre: Genre::Exploration,
    giver: Liora,
    requires: &[],
    level: 1,
    offer: &[Them(
        "Three standing stones ring this land, and lately they whisper. Stand before each one and listen. Then tell me what you heard.",
    )],
    stages: &[
        stage(
            "Visit the three standing stones in the south, east and north.",
            &[Visit(SouthStone), Visit(EastStone), Visit(NorthStone)],
        ),
        stage(
            "The work is done. Time to tell Liora about it.",
            &[Talk(
                Liora,
                &[
                    You(
                        "I stood before all three stones. They whisper a name, and it is always the same one.",
                    ),
                    Them(
                        "A name, you say? All three the same? Then the old king stirs beneath his barrow, and worse stirs above it.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(80, 130)],
    ..SIMPLE
};

pub const TROLL_OF_THE_PASS: Quest = Quest {
    title: "The Troll of the Pass",
    genre: Genre::Bounty,
    giver: Sigrun,
    requires: &[],
    level: 4,
    offer: &[Them(
        "Grimjaw holds the eastern pass and eats my patrols. Bring fire if you have it, and courage if you do not.",
    )],
    stages: &[
        stage(
            "Defeat Grimjaw at Troll Pass, east of Frosthold.",
            &[Defeat(FrostTroll)],
        ),
        stage(
            "The work is done. Time to tell Sigrun about it.",
            &[Talk(
                Sigrun,
                &[
                    You("Grimjaw has eaten his last patrol. The pass is yours again."),
                    Them(
                        "The pass is open and my patrols have stopped drawing lots. Frosthold remembers its friends.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(130, 160)],
    ..SIMPLE
};

pub const CROWN_OF_THE_BARROW: Quest = Quest {
    title: "Crown of the Barrow",
    genre: Genre::Treasure,
    giver: Liora,
    requires: &[QuestId::WhisperingStones],
    level: 1,
    offer: &[Them(
        "The Barrow King was buried with the crown that once bound the wyrm. Open the chest behind his throne. He will object.",
    )],
    stages: &[
        stage(
            "Open the chest in the Barrow of Kings, north of Pinehollow.",
            &[Loot(KingsBarrow)],
        ),
        stage(
            "The work is done. Time to tell Liora about it.",
            &[Talk(
                Liora,
                &[
                    You("Here is the crown. Its king did object."),
                    Them(
                        "It hums, do you feel it? With this crown the wyrm can be grounded. Go to Maren. She must know.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(120, 200)],
    ..SIMPLE
};

pub const THE_BLACK_WYRM: Quest = Quest {
    title: "The Black Wyrm",
    genre: Genre::Bounty,
    giver: Maren,
    requires: &[
        QuestId::WolvesAtTheGate,
        QuestId::CrownOfTheBarrow,
        QuestId::TrollOfThePass,
    ],
    level: 8,
    offer: &[Them(
        "So it is true. Vharnoth has woken on the peak above Frosthold. You carry the crown, and you have faced worse than most who sing about it. End this.",
    )],
    stages: &[
        stage(
            "Slay Vharnoth on Wyrm's Peak, north of Frosthold.",
            &[Defeat(Dragon)],
        ),
        stage(
            "The work is done. Time to tell Maren about it.",
            &[Talk(
                Maren,
                &[
                    You("Vharnoth is dead. I watched the fire go out of those eyes."),
                    Them(
                        "The sky is quiet. They will sing of you long after these roofs have fallen. Welcome home, Wyrmbane.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(1000, 1000)],
    ..SIMPLE
};

pub const SILK_AND_VENOM: Quest = Quest {
    title: "Silk and Venom",
    genre: Genre::Hunt,
    giver: Eirik,
    requires: &[],
    level: 1,
    offer: &[Them(
        "My snares come back full of silk. They nest in the hollow at the far edge of the Gloomwood, and they are growing bolder. Burn them, cut them, I do not care.",
    )],
    stages: &[
        stage(
            "Kill 6 gloom spiders. They nest in Spider Hollow, in the far west.",
            &[Kill(Spider, 6)],
        ),
        stage(
            "The work is done. Time to tell Eirik about it.",
            &[Talk(
                Eirik,
                &[
                    You("Six spiders fewer. I will be picking silk out of my hair for a week."),
                    Them("The wood is quiet again. As quiet as it ever gets."),
                ],
            )],
        ),
    ],
    endings: &[reward(80, 110)],
    ..SIMPLE
};

pub const WITCH_OF_THE_FEN: Quest = Quest {
    title: "The Witch of the Fen",
    genre: Genre::Bounty,
    giver: Ysolde,
    requires: &[QuestId::FrostBlooms],
    level: 4,
    offer: &[Them(
        "The fever does not come from the water. It comes from Mother Grell, who stirs the water. Follow the fen to its darkest corner, and do not answer if she calls your name.",
    )],
    stages: &[
        stage(
            "Defeat Mother Grell in Hag Hollow, in the south-western fen.",
            &[Defeat(FenWitch)],
        ),
        stage(
            "The work is done. Time to tell Ysolde about it.",
            &[Talk(
                Ysolde,
                &[
                    You(
                        "Mother Grell stirs nothing anymore. She did call my name. I did not answer.",
                    ),
                    Them(
                        "The wind smells of reeds again, not of rot. You have done more than any medicine of mine.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(130, 170)],
    ..SIMPLE
};

pub const SONG_OF_THE_DROWNED: Quest = Quest {
    title: "Song of the Drowned",
    genre: Genre::Hunt,
    giver: Joran,
    requires: &[],
    level: 1,
    offer: &[Them(
        "My crew went down off the southern fen, and they did not stay down. You will find them around the sunken chapel. Give them the rest I could not.",
    )],
    stages: &[
        stage(
            "Lay 6 drowned ones to rest around the Drowned Chapel in the south-west.",
            &[Kill(Drowned, 6)],
        ),
        stage(
            "The work is done. Time to tell Joran about it.",
            &[Talk(
                Joran,
                &[
                    You("Your crew is at rest. This time they will stay down."),
                    Them(
                        "The singing has stopped. I thought I would be glad. Take the gold, friend, they have no use for it.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(120, 150)],
    ..SIMPLE
};

pub const THE_CINDER_LORD: Quest = Quest {
    title: "The Cinder Lord",
    genre: Genre::Bounty,
    giver: Odric,
    requires: &[QuestId::TheExilesSignet],
    level: 6,
    offer: &[Them(
        "So Varro was right, and I sent him away for it. Azgrim gathers his fiends in the Cinder Maw. If he marches, no wall of mine will hold.",
    )],
    stages: &[
        stage(
            "Defeat Azgrim in the Cinder Maw, in the south-eastern Ashlands.",
            &[Defeat(CinderLord)],
        ),
        stage(
            "The work is done. Time to tell Odric about it.",
            &[Talk(
                Odric,
                &[
                    You("Azgrim is ash among the ashes. No army will march on Aldermark."),
                    Them(
                        "The glow on the horizon is gone. Aldermark will light a lamp for you every night from now on.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(300, 320)],
    ..SIMPLE
};

pub const THE_EXILES_SIGNET: Quest = Quest {
    title: "The Exile's Signet",
    genre: Genre::Delivery,
    giver: Varro,
    requires: &[],
    level: 1,
    offer: &[Them(
        "I warned Aldermark about the fire in the Maw and was banished for it. Take my signet to Castellan Odric. He will know what it means that I am willing to part with it.",
    )],
    stages: &[stage(
        "Bring Varro's signet to Castellan Odric in Aldermark.",
        &[Talk(
            Odric,
            &[
                You("Varro sends you this signet. They said you would know what it means."),
                Them(
                    "Varro's ring. He swore he would only give it up with his life, or with the truth. Gods, what have I done?",
                ),
            ],
        )],
    )],
    endings: &[reward(70, 90)],
    ..SIMPLE
};

pub const THE_PILGRIMS_WAY: Quest = Quest {
    title: "The Pilgrim's Way",
    genre: Genre::Exploration,
    giver: Halvar,
    requires: &[],
    level: 1,
    offer: &[Them(
        "Five shrines stand in the corners of this land, and no road leads to any of them. I am too old to see them again. Go in my stead, and kneel at each one. They give more than they ask.",
    )],
    stages: &[
        stage(
            "Find the five hidden shrines. Praying at their altars makes you stronger for good.",
            &[
                Visit(ShrineOfEndurance),
                Visit(ShrineOfTheMind),
                Visit(ShrineOfMight),
                Visit(ShrineOfHaste),
                Visit(ShrineOfTheSoul),
            ],
        ),
        stage(
            "The work is done. Time to tell Halvar about it.",
            &[Talk(
                Halvar,
                &[
                    You(
                        "I have knelt at all five shrines, Halvar. Every one of them still stands.",
                    ),
                    Them(
                        "All five? Then you have walked further than I ever did. Sit. The crows want to hear all of it.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(200, 400)],
    ..SIMPLE
};
