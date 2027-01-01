//! Finds in the Pale Waste.

use super::super::prelude::*;

pub const DO_NOT_THAW: Quest = Quest {
    title: "Do Not Thaw",
    genre: Genre::Exploration,
    giver: Ermanric,
    find: found(
        "A crate on the ice",
        Clue::Box,
        Lies(At(FrozenFleet, (-5, -3))),
        "A crate as large as a wardrobe stands on the ice, among the dead ships. Something has pushed its boards apart from the inside. It is a block of ice, and it is clear as glass.\n\nIn it stands a man with a crown and a beard. He looks extremely annoyed.",
        FreightPaper,
    ),
    level: 23,
    accept: "Who sends a king by freight?",
    stages: &[
        stage(
            "Somebody at World's End has packed up a king and sent him to Highspire. He got no further than the Frozen Fleet. Ask for the sender at World's End, far in the east. And wait by the crate in the evening, with a lamp: it is said that he talks then.",
            &[
                Talk(
                    Ragnfrid,
                    &[
                        Them(
                            "The king? I cut him out myself. I cut ice for the cellars, and all at once it had a beard. The university pays forty for anything that is old.",
                        ),
                        You("Does he really talk?"),
                        Them(
                            "When the lamp is too close, and it melts a little around the mouth. He asked me for the year, and I told him. I should not have done that. He did not say anything else until Thursday.",
                        ),
                        Them(
                            "If you thaw him, he will want to go home. I did not have the heart to tell him what it looks like there.",
                        ),
                    ],
                ),
                look(
                    "Hold a lamp to the ice",
                    Clue::Glint,
                    At(FrozenFleet, (-4, -5)),
                    "For a long time, nothing happens. Then a drop runs down from the corner of his mouth, and something moves.\n\n'...orse,' says the king. 'Where. Is. My. Horse.'",
                ),
            ],
        ),
        stage(
            "There is a king in the ice, and he wants his horse. The freight paper says that he must not be thawed. Decide, by the crate at the Frozen Fleet.",
            &[choose(
                "Decide about the king",
                Clue::Box,
                At(FrozenFleet, (-4, -5)),
                "He has stopped talking. He only looks at you, from above, although he is standing lower than you are. There is enough wood in these ships for a very large fire. And the sledge on which he came is still in one piece.",
                &[
                    reply(
                        "Light a fire.",
                        "It takes the whole night, and two ships. Towards morning there is a crack, and a man of nine hundred years falls on his face. 'You may help me up,' he says into the snow.",
                        To::Stage(2),
                    ),
                    reply(
                        "Send him on to Highspire. That is what it says.",
                        "You turn him round, so that he can at least see where he is going. It is a very long look that he gives you.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage(
            "The king has thawed. He sits by the remains of the fire at the Frozen Fleet and steams. Talk to him.",
            &[Talk(
                Ermanric,
                &[
                    Them(
                        "Ermanric, King from the ice to the sea. You have taken your time. Where is my horse?",
                    ),
                    You("I am afraid that it is dead."),
                    Them("Who did it?"),
                    You("Time, Your Majesty."),
                    Them("Find him, and bring him before me."),
                    You("It has been nine hundred years."),
                    Them(
                        "So the woman said. I do not take advice from ice cutters. We ride to my hall, in the White Maw. I mean that we walk. You may go first. In case of wolves.",
                    ),
                ],
            )],
        ),
        stage(
            "King Ermanric wants to go home. His hall stood in the White Maw, east of the Frozen Fleet. Take him there. He will be disappointed.",
            &[
                Fight(
                    "Clear the royal hall of its tenants",
                    At(WhiteMaw, (-4, -5)),
                    &[Bear, Bear, Wolf, Wolf, Wolf],
                ),
                look(
                    "Look at what is carved into the throne",
                    Clue::Glint,
                    At(WhiteMaw, (4, -5)),
                    "There is a throne, and generations of bears have raised their young on it. Words have been carved into the back of it, deeply and with great anger.\n\n'HERE SAT ERMANRIC THE HUNGRY. IN THE LAST WINTER HE HAD THE GRANARY LOCKED. WE HAVE PUT HIM IN THE LAKE. HE WENT ON GIVING ORDERS UNTIL IT FROZE.'",
                ),
            ],
        ),
        stage(
            "The king's own people threw him into the lake. He is standing in front of his throne, in the White Maw, and cannot read it: his eyes are still full of ice.",
            &[Decide(
                ErmanricAtMaw,
                &[
                    Them(
                        "It is smaller than I remember. And it smells. What have they written there?",
                    ),
                    You("It is about you."),
                    Them(
                        "Naturally it is about me. It is my chair. Read it out. Loudly. I want to hear the echo.",
                    ),
                ],
                &[
                    reply(
                        "Read it out as it is.",
                        "'The Hungry.' I was not hungry. I was the only one who was not hungry. I locked it so that something would be left for the spring. I was going to explain it to them. I was going to do it after dinner.",
                        To::Stage(5),
                    ),
                    reply(
                        "'Ermanric the Good. They wept for him.'",
                        "Did they? All of them? I did not think that... I had the impression, in the lake, that they were shouting. But one hears so badly under water. Well. Then I can sit down.",
                        To::End(1),
                    ),
                ],
            )],
        ),
        stage(
            "Ermanric the Hungry has remembered something: the granary was never opened. It is in the Blue Depths, south-west of the White Maw, and it has been kept cold for nine hundred years. He wants to see it. He has asked you to come along. He said 'please', after a fashion.",
            &[
                Fight(
                    "Talk to the old guards of the granary",
                    Cave(BlueDepths, 2),
                    &[Wight, Wight, Wight, Wight],
                ),
                look(
                    "Open the granary",
                    Clue::Sack,
                    Cave(BlueDepths, 4),
                    "The seal breaks like a biscuit. Behind it are sacks up to the ceiling, white with frost, each of them with a crown on it. The king puts his hand into one of them and lets the rye run through his fingers. Then he counts the sacks. He counts them twice.\n\n'It would have been enough,' he says. 'For all of them. Until May.'",
                ),
            ],
        ),
        stage_to(
            "They are always hungry at World's End, and there are four hundred sacks of rye in the Blue Depths. Talk to Ragnfrid. The king has gone on ahead. He wanted to practise on the way.",
            &[Talk(
                Ragnfrid,
                &[
                    Them(
                        "Your king is here. He knocked. He stood in front of my door and said 'please'. It sounded like a threat.",
                    ),
                    You("He has brought you some rye."),
                    Them(
                        "Four hundred sacks! He wants to hand it out himself. He asks everybody for their name, and then he gives them twice as much as they want. Old Aki has asked him why. Do you know what he said?",
                    ),
                    You("No."),
                    Them(
                        "'It is after dinner.' And then he had something in his eye. Ice, he says.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The king has been delivered to Highspire, to the cellar of the Faculty of Stone. Ask Dean Wolfhart whether he has arrived in good condition.",
            &[Talk(
                Wolfhart,
                &[
                    Them(
                        "Splendid. Splendid! Nine hundred years, and not a scratch on him. We have put him between the granite and the brooms.",
                    ),
                    You("Does he say anything?"),
                    Them(
                        "On Tuesdays, when the students hold the lamp too close. Something about a horse. We are working on a theory. It may be a religious formula.",
                    ),
                    You("Perhaps he wants his horse."),
                    Them("My dear friend. Leave that to the experts."),
                ],
            )],
            To::End(2),
        ),
    ],
    endings: &[
        ending(
            "They bake a dark, sour bread at World's End these days, and call it king's bread. Its inventor works in the kitchen. He still gives orders, but they begin with 'please', and people have got used to doing the opposite.",
            700,
            2300,
        ),
        ending(
            "He sat down on his throne, had you close the door because of the draught, and by the next morning he was frozen through. He is smiling. The bears have come back, and they do not seem to mind him.",
            900,
            2000,
        ),
        ending(
            "There is a new theory in Highspire. The horse stands for the soul. The king has heard of it, and since then he has not said another word.",
            1000,
            1600,
        ),
    ],
    company: &[
        ally(
            Ermanric,
            3,
            3,
            &[
                "These roads are a disgrace. I shall have somebody hanged. Who does the roads?",
                "You there. Yes, you. Carry on.",
                "The snow used to be whiter.",
                "My horse was called Thunder. He was afraid of it.",
            ],
        ),
        ally(
            Ermanric,
            5,
            5,
            &[
                "I have said 'please'. What happens next? Is that all?",
                "They could have asked me. ... They did ask me. I remember it now. Every day.",
                "How does one say it, when one has been wrong? There must be a formula.",
            ],
        ),
    ],
    ..SIMPLE
};

pub const THE_MAN_IN_THE_SUMMER_SHIRT: Quest = Quest {
    title: "The Man in the Summer Shirt",
    genre: Genre::Exploration,
    giver: Milena,
    find: found(
        "A man in a summer shirt",
        Clue::Body,
        Wayside(WorldsEnd, BlueDepths, 60),
        "A man lies in the snow. He is wearing sandals and a thin summer shirt, and he has a tan.\n\nHis hand is closed around something, and you have to open it finger by finger. They are strawberries. They are frozen on the outside, and still soft in the middle.",
        LetterFromBelow,
    ),
    level: 26,
    accept: "Where do strawberries grow up here?",
    stages: &[
        stage(
            "A hundred and four people live somewhere without a sky, and believe that the world has ended. The sandals have left a trail, and it leads back to the Blue Depths, west of World's End. Follow it into the cave.",
            &[
                Fight(
                    "Get past those who guard the dark",
                    Cave(BlueDepths, 3),
                    &[Wight, Wight, Wight, Wight],
                ),
                look(
                    "Follow the warm air",
                    Clue::Tracks,
                    Cave(BlueDepths, 4),
                    "Here the ice drips. Behind a curtain of icicles is a door, a perfectly ordinary wooden one. Somebody has painted it green, and there is a flower on it.\n\nThe handle is warm.",
                ),
            ],
        ),
        stage(
            "Behind the green door, in the deepest chamber of the Blue Depths, it is summer. A woman is standing there with a watering can, and she stares at your coat.",
            &[Talk(
                Milena,
                &[
                    Them(
                        "You are wearing fur. And you are quite white around the nose. Are you dead? Mother Radka says that only the dead walk about up there.",
                    ),
                    You("I am alive. There are a lot of us."),
                    Them("How many?"),
                    You("Ten cities. I have never counted the villages."),
                    Them(
                        "Ten. He said that there would be one. One, and the rest I would have to imagine. We had a bet, my husband and I. He went to look. Have you met him? Jaromir. He has sandals on. I told him to put on something else.",
                    ),
                    You("I have met him. I am sorry."),
                    Them("Ah. Did he see it? The sky? Did he at least see it?"),
                    You("He was lying on his back."),
                ],
            )],
        ),
        stage(
            "Mother Radka leads the people of the warm valley, and she tells them that nothing is left up there. Talk to her, in the Blue Depths. And look at the book that she keeps.",
            &[
                Talk(
                    Radka,
                    &[
                        Them("Shut the door, please. You are letting the winter in."),
                        You("You know that the world is still there."),
                        Them(
                            "Every Mother knows it. One is told by the one before, when she is dying. They fled down here from a war, two hundred years ago, and said to the children: for one year, there is nothing up there. And then it was so quiet. So they said it for another year.",
                        ),
                        Them(
                            "Nobody has been killed down here for two hundred years. We do not have a word for it. How many have you killed, on your way to me?",
                        ),
                    ],
                ),
                find(
                    "Read the book of the Mothers",
                    Clue::Papers,
                    Cave(BlueDepths, 5),
                    "One line for each year, in eleven different hands. They nearly all begin with the same words. The last pages are about something else.",
                    BookOfTheMothers,
                ),
            ],
        ),
        stage(
            "The warmth of the valley is coming to an end: every year the garden is a step smaller. Mother Radka has told nobody. Decide with her what the hundred and four are to hear.",
            &[Decide(
                Radka,
                &[
                    Them(
                        "Ten years. Perhaps twelve. I have measured it with my feet. I thought that it might be enough for me, and that the next one would have a better idea.",
                    ),
                    You("They have a right to know it."),
                    Them(
                        "They have a right to strawberries. If I open that door, half of them will freeze on the way, and the other half will find out what people do to each other. And if I do not open it, it will get cold here. What would you do? You have seen it up there. Is it worth it?",
                    ),
                ],
                &[
                    reply(
                        "Yes. Open the door. I will bring them through.",
                        "You did not even have to think about it. Hm. Then I will fetch the blankets. And somebody will have to explain to the children what a horizon is.",
                        To::Stage(4),
                    ),
                    reply(
                        "Not today. But tell them, before it gets cold.",
                        "Before it gets cold. Yes. That is a good sentence. I shall write it down and read it every morning. But what will you say to Milena?",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "A hundred and four people in blankets are standing behind a green door. Clear the way out of the Blue Depths for them.",
            &[Fight(
                "Clear the way to the entrance",
                Cave(BlueDepths, 1),
                &[Wight, Wight, Wight, Wight, Wight],
            )],
        ),
        stage_to(
            "They have made it. All of them have made it, to World's End, east of the caves. Milena is standing on the ice there and looks up.",
            &[Talk(
                MilenaAtWorldsEnd,
                &[
                    Them(
                        "It goes on. I thought that there would be a ceiling at some point. I have been waiting for it since this morning.",
                    ),
                    You("There is none."),
                    Them(
                        "I know. He wrote that to me. In the snow, with his finger, next to where he lay. I have found the place. It says 'You owe me'.",
                    ),
                    You("The bet."),
                    Them(
                        "He said one city. I said none. He has won. What does one pay with, up here?",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Mother Radka will keep silent a little longer. Milena has been waiting in the garden, in the Blue Depths. Decide what to tell her.",
            &[Decide(
                Milena,
                &[
                    Them(
                        "She has talked to you for a long time. And now you will tell me that you made a mistake, and that there is nothing up there. You do not have to. I can see it in your face.",
                    ),
                    You("Milena..."),
                    Them(
                        "You have snow on your boots, and a coin in your belt with a head on it that I have never seen. Somebody must have made that coin.",
                    ),
                ],
                &[
                    reply(
                        "It is cold up there. Put on something else, when you come.",
                        "When. Good. You have said 'when'. I will not tell anybody. I will only teach the children how to make boots. If somebody asks what they are for, I shall say, for dancing.",
                        To::End(1),
                    ),
                    reply(
                        "Keep the coin.",
                        "It is heavy. Is that what it costs? I shall hang it up over the door. When somebody asks, I will say, that is the moon. We still have a song about that.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "A hundred and four people stood on the ice at World's End and did not say a word. Then it got dark, and the lights came out above them, and a child asked who had thought of that.",
            800,
            2600,
        ),
        ending(
            "In the warm valley under the ice, they have begun to make boots, in all sizes. Nobody has said why. There is a coin over the green door, and it catches the light in the evenings.",
            950,
            2350,
        ),
    ],
    road: &[meet(
        5,
        Attack(
            "The smell of strawberries carries a long way in the snow, and something has followed it.",
            &[Wolf, Wolf, Wolf, Wolf],
        ),
    )],
    ..SIMPLE
};
