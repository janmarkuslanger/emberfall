//! The war with the orcs: from the iron on the wyrm's neck to the hall of the warlord overseas.
//! Before its last part, the story goes through "The First Mourner" in `late`.

use super::prelude::*;

// This side of the sea

pub const IRON_IN_THE_SURF: Quest = Quest {
    title: "Iron in the Surf",
    genre: Genre::Mystery,
    giver: Maren,
    requires: &[QuestId::TheBlackWyrm],
    level: 9,
    offer: &[
        Them(
            "A collar. I have been thinking about it all night. Nobody puts a collar on a thing like that to keep it from running away. You do it so that it comes when you call.",
        ),
        You("The orcs called it."),
        Them(
            "And it came, and now it is dead, and they are not. I was so glad about the quiet sky that I forgot to look at the sea. Go back up there and get me that iron. Somebody must be able to read it.",
        ),
    ],
    accept: "I will fetch the collar.",
    stages: &[
        stage(
            "Vharnoth wore an iron collar. Find it among the bones on Wyrm's Peak, north of Frosthold.",
            &[find(
                "Look for the collar",
                Clue::Glint,
                At(WyrmsPeak, (5, 2)),
                "It is as wide as a cartwheel, and it was put on hot. Under the iron, the scales have never grown back. Every link bears the same mark: nine small hammers in a ring.",
                WyrmCollar,
            )],
        ),
        stage(
            "Nine hammers are stamped into the iron. Ruland, the chain maker in Ironmoor, far in the east, knows every mark there is.",
            &[Hand(
                Ruland,
                &[
                    You("Whose mark is this?"),
                    Them(
                        "Nobody's. I mean, nobody's here. Put it on the anvil. Listen to that. That is ship iron. Somebody has pulled the nails out of a great many boats to make this.",
                    ),
                    You("Who takes the nails out of their own boats?"),
                    Them(
                        "Somebody who is not going home. Ask at Eastwatch, where the road ends at the water. They see the sails first. Lately they have not been seeing much else.",
                    ),
                ],
                WyrmCollar,
            )],
        ),
        stage(
            "The collar was made from the nails of ships. Ask at Eastwatch, the harbour east of Ironmoor.",
            &[Talk(
                Aslaug,
                &[
                    Them("If you have come to buy fish, you are four months late."),
                    You("I have come because of the orcs."),
                    Them(
                        "Then you are the first. I write to Ironmoor every week, and they write back that they have taken note. They come with every new moon. Six ships, eight ships. They land, they drag the ships up the beach, and then they break the oars. I thought that I had seen wrong. One does not do that on a raid.",
                    ),
                    You("They are not raiding."),
                    Them("No. They are moving in. And that down there is not driftwood. Get up!"),
                ],
            )],
        ),
        stage(
            "A boat of orcs has landed below Eastwatch. Throw them back.",
            &[Fight(
                "Defeat the landing party",
                At(Eastwatch, (-2, -6)),
                &[Orc, Orc, OrcArcher],
            )],
        ),
        stage(
            "The beach is quiet again. Speak to Aslaug at Eastwatch.",
            &[Talk(
                Aslaug,
                &[
                    You("That was one boat."),
                    Them(
                        "Yes. I have counted nineteen since the spring, and I have to sleep sometimes. They have camps now, from the desert up to the white peaks. Somebody over there is sending them, and he is not running out.",
                    ),
                    You("Do you know who?"),
                    Them(
                        "They shout a name when they come up the beach. Ghorrak. I had hoped that it meant 'sorry'.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "Aslaug has written to Ironmoor again. This time she has put the collar into the parcel. They have not replied, but they have counted their swords.",
        180,
        420,
    )],
    ..SIMPLE
};

pub const NINETEEN_BOATS: Quest = Quest {
    title: "Nineteen Boats",
    genre: Genre::Hunt,
    giver: Aslaug,
    requires: &[QuestId::IronInTheSurf],
    level: 12,
    offer: &[
        Them(
            "Here, look at my map. The crosses are camps. I have used up the red chalk, the rest are in blue.",
        ),
        You("What do you want me to do about them?"),
        Them(
            "As long as they have a fire on this side, the next boat knows where to steer. Put out the fires. Two would do for a start, the Keelhaul Camp and the Splitkeel Camp. And if you find anything written, bring it. I did not think that they wrote. I also did not think that they would come.",
        ),
    ],
    accept: "I will put out their fires.",
    stages: &[
        stage(
            "The fires of the orcs show their ships the way. Put them out: at the Keelhaul Camp, south-east of Ironmoor, and at the Splitkeel Camp, in the north-east of the Windplains.",
            &[
                Fight(
                    "Break the Keelhaul Camp",
                    At(KeelhaulCamp, (0, -5)),
                    &[Orc, Orc, OrcArcher, OrcShaman],
                ),
                Fight(
                    "Break the Splitkeel Camp",
                    At(SplitkeelCamp, (0, -5)),
                    &[Orc, OrcBerserker, OrcArcher, OrcArcher],
                ),
                find(
                    "Search the largest hut",
                    Clue::Papers,
                    At(SplitkeelCamp, (1, 3)),
                    "Under a stone lies a strip of bark with writing on it. The letters are large and careful, like those of somebody who has learned them late.",
                    BarkOrders,
                ),
            ],
        ),
        stage(
            "Two fires are out. Read the strip of bark, and take it to Aslaug at Eastwatch.",
            &[Hand(
                Aslaug,
                &[
                    You("They write."),
                    Them(
                        "'You will not come back, because there is nothing to come back to.' Well. That is almost what my mother said when I moved here.",
                    ),
                    You("It is not the letter of somebody who wants gold."),
                    Them(
                        "No. Gold would be easier. One can run out of gold. Listen, something odd has happened while you were away. One of them has come to the door and knocked.",
                    ),
                ],
                BarkOrders,
            )],
        ),
    ],
    endings: &[ending(
        "Two columns of smoke less stand over the eastern coast. The next ships come in the dark and take a day to find each other.",
        300,
        700,
    )],
    road: &[meet(
        0,
        Attack(
            "A horn, and then another one, closer. They have been looking for you.",
            &[Orc, Orc, OrcArcher],
        ),
    )],
    ..SIMPLE
};

pub const THE_ORC_WHO_KNOCKED: Quest = Quest {
    title: "The Orc Who Knocked",
    genre: Genre::Intrigue,
    giver: Aslaug,
    requires: &[QuestId::NineteenBoats],
    level: 14,
    offer: &[
        Them(
            "She is sitting by the nets. She had an axe, and she gave it to me with the handle first. My men want to hang her. I have told them that we have no tree.",
        ),
        You("What does she want?"),
        Them(
            "Soup, first of all. And then somebody who has been to the camps and can tell whether she is lying. I cannot. I have never heard one of them speak without an axe in the sentence.",
        ),
    ],
    accept: "I will hear her.",
    stages: &[
        stage(
            "An orc has come to Eastwatch of her own accord. Speak to Ushka. She is sitting by the nets.",
            &[Talk(
                Ushka,
                &[
                    Them(
                        "You are the one with the earth under the nails. They talk about you. Sit.",
                    ),
                    You("Why did you leave them?"),
                    Them(
                        "I was a shaman. I spoke for the trees. Ghorrak cut them down for ships, one after the other, and when there was one left, he asked me what it says. I said, it says, sit down and plant. He laughed. Then he broke my staff, and sent me over here in the first row.",
                    ),
                    You("Why should I believe you?"),
                    Them(
                        "You should not. I would not. So I give you something. In three nights he wants the village in the meadows, where the wyrm was. Three ships landed for it at the Blacksail Camp, near the desert. Go and look. If I lie, you know where I sit.",
                    ),
                ],
            )],
        ),
        stage(
            "Ushka says that the orcs are gathering at the Blacksail Camp, on the coast of the Sunscar, to march on Hearthvale. See whether it is true.",
            &[
                look(
                    "Look at the beach by the camp",
                    Clue::Tracks,
                    At(BlacksailCamp, (1, 4)),
                    "The keels of three ships have cut three furrows into the sand. Next to them, the feet of a hundred or more, and they go west. Nobody has come back.",
                ),
                Fight(
                    "Defeat those who were left behind",
                    At(BlacksailCamp, (0, -5)),
                    &[Orc, OrcBerserker, OrcBerserker, OrcShaman],
                ),
            ],
        ),
        stage(
            "Ushka has told the truth. Her own people are on their way to Hearthvale. Decide what becomes of her, and speak to her at Eastwatch.",
            &[Decide(
                Ushka,
                &[
                    Them("You have sand on your boots. So you went to look. Good. And?"),
                    You("Three ships. They are marching."),
                    Them(
                        "I knew most of them. The one with the red shield stole my bread when he was five. I have just told you where he sleeps. Do not thank me for it. Tell me what happens with me now.",
                    ),
                ],
                &[
                    reply(
                        "You go back over the sea, and you go as my ally.",
                        "Ally. We have a word for that, too. It means 'someone who carries the other end'. I go tonight. There is a village of runaways over there. Ask for me.",
                        To::End(0),
                    ),
                    reply(
                        "You are free. What you do with it is your business.",
                        "Nobody has said that to me before. It is a strange thing to be given, one does not know where to hold it. I think I go home and see what is left. Perhaps we meet.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "In the morning a rowing boat is missing at Eastwatch. Aslaug has written it down as stolen, with a very small pen.",
            320,
            800,
        ),
        ending(
            "In the morning the place by the nets is empty. The bowl has been washed and stands upside down to dry.",
            360,
            780,
        ),
    ],
    ..SIMPLE
};

pub const TOMAS_RINGS_TWICE: Quest = Quest {
    title: "Tomas Rings Twice",
    genre: Genre::Rescue,
    giver: Maren,
    requires: &[QuestId::TheOrcWhoKnocked],
    level: 15,
    offer: &[
        Them("You are out of breath. Nobody who runs like that brings good news. Say it quickly."),
        You("They are coming back. A hundred of them, over the south fields."),
        Them(
            "A hundred. We have eleven spears and a priest. Well. Last time they came at night, and with a dragon, and nobody warned us. Tonight they have no dragon, and we have you, and Tomas has a new rope. Send him up to the bell. The children go to Pinehollow.",
        ),
    ],
    accept: "I will not let them in.",
    stages: &[
        stage(
            "The orcs are marching on Hearthvale. Tell Tomas to ring the bell.",
            &[Talk(
                Tomas,
                &[
                    You("Ring, Tomas."),
                    Them(
                        "Once is for fire, twice is for wolves. We have never had one for orcs. I have thought about it all winter. I am going to ring until my arm falls off, and then I am going to use the other one.",
                    ),
                ],
            )],
        ),
        stage(
            "The bell of Hearthvale is ringing. Hold the field in the south, where the wyrm came down.",
            &[Fight(
                "Hold the south field",
                At(Hearthvale, (3, -15)),
                &[Orc, Orc, Orc, OrcArcher, OrcArcher],
            )],
        ),
        stage(
            "The first row has broken. Others have gone around the village, to Goldenfield Farm in the north-east.",
            &[Fight(
                "Hold Goldenfield Farm",
                At(GoldenfieldFarm, (-7, 7)),
                &[Orc, Orc, OrcBerserker, OrcShaman],
            )],
        ),
        stage(
            "Those who are left gather for one more rush, at the gate of the village.",
            &[Fight(
                "Hold the gate",
                At(Hearthvale, (0, -11)),
                &[OrcBerserker, OrcBerserker, OrcArcher, OrcShaman],
            )],
        ),
        stage(
            "It is quiet, apart from the bell. Go to Maren.",
            &[Talk(
                Maren,
                &[
                    Them("Somebody has to go up and tell him that he can stop."),
                    You("How many have we lost?"),
                    Them(
                        "A roof, and Jonas' good scarecrow. They took it for a guard. I have lit a candle for it.",
                    ),
                    You("They will come again."),
                    Them(
                        "With every new moon, until we are all very tired. I have thought about it. One can hold a door for ever, or one can go and see who is knocking. I am too old for boats. You are not. Aslaug has one, tell her that I sent you.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "Tomas could not hear for three days, and has told everybody very loudly that it was worth it.",
        450,
        1100,
    )],
    ..SIMPLE
};

// Overseas

pub const THE_OTHER_SHORE: Quest = Quest {
    title: "The Other Shore",
    genre: Genre::Exploration,
    giver: Aslaug,
    requires: &[QuestId::TomasRingsTwice],
    level: 18,
    offer: &[
        Them(
            "Maren has sent you. I knew it. Nobody asks after my boat who has other plans for the week.",
        ),
        You("How far is it?"),
        Them(
            "East, and a little north, until the gulls turn round. Then the same again. There is a pier on the other side, people who got away have built it. They light a lamp there when the patrols have gone by. I have never been. I have only ever seen the lamp.",
        ),
    ],
    accept: "I will take the boat.",
    stages: &[
        stage(
            "Sail north-east from Eastwatch, over the strait, to the pier at Landfall. It is the land of the orcs.",
            &[Visit(Landfall)],
        ),
        stage(
            "You have landed in the land of the orcs. There is a village of people who have got away, Lastanchor, south-east of the pier. Ask for whoever speaks for them.",
            &[Talk(
                Hildegund,
                &[
                    Them("Stop there. Say something that an orc would not say."),
                    You("Is there soup?"),
                    Them(
                        "They say that, too. But not so politely. I am Hildegund. I was in the pits for six years, and I have been out for two. There are forty of us. The patrols know about us. It is not worth their while yet. That will change, now that you have moored your boat at our pier.",
                    ),
                    You("Then I had better be worth it."),
                    Them(
                        "There is a camp in the north, the Broken Oars. They take our people when they go for water. Show me that one can beat them on their own ground. I do not believe it, you see. I would like to.",
                    ),
                ],
            )],
        ),
        stage(
            "Hildegund wants to see that the orcs can be beaten in their own land. Attack the camp at the Broken Oars, north of Lastanchor.",
            &[
                Fight(
                    "Defeat the slave hunters",
                    At(BrokenOars, (0, -5)),
                    &[Orc, Orc, OrcBerserker, OrcArcher, OrcShaman],
                ),
                look(
                    "Look at the heap by the water",
                    Clue::Bones,
                    At(BrokenOars, (1, 4)),
                    "Oars. Thousands of them, and every one is broken in the middle. Some are so old that grass is growing out of them, and some are still wet. Names have been cut into the handles, and they are not human names.",
                ),
            ],
        ),
        stage(
            "The slave hunters are dead. Return to Hildegund in Lastanchor.",
            &[Talk(
                Hildegund,
                &[
                    You("He breaks the oars of his own people."),
                    Them(
                        "So that nobody thinks of going home. He did it to his own ship first, people say. That is how he got his name, and his throne. What do you do against somebody like that?",
                    ),
                    You("What does he need?"),
                    Them(
                        "Ships. Iron. And hands to make both of them. The ships lie at the Slipways, in the far south. The iron comes from Nine Hammers, and the hands, those are in the pits. Without them, he is a large man in a large chair.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "In Lastanchor, they leave the lamp on the pier burning all night now. If somebody wants to see it, let them.",
        500,
        1300,
    )],
    ..SIMPLE
};

pub const NOTHING_THAT_FLOATS: Quest = Quest {
    title: "Nothing That Floats",
    genre: Genre::Bounty,
    giver: Hildegund,
    requires: &[QuestId::TheOtherShore],
    level: 21,
    offer: &[
        Them("They launch at the new moon. Eleven ships this time. I have a boy who can count."),
        You("Where?"),
        Them(
            "The Slipways, down on the southern coast. You will smell the tar from Bloodwater on. They used to have a forest there. Now they have ships, and when those have sailed, they have nothing. I am told that it makes them very keen.",
        ),
    ],
    accept: "They will not sail.",
    stages: &[
        stage(
            "Eleven ships are to sail from the Slipways, in the far south-west of the land of the orcs. First get past their camp at Bloodwater.",
            &[Fight(
                "Break through at Bloodwater",
                At(BloodwaterCamp, (0, -5)),
                &[Orc, Orc, OrcBerserker, OrcArcher, OrcArcher],
            )],
        ),
        stage(
            "The way to the Slipways is open. Drive the shipwrights' guards away from the hulls.",
            &[
                Fight(
                    "Defeat the guards of the yard",
                    At(Slipways, (0, -4)),
                    &[Orc, OrcBerserker, OrcBerserker, OrcArcher, OrcShaman],
                ),
                find(
                    "Look at the shipwright's table",
                    Clue::Papers,
                    At(Slipways, (1, 4)),
                    "A tally on a hide. On the left there are ships, on the right there are trees. The left column gets longer from year to year. The right one ends with a one.",
                    TreeTally,
                ),
            ],
        ),
        stage(
            "Eleven ships lie on the slips, tarred and dry. One torch is enough. But people could go home with one of them.",
            &[choose(
                "Decide about the ships",
                Clue::Sack,
                At(Slipways, (0, 3)),
                "Tar, tow and a south wind. It would be over in an hour. The smallest ship would hold forty people, if they like each other. It would also be seen, and somebody would have to guard it until it sails.",
                &[
                    reply(
                        "Burn all eleven.",
                        "The fire runs from hull to hull as if it had been waiting for it. At Oarbreak Hold, they must think that the sun is rising in the wrong place.",
                        To::Stage(3),
                    ),
                    reply(
                        "Burn ten, and keep the smallest.",
                        "Ten of them burn. You push the eleventh into the reeds, and it floats as if it had been built for something better. It does not stay a secret for long.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "The fleet has burnt, all of it. Return to Hildegund in Lastanchor.",
            &[Talk(
                Hildegund,
                &[
                    Them("We saw it. We have sat on the roofs, and somebody brought a fiddle."),
                    You("There was a ship that you could have gone home with."),
                    Them(
                        "I know. I can count, too. Forty people would have gone, and three hundred are in the pits. I would not have known what to tell them. It is all right. It was a beautiful fire.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Ten ships have burnt, and the eleventh lies in the reeds by the Slipways. Orcs are coming along the beach to get it back.",
            &[Fight(
                "Defend the last ship",
                At(Slipways, (-2, -4)),
                &[OrcBerserker, OrcBerserker, OrcShaman, OrcArcher, OrcArcher],
            )],
        ),
        stage_to(
            "The smallest ship belongs to you. Return to Hildegund in Lastanchor.",
            &[Talk(
                Hildegund,
                &[
                    You("You have a ship. Forty people, if they like each other."),
                    Them(
                        "They do not. They have shared one well for two years. But they will get in.",
                    ),
                    You("And you?"),
                    Them(
                        "I am going on the last trip, and that one comes after the pits. Somebody has painted a name on her already. She is called 'Undecided'. There was a vote.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "No sail was seen off Eastwatch at the next new moon. Aslaug stayed up until dawn to be quite sure of it, and then slept for two days.",
            700,
            1700,
        ),
        ending(
            "A small, black ship comes in at Eastwatch, far too full, and everybody on board is arguing. Aslaug has seldom heard anything so beautiful.",
            600,
            1800,
        ),
    ],
    ..SIMPLE
};

pub const THE_HANDS_IN_THE_PITS: Quest = Quest {
    title: "The Hands in the Pits",
    genre: Genre::Rescue,
    giver: Hildegund,
    requires: &[QuestId::NothingThatFloats],
    level: 24,
    offer: &[
        Them(
            "Three hundred people. I know where each of them sleeps, because I slept there. I got out because somebody held a door open. He did not get out.",
        ),
        You("Then we go and get the rest."),
        Them(
            "They are chained in rows, and the chains come from Nine Hammers. There is one key for all of them. The smith wears it round her neck. First the key, then the pits. The other way round I have tried it, in my sleep. It does not end well.",
        ),
    ],
    accept: "First the key.",
    stages: &[
        stage(
            "The smith of Nine Hammers, east of Lastanchor, wears the key to all the chains in the pits. She forged the collar of the wyrm, too. Get the key.",
            &[
                Fight(
                    "Defeat the smiths",
                    At(NineHammers, (0, -5)),
                    &[OrcShaman, OrcShaman, OrcBerserker, OrcBerserker, Orc],
                ),
                find(
                    "Look for the key",
                    Clue::Glint,
                    At(NineHammers, (1, 3)),
                    "It hangs on a nail, next to a second collar, twice as large as the first. That one is not finished. On the anvil lies a drawing of something with more than one neck.",
                    PitKey,
                ),
            ],
        ),
        stage(
            "You have the key. Go to the Thrall Pits, east of Nine Hammers, and get past the overseers.",
            &[Fight(
                "Defeat the overseers",
                At(ThrallPits, (0, -5)),
                &[
                    OrcBerserker,
                    OrcBerserker,
                    OrcBerserker,
                    OrcArcher,
                    OrcArcher,
                    OrcShaman,
                ],
            )],
        ),
        stage(
            "The overseers are dead, and nobody in the pits has got up. Give the key to the man at the front of the first row.",
            &[Hand(
                Reinmar,
                &[
                    Them("Is the shift over? I did not hear the horn."),
                    You("It is over. This is the key."),
                    Them(
                        "That is a trick. They did that once, with a key made of bread. I ate it. Turn it yourself, please. My hands do not do that any more. Oh. It really turns.",
                    ),
                    You("Can you walk?"),
                    Them(
                        "All of us can walk, we have done nothing else. Three hundred and four. I have counted them every evening, so that nobody gets lost. Somebody tell the back row. They will not believe it from me, I am known for my jokes.",
                    ),
                ],
                PitKey,
            )],
        ),
        stage(
            "Three hundred and four people are walking west. Reinmar comes with you. The watch at Skullwatch, north-east of the pits, has seen the dust. Stop them before they ride out.",
            &[Fight(
                "Stop the watch",
                At(Skullwatch, (0, -5)),
                &[Orc, Orc, OrcBerserker, OrcBerserker, OrcArcher, OrcShaman],
            )],
        ),
        stage(
            "Nobody is following any more. Return to Hildegund in Lastanchor.",
            &[Talk(
                Hildegund,
                &[
                    Them(
                        "I stood at the gate and counted. Three hundred and four. And then one more, a small one. He was born on the way.",
                    ),
                    You("Where will they all sleep?"),
                    Them(
                        "Nobody is sleeping. They are sitting in the grass, looking at their feet. Reinmar was the one with the door, did he tell you that? I have thought for two years that he was dead. He says that he had simply been busy.",
                    ),
                    You("Ghorrak has nobody left to do his work."),
                    Them(
                        "That is what I do not like. They had stopped feeding the back row. Reinmar asked who was going to do the digging, and the overseer laughed. The new ones do not eat, he said. They do not sleep. And one can give them an oar, because they have no home to row to.",
                    ),
                    You("He wants the dead."),
                    Them(
                        "More than two hundred of his ships lie on your beaches, and he does not dare to have anybody row them back. With the dead, he could fetch all forty clans in one night. If there is somebody on your side who can call them, Ghorrak must not get him. His hall can wait for that long.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "Lastanchor has grown from forty people to three hundred and forty-five. There is a queue at the well, and nobody complains about it.",
        900,
        2300,
    )],
    company: &[fellow(
        Reinmar,
        3,
        3,
        &[
            "So this is what it looks like from up here. I had imagined it larger.",
            "Three hundred and one, three hundred and two... no, go on. They are all there.",
            "I was a teacher of arithmetic. You would not believe how useful that was.",
        ],
    )],
    ..SIMPLE
};

pub const THE_OARBREAKER: Quest = Quest {
    title: "The Oarbreaker",
    genre: Genre::Bounty,
    giver: Hildegund,
    requires: &[QuestId::TheHandsInThePits, QuestId::TheFirstMourner],
    level: 30,
    offer: &[
        Them(
            "He has no ships, no iron and nobody to do his work. He stood on the cliff for three nights and waited for the dead to row in, and not even they have come. And what does he do? He has the drums beaten. He is calling in every clan there is, and then he will come. On foot, if he has to.",
        ),
        You("Then I will be there before them."),
        Them(
            "The orc is sitting by the fire, the one who talks to stumps. I did not want her here. Now she peels our turnips. She says that it is not enough to kill him. Listen to her. I do not like saying that.",
        ),
    ],
    accept: "It ends at Oarbreak Hold.",
    stages: &[
        stage(
            "Ghorrak is calling the clans to Oarbreak Hold. Ushka knows something that Hildegund does not. She is in Lastanchor.",
            &[Talk(
                UshkaAtLastanchor,
                &[
                    Them(
                        "If you kill him, the strongest one sits down in his chair. I have seen it three times. The chair does not mind.",
                    ),
                    You("What else can I do?"),
                    Them(
                        "Before there was a chair, there was a horn. Whoever blew it could call the clans home, and they had to come. He could not break it, so he buried it with the old chiefs, in the north, and told everybody that it was lost. Get the horn. Then him. Then we talk again.",
                    ),
                ],
            )],
        ),
        stage(
            "Whoever blows the old horn can call the clans home. It lies in the Cairn of the Chiefs, in the north-west of the land of the orcs.",
            &[
                Fight(
                    "Convince the old chiefs",
                    At(ChiefsCairn, (-3, -4)),
                    &[Wight, Wight, Wight, Wight, Wight],
                ),
                find(
                    "Open the smallest grave",
                    Clue::Box,
                    At(ChiefsCairn, (4, -3)),
                    "There is no chief in it, only a horn, wrapped into a child's blanket. Somebody was told to throw it into the sea and did not have the heart.",
                    HomewardHorn,
                ),
            ],
        ),
        stage(
            "You have the horn of the clans. Now go to Oarbreak Hold, in the middle of the land, and put an end to Ghorrak Oarbreaker.",
            &[Defeat(Warlord)],
        ),
        stage(
            "Ghorrak is dead. Outside, the clans are waiting for somebody to sit down in the chair. Ushka has followed you as far as Lastanchor's gate. Decide with her what happens to the horn.",
            &[Decide(
                UshkaAtLastanchor,
                &[
                    You("He is dead."),
                    Them("I heard it. The drums have stopped. What did he say?"),
                    You("He asked whether the oars were broken. I said yes."),
                    Them(
                        "All his life he was afraid that somebody would go home. Now you have the horn in your hand, and forty clans hold their breath. What do you do with it?",
                    ),
                ],
                &[
                    reply(
                        "You blow it. Call them home, and give them something to do there.",
                        "I? I have got a voice like a gate. All right. All right. They will come, and they will be angry, and I will put a spade into every hand. Do you know how long an oak takes? That is a long time to be at peace.",
                        To::Stage(4),
                    ),
                    reply(
                        "I blow it once, and then I break it. Nobody should call them ever again.",
                        "Hm. Yes. That is hard, and it is clean. They will hear it, and go, each clan where it likes, and there will be no one they all obey. It will not be peace. But it will never again be an army.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "The horn has called the clans home, and Ushka has given them spades. Bring the news to Maren in Hearthvale, where it began.",
            &[Talk(
                Maren,
                &[
                    Them("The sea has been empty for two new moons. Is it true?"),
                    You("Ghorrak is dead. They are planting trees, Maren."),
                    Them(
                        "Orcs, with little trees. I would give a year to see that, and I have not got so many. I have asked you a question once, when you came down that road with earth in your hair. Whether you had seen the dragon. I should have asked whether you were hungry. Come in. Everybody is there.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The horn has sounded once and will never sound again. The clans have scattered. Bring the news to Maren in Hearthvale, where it began.",
            &[Talk(
                Maren,
                &[
                    Them("The sea has been empty for two new moons. Is it true?"),
                    You("Ghorrak is dead, and there will not be another one like him."),
                    Them(
                        "Then I can have the spears put away. No. I will have them hung up over the door, where one sees them. I have asked you a question once, when you came down that road with earth in your hair. Whether you had seen the dragon. I should have asked whether you were hungry. Come in. Everybody is there.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "On the other side of the sea there are forty thousand oaks, and the highest of them reaches up to your knee. In Hearthvale, they have turned the benches round again. Nobody faces any particular direction.",
            2500,
            4200,
        ),
        ending(
            "Here and there a single sail is still seen in the east. It turns away when it sees the lamp of Eastwatch. In Hearthvale, they have turned the benches round again. Nobody faces any particular direction.",
            3000,
            4000,
        ),
    ],
    ..SIMPLE
};

// What else there is overseas

pub const ONE_ACORN: Quest = Quest {
    title: "One Acorn",
    genre: Genre::Exploration,
    giver: Ottokar,
    requires: &[QuestId::TheOtherShore],
    level: 19,
    offer: &[
        Them(
            "I was a forester, at home. They brought me here because I know how to fell a tree. I have felled four hundred and six for them. I have them all up here, behind the forehead.",
        ),
        You("It was not your choice."),
        Them(
            "The trees did not ask. Listen. There is one left. It stands in the far south, behind Stumpfield, and they have let it stand because they are afraid of it. It is autumn soon. I need an acorn. One.",
        ),
    ],
    accept: "I will get you an acorn.",
    stages: &[
        stage(
            "Ottokar needs an acorn from the last tree in the land of the orcs. It stands in the south, beyond Stumpfield.",
            &[
                Fight(
                    "Defeat the woodcutters at Stumpfield",
                    At(Stumpfield, (0, -5)),
                    &[Orc, Orc, Orc, OrcBerserker],
                ),
                find(
                    "Look under the last tree",
                    Clue::Plant,
                    At(LastTree, (2, -2)),
                    "Axes lie in the grass, a dozen of them, put down side by side. Nobody has touched the trunk. Between the roots, somebody has swept the leaves together, and in the middle lies an acorn, as if on a plate.",
                    LastAcorn,
                ),
            ],
        ),
        stage(
            "You have an acorn of the last tree. Bring it to Ottokar in Lastanchor, and decide with him.",
            &[Decide(
                Ottokar,
                &[
                    Them(
                        "Give it here. No. You hold it, I am shaking. Is it heavy? They should be heavy.",
                    ),
                    You("Where do you want to plant it?"),
                    Them(
                        "That is what I ask myself all night. Here, in this earth, where it belongs, and where the next one with an axe will find it. Or I take it home with me, over the sea. It would be safe there. And there would be none left here.",
                    ),
                ],
                &[
                    reply(
                        "Plant it here.",
                        "Yes. Behind the well. I will sit next to it. I have got nothing else to do for the next eighty years.",
                        To::End(0),
                    ),
                    reply(
                        "Take it home, where it is safe.",
                        "Safe. Yes. I know a place, by my mother's house. I will tell it where it comes from. Somebody should.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Behind the well in Lastanchor, two leaves stick out of the ground. At night an orc is sometimes seen there. She has brought water.",
            380,
            1250,
        ),
        ending(
            "Ottokar carries a pot with him, wherever he goes, and talks to it. People have stopped laughing since it has been answering him with leaves.",
            420,
            1200,
        ),
    ],
    ..SIMPLE
};

pub const SIGNED_FAREWELL: Quest = Quest {
    title: "Signed, Farewell",
    genre: Genre::Delivery,
    giver: Hjordis,
    requires: &[QuestId::TheOtherShore],
    level: 22,
    offer: &[
        Them(
            "You are not the first who has come over to put an end to it. Did they tell you that? Of course not. Sixty went, eleven years ago, from Aldermark, with flags. My brother carried one.",
        ),
        You("What became of them?"),
        Them(
            "They built a fort, far in the north-east. They had a sense of humour, they called it Fort Farewell. I came after him, got as far as this smithy, and then I did not want to know it any more. Now you are here. Go and look, please. I would like to stop not knowing.",
        ),
    ],
    accept: "I will look for your brother.",
    stages: &[
        stage(
            "Sixty soldiers from Aldermark built Fort Farewell eleven years ago, in the north-east of the land of the orcs. Find out what became of them.",
            &[
                Fight(
                    "Calm the garrison",
                    At(FortFarewell, (-3, -4)),
                    &[Wight, Wight, Wight, Wight, Wight],
                ),
                find(
                    "Open the field post",
                    Clue::Box,
                    At(FortFarewell, (4, -3)),
                    "Sixty letters, sorted by street. On top lies a list: who was the last to go to the gate, and when. Nobody has run away. The last entry says that they can hear horns in the south, and that this must be the relief.",
                    FieldPost,
                ),
            ],
        ),
        stage(
            "There was no relief. You have the letters of Fort Farewell. Take them to Hjordis in Lastanchor.",
            &[Hand(
                Hjordis,
                &[
                    You("They held it until the end. This is for you."),
                    Them(
                        "'Hjordis, whatever you do, do not come after me.' Ha. He has known me for twenty years, and then he writes something like that.",
                    ),
                    You("He carried the flag to the end."),
                    Them(
                        "It was a very ugly flag. I will see to it that the others get theirs. Sixty doors. I have been wondering what I should do when this is over.",
                    ),
                ],
                FieldPost,
            )],
        ),
    ],
    endings: &[ending(
        "In the next years, a woman with burnt hands knocks on sixty doors in Aldermark. She always stays for a cup of tea, and she always knows something funny to tell about the dead.",
        520,
        1600,
    )],
    ..SIMPLE
};

pub const WHAT_THE_THROAT_SAYS: Quest = Quest {
    title: "What the Throat Says",
    genre: Genre::Mystery,
    giver: UshkaAtLastanchor,
    requires: &[QuestId::NothingThatFloats],
    level: 25,
    offer: &[
        Them(
            "In the north there is a cave, the Old Throat. When I was small, one went in there and asked something, and the mountain answered. Ghorrak went, too. He came out and had the first tree felled.",
        ),
        You("What did it tell him?"),
        Them(
            "That is what I want to know. All that he has done he has done because of one sentence. My teacher is still down there. He has not come out since, and he does not open to me. I have knocked. I knock a lot, lately.",
        ),
    ],
    accept: "I will ask the mountain.",
    stages: &[
        stage(
            "In the Old Throat, in the far north of the land of the orcs, the mountain gave Ghorrak an answer. Find out what it was.",
            &[
                Fight(
                    "Get past the guards of the cave",
                    Cave(OldThroat, 3),
                    &[OrcShaman, OrcShaman, Wight, Wight],
                ),
                find(
                    "Look behind the last chamber",
                    Clue::Bones,
                    Cave(OldThroat, 5),
                    "Behind a gap in the rock, there is a stool, and a funnel made of hide that leads outside. On the stool sits somebody who has been dead for years. He has a slate on his knees.",
                    OracleSlate,
                ),
            ],
        ),
        stage(
            "The mountain never said anything. It was a man with a funnel. Read his slate, and tell Ushka in Lastanchor.",
            &[Decide(
                UshkaAtLastanchor,
                &[
                    Them("You have been gone for long. Did it speak?"),
                    You("I have found your teacher."),
                    Them("Is he well? No. I can see it. Then tell me the other thing."),
                ],
                &[
                    reply(
                        "It was he who spoke. There was never a mountain.",
                        "With a funnel. I asked it, when I was nine, whether I would be a great shaman. It said: 'Eat more.' And I have... that was him. He was worried that I was too thin. Give me a moment. I do not know yet whether I am laughing.",
                        To::End(0),
                    ),
                    reply(
                        "The mountain is silent. It has nothing more to say.",
                        "Silent. Then it has said everything. One can live with that. You are a bad liar, do you know that? Thank you. I will ask you again when I am old.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Ushka answers questions now, in the open, sitting on a stump. Most of the time she says: I do not know. They come from far away to hear it.",
            560,
            1900,
        ),
        ending(
            "Nobody goes to the Old Throat any more. Ushka has hung a wreath over the entrance, a small one, with a good deal of food in it.",
            600,
            1850,
        ),
    ],
    ..SIMPLE
};
