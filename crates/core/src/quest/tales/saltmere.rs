//! Quests that begin in Saltmere.

use super::prelude::*;

pub const THE_GULLS_LAST_VOYAGE: Quest = Quest {
    title: "The Gull's Last Voyage",
    genre: Genre::Mystery,
    giver: Marisol,
    level: 2,
    hails: true,
    offer: &[
        Them("You! You look as if you do not belong to anybody here. That is exactly what I need."),
        You("And what do you need it for?"),
        Them(
            "The Gull ran aground east of the city. Nine dead and a cargo of silver lost. The captain swears that it was the storm. I am the harbourmaster, and I keep a book of the weather. There was no storm.",
        ),
    ],
    accept: "Then let us see what the wreck has to say.",
    stages: &[
        stage(
            "The Gull sank in a storm that never was. Examine the wreck on the shore and ask the only survivors.",
            &[
                find(
                    "Search the wreck",
                    Clue::Papers,
                    At(WreckOfTheGull, (1, 0)),
                    "The hull is broken from the inside, by axes. In the captain's cabin lies the ship's log. The last page has been torn out, and the one before is pressed through with writing.",
                    GullLog,
                ),
                look(
                    "Examine the cargo",
                    Clue::Box,
                    At(WreckOfTheGull, (-3, -1)),
                    "Twelve chests, all sealed by the harbour. You break one open. Gravel. There has never been any silver on this ship.",
                ),
                Talk(
                    Rurik,
                    &[
                        You("Tell me about the storm, Captain."),
                        Them(
                            "Waves like houses. I lost nine good men. I see them every night. What else do you want to hear?",
                        ),
                        You("Which way did the wind blow?"),
                        Them("From the. From all sides. It was a storm!"),
                    ],
                ),
            ],
        ),
        stage(
            "The silver was never on board. Nils, the dock boy, helped with the loading.",
            &[Talk(
                Nils,
                &[
                    You("You loaded the chests onto the Gull."),
                    Them("They told me not to say that they were light. I mean heavy. I mean."),
                    You("Who told you?"),
                    Them(
                        "The old gentleman from the counting house. He gave me a whole silver coin. And then the Gull did not come back, and my uncle was on it. I still have the coin. I cannot spend it.",
                    ),
                ],
            )],
        ),
        stage(
            "An old gentleman from the counting house arranged the loading. Merchant Valerian insured the cargo. His papers are in his house.",
            &[find(
                "Search Valerian's house",
                Clue::Papers,
                Room(Saltmere, TownHouse, 1, (2, 3)),
                "A policy on twelve chests of silver, worth more than the whole harbour. And a receipt, signed by Captain Rurik: 'For the rocks, half now.'",
                RurikReceipt,
            )],
        ),
        stage(
            "Valerian paid Rurik to wreck the ship. But nine sailors were not supposed to die. Talk to Rurik.",
            &[Decide(
                Rurik,
                &[
                    You("For the rocks, half now. Your signature, Captain."),
                    Them(
                        "They were supposed to get into the boats! I told them to. I did not know that Valerian had sold the boats as well. Old planks, painted over. They sank like stones, and I stood on the rock and listened.",
                    ),
                    You("Nine men."),
                    Them(
                        "I know their names. I say them every night, in order. What do you want from me?",
                    ),
                ],
                &[
                    reply(
                        "Stand before the harbour court, and take Valerian with you.",
                        "They will hang us both. Good. Side by side. I want to see whether he sinks too.",
                        To::Stage(4),
                    ),
                    reply(
                        "Give the blood money to the widows, and then tell them why.",
                        "Tell them? To their faces? You are crueler than any court. But yes. Yes, that is what I owe them.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Rurik will testify. Tell Marisol.",
            &[Talk(
                Marisol,
                &[
                    You(
                        "There was no storm and no silver. Valerian and Rurik planned it. Rurik will confess.",
                    ),
                    Them(
                        "I knew it. My book does not lie. I shall have Valerian's chest opened in front of the whole quay. Let everybody hear the gravel.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Rurik goes from door to door. Tell Marisol what has happened.",
            &[Talk(
                Marisol,
                &[
                    You(
                        "Rurik took the money to the widows, and the truth with it. Valerian did the rest.",
                    ),
                    Them(
                        "I have heard. Nine doors. At the third one, they say, he could no longer stand. And at the ninth, old Berit made him soup. I do not understand people. I understand the weather.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Valerian and Rurik hanged on the same morning. Nils threw his coin into the harbour.",
            200,
            300,
        ),
        ending(
            "Rurik mends nets for the widows now. Valerian left the city at night, in a boat, which he had not examined closely enough.",
            170,
            320,
        ),
    ],
    ..SIMPLE
};

pub const THE_SINGER_AND_THE_SEA: Quest = Quest {
    title: "The Singer and the Sea",
    genre: Genre::Mystery,
    giver: Isolde,
    level: 3,
    offer: &[
        Them(
            "You are listening to me, and not to my neckline. That is rare. May I ask you something strange?",
        ),
        You("I collect strange things."),
        Them(
            "My Tamlin drowned four years ago. Since last month, I have been getting letters from him. In his hand. With things in them that only he can know.",
        ),
    ],
    accept: "Let me see those letters.",
    stages: &[
        stage(
            "Isolde, a singer, receives letters from her drowned love.",
            &[Receive(
                Isolde,
                &[
                    Them(
                        "This is the last one. They always lie on the pier, under a stone, when the fog lifts.",
                    ),
                    You("And you have never seen who brings them?"),
                    Them("I have never dared to stay."),
                ],
                TamlinLetter,
            )],
        ),
        stage(
            "The letters appear on the long pier. Look around there and ask who is out in the fog.",
            &[
                look(
                    "Examine the pier",
                    Clue::Tracks,
                    At(Saltmere, (27, 2)),
                    "Wet footprints lead out of the water, up to a flat stone, and back again. They are barefoot. Sea salt glitters in them, and a little lamp oil.",
                ),
                Talk(
                    Odo,
                    &[
                        You(
                            "You are at the quay before everyone else. Who comes out of the water?",
                        ),
                        Them(
                            "I sell fish. I do not ask the sea for its guest list. But the ferryman's lamp was out there, three times now. Brannoc never rows in fog. Says he has a reason.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The ferryman Brannoc was on the water each time. He lives outside the city, in the Ferryman's Hut.",
            &[Talk(
                Brannoc,
                &[
                    You("You were on the water when the letters came."),
                    Them(
                        "I wondered when somebody would ask. Four years ago I pulled a man out of the nets. Half dead. He asked me to let him be all dead. His face was gone, from the rocks. He did not want her to see it.",
                    ),
                    You("Tamlin is alive?"),
                    Them(
                        "If you call it that. He lives in the grotto, where the tide keeps visitors out. I bring him bread and ink.",
                    ),
                ],
            )],
        ),
        stage(
            "Tamlin lives in the Tidewater Grotto, where nobody would look for him.",
            &[Decide(
                Tamlin,
                &[
                    Them(
                        "Do not hold up the light. Please. Brannoc says you have met her. Is she still singing?",
                    ),
                    You("Every evening. She has your letters under her pillow."),
                    Them(
                        "I only wanted her to stop waiting. So I wrote that I was at peace. Then she wrote back, and I was not at peace at all.",
                    ),
                ],
                &[
                    reply(
                        "Go to her. She has loved a dead man for four years. She can love a scarred one.",
                        "You make it sound like a small step. It is two miles and a lifetime. Walk ahead of me. If I stop, do not turn around.",
                        To::Stage(4),
                    ),
                    reply(
                        "Write one last letter. An honest farewell. Then let her go.",
                        "Yes. That is what the others should have been. Wait. I know exactly what to write. I have had four years to think about it.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Tamlin is on his way to Saltmere. Prepare Isolde.",
            &[Talk(
                Isolde,
                &[
                    You("He is alive, Isolde. He is outside. He is afraid of what you will see."),
                    Them(
                        "He is. Outside. Four years. That idiot. That beautiful idiot. Do I look... No. It does not matter how I look. That is the whole point, is it not?",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Bring Isolde the last letter.",
            &[Talk(
                Isolde,
                &[
                    You("This is the last one. There will be no more."),
                    Them(
                        "He says goodbye. He never did that, you know. He just went to sea. Would you leave me alone now? I have a song to finish.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "In the tavern of Saltmere, a man with a hood sits in the corner every evening. The singer only ever looks at him.",
            130,
            320,
        ),
        ending(
            "Isolde's new song is sung in every harbour from here to the ice. It has no sad ending. It just has an ending.",
            160,
            300,
        ),
    ],
    ..SIMPLE
};

pub const NIGHT_CARGO: Quest = Quest {
    title: "Night Cargo",
    genre: Genre::Intrigue,
    giver: Tamsin,
    level: 2,
    offer: &[
        Them(
            "Close the door. You look like someone who can carry a crate without reading the label.",
        ),
        You("What does the label say?"),
        Them(
            "Nothing. That is the beauty of it. It stands in the grotto north of here. The tide took my people by surprise, and so did the drowned. I need it back.",
        ),
    ],
    accept: "I will fetch your crate.",
    stages: &[
        stage(
            "Tamsin's crate was lost in the Tidewater Grotto.",
            &[find(
                "Recover the crate",
                Clue::Box,
                Cave(TidewaterGrotto, 3),
                "A crate without a label. It has sprung open. Small brown bottles, packed in straw: fever medicine. Enough for a whole city, and every bottle carries the seal of the temple.",
                BrownBottle,
            )],
        ),
        stage(
            "The crate is full of medicine with the seal of Saltmere's temple. Brother Anselm should know something about that.",
            &[Talk(
                Anselm,
                &[
                    You("Is the temple missing any fever medicine?"),
                    Them(
                        "Missing? We sell it. At a price that the council has set. If people cannot pay, we pray for them. You have found some? Then it must be returned at once.",
                    ),
                    You("And what happens to those who cannot pay?"),
                    Them("As I said. We pray."),
                ],
            )],
        ),
        stage(
            "Decide who gets the medicine.",
            &[Decide(
                Tamsin,
                &[
                    You("It is stolen medicine, Tamsin."),
                    Them(
                        "It is medicine. They charge a month's wages. I charge a fish, or a smile, or nothing. Do I look rich to you? Look at my shoes.",
                    ),
                ],
                &[
                    reply(
                        "Take it. And next time, tell me what I am carrying.",
                        "Next time I will let you help hand it out. It is the better part of the job.",
                        To::End(0),
                    ),
                    reply(
                        "I am taking it back to the temple.",
                        "Then look the people in the quay houses in the eye on your way there. All of them. It is not a long walk.",
                        To::Stage(3),
                    ),
                ],
            )],
        ),
        stage_to(
            "Bring the medicine back to Brother Anselm.",
            &[Hand(
                Anselm,
                &[
                    You("Your medicine."),
                    Them(
                        "The temple thanks you. Here is the reward that the council has set aside. I shall. I shall pray tonight. For longer than usual.",
                    ),
                ],
                BrownBottle,
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The fever passed through the quay houses without taking a single child. Nobody knows why. Everybody knows why.",
            60,
            230,
        ),
        ending(
            "The temple of Saltmere has a new roof. In the quay houses, they hung black cloth in four windows.",
            210,
            170,
        ),
    ],
    ..SIMPLE
};

pub const THE_FERRYMANS_TOLL: Quest = Quest {
    title: "The Ferryman's Toll",
    genre: Genre::Exploration,
    giver: Brannoc,
    offer: &[
        Them(
            "I take one coin for the crossing. Always have. Three nights ago, somebody paid with this.",
        ),
        You("That is no coin I have ever seen."),
        Them(
            "Nobody has. It is from the old kingdom. My passenger was wet when he got in, and he got off in the middle of the lake. I would like to give him his change.",
        ),
    ],
    accept: "Give me the coin. I will ask around.",
    stages: &[
        stage(
            "Brannoc was paid with a coin of the old kingdom by a passenger who got off in the middle of the water.",
            &[
                Receive(
                    Brannoc,
                    &[Them(
                        "Here. It never gets warm, no matter how long you hold it. And be polite, whoever you ask.",
                    )],
                    OldCoin,
                ),
                Talk(
                    Joran,
                    &[
                        You("Who pays with coins of the old kingdom?"),
                        Them(
                            "The drowned pay with them, friend. They all had a coin under the tongue. If one of them paid for a crossing, he wanted to go somewhere. Where do the dead want to go? Home. Ask the sunward stone. The old kings buried their ferrymen there.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The old kingdom buried its ferrymen near the Sunward Stone, north-east of Saltmere.",
            &[look(
                "Look for the ferryman's grave",
                Clue::Bones,
                At(EastStone, (-2, -1)),
                "A flat slab with a boat carved into it, and an empty grave. 'Here rests Orm, who carried others.' You lay the cold coin on the slab. When you look again, it is gone, and the grave is closed.",
            )],
        ),
        stage(
            "Orm the ferryman has come home. Tell Brannoc.",
            &[Talk(
                Brannoc,
                &[
                    You("He was a ferryman, like you. He only wanted to be carried for once."),
                    Them(
                        "Four hundred years of rowing others, and nobody to row him. Well. Now somebody has. Put your money away, you will never pay for a crossing again. And take this. It was in the boat this morning.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(110, 190)],
    ..SIMPLE
};

pub const NETS_FULL_OF_TEETH: Quest = Quest {
    title: "Nets Full of Teeth",
    genre: Genre::Hunt,
    giver: Odo,
    offer: &[Them(
        "Fresh fish? Ha. My nets are full of holes, and the holes have teeth marks. The drowned are walking up the coast. Put five of them back where they belong, and I will eat my hat. Or you will eat my fish, free.",
    )],
    accept: "Five of them. I will see to it.",
    stages: &[
        stage(
            "Odo wants five of the drowned gone. They haunt the Tidewater Grotto and the southern fen.",
            &[Kill(Drowned, 5)],
        ),
        stage(
            "Odo's nets should be safe. Collect the reward.",
            &[Talk(
                Odo,
                &[
                    You("Your nets can go out again."),
                    Them(
                        "Already did. Full to the brim, and not a single finger in them. Here, take the money. The hat stays on.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(90, 120)],
    ..SIMPLE
};

pub const SOMETHING_UNDER_THE_PIER: Quest = Quest {
    title: "Something Under the Pier",
    genre: Genre::Hunt,
    giver: Nils,
    offer: &[Them(
        "There is something under the south pier. It knocks. At first I knocked back. I should not have knocked back.",
    )],
    accept: "I will take a look.",
    stages: &[
        stage(
            "Something is knocking under the southern pier of Saltmere.",
            &[Fight(
                "Face what comes out of the water",
                At(Saltmere, (22, -12)),
                &[Drowned, Drowned, Drowned],
            )],
        ),
        stage(
            "It has stopped knocking. Tell Nils.",
            &[Talk(
                Nils,
                &[
                    You("It will not knock anymore. Three of them."),
                    Them(
                        "Three? I only ever heard one. So two of them were just listening. I am not going to sleep tonight. Here, these are my savings. I insist.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(40, 100)],
    ..SIMPLE
};

pub const MEDICINE_FOR_SALTMERE: Quest = Quest {
    title: "Bitter Medicine",
    genre: Genre::Delivery,
    giver: Anselm,
    requires: &[QuestId::NightCargo],
    offer: &[Them(
        "You made me think, and I have slept badly ever since. I want to make the medicine myself and give it away. But I need Ysolde's recipe. She lives in the fen, and she does not think much of temples.",
    )],
    accept: "I will speak to her.",
    stages: &[
        stage(
            "Brother Anselm wants to make medicine for the poor. Ysolde in the Fen Hut has the recipe.",
            &[Receive(
                Ysolde,
                &[
                    You(
                        "The temple of Saltmere is asking for your fever recipe. To give the medicine away.",
                    ),
                    Them(
                        "A temple that gives something away? Has the sea caught fire? Here. Tell him to stir to the left. To the right it is poison, and that would be awkward for a man of faith.",
                    ),
                ],
                FeverRecipe,
            )],
        ),
        stage(
            "Bring the recipe to Brother Anselm.",
            &[Talk(
                Anselm,
                &[
                    You("Stir to the left. That is important."),
                    Them(
                        "To the left. I shall paint an arrow on the kettle. May I ask you one more thing? If the council comes, you were never here.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(50, 150)],
    ..SIMPLE
};
