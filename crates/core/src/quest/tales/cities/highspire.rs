//! Ten quests that begin in Highspire or close to it.

use crate::quest::tales::prelude::*;

pub const WHAT_THE_PORTERS_CARRY: Quest = Quest {
    title: "What the Porters Carry",
    genre: Genre::Intrigue,
    giver: Jorunda,
    hails: true,
    level: 8,
    offer: &[
        Them(
            "You carry your own pack. Good. Then you can stop a moment. Nobody else who came through this gate has.",
        ),
        You("Why are the baskets lying on the ground?"),
        Them(
            "Because we put them down. Hemmo went under the snow at the Frozen Falls six days ago, with a crate on his back. The bursary wrote: loss of one crate, loss of one carrying frame.",
        ),
        You("And Hemmo?"),
        Them(
            "That is the question. Nothing goes up these steps until they write his name. And I want to know who sent him by the falls. That path was closed.",
        ),
    ],
    accept: "I will find out who sent him.",
    scene: &[
        (Clue::Sack, At(Highspire, (5, -38))),
        (Clue::Box, At(Highspire, (6, -40))),
        (Clue::Sack, At(Highspire, (-4, -37))),
    ],
    stages: &[
        stage(
            "The porter Hemmo died on a closed path, and the bursary only counted his crate. Ask the bursar and old Osk in the porters' store, and look for the waybill there.",
            &[
                Talk(
                    Crispian,
                    &[
                        You("A porter died at the Frozen Falls. Who sent him there?"),
                        Them(
                            "The work sent him. It is in the books: one crate of lenses for the Faculty of Stars. A bitter loss. They cannot be replaced before summer.",
                        ),
                        You("The path was closed."),
                        Them(
                            "The path was open. The snow warden signs for it, not I. If old Ubbe over in Cloudrest forgets to hang up his red board, then ask old Ubbe.",
                        ),
                    ],
                ),
                Talk(
                    Osk,
                    &[
                        You("Did Hemmo know that the path was closed?"),
                        Them(
                            "He went by the board, like all of us. Red board, stay home. No board, go. There was no board.",
                        ),
                        You("The waybill would have told him more."),
                        Them(
                            "It would, if one of us could read it. Funny, is it not? A whole city of teachers. In forty-one years, not one of them has asked.",
                        ),
                    ],
                ),
                find(
                    "Look for the waybill",
                    Clue::Papers,
                    Room(Highspire, Warehouse, 0, (-4, 2)),
                    "Two hundred slips hang on nails along the wall. One of them has a line of red ink at the bottom. Double pay, for a single crate.",
                    PorterWaybill,
                ),
            ],
        ),
        stage(
            "The waybill says that the path by the Frozen Falls was open. Look at the place where Hemmo died, north of the city.",
            &[
                find(
                    "Dig for the crate",
                    Clue::Box,
                    At(FrozenFalls, (-2, -1)),
                    "A carrying frame, and under it the crate, strapped down with great care. There are no lenses in it. There is plum wine, twelve bottles, packed in straw. He had wrapped his own coat around it, against the frost.",
                    PlumWine,
                ),
                look(
                    "Examine the post by the path",
                    Clue::Tracks,
                    At(FrozenFalls, (2, -2)),
                    "A post with two iron hooks. A red board hangs from them, as it should. But it hangs the wrong way round, and there is old snow below it and none on top. Somebody put it back after the avalanche.",
                ),
            ],
        ),
        stage(
            "Hemmo died for twelve bottles of plum wine, and somebody took down the red board and hung it up again. Ubbe, the snow warden, lives in Cloudrest.",
            &[Talk(
                Ubbe,
                &[
                    You("The bursar says that you forgot your red board."),
                    Them(
                        "I hung it up with these hands, and then I rang the bell three times. Forty winters. I have forgotten my wife's birthday. I have never forgotten that board.",
                    ),
                    You("Somebody took it down."),
                    Them(
                        "The week before, a clerk was here. Thin lad, ink on his cuffs, Pennick. He asked what it costs to take a board down for two days. I told him: usually a man.",
                    ),
                    You("What did he say?"),
                    Them("He wrote it down."),
                ],
            )],
        ),
        stage(
            "Pennick, a clerk of the bursary, asked about the board. He has a room in the south-east of Highspire, not far from the gate.",
            &[Receive(
                Pennick,
                &[
                    You("What does it cost to take down a red board, Pennick?"),
                    Them(
                        "I have not slept since. I hung it up again. I thought, if I hang it up again quickly, then. I do not know what I thought.",
                    ),
                    You("Who told you to do it?"),
                    Them(
                        "Here. I was supposed to burn it. It was for the Rector's midwinter feast. She does not even drink.",
                    ),
                    Them(
                        "And ask at the gate who gave him the load. I only took down a board. Somebody looked Hemmo in the face that morning. She knew. Ubbe's bell can be heard all the way down there.",
                    ),
                ],
                OrderForTheBoard,
            )],
        ),
        stage(
            "The bursar had the board taken down. But the waybill is marked with a J, and the bell was heard at the gate. Speak to Jorunda.",
            &[Decide(
                Jorunda,
                &[
                    You("The bursar had the board taken down, for wine. And you heard the bell."),
                    Them("Three times. Yes."),
                    You("You allotted the load."),
                    Them(
                        "His girl needs a winter coat. He asked me for the double pay, and I thought, he is quick, he knows the falls. I gave it to him as a favour. Then I put down my basket and shouted at everybody else.",
                    ),
                    Them("You are going up to the Rector now. Will you say that as well?"),
                ],
                &[
                    reply(
                        "I will say all of it. The board, the wine and you.",
                        "Good. I have been waiting for somebody to ask me. It seems that we are no better at asking than they are.",
                        To::Stage(5),
                    ),
                    reply(
                        "I will tell her about the board. Your part is yours to carry.",
                        "I can carry a lot. They used to praise me for it. Go, then. Get him his name.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Put a bottle of the wine on the Rector's table and tell her everything.",
            &[Hand(
                Quintilla,
                &[
                    You(
                        "This is what Hemmo carried. Not lenses. Wine for your feast. The bursar had the closed path opened for it, and the speaker of the porters let him go although she had heard the bell.",
                    ),
                    Them("She let you tell me that?"),
                    You("She asked me whether I would."),
                    Them(
                        "Then there is one honest person at that gate, and I have none in this hall. Crispian, put down your pen. No. Pick it up again. Write: Hemmo. And then you will go down there and ask them for the other names.",
                    ),
                ],
                PlumWine,
            )],
            To::End(0),
        ),
        stage_to(
            "Put a bottle of the wine on the Rector's table and tell her about the board.",
            &[Hand(
                Quintilla,
                &[
                    You(
                        "This is what Hemmo carried. Not lenses. Wine for your feast. Your bursar had the closed path opened for it.",
                    ),
                    Them(
                        "I do not drink. I have told him so for eleven years. He has it poured for the deans, so that they vote before they fight.",
                    ),
                    You("His name was Hemmo."),
                    Them(
                        "Hemmo. Crispian, write it down. In the book, not on a slip. And tell the speaker of the porters that she has won. She must be a remarkable woman.",
                    ),
                ],
                PlumWine,
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "There is a stone by the gate now with two hundred and six names on it. Jorunda reads the first line aloud to every new porter: 'If you hear the bell, put it down.' The bursar carries a crate up the steps each morning, until spring.",
            260,
            430,
        ),
        ending(
            "The porters got their name in the book and a third more pay. They carried Jorunda through the city on their shoulders. People say that she wept for joy.",
            300,
            390,
        ),
    ],
    ..SIMPLE
};

pub const ONE_STAR_SHORT: Quest = Quest {
    title: "One Star Short",
    genre: Genre::Mystery,
    giver: Seraphine,
    level: 9,
    offer: &[
        Them(
            "Can you count to seven? Then you are ahead of my faculty. The Ploughman has seven stars. I have drawn him a hundred times.",
        ),
        You("And?"),
        Them(
            "The new chart came back from the copyists with six. The Widow's Candle is gone from his left hand. I asked. They say that it was never there. All of them, in the same words.",
        ),
        You("And what do your eyes say?"),
        Them(
            "I saw it last night, over the roof of the inn. The Dean says that my eyes need rest. I want to know whether I am going mad. It would be a relief, in a way.",
        ),
    ],
    accept: "I will find your star.",
    stages: &[
        stage(
            "A star is missing from the newest chart of Highspire, and everybody denies that it ever existed. Look at the chart, and ask the copyist in the library tower and the smith who grinds the lenses.",
            &[
                look(
                    "Examine the new chart",
                    Clue::Papers,
                    Room(Highspire, Tower, 0, (-3, 4)),
                    "The Ploughman has six stars. Where his left hand should be, the parchment is a little thinner and a little whiter than elsewhere. Somebody has scraped there, very gently, with a sharp knife.",
                ),
                Talk(
                    Pellegrin,
                    &[
                        You("What became of the Widow's Candle?"),
                        Them("There is no such star. There never was. I have sworn to it."),
                        You("When?"),
                        Them("On Tuesday."),
                        You("You were asked to swear that something never existed?"),
                        Them(
                            "It did strike me as unusual. But it was a short oath, and there was cake.",
                        ),
                    ],
                ),
                Talk(
                    Irmhild,
                    &[
                        You(
                            "You grind the lenses for the Faculty of Stars. Is there anything wrong with the great one?",
                        ),
                        Them(
                            "There had better not be. Well. There is a speck on it, as grey as a louse. I ground it in myself, a month ago. Dean Adelhard told me to the hair where he wanted it.",
                        ),
                        You("Did he say what it was for?"),
                        Them(
                            "For taking aim, he said. Paid double and carried the lens home himself. Now that I say it out loud, who aims at a star?",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The Dean had the star scraped off the chart and hidden behind a speck on the lens. An astronomer whom he dismissed lives in a hut north of the city.",
            &[
                Talk(
                    Melchior,
                    &[
                        You("Have you seen the Widow's Candle?"),
                        Them(
                            "Have I seen it? Turn around. No, higher. There. And now tell me that I need rest.",
                        ),
                        You("It is brighter than I expected."),
                        Them(
                            "It is brighter than yesterday. That is not a star, friend. Stars stay where they are. That is a visitor, and it has been here before. It is all in my book, if you can read a slanting hand.",
                        ),
                    ],
                ),
                find(
                    "Read Melchior's night book",
                    Clue::Papers,
                    Room(AstronomersHut, House, 0, (1, 3)),
                    "It lies beside the bed, with a pen stuck in it like a knife. One hundred and twelve nights, and the writing grows larger as the star does.",
                    MelchiorNightBook,
                ),
            ],
        ),
        stage(
            "The Candle has been seen before. Somebody scratched a record of it into a wall at the Old Observatory, in the far north-east.",
            &[look(
                "Search the walls of the observatory",
                Clue::Glint,
                At(OldObservatory, (-2, 3)),
                "A star with a tail, four times, one below the other. Ninety years lie between each and the next. Under the last one are strokes, in neat groups: eighty-one. Beside them, in another hand and cut much deeper: 'AND TEN MORE. ASK WHO.'",
            )],
        ),
        stage(
            "The light comes back every ninety years, and the last time somebody counted eighty-one of something. Dean Adelhard must know. Search his tower in the north-west.",
            &[find(
                "Search the Dean's desk",
                Clue::Papers,
                Room(Highspire, Tower, 2, (-3, 4)),
                "Under the blotter lies a letter that was begun four times. Beside it stands a pair of slippers, very small and very old, in a glass case.",
                AdelhardDraft,
            )],
        ),
        stage(
            "Adelhard hid the star because eighty-one people walked out onto the ice the last time it came. He stands at his window. Speak to him.",
            &[Decide(
                Adelhard,
                &[
                    You("I have read the letter that you did not send."),
                    Them(
                        "Then you know why. My grandmother told it to me instead of fairy tales. They saw the light grow, and lost their minds, and went to meet it. Students, most of them. Singing.",
                    ),
                    You("The wall says ninety-one."),
                    Them("Ninety-one? No. Eighty-one. It is always eighty-one. What ten?"),
                    Them(
                        "It does not matter. I cannot take it out of the sky. But people here do not look up. They look at the chart. Let me have that. Let it pass.",
                    ),
                ],
                &[
                    reply(
                        "Put it back on the chart. People who have been warned can hold on to each other.",
                        "Hold on to each other. In this city? Well. Somebody would have to begin with it. Tell her to draw it in. Tell her that there is nothing wrong with her eyes.",
                        To::Stage(5),
                    ),
                    reply(
                        "Then let it pass in silence. I will speak to Seraphine.",
                        "Be kind to her. She is the best that I have ever had. That is why I had to tell her that she was tired.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "The Candle may go back on the chart. Tell Seraphine.",
            &[Talk(
                Seraphine,
                &[
                    You(
                        "The Dean had it scraped off. He was afraid. Draw it in again, and write beside it what it is.",
                    ),
                    Them(
                        "He was afraid, and so he told me that I was ill. I shall need a moment to be angry. Then I shall need the large brush.",
                    ),
                    Them("Seven. Look at him. He has his hand back."),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "You promised the Dean to let the star pass in silence. Seraphine is waiting for an answer.",
            &[Talk(
                Seraphine,
                &[
                    You("There is no seventh star. The Dean is right. You should rest."),
                    Them("I see. You looked, then? With your own eyes?"),
                    You("I looked."),
                    Them(
                        "You are not looking at me while you say that. Here is your money. I shall draw the Ploughman with six. He can do his work with one hand, I suppose. Many people do.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "On the brightest night, all of Highspire stood on the roofs. They had tied themselves together with washing lines, just in case. Nobody went anywhere. Adelhard held the end of the rope.",
            250,
            440,
        ),
        ending(
            "The light grew, and faded, and nobody spoke of it, although everybody had two shadows for a week. Seraphine no longer signs her charts.",
            320,
            380,
        ),
    ],
    ..SIMPLE
};

pub const NINETY_YEARS_OVERDUE: Quest = Quest {
    title: "Ninety Years Overdue",
    genre: Genre::Mystery,
    giver: Hieronymus,
    requires: &[QuestId::OneStarShort],
    level: 11,
    offer: &[
        Them(
            "This lay before my door this morning, wrapped in oilcloth. It was lent ninety years ago. I have worked out the fine. It comes to roughly one horse.",
        ),
        You("At least it came back."),
        Them(
            "It came back longer. We lent out forty pages. Now it has sixty-one. And the borrower is entered as Ithriel, of the Fourteenth Tower.",
        ),
        You("There are thirteen towers."),
        Them(
            "So they say. I have been saying it for fifty years. This morning I went outside and counted.",
        ),
    ],
    accept: "Let me see the book.",
    stages: &[
        stage(
            "A book has come back to the library of Highspire after ninety years, with twenty-one new pages.",
            &[Receive(
                Hieronymus,
                &[Them(
                    "Here. Read the end. I have read it twice and then locked the door, and I do not know why I locked it.",
                )],
                OverdueBook,
            )],
        ),
        stage(
            "Ithriel writes that the eighty-one were not mad. Look into the tower that nobody counts, in the far north-east corner of the city. The monks pray for the dead, and the innkeeper sees every stranger.",
            &[
                look(
                    "Search the uncounted tower",
                    Clue::Ashes,
                    Room(Highspire, Tower, 13, (-3, 4)),
                    "The shelves are empty, and there is a lighter patch over the door where a name used to be. On the back of the lowest shelf somebody has kept a list: 'coats, 81. Asked for, in writing. Refused. Asked again. Refused.'",
                ),
                Talk(
                    Odilo,
                    &[
                        You("Who prays for the eighty-one who walked out onto the ice?"),
                        Them(
                            "We do. Every year, one prayer for each of them. The university pays for it. They lie in our ossuary in the south-east, with all honours.",
                        ),
                        You("Have you seen them there?"),
                        Them(
                            "I have seen the wall with the shrouds behind it. One does not count the dead, friend. One trusts that somebody has.",
                        ),
                    ],
                ),
                Talk(
                    Fridolin,
                    &[
                        You("Did somebody arrive last night with a book in oilcloth?"),
                        Them(
                            "A lad with a sledge. He had one soup and two questions: where the library was, and whether his great-grandmother would have to pay. He smelled of lamp oil from top to toe.",
                        ),
                        You("Did he say where he was from?"),
                        Them(
                            "He did not have to. There is only one house on the whole southern road where they burn that much oil. Last Lantern.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The book was brought from Last Lantern, the last house on the road to the south-west.",
            &[
                Talk(
                    Sunniva,
                    &[
                        You("You had a book returned to Highspire."),
                        Them(
                            "I did. Is it about the fine? I promised it to her when I was nearly seventy, and then I kept it for another twenty-four years. I read slowly, and I did not want to be finished.",
                        ),
                        You("You knew Ithriel."),
                        Them(
                            "She came looking for the others and found me under the table, four years old. My mother kept the lantern. They had come through, eighty-one of them with chattering teeth, and she went along to cook for them.",
                        ),
                        Them(
                            "When I saw that light in the sky again, I knew that it was due. Did they count my mother? They never counted my mother.",
                        ),
                    ],
                ),
                look(
                    "Look at Ithriel's room",
                    Clue::Papers,
                    Room(LastLantern, House, 0, (1, 3)),
                    "A bed, a gown with thirteen patches, and a mason's hammer that is worn down to half its size. She has drawn a map on the wall. It leads west across the ice, to a place called the Graves of the First. An arrow points to it: 'behind the old ones'.",
                ),
            ],
        ),
        stage(
            "Ithriel buried somebody in the Pale Waste. But the monks say that the eighty-one lie in their ossuary, south-east of Highspire.",
            &[look(
                "Look behind the shrouds",
                Clue::Bones,
                At(MonksOssuary, (1, -2)),
                "Eighty-one niches, eighty-one bundles in fine linen. You open one, and then another. Old examination papers, rolled up tightly and tied with cord. Not one of them is a person. They have been prayed for every year.",
            )],
        ),
        stage(
            "The ossuary is full of paper. Ithriel's map leads to the Graves of the First, far out in the Pale Waste in the west.",
            &[
                Fight(
                    "Defeat the old dead",
                    At(GravesOfTheFirst, (-2, 1)),
                    &[Wight, Wight, Wight, Wight],
                ),
                find(
                    "Search behind the old graves",
                    Clue::Bones,
                    At(GravesOfTheFirst, (2, -2)),
                    "Row upon row of cairns, each one built by the same hands. You count ninety-one. One more stands apart, built by somebody less skilled and with more love. A slate leans against it.",
                    RollOfNinetyOne,
                ),
            ],
        ),
        stage(
            "The Rector of those days sent them out to measure the light, without coats, and called them mad afterwards. Ithriel was struck from the rolls because she said so. Hieronymus is waiting.",
            &[Decide(
                Hieronymus,
                &[
                    You(
                        "There were ninety-one. Nobody was mad. They were sent, and the only one who spoke up was struck from the rolls.",
                    ),
                    Them(
                        "And I have told visitors about the mad students for fifty years. I do the voices.",
                    ),
                    You("The names are on this slate."),
                    Them(
                        "The university lives on gifts. There are families who give because we prayed so nicely. The open shelf will cost us our firewood for a winter or two. Or I put it among the legends, for whoever looks. Where does it go?",
                    ),
                ],
                &[
                    reply(
                        "On the open shelf. And read the names aloud, all ninety-one.",
                        "In the hall, then, tonight. Ninety-two. She has a stone too. And I shall waive the fine, I think. No. I shall pay it.",
                        To::End(0),
                    ),
                    reply(
                        "Among the legends. It has waited for ninety years, and the living need the wood.",
                        "That is what I would have said. I had hoped that you would say something else. Shelf nineteen, at the very bottom. I shall leave a lamp there.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "It was a cold winter in Highspire, and the scholars wore their blankets to the lectures. Over the door of the fourteenth tower there is a name again. Sunniva came in person, on the sledge, to hear them read out a cook.",
            270,
            450,
        ),
        ending(
            "The stoves stayed warm. Once in a while a student comes up from shelf nineteen, very pale, and asks how many towers there are. Hieronymus always answers: 'Count them.'",
            320,
            410,
        ),
    ],
    ..SIMPLE
};

pub const NOBODY_PASSES_TWICE: Quest = Quest {
    title: "Nobody Passes Twice",
    genre: Genre::Exploration,
    giver: Ignace,
    level: 8,
    offer: &[
        Them(
            "There is an examination here that nobody has ever passed twice. One question, three places. I passed it thirty years ago. The statutes say that the master must sit it again.",
        ),
        You("Then sit it."),
        Them(
            "Look at my knees. I need somebody to walk to the three places and tell me what stands there today. That is the question, you see: what stands there?",
        ),
        You("That sounds easy."),
        Them("Everybody says so. The first time."),
    ],
    accept: "I will walk it for you.",
    stages: &[
        stage(
            "Ignace needs somebody to walk to the three stations of his examination. He has kept his old paper.",
            &[Receive(
                Ignace,
                &[Them(
                    "My answers from back then, so that you know what to look for. They gave me a gold star. You will find everything as it is written there, I should think. Stone does not run away.",
                )],
                IgnaceOldPaper,
            )],
        ),
        stage(
            "Look at the three stations: Terrace Farm in the south-east, the Frozen Falls in the north and the Old Observatory in the north-east. Compare them with Ignace's paper.",
            &[
                look(
                    "Count the terraces",
                    Clue::Plant,
                    At(TerraceFarm, (-2, -5)),
                    "Nine, not fourteen. Below them lies a slope of rubble with young birches in it. The stones of the lowest wall have been laid, torn away and laid again. There is fresh moss on them, and there are fresh fingerprints in the clay.",
                ),
                Talk(
                    Wiebka,
                    &[
                        You(
                            "Thirty years ago, a young man wrote down what stands here. A woman at the wall, laughing.",
                        ),
                        Them(
                            "With a gown and a little notebook? I remember. I was not laughing. I was howling like a dog. We had buried my father, and every autumn I had to watch them walk past with their notebooks.",
                        ),
                        You("Why did that hurt?"),
                        Them(
                            "I had sat for that school myself, ten years before him. They never even wrote to me. He looked at me, he wrote something down, and he raised his hat. He could have asked.",
                        ),
                    ],
                ),
                look(
                    "Look at the falls",
                    Clue::Glint,
                    At(FrozenFalls, (1, 1)),
                    "'Frozen through. Nothing moves.' You take off your cap and lay your ear against the ice. Far inside, something is rushing down without a pause. It must have been doing so for a thousand years.",
                ),
                look(
                    "Look at the observatory",
                    Clue::Ashes,
                    At(OldObservatory, (2, 1)),
                    "'Nobody comes here any more.' The ashes are warm. A cushion lies on the stone bench, worn through in the middle, and the old brass has been polished by somebody who comes here often and loves it.",
                ),
            ],
        ),
        stage(
            "Nothing at the three stations is as Ignace described it. Most of it never was. Bring him your answer.",
            &[Decide(
                Ignace,
                &[
                    You(
                        "Nine terraces. Water behind the ice. Somebody keeps a fire at the observatory. And the woman was not laughing.",
                    ),
                    Them("She was. I can see her before me."),
                    You("She had buried her father. She says that you could have asked."),
                    Them(
                        "They gave me a star for that. Thirty years I have sat here and marked other people's answers. And now? I go in at noon. What do I say?",
                    ),
                ],
                &[
                    reply(
                        "Say that you were wrong, and that you did not walk there yourself.",
                        "Then I shall fail. In front of everybody whom I have ever failed. Hm. You know, my knees feel better already.",
                        To::End(0),
                    ),
                    reply(
                        "Say what I have told you. Nobody will know who walked it.",
                        "Nine, water, fire, weeping. I can remember that. I have always been good at remembering. That was the trouble, I suppose.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Ignace failed, like everybody before him. Then the examiners asked each other what they themselves had written, and it grew very quiet. They kept him on. He now asks a second question: 'Are you sure?'",
            130,
            260,
        ),
        ending(
            "For the first time in the history of Highspire, somebody passed twice. There was a feast. Ignace sat at the head of the table and did not lay a hand on his second star.",
            160,
            210,
        ),
    ],
    ..SIMPLE
};

pub const THE_ECHO_COMES_FIRST: Quest = Quest {
    title: "The Echo Comes First",
    genre: Genre::Rescue,
    giver: Saelwyn,
    level: 7,
    offer: &[
        Them(
            "In the Echo Caverns, the echo answers before one calls. My assistants have heard it. In four hundred years of my art, nobody has described anything like it.",
        ),
        You("And you want me to go and call?"),
        Them(
            "I want you to go and keep quiet. Bring me their notes, they left them there in their excitement. And ask in Cloudrest. The villagers have been going there for a week to put questions to it.",
        ),
    ],
    accept: "I will go and listen.",
    stages: &[
        stage(
            "An echo in the Echo Caverns, east of Highspire, answers before one calls. Find the notes of Saelwyn's assistants there, and ask in Cloudrest who has heard it.",
            &[
                Talk(
                    Mirte,
                    &[
                        You("Have you heard the echo?"),
                        Them(
                            "I have! Two coppers they wanted, at the entrance. I was going to ask whether my sister would marry. And before I had opened my mouth, it said: 'Help me.' My sister! To the letter!",
                        ),
                        You("And what did you do?"),
                        Them(
                            "I told her not to marry him. It is uncanny, is it not? Although on the last day there was nothing at all any more. I asked for my coppers back.",
                        ),
                    ],
                ),
                find(
                    "Look for the notes",
                    Clue::Papers,
                    Cave(EchoCaverns, 1),
                    "Two folding chairs, a tea kettle and a notebook. Everything that the echo said is written down with the day and the hour. You read it once. Then you start to run.",
                    ListeningNotes,
                ),
            ],
        ),
        stage(
            "That is no echo. Somebody has been lying in the caverns for a week, calling for help.",
            &[
                Fight(
                    "Fight your way into the depths",
                    Cave(EchoCaverns, 3),
                    &[Spider, Spider, Spider, Wight],
                ),
                Talk(
                    Jostein,
                    &[
                        Them(
                            "If you are going to ask me whether you will be rich, then the answer is no.",
                        ),
                        You("I have come to get you out."),
                        Them(
                            "My leg is broken. I went after a goat. I called, and there were people up there, I heard them. They were whispering. One of them said: 'Magnificent.'",
                        ),
                        You("They thought that you were an echo."),
                        Them(
                            "I thought that I was dead. I have been thinking it over for days. Give me your shoulder. And the goat comes too.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Jostein the goatherd is out of the cave. Saelwyn is still waiting for her echo.",
            &[Talk(
                Saelwyn,
                &[
                    You("Your echo is called Jostein. He has a broken leg and a goat."),
                    Them("No. They wrote that it was growing weaker. They wrote that it sang."),
                    You("It did. He was trying not to fall asleep."),
                    Them(
                        "I have spent my life teaching people to listen, and I have raised two who can hear everything except for a man. The lecture is tonight. It will take place. He shall sit in the first row, and they shall read it to him.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "The two assistants read all seven days aloud. At 'please' one of them could not go on. Jostein got up on his crutch and finished the sentence. They carry his firewood now.",
        150,
        240,
    )],
    ..SIMPLE
};

pub const A_GRUDGE_IN_TWO_VOLUMES: Quest = Quest {
    title: "A Grudge in Two Volumes",
    genre: Genre::Treasure,
    giver: Wolfhart,
    level: 9,
    offer: &[
        Them(
            "Two hundred years ago, our founder Bertram lent a ladder to the Faculty of Numbers. It was never returned. Since then, we have not spoken to them, except to insult them.",
        ),
        You("You want me to look for a ladder."),
        Them(
            "It is a matter of principle. They say that Bertram hid it himself, to make them look bad. Find it, and we have won. Three of my students are lame from this quarrel. It must not have been for nothing.",
        ),
    ],
    accept: "I will look for your ladder.",
    stages: &[
        stage(
            "The Faculties of Stone and Numbers have quarrelled over a ladder for two hundred years. Wolfhart has the insults of his founder. The answers must be with Dean Corisande, in the north of the city.",
            &[
                Receive(
                    Wolfhart,
                    &[Them(
                        "Volume one. Everything that Bertram nailed to the door of the hall. We read from it at weddings. Note the style.",
                    )],
                    InsultsOfBertram,
                ),
                Talk(
                    Corisande,
                    &[
                        You("I am looking for a ladder."),
                        Them(
                            "Of course you are. It was returned. We have a receipt, and they say that it is forged, and we say that they cannot read. I have been doing this for sixty years. One does get tired.",
                        ),
                        You("Did anybody ever try to make peace?"),
                        Them(
                            "Odalys herself, they say, when she was old. She stood up in the hall and began to laugh and could not go on. They led her out. Volume two is on the shelf. Help yourself.",
                        ),
                    ],
                ),
                find(
                    "Take the second volume",
                    Clue::Papers,
                    Room(Highspire, Tower, 3, (-3, 4)),
                    "The answers of Magistra Odalys. The first letter of every notice is drawn in red, and now that you think of it, so it is in volume one. Each has been copied faithfully for two hundred years, and nobody has ever asked why.",
                    InsultsOfOdalys,
                ),
            ],
        ),
        stage(
            "Read the red letters from top to bottom. Bertram's say FALLS. Odalys' say NOON. They were not insults at all. They were appointments.",
            &[find(
                "Search at the Frozen Falls",
                Clue::Box,
                At(FrozenFalls, (3, -1)),
                "Behind the ice there is a dry ledge, with room for two and a place for a fire. A ladder leans there. It has three rungs. On the topmost one stands a tin box with a letter in it.",
                OdalysLastLetter,
            )],
        ),
        stage(
            "Bertram and Odalys loved each other, and hid it behind a quarrel that outlived them. Wolfhart wants to hear about his ladder.",
            &[Decide(
                Wolfhart,
                &[
                    You("I have found it. It has three rungs."),
                    Them("Three? One cannot reach anything with that."),
                    You("No. I do not think that it was ever meant for that."),
                    Them(
                        "You are making a strange face. What else did you find? Will it win us the quarrel?",
                    ),
                ],
                &[
                    reply(
                        "Read this. And then go and read it to Corisande.",
                        "They. At noon. Oh, you old goat. And three of mine are lame. Give me my coat. No, the good one.",
                        To::End(0),
                    ),
                    reply(
                        "Nothing else. Only a ladder, rotten through. Nobody has won.",
                        "Thank the stones. I was afraid that it might be over. What would I have said to her at the midwinter feast? I have been working on something since autumn.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "The two deans read the letter together, at noon, with the door closed. The Faculties of Stone and Numbers have made peace. They are now both at odds with the Faculty of Law.",
            150,
            250,
        ),
        ending(
            "The grudge is now in its third volume. The newest notice is by Corisande, and it is quite good. Nobody but you has noticed that its first letters are red.",
            160,
            230,
        ),
    ],
    ..SIMPLE
};

pub const FORTY_YEARS_IN_THE_POST: Quest = Quest {
    title: "Forty Years in the Post",
    genre: Genre::Delivery,
    giver: Benedikta,
    requires: &[QuestId::NobodyPassesTwice],
    level: 9,
    offer: &[
        Them(
            "After that business with Master Ignace, I was told to put the old rolls in order. So I moved the large cabinet. Nobody had ever moved the large cabinet.",
        ),
        You("And what was behind it?"),
        Them(
            "A dead mouse, a spoon and a letter. Sealed, paid for and never sent. The rule says that what is paid for must be delivered. It does not say within what time.",
        ),
    ],
    accept: "I will deliver it.",
    stages: &[
        stage(
            "Behind a cabinet of the Registry lay a letter that should have been sent forty years ago.",
            &[Receive(
                Benedikta,
                &[Them(
                    "To a W. Larkstone, at Last Lantern. The ink is my predecessor's. He was a very thorough man. It is the only thing that he ever lost, as far as we know. I have begun to look under the other cabinets.",
                )],
                LateAdmission,
            )],
        ),
        stage(
            "The letter is addressed to W. Larkstone at Last Lantern, in the south-west.",
            &[Talk(
                Sunniva,
                &[
                    You("I have a letter for somebody by the name of Larkstone."),
                    Them(
                        "There have been no Larkstones here since the roof fell in. The father was a hard man. The girl did sums on the barn door with a piece of coal. She walked up to the city once, for an examination, and sang all the way.",
                    ),
                    You("What became of her?"),
                    Them(
                        "She waited for the post. All autumn she stood by my lantern. When the snow came, her father said: there you are. So she married up to the terraces. Wiebka. She has never sung again, that I know of.",
                    ),
                ],
            )],
        ),
        stage(
            "W. Larkstone is Wiebka of Terrace Farm. She has believed for forty years that Highspire never wrote to her.",
            &[Decide(
                Wiebka,
                &[
                    You("This is for you. It had fallen behind a cabinet."),
                    Them(
                        "Larkstone. Nobody has called me that since I had two good knees. Hold it, my hands are all clay. No. Read it to me.",
                    ),
                    You("You passed. With distinction. First of your year."),
                    Them(
                        "First. My father died thinking that I had made a fool of him. I thought so too. I have built these walls for forty years, and every stone of them I have worked out in my head.",
                    ),
                    Them(
                        "'Kindly reply before the first snow.' Well, stranger. What does one reply to that?",
                    ),
                ],
                &[
                    reply(
                        "That you accept. They owe you a bed, a gown and candles.",
                        "At fifty-eight! They will laugh. Let them. I can hold up a mountainside with dry stone, and I should like to know why it works. Keep the paper. I know what it says now.",
                        To::Stage(3),
                    ),
                    reply(
                        "That you have found something better.",
                        "Something better. Nine terraces and a bad back. Yes. Do you know, I believe that is even true. Tell them in exactly those words. And keep the paper. I have been angry at it for long enough.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "Wiebka accepts her place. Tell the Registrar.",
            &[Talk(
                Benedikta,
                &[
                    You("W. Larkstone accepts. She starts tomorrow."),
                    Them("The reply was due before the first snow."),
                    You("Which one?"),
                    Them(
                        "It does not say. It really does not say. Oh, that is a beautiful gap. Bed, gown, candles. The Faculty of Numbers will scream. Here, for your trouble, and let me shake your hand.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Wiebka declines. Tell the Registrar.",
            &[Talk(
                Benedikta,
                &[
                    You("W. Larkstone thanks you. She has found something better."),
                    Them(
                        "Better? Than Highspire? Nobody has ever. We do not even have a form for it. What did she find?",
                    ),
                    You("Nine terraces and a bad back."),
                    Them(
                        "I shall write it down just like that. And then I think that I shall sit here for a moment. I came here at seventeen, you know. Nobody asked me either.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Three days a week, an old woman with clay under her nails sits in the first row of the Faculty of Numbers. She has corrected the Dean twice. On the steps she sings, badly and loudly.",
            120,
            260,
        ),
        ending(
            "The only refusal that Highspire ever received hangs framed in the Registry. Every cabinet in the city has been moved since. There were eleven more letters.",
            150,
            240,
        ),
    ],
    ..SIMPLE
};

pub const SIX_WOLVES_TOO_MANY: Quest = Quest {
    title: "Six Wolves Too Many",
    genre: Genre::Hunt,
    giver: Tiburtius,
    level: 7,
    offer: &[
        Them(
            "I have published a book. 'The Wolves of the Shattered Peaks, Thirty-Four in Number.' Nine years of work. Yesterday I counted again. Forty.",
        ),
        You("Then write a new book."),
        Them(
            "Do you know what binding costs? No. It is either the book or the wolves. Six of them. And please have a look at the Howling Den in the west. That is where I always sat and counted.",
        ),
    ],
    accept: "Six wolves. Your book is safe.",
    stages: &[
        stage(
            "Tiburtius has counted six wolves more than his book allows. Kill six, and look at his old seat at the Howling Den, west of the city.",
            &[
                Kill(Wolf, 6),
                look(
                    "Look at the Howling Den",
                    Clue::Tracks,
                    At(HowlingDen, (-1, -1)),
                    "A flat stone with a good view, and pencil strokes on the rock beside it: thirty-four, in groups of five. Around the stone the snow is trodden flat, by paws. They sat here in a half circle, night after night, and looked at whoever was sitting there.",
                ),
            ],
        ),
        stage(
            "Six wolves fewer. Tell Tiburtius at the market of Highspire.",
            &[Talk(
                Tiburtius,
                &[
                    You(
                        "Six. Your book is right again. But they were sitting around you, Tiburtius. Every night. In a half circle.",
                    ),
                    Them("In a half circle? How many?"),
                    You("All of them, by the look of it."),
                    Them(
                        "Nine years, and not one of them bit me. I thought that I was watching them. Oh dear. And now there are six seats empty, and they will want to know why. I do not think that I shall go back. Here. Take it. Take it all.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(95, 150)],
    ..SIMPLE
};

pub const A_TOLL_IN_GOOD_VERSE: Quest = Quest {
    title: "A Toll in Good Verse",
    genre: Genre::Bounty,
    giver: Mechthild,
    level: 8,
    offer: &[
        Them(
            "A bounty. The Toll Takers, on the road in the south. Their leader is a Gerwin. He robs people in verse. The Faculty of Letters complains that the verse is good.",
        ),
        You("How many are there?"),
        Them(
            "Five or six at the camp, and bowmen. I have twenty guards, and eighteen of them are here because they fainted at their examinations. So I am asking you. Bring me his ledger as proof.",
        ),
    ],
    accept: "I will put an end to the toll.",
    stages: &[
        stage(
            "Gerwin's Toll Takers camp south of Highspire. Defeat him and his men, and take his ledger.",
            &[
                Fight(
                    "Defeat Gerwin and his men",
                    At(TollTakersCamp, (0, 3)),
                    &[Bandit, BanditArcher, BanditArcher, Bandit],
                ),
                find(
                    "Take the ledger",
                    Clue::Papers,
                    At(TollTakersCamp, (4, 1)),
                    "It lies open on a camp stool, next to a mended gown of the Faculty of Law. There are two columns in it, and the second is not what you expected.",
                    GerwinLedger,
                ),
            ],
        ),
        stage(
            "Gerwin used the toll to pay the fees of poor students, who know nothing about it. Mechthild is waiting for the ledger in the barracks.",
            &[Decide(
                Mechthild,
                &[
                    You("The road is free. Gerwin is dead."),
                    Them(
                        "Good. And the ledger? The bursary is asking for it. If stolen money has been paid in anywhere, they want it back, together with whoever it was paid for.",
                    ),
                ],
                &[
                    reply(
                        "It burned. There was a campfire. It was a wild fight.",
                        "Was it? You have ink on your thumb. Well, a pity. My sister's boy is at the Faculty of Numbers, you know. He won a prize. We have always wondered who gives it. Here is your bounty, and mine on top.",
                        To::End(0),
                    ),
                    reply(
                        "Here. Read it, and copy out whatever you need.",
                        "Fees. Boots. 'He thinks that it is a prize.' Oh, no. That is my sister's boy. You have done your duty. Now I have to do mine. Take your money, and close the door.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "The road to the south is safe, and a little poorer in rhymes. In spring, somebody paid the fees of four students again. It was done in very small coins, such as guards are paid in.",
            110,
            170,
        ),
        ending(
            "Four students were sent down before the month was out. One of them has been seen on the southern road. He is said to be good at numbers.",
            110,
            140,
        ),
    ],
    ..SIMPLE
};

pub const SLEEP_FOR_THE_EXAMINERS: Quest = Quest {
    title: "Sleep for the Examiners",
    genre: Genre::Gathering,
    giver: Odilo,
    level: 7,
    offer: &[
        Them(
            "It is the week of the examinations, and my sleeping draught has run out. Last year I had three of them in the snow in their nightshirts, reciting.",
        ),
        You("The poor students."),
        Them(
            "The students? They sleep like marmots. It is the examiners. Bring me seven frost blooms, petals closed if you can. They grow wherever the snow is left in peace.",
        ),
    ],
    accept: "Seven blooms, petals closed.",
    stages: &[
        stage(
            "Brother Odilo needs seven frost blooms for a sleeping draught. They grow in the snow all over the north.",
            &[Gather(7)],
        ),
        stage(
            "You have the blooms. Bring them to Odilo in the western temple of Highspire.",
            &[Talk(
                Odilo,
                &[
                    You("Seven. What keeps the examiners awake?"),
                    Them(
                        "The same as every year. Each of them is afraid that a student will ask him something back.",
                    ),
                    You("Does that happen?"),
                    Them(
                        "Once. Before my time. She asked what all this was good for. They searched for the answer until the thaw. Here, for your trouble. And a cup for you. You look as if somebody had asked you, too.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(85, 130)],
    ..SIMPLE
};
