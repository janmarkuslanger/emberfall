//! The wayfinders of Qaresh, who write down where the roads go.

use super::prelude::*;

pub const WHITE_PAPER: Quest = Quest {
    title: "White Paper",
    genre: Genre::Exploration,
    giver: Roshan,
    level: 5,
    offer: &[
        Them(
            "You have come far. I can hear the sand in your boots, and it is from three countries.",
        ),
        You("I would like to join the wayfinders."),
        Them(
            "I do not need anybody who can walk. Goats can walk. I need somebody who can look so well that I can see it. I am blind, as you may have noticed. You should have noticed.",
        ),
        Them(
            "Go to the Bones of the Giant, and to the Well-Keeper's House. Then come back and take me there. With words.",
        ),
    ],
    accept: "I will look properly.",
    stages: &[
        stage(
            "The Wayfinders' Guild of Qaresh takes those who can look. Look closely at the Bones of the Giant in the far west, and at the Well-Keeper's House in the south-west.",
            &[
                look(
                    "Look at the giant",
                    Clue::Bones,
                    At(BonesOfTheGiant, (2, -4)),
                    "You walk round him once. On the left, eleven ribs stand out of the sand, on the right only nine. The two that are missing lie further off, side by side, and somebody has hung a hammock between them. The wind comes from the south and smells of salt.",
                ),
                look(
                    "Look at the dry well",
                    Clue::Tracks,
                    At(WellKeepersHouse, (-3, -4)),
                    "There is no water in it. But the rope is new, and the bucket has been mended. Every day, somebody lets it down and pulls it up again, and one can see where he stands while he does it: two hollows in the stone, one for each foot.",
                ),
            ],
        ),
        stage(
            "You have seen both places. Describe them to Roshan in the guild hall of Qaresh.",
            &[Decide(
                Roshan,
                &[
                    Them(
                        "I am closing my eyes. That is a joke. I am standing in the sand, and the sun is on my neck. Where am I?",
                    ),
                    You("In front of the giant."),
                    Them("Good. I put out my hand and count his ribs. How many do I find?"),
                ],
                &[
                    reply(
                        "Twenty. Eleven on the left, nine on the right.",
                        "And two are missing. Yes. They were still standing when I could see. Is there really a hammock? I smell salt. Oh, you have taken me along. You have really taken me along.",
                        To::End(0),
                    ),
                    reply(
                        "Twenty-four, like everybody.",
                        "He is not like everybody. He is the only giant we have. You were there, and you did not look. But you did not say 'about', either. Go back. This time, take me by the hand.",
                        To::Stage(2),
                    ),
                ],
            )],
        ),
        stage(
            "You did not count the ribs of the giant. Go back to the Bones of the Giant, far to the west of Qaresh, and look again.",
            &[look(
                "Count the ribs",
                Clue::Bones,
                At(BonesOfTheGiant, (2, -4)),
                "Eleven on the left. Nine on the right. You touch each of them, because he would have done that. They are warm on one side. At the seventh, somebody has carved a heart, long ago, and the wind has nearly finished reading it.",
            )],
        ),
        stage_to(
            "Describe the giant to Roshan in the guild hall of Qaresh once more.",
            &[Talk(
                Roshan,
                &[
                    You("Twenty. And there is a heart on the seventh, on the left."),
                    Them(
                        "It is still there? I carved that. I was nineteen. I have never told anybody, because nobody has ever mentioned it. You are the first who got as far as the seventh. Welcome to the guild.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "On the great map, the giant has twenty ribs now and a hammock. Roshan runs his fingers over it in the evenings and smells salt.",
            190,
            320,
        ),
        ending(
            "On the great map, the giant has twenty ribs now, and on one of them there is a tiny heart. Nobody asks. Roshan hopes that somebody will.",
            150,
            340,
        ),
    ],
    ..SIMPLE
};

pub const THE_VILLAGE_THAT_WAS_A_LIE: Quest = Quest {
    title: "The Village That Was a Lie",
    genre: Genre::Mystery,
    giver: Roshan,
    requires: &[QuestId::WhitePaper],
    level: 8,
    offer: &[
        Them("Do you know how a mapmaker catches a thief? He draws something that is not there."),
        You("And if it turns up on somebody else's map..."),
        Them(
            "...then it was stolen. My grandfather did that. In the far west, where nobody goes. A village. Two houses, a well, good people. Caravan's End.",
        ),
        You("I have heard of Caravan's End."),
        Them(
            "Yes. That is the problem. Last week, somebody from there came in here and asked for directions home.",
        ),
    ],
    accept: "I will see whether it is there.",
    stages: &[
        stage(
            "Roshan's grandfather made up a village to catch map thieves, and now people say that they live there. Look for the old sheet in the guild hall of Qaresh.",
            &[find(
                "Look for sheet nineteen",
                Clue::Papers,
                Room(Qaresh, GuildHall, 0, (6, 3)),
                "Everything on it is drawn with a hard, thin line. Only the village is different. He took his time over that. There is smoke coming from the chimney.",
                OldMapSheet,
            )],
        ),
        stage(
            "Caravan's End was invented eighty years ago. Travel there, far to the west of Qaresh, and speak to somebody who cannot exist. The goatherd Tala, for example.",
            &[
                Talk(
                    Tala,
                    &[
                        You("How long has this village been here?"),
                        Them(
                            "Since my grandmother. She came with a caravan, forty people. They had a map, a cheap one, a copy. It said: here is a well, and good people.",
                        ),
                        You("And there was nothing."),
                        Them(
                            "Sand. They had no water to go back. My grandmother looked at the map for a long time, and then she said: well, then we shall have to be the good people. They dug for nine days. The well is exactly where he drew it.",
                        ),
                    ],
                ),
                look(
                    "Look into the well diggers' hole",
                    Clue::Tracks,
                    At(CaravansEnd, (5, -5)),
                    "The first hole, next to the path. They gave up on it after six days. Twelve flat stones lie around it, with names on them. Those are the ones who did not see the water.",
                ),
            ],
        ),
        stage(
            "Forty people followed a made-up village into the desert, and twelve of them died of it. Roshan has to know. Decide how you tell him.",
            &[Decide(
                Roshan,
                &[
                    Them("Well? Is there somebody?"),
                    You("There is a well. Exactly where he drew it."),
                    Them(
                        "That cannot be. He never went there. He told me so himself, he laughed about it. How did they come to be there?",
                    ),
                ],
                &[
                    reply(
                        "They followed his map. Twelve of them died, and the others dug.",
                        "Twelve. For a trick. And we have laughed about it for eighty years, at every feast. Read me the names. Slowly. I want to write them on the sheet myself, and you will guide my hand.",
                        To::End(0),
                    ),
                    reply(
                        "They liked the look of it, and made it come true.",
                        "So a lie can be useful, if somebody good finds it. He would have... You have taken a breath there. Before 'liked'. I am blind, not deaf. But I see that you mean it kindly. I shall ask you again in a year.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "On sheet nineteen there are twelve names now, in crooked letters. The guild has sent Caravan's End a pump. It no longer draws anything that is not there.",
            270,
            460,
        ),
        ending(
            "Caravan's End has got a second line on the great map: 'Good people. Checked.' A year later to the day, Roshan asks you again.",
            270,
            440,
        ),
    ],
    ..SIMPLE
};

pub const NINE_HUNDRED_STEPS_DOWN: Quest = Quest {
    title: "Nine Hundred Steps Down",
    genre: Genre::Exploration,
    giver: Roshan,
    requires: &[QuestId::TheVillageThatWasALie],
    level: 11,
    offer: &[
        Them("How deep are the Singing Caves?"),
        You("Very deep?"),
        Them(
            "'Very' is not a number. My map says: nine hundred steps. Then there is a stroke. The man who was counting did not come back up, and nobody has wanted to count on from there.",
        ),
        Them(
            "Nasrin wants to. She counts everything, she cannot help it. Go with her, and see to it that she also counts the steps back.",
        ),
    ],
    accept: "Nine hundred and one cannot be that bad.",
    stages: &[
        stage(
            "The Singing Caves, east of Qaresh, are nine hundred steps deep, or so the map says. Go down with Nasrin, and clear the way for her.",
            &[Fight(
                "Clear the stairs",
                Cave(SingingCaves, 2),
                &[Scorpion, Scorpion, Scorpion],
            )],
        ),
        stage(
            "Nasrin has got to eight hundred and something. Here the last surveyor stopped counting. Find out why.",
            &[
                find(
                    "Look at what lies on step nine hundred",
                    Clue::Papers,
                    Cave(SingingCaves, 4),
                    "A notebook, a lamp without oil, and a pair of sandals, side by side, the way one puts them down at a door. Nasrin whispers: 'Nine hundred.' And from below, somebody says at the same time: 'Nine hundred.'",
                    LineOfTheCounter,
                ),
                Fight(
                    "Keep those away who have heard you",
                    Cave(SingingCaves, 3),
                    &[Wight, Wight],
                ),
            ],
        ),
        stage(
            "Somebody is counting along, further down in the Singing Caves. Nasrin has gone pale, and she has not lost count.",
            &[choose(
                "Answer the voice",
                Clue::Tracks,
                Cave(SingingCaves, 5),
                "There is a shaft, and the wind is standing in it like the breath in a flute. Every word that falls in comes back out a moment too early, because the next one is already on its way. It is only an echo. It has the voice of a man. Nobody has told it for forty years that he may stop.",
                &[
                    reply(
                        "\"Nine hundred and one. That was the last one. Thank you.\"",
                        "It is silent. Then, very softly: 'Nine hundred and one.' It sounds the way somebody sounds who sits down. Since then the caves have been singing a little lower. Nasrin writes: 901. She has to start twice.",
                        To::Stage(3),
                    ),
                    reply(
                        "Say nothing, and let it count.",
                        "You climb up again, without a word. Behind you, it goes on: nine hundred and two. Nine hundred and three. It does not sound unhappy. 'If nobody interrupts it,' says Nasrin, 'it will get to the end one day. I would like to know the number.'",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "The Singing Caves are nine hundred and one steps deep. Tell Roshan in Qaresh.",
            &[Talk(
                Roshan,
                &[
                    You("Nine hundred and one."),
                    Them("One more? He was one step away from the end?"),
                    You("He did not know. He asked how far it goes, and waited for an answer."),
                    Them(
                        "He was called Dawud. He was the only one who counted aloud when he was happy. I shall write it down: nine hundred and one, by Dawud and the guild. He did get there. It only took a little longer.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The echo in the Singing Caves is still counting. Tell Roshan in Qaresh.",
            &[Talk(
                Roshan,
                &[
                    You("It is still counting. We did not want to disturb it."),
                    Them(
                        "You have left the number open? On my map? That is... hm. Dawud used to count aloud when he was happy. You could hear him from the street.",
                    ),
                    Them(
                        "Then the map shall say: 'nine hundred, and still going.' It is bad workmanship. I find that I do not mind.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The stroke on the map has gone. Nasrin has slept through the night for the first time in years. She says that she forgot to count the sheep.",
            330,
            650,
        ),
        ending(
            "Once a year, Nasrin climbs down and listens for how far it has got. She tells Roshan the number, and nobody else.",
            330,
            650,
        ),
    ],
    company: &[fellow(
        Nasrin,
        0,
        2,
        &[
            "Forty-one. Forty-two. Do not talk to me. Forty-three.",
            "I count the steps so that I do not have to think about what lives on them.",
            "You take two at a time. Could you not? You are spoiling my average.",
        ],
    )],
    ..SIMPLE
};

pub const THE_RIVAL_MAP: Quest = Quest {
    title: "The Rival Map",
    genre: Genre::Intrigue,
    giver: Roshan,
    requires: &[QuestId::NineHundredStepsDown],
    level: 14,
    offer: &[
        Them("Somebody is selling maps at the gate. For two silver coins. Ours costs forty."),
        You("And that worries you?"),
        Them(
            "Competition does not worry me. But two caravans bought that map, and neither of them has arrived. They both wanted to go to Salim. That is the safest road in the country.",
        ),
        Them(
            "Nasrin has bought one. She says that it is beautifully drawn. That worries me most of all.",
        ),
    ],
    accept: "I will follow the map.",
    stages: &[
        stage(
            "A cheap map is leading caravans astray. Nasrin has one. Ask her in the guild hall of Qaresh.",
            &[Receive(
                Nasrin,
                &[
                    You("May I see the map?"),
                    Them(
                        "Here. Look at the line. It gets thinner before every bend, as if it were taking a breath. One learns that only here. And it takes years.",
                    ),
                    You("So it is one of us."),
                    Them(
                        "I have only said that it is well drawn. I do not want to say any more. I have counted how many of us there are. It was a very short count.",
                    ),
                ],
                RivalMap,
            )],
        ),
        stage(
            "The map leaves the road at the third well and turns north. Follow it. It ends at the Dune Raiders' Camp, north-west of Qaresh.",
            &[
                Fight(
                    "Deal with the friendly people",
                    At(DuneRaidersCamp, (-4, -8)),
                    &[Bandit, Bandit, Bandit, BanditArcher],
                ),
                look(
                    "Search their tent",
                    Clue::Papers,
                    At(DuneRaidersCamp, (5, -7)),
                    "Two dozen maps, ready to be sold, and a letter in clumsy writing: 'The girl is well. She eats. Another twenty by the new moon, or she does not eat.' Next to it lies a child's drawing. It shows a fig tree.",
                ),
            ],
        ),
        stage(
            "Somebody is being blackmailed with a child, and draws fig trees. Farrokh, the copyist of the guild, has never been further than the fig tree at the gate. He is in the guild hall of Qaresh.",
            &[Talk(
                Farrokh,
                &[
                    You("You have a daughter."),
                    Them("You have seen her? Is she... no. Say it quickly."),
                    You("I have seen her drawing. She was not in the camp any more."),
                    Them(
                        "They take her along when they ride to the Scorpion Nest, in the south. To the water there. I have drawn that place a hundred times. I know every stone. I could not go. I got as far as the fig tree. Every night, I got as far as the fig tree.",
                    ),
                ],
            )],
        ),
        stage(
            "The raiders are holding Farrokh's daughter at the Scorpion Nest, south of Qaresh. Farrokh is coming along. He has never left the city before.",
            &[
                Fight(
                    "Free the girl",
                    At(ScorpionNest, (-4, -4)),
                    &[Bandit, Bandit, BanditArcher, Scorpion],
                ),
                look(
                    "Lift the tarpaulin",
                    Clue::Sack,
                    At(ScorpionNest, (5, -4)),
                    "Two eyes, very large. 'Papa does not go out,' says the girl. 'That is somebody else.' And then Farrokh is there, full of sand, without his hat, and for a while nobody says anything that one could write down.",
                ),
            ],
        ),
        stage(
            "The girl is safe. But two caravans have followed Farrokh's map. Roshan wants to know who drew it.",
            &[Decide(
                Roshan,
                &[
                    Them(
                        "I have run my fingers over it. I know whose line that is. I taught it to him. I want to hear it from you.",
                    ),
                    You("They had his daughter."),
                    Them(
                        "And nineteen people who wanted to go to Salim. He could have come to me. He sat there, four paces away, and said that the ink was poor. What do I do with a man like that?",
                    ),
                ],
                &[
                    reply(
                        "Let him stay. He should draw the road to Salim again, and walk it.",
                        "Every step. With a stone for each of the nineteen. He has been outside now, he says that the sky is higher than he had drawn it. Yes. Let him walk.",
                        To::End(0),
                    ),
                    reply(
                        "He cannot draw maps any more. People have to be able to trust them.",
                        "No. They do. I shall tell him myself. He will take the girl and go, and he will find the way. He has drawn it often enough. I am going to miss the breath before the bend.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "On the road to Salim stand nineteen new way-stones. By the last one, somebody has planted a fig tree. It is small, but it is the right one.",
            430,
            1000,
        ),
        ending(
            "Farrokh's desk is empty. Months later, a letter arrives, without a sender. Inside, there is a drawing by a child: a house, a fig tree, and a man in front of the door. Outside.",
            450,
            1000,
        ),
    ],
    company: &[fellow(
        Farrokh,
        3,
        3,
        &[
            "It is all so far apart. On paper, it is the width of a thumb.",
            "Is it always this loud? The wind?",
            "I am not looking up. Tell me when it is over.",
        ],
    )],
    ..SIMPLE
};

pub const THE_EDGE_OF_THE_PAPER: Quest = Quest {
    title: "The Edge of the Paper",
    genre: Genre::Exploration,
    giver: Roshan,
    requires: &[QuestId::TheRivalMap],
    level: 18,
    offer: &[
        Them(
            "Give me your hand. Here. This is Qaresh. Further up. Aldermark. Further. Frosthold. Further. What do you feel?",
        ),
        You("Nothing. Smooth paper."),
        Them(
            "That is where my wife went. Mahsa. She was the better one of us two. She said: one more sheet, and then we are finished. That was twenty-six years ago.",
        ),
        Them(
            "I did not go blind until later. Before that, I looked at that white spot for six years. I want to know how far she got. I can no longer do anything else with it, but I want to know.",
        ),
    ],
    accept: "I will go to the edge, and then a little further.",
    stages: &[
        stage(
            "Roshan's wife Mahsa disappeared in the far north twenty-six years ago, at the edge of the map. Ask old Aki at World's End, beyond Frosthold, about her.",
            &[Talk(
                Aki,
                &[
                    You("Did a mapmaker ever come through here?"),
                    Them(
                        "A woman with sand in her boots. Here! Sand! I laughed for a week. She asked what was behind my house. I said, nothing. She said: how wonderful.",
                    ),
                    You("Which way did she go?"),
                    Them(
                        "North-west, past the ships in the ice. I gave her my glove, she had only one. She said that she would send it back. I have been keeping the other one. One never knows.",
                    ),
                ],
            )],
        ),
        stage(
            "Mahsa went north-west, past the Frozen Fleet. Look for a trace of her there, at the very edge of the world.",
            &[
                Fight(
                    "Get past those who froze",
                    At(FrozenFleet, (-3, -5)),
                    &[Wight, Wight, Wight, Wight],
                ),
                look(
                    "Look at the nearest ship",
                    Clue::Tracks,
                    At(FrozenFleet, (4, -4)),
                    "Three notches in the railing, at the height of a hand, and an arrow. That is the sign of the wayfinders: I was here, I am well, I am going on. Next to it she has scratched a small fish. It is smiling. The arrow points to the White Maw.",
                ),
            ],
        ),
        stage(
            "The sign of Mahsa points east, to the White Maw. That is where the last sheet ends.",
            &[
                Fight(
                    "Get past the wolves",
                    At(WhiteMaw, (-5, -6)),
                    &[Wolf, Wolf, Wolf, Bear],
                ),
                find(
                    "Open the last cairn",
                    Clue::Box,
                    At(WhiteMaw, (5, -6)),
                    "It is built like the cairns around Qaresh, with the flat stone to the south. Inside lies a glove, and in the glove a tin. She sits next to it, upright, wrapped in everything that she had. She is looking north. There is nobody who looks less as if they had got lost.",
                    LastCairnNote,
                ),
            ],
        ),
        stage(
            "Mahsa got further than anybody before her, and she asks Roshan to leave the place white. He is waiting in the guild hall of Qaresh.",
            &[Decide(
                Roshan,
                &[
                    Them("You are walking slowly. So you have found her."),
                    You("She built a cairn. And she left you a letter."),
                    Them(
                        "Read it to me. No. Wait. Is it good? Is it in her voice? ... Once more, please. The part about the bad workmanship.",
                    ),
                    Them(
                        "Here is the pen. I cannot see where the spot is. You have to do it, or not do it.",
                    ),
                ],
                &[
                    reply(
                        "I leave it white.",
                        "She was always right about that sort of thing. It annoyed me so much. Give me your hand again. There. Smooth. That is her, then. That is the finest place on the whole map.",
                        To::End(0),
                    ),
                    reply(
                        "I draw the cairn, and nothing else.",
                        "One stroke. So that people know that somebody was there. Not what she saw. Only that she did. Yes. She will be cross with me. I am looking forward to it.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "On the great map, there is a white spot in the far north. Every apprentice asks whether that is a mistake. The Master of Ways says: 'No. That is the best part.' That is you.",
            540,
            1500,
        ),
        ending(
            "On the great map, there is a single cairn in the far north, and next to it a small fish. It is smiling. You are Master of Ways now, and nobody has ever asked you for the way there.",
            540,
            1500,
        ),
    ],
    ..SIMPLE
};
