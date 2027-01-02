//! The first quests: the night the orcs came, the wyrm that flies with them, and other troubles.

use super::prelude::*;

/// Where the wyrm came down, just outside the village.
const SCORCHED_FIELD: Spot = At(Hearthvale, (3, -15));

/// How every story begins. It also teaches the player to walk, talk, examine things and fight;
/// the game shows the keys for each stage.
pub const THE_NIGHT_IT_FLEW_OVER: Quest = Quest {
    title: "The Night It Flew Over",
    genre: Genre::Mystery,
    giver: Maren,
    hails: true,
    requires: &[],
    level: 1,
    offer: &[
        Them(
            "You there, with the earth in your hair! Did you see the dragon? You must have seen it. We have just been attacked, by orcs, a whole boatload of them, and that thing was flying ahead of them.",
        ),
        You(
            "I have seen no dragon. I woke up in a grave by the north road, just now. I do not know why.",
        ),
        Them(
            "In a grave. Then you are the only one who slept tonight. We will have to talk about that, but not while my roof is burning. They have gone, and nobody here dares to look where. Tomas had the watch. Will you ask him what he saw?",
        ),
    ],
    accept: "I will ask him.",
    stages: &[
        stage(
            "Orcs have attacked Hearthvale in the night, and a dragon flew ahead of them. Tomas had the watch. He is standing in the south-east of the village.",
            &[Talk(
                Tomas,
                &[
                    Them(
                        "I rang the bell. I have rung it for fires and for wolves, for forty years. I rang until the rope broke. Orcs! My grandfather told me about them, and I thought that he drank.",
                    ),
                    You("And the dragon?"),
                    Them(
                        "It came first. It set fire to the south field, so that they could see where they were going. Like a lantern. Then somebody blew a horn, and it turned round in the air and flew north, like a dog that is whistled for. Go and look, if you must. But take your weapon. I have counted them on the way in, and there was one less on the way out.",
                    ),
                ],
            )],
        ),
        stage(
            "The dragon set fire to the south field, to light the way for the orcs. Look at the place where the smoke is rising.",
            &[find(
                "Examine the scorched field",
                Clue::Ashes,
                SCORCHED_FIELD,
                "Under the ashes, the earth has melted to glass. In the middle lies a scale, black, as large as your hand. It is still warm, and its edge has been rubbed smooth, as if by iron. Then you notice that the birds have gone quiet. Somebody is breathing behind you.",
                BlackScale,
            )],
        ),
        stage(
            "One of the orcs has stayed behind, for the last of the sheep. Defeat him.",
            &[Fight("Defeat the orc", SCORCHED_FIELD, &[Orc])],
        ),
        stage(
            "The orc is dead, and you have a black scale that will not cool down. Show it to Maren.",
            &[Hand(
                Maren,
                &[
                    You("One of them was still there. And this was lying in the ashes."),
                    Them(
                        "Put it away. No. Show me again. My grandmother had a name for what wears these: Vharnoth. It sleeps under the peak above Frosthold, she said, and it does nobody any harm who lets it sleep. And now it flies with orcs.",
                    ),
                    You("What do they want here?"),
                    Them(
                        "They did not take the silver. They took seed, and ploughs. I do not like that at all. They come from over the sea, and they have come to stay. As long as that beast clears the way for them, we need not even bar the door. So that comes first. Liora in Pinehollow can read the old stones, she may know how one puts it to sleep. I will send her the scale. Tomas is writing to the Thane in Frosthold. And I, I have wolves at my gate, now that the fire has driven them out of the hills.",
                    ),
                ],
                BlackScale,
            )],
        ),
    ],
    endings: &[ending(
        "That evening, every bench in Hearthvale has been turned round. Everybody sits facing east, where the sea is.",
        20,
        60,
    )],
    ..SIMPLE
};

pub const WOLVES_AT_THE_GATE: Quest = Quest {
    title: "Wolves at the Gate",
    genre: Genre::Hunt,
    giver: Maren,
    requires: &[QuestId::TheNightItFlewOver],
    level: 1,
    offer: &[Them(
        "The orcs have gone, and the wolves have come. The fire has driven a whole pack out of the hills. Three sheep gone this week, and last night they came for the dog. The pack dens to the south-east. Thin it out before they come for the children.",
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
    requires: &[QuestId::TheNightItFlewOver],
    level: 1,
    offer: &[Them(
        "I have written down what I saw that night, the orcs and the dragon. Thane Sigrun in Frosthold lives right below its peak, and she must read it. But my knee will not carry me past the tundra. Follow the north road. She pays on delivery.",
    )],
    stages: &[stage(
        "Carry Tomas' letter to Thane Sigrun in Frosthold.",
        &[Talk(
            Sigrun,
            &[
                You("A letter from Tomas in Hearthvale. His knee sends its apologies."),
                Them(
                    "From Tomas? Hm. Orcs. So that is who blows the horn that it comes home to. I would send scouts up to the peak, but a troll is sitting in my pass and eats them. Come back when you have a few scars, courier. I shall need somebody like you.",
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
    requires: &[QuestId::TheNightItFlewOver],
    level: 1,
    offer: &[Them(
        "So you are the one who found the scale. I have put it into an iron box, and now the box is warm. Three standing stones ring this land, and lately they whisper. Stand before each one and listen. Then tell me what you heard.",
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
    requires: &[QuestId::LetterToTheNorth],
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
                        "The pass is open, and my scouts are back from the peak. The snow up there has melted, in the middle of winter, and the rock is breathing. There are boot prints, too, and not ours. Somebody is feeding it. Tell Maren that her grandmother was right. Frosthold remembers its friends.",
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
        "So it is true. Vharnoth lies on the peak above Frosthold and comes when the orcs blow their horn. Last night they burnt two farms, and it flew ahead. You carry the crown, and you have faced worse than most who sing about it. Take it away from them.",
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
                    You(
                        "Vharnoth is dead. I watched the fire go out of those eyes. Maren, it was wearing a collar. An iron one.",
                    ),
                    Them(
                        "A collar. Let me think about that tomorrow. Tonight the sky is quiet, and they will sing of you long after these roofs have fallen. Welcome home, Wyrmbane.",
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
