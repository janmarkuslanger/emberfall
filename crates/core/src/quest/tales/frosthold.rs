//! Quests that begin in Frosthold.

use super::prelude::*;

pub const THE_CHILD_IN_THE_SNOW: Quest = Quest {
    title: "The Child in the Snow",
    genre: Genre::Rescue,
    giver: Asta,
    hails: true,
    offer: &[
        Them(
            "Please! You have a lantern. Nobody here goes out after dark, they all say tomorrow, tomorrow. There is no tomorrow out there!",
        ),
        You("Slowly. Who is out there?"),
        Them(
            "Yrsa. My daughter. She is seven. She went to look for her dog, and that was before noon. The snow is already covering everything.",
        ),
    ],
    accept: "I am going. Which way did she go?",
    stages: &[
        stage(
            "Asta's daughter Yrsa has been missing in the snow since noon. Look for traces and ask those who are out there every day.",
            &[
                look(
                    "Look for tracks at the gate",
                    Clue::Tracks,
                    At(Frosthold, (-4, -40)),
                    "Small boots, next to the paws of a dog. They lead out of the gate and then west. A second pair of boots joins them after a few steps. Large ones.",
                ),
                Talk(
                    Einar,
                    &[
                        You("You were on watch at noon. Did you see a girl?"),
                        Them(
                            "I. Yes. She asked me to open the small door. She said her mother knew. I have two girls of my own, and I did not ask. I did not ask!",
                        ),
                        You("Was anybody with her?"),
                        Them(
                            "Kettil the trapper was just leaving. He lives in the cabin to the south-west.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The large tracks belong to Kettil, the trapper. He lives in a cabin south-west of Frosthold.",
            &[
                Talk(
                    Kettil,
                    &[
                        You("There was a girl with you."),
                        Them(
                            "For a hundred steps, yes. I told her to turn around. I thought that she had. Then, an hour ago, I heard barking from the den in the west. I have one leg and one arrow. I was just about to go anyway.",
                        ),
                        You("Stay here. Keep the fire going."),
                    ],
                ),
                find(
                    "Look at what Kettil found",
                    Clue::Sack,
                    Room(TrappersCabin, House, 0, (2, 2)),
                    "A red mitten, knitted by somebody who loves the one who wears it. It is frozen stiff.",
                    RedMitten,
                ),
            ],
        ),
        stage(
            "The barking came from the Frostfang Den, far to the west.",
            &[
                Fight(
                    "Drive off the wolves",
                    At(FrostfangDen, (1, -3)),
                    &[Wolf, Wolf, Wolf, Wolf],
                ),
                Talk(
                    Yrsa,
                    &[
                        Them(
                            "Shh. Bjalla is asleep. She bit the big one, and then she fell asleep.",
                        ),
                        You("Yrsa. Your mother sent me. Here is your mitten."),
                        Them("That one was lost. Is Bjalla going to wake up?"),
                        You(
                            "No, little one. She kept you warm until I came. That was the most important thing she ever did.",
                        ),
                        Them("Then we have to carry her. She does not like the snow."),
                    ],
                ),
            ],
        ),
        stage(
            "Kettil takes Yrsa home on his sledge. Go to Asta.",
            &[Talk(
                Asta,
                &[
                    You("She is alive. Kettil is bringing her. And the dog."),
                    Them(
                        "The dog. I told her this morning that we could not feed it any longer. That it had to go. That is why she... Thank you. I cannot say any more right now. Thank you.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "Behind Asta's house there is a small grave with a red mitten on it. In Frosthold, people take their hats off when they pass.",
        90,
        260,
    )],
    ..SIMPLE
};

pub const THE_TRAITOR_OF_FROSTHOLD: Quest = Quest {
    title: "The Traitor of Frosthold",
    genre: Genre::Intrigue,
    giver: Sigrun,
    // Gunnar is not around anymore afterwards.
    requires: &[QuestId::LetterToTheNorth, QuestId::WolvesOfTheNorth],
    level: 4,
    offer: &[
        Them(
            "Close the door behind you. I have lost three patrols. Each of them walked into an ambush on a route that only four people knew.",
        ),
        You("One of the four is talking."),
        Them(
            "One of them is me. Another is Brynja, and I would sooner doubt my own hand. That leaves Gunnar, my quartermaster, and Halla, who weaves our banners and hears everything. Find out who it is. And be quiet about it.",
        ),
    ],
    accept: "I will find your traitor.",
    stages: &[
        stage(
            "Somebody betrays the routes of Frosthold's patrols. Gunnar and Halla both knew them.",
            &[
                Talk(
                    Gunnar,
                    &[
                        You("Three patrols, Gunnar. You packed their supplies."),
                        Them(
                            "Each one. I wrote the lists. I have drunk with every one of those boys. If you find out who it was, do not take him to Sigrun. Bring him to me.",
                        ),
                    ],
                ),
                Talk(
                    Halla,
                    &[
                        You("You weave the banners. You know which patrol goes out when."),
                        Them(
                            "I also know who drinks, who cries and who writes letters at night. Ask me who buys more candles than he needs. But I will say no names. A weaver who talks has no customers.",
                        ),
                    ],
                ),
                look(
                    "Examine the stores",
                    Clue::Papers,
                    Room(Frosthold, Warehouse, 0, (2, 1)),
                    "The lists are neat. Too neat. On three of them, the first letters of each line make a word: PASS, LAKE, TOMBS. Those were the routes of the three patrols.",
                ),
            ],
        ),
        stage(
            "The supply lists contain hidden messages. Gunnar writes the lists. His quarters are in the eastern barracks.",
            &[find(
                "Search Gunnar's bunk",
                Clue::Papers,
                Room(Frosthold, Barracks, 1, (4, 3)),
                "Under the mattress are forty candle stubs, a bag of gold that was never opened, and a letter.",
                GunnarLetter,
            )],
        ),
        stage(
            "Gunnar's son is being held by bandits. He paid with the lives of others. They hold the boy at Raven Keep.",
            &[Decide(
                Gunnar,
                &[
                    You("They have your son."),
                    Them(
                        "Since autumn. Eirik Gunnarson. He is eleven. Each time, they send me a button from his coat. There were eight buttons on it. I have got six.",
                    ),
                    You("Twenty-four people are dead."),
                    Them("I can count. I do nothing else all day."),
                ],
                &[
                    reply(
                        "I will bring your boy home. Then you go to Sigrun and tell her everything.",
                        "You would. For me? I do not deserve that. He does. I will wait here. I will not run, where to?",
                        To::Stage(3),
                    ),
                    reply(
                        "I have to tell Sigrun now.",
                        "Yes. Yes, you have to. Ask her to send somebody for him. He has done nothing. He is only eleven.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage(
            "Free Gunnar's son at Raven Keep, south-east of Frosthold.",
            &[
                Fight(
                    "Defeat the kidnappers",
                    At(RavenKeep, (-3, 3)),
                    &[Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                Talk(
                    LittleEirik,
                    &[
                        Them("I am not crying. I am just cold."),
                        You("Your father sent me. Can you walk?"),
                        Them(
                            "They always talked about him. They said he was their best man. That is a lie, is it not? He is ours.",
                        ),
                    ],
                ),
            ],
        ),
        stage_to(
            "The boy is free. Gunnar has gone to Sigrun. Hear what she has to say.",
            &[Talk(
                Sigrun,
                &[
                    Them(
                        "He stood right there, and laid his sword in front of me. The boy was holding his coat. By our law I have to kill him.",
                    ),
                    You("And will you?"),
                    Them(
                        "He will go to the wall in the far north and stand guard there until he dies. The boy stays with me. He shall learn to count differently. You did more than I asked. I have not decided yet whether that is good.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Tell Sigrun the truth about Gunnar.",
            &[Talk(
                Sigrun,
                &[
                    You("It was Gunnar. They have his son. He is at Raven Keep."),
                    Them(
                        "Gunnar taught me to ride. I will do it myself, he is owed that. Brynja is already saddling up for the boy.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Somewhere on the northern wall, a man counts the days. Once a year, a boy brings him eight buttons and takes them back home.",
            220,
            380,
        ),
        ending(
            "Brynja brought the boy back alive. He has never asked about his father. He counts the candles in the hall.",
            260,
            300,
        ),
    ],
    ..SIMPLE
};

pub const THAWED_SECRETS: Quest = Quest {
    title: "Thawed Secrets",
    genre: Genre::Mystery,
    giver: Kettil,
    requires: &[QuestId::TheChildInTheSnow],
    offer: &[Them(
        "You again. Good. I found a man in the ice. He has been dead for a long time, but he is looking at me as if he were waiting for something.",
    )],
    accept: "Show me where.",
    stages: &[
        stage(
            "Kettil found a man frozen in the ice of the Frostvein Cavern.",
            &[find(
                "Examine the frozen man",
                Clue::Body,
                Cave(FrostveinCavern, 2),
                "He wears armour as it has not been forged for a hundred years. He did not freeze while fleeing. He sat down. In his glove is a letter that never arrived.",
                FrozenLetter,
            )],
        ),
        stage(
            "The letter is a hundred years old. It was meant for the priestess of Frosthold. Mother Solveig holds that office today.",
            &[Talk(
                Solveig,
                &[
                    You("This is addressed to you. It is a little late."),
                    Them(
                        "'The avalanche was no accident. Thane Ulfar had it set off himself.' Oh. Oh no. We sing songs about Ulfar. He held the pass all alone, they say, when his whole company was buried.",
                    ),
                    You("He buried them?"),
                    Them(
                        "So nobody could say that he had wanted to surrender. And this boy here had got out, to tell us. His name is at the bottom. Leif. Nobody has ever sung about a Leif.",
                    ),
                ],
            )],
        ),
        stage(
            "Give Leif a grave where his company fell, near the Troll Pass.",
            &[look(
                "Bury Leif's letter at the pass",
                Clue::Bones,
                At(TrollPass, (-4, -5)),
                "You lay his name under a pile of stones and weigh it down. The wind, which never stops up here, stops for a moment.",
            )],
        ),
        stage(
            "Tell Kettil that the man in the ice no longer has to wait.",
            &[Talk(
                Kettil,
                &[
                    You("His name was Leif. He had a message, and it has been delivered."),
                    Them(
                        "Leif. Hm. I went back there yesterday. His eyes are closed now. I did not do that. Here, he would have wanted you to have his purse. He has no use for it.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "In Frosthold, they now sing a new verse. It is about Leif. Ulfar's statue has lost its nose, and nobody will say how.",
        120,
        260,
    )],
    ..SIMPLE
};

pub const THE_WEAVERS_DEBT: Quest = Quest {
    title: "The Weaver's Debt",
    genre: Genre::Intrigue,
    giver: Halla,
    offer: &[
        Them(
            "You are new, so you can keep a secret. My blue is running out. Everybody in Frosthold loves my blue. Nobody knows where I have it from.",
        ),
        You("And where is that?"),
        Them(
            "From a man who lives in a hole. He collects frost moss, and I have owed him for two winters. Bring him this purse, and ask for more. Ask nicely.",
        ),
    ],
    accept: "I will take him the purse.",
    stages: &[
        stage(
            "Halla owes money to the man who collects frost moss for her. He lives in the Frostvein Cavern.",
            &[Decide(
                Skarde,
                &[
                    You("Halla sends you what she owes."),
                    Them(
                        "Money. What should I do with money down here? Buy a darker hole? I wanted her to come herself. I told her so. Two winters ago. She laughed.",
                    ),
                    You("You collect the moss for her."),
                    Them("It glows a little when you hum. I hum her songs. Do not tell her that."),
                ],
                &[
                    reply(
                        "Tell her yourself. Bring her the moss in person.",
                        "In the city? With all those. People? I would have to wash. Hm. Hm! Is there still a bath behind the smithy?",
                        To::Stage(1),
                    ),
                    reply(
                        "She will not come. Take the money and let her go.",
                        "You are honest. That is worse than the cold. Here is the moss. It is the last that I have picked. Tell her that the blue is used up.",
                        To::Stage(2),
                    ),
                ],
            )],
        ),
        stage_to(
            "Skarde wants to come to the city. Warn Halla.",
            &[Talk(
                Halla,
                &[
                    You("He is bringing the moss himself. He is taking a bath first."),
                    Them(
                        "He is what? Skarde? Oh no. Oh. I have two different shoes on. Has he said anything? What did he say? Never mind, tell me everything, and hold this yarn.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Bring Halla the last of the moss.",
            &[Talk(
                Halla,
                &[
                    You("This is the last. The blue is used up, he says."),
                    Them(
                        "Used up. Then it was never about the money. I did laugh back then, you know. I was startled. I have been thinking about it for two winters. Well. Then there will be grey banners from now on.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The new banners of Frosthold are so blue that travellers stop. At the market, a shy man hums along.",
            70,
            170,
        ),
        ending(
            "The new banners are grey. Everybody says that they look dignified.",
            110,
            150,
        ),
    ],
    ..SIMPLE
};

pub const THE_OATH_STONE: Quest = Quest {
    title: "The Oath Stone",
    genre: Genre::Exploration,
    giver: Einar,
    requires: &[QuestId::TheChildInTheSnow],
    level: 3,
    offer: &[
        Them(
            "I opened the door for that girl, and since then I cannot bear my own face. There is an old custom. You take your guilt to the Starfall Stone and leave it there. But I am not allowed to leave my post.",
        ),
        You("Can somebody else carry it?"),
        Them(
            "If he is stupid enough to walk through the whole north for it. I would be in your debt forever.",
        ),
    ],
    accept: "Then give me your guilt.",
    stages: &[
        stage(
            "Einar wants his guilt taken to the Starfall Stone in the far north-west.",
            &[Receive(
                Einar,
                &[Them(
                    "This is my guard's whistle. I did not blow it that day. Leave it there. And if the stone says something, please do not tell me.",
                )],
                GuardWhistle,
            )],
        ),
        stage(
            "Lay Einar's whistle down at the Starfall Stone.",
            &[
                look(
                    "Lay the whistle down at the stone",
                    Clue::Glint,
                    At(NorthStone, (1, -1)),
                    "All around the stone lie things: rings, knives, a doll, a crown made of wood. You lay the whistle with them. As you leave, you hear it, very faintly, as if somebody were trying it out.",
                ),
                Fight(
                    "Something does not want to let you go",
                    At(NorthStone, (-2, -2)),
                    &[Wight, Wight],
                ),
            ],
        ),
        stage(
            "Return to Einar.",
            &[Talk(
                Einar,
                &[
                    You("It is done."),
                    Them(
                        "I know. I slept last night, for the first time. And Yrsa came by this morning. She brought me a whistle that she had carved herself. She said I had looked as if I had lost mine.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(80, 230)],
    ..SIMPLE
};

pub const WOLVES_OF_THE_NORTH: Quest = Quest {
    title: "Wolves of the North",
    genre: Genre::Hunt,
    giver: Gunnar,
    offer: &[Them(
        "According to my list, we have forty barrels of meat. According to the wolves, we have thirty-one. Correct the wolves. Six will do.",
    )],
    accept: "I will correct them.",
    stages: &[
        stage(
            "Gunnar wants six wolves dead. They roam around Frosthold and the Frostfang Den.",
            &[Kill(Wolf, 6)],
        ),
        stage(
            "Report to Gunnar.",
            &[Talk(
                Gunnar,
                &[
                    You("Six wolves, struck off the list."),
                    Them(
                        "I like you. You speak my language. Sign here. And here. And here is your money.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(75, 90)],
    ..SIMPLE
};

pub const EMBERS_FOR_THE_FORGE: Quest = Quest {
    title: "Embers for the Forge",
    genre: Genre::Hunt,
    giver: Torvald,
    level: 3,
    offer: &[Them(
        "Coal does not get hot enough for what I want to make. Ember fiends do. Put out four of them, and something of their fire will stick to you. It always does. That is enough for me.",
    )],
    accept: "I will bring you their fire.",
    stages: &[
        stage(
            "Torvald needs the fire of four ember fiends from the Ashlands in the south-east.",
            &[Kill(EmberFiend, 4)],
        ),
        stage(
            "Your clothes are still glimmering. Quickly, to Torvald.",
            &[Talk(
                Torvald,
                &[
                    You("I think my sleeve is still burning."),
                    Them(
                        "Hold still! There. Do you see that colour? White with a blue edge. I have been dreaming of this for ten years. Take this, and a new sleeve.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(160, 190)],
    ..SIMPLE
};

pub const THE_RESTLESS_DEAD: Quest = Quest {
    title: "The Restless Dead",
    genre: Genre::Hunt,
    giver: Solveig,
    level: 3,
    offer: &[Them(
        "I have buried half of this city, and I did it properly. And yet they walk about out there. It is not my dead, those are older. But they wake mine up. Lay six wights to rest for me.",
    )],
    accept: "They shall sleep.",
    stages: &[
        stage(
            "Mother Solveig asks you to lay six wights to rest. They walk the moors and the far north.",
            &[Kill(Wight, 6)],
        ),
        stage(
            "Tell Mother Solveig.",
            &[Talk(
                Solveig,
                &[
                    You("Six of them are lying down again."),
                    Them(
                        "I heard it. It has become quieter under the floor. Take this, it is from the collection. The dead would like to contribute too.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(120, 150)],
    ..SIMPLE
};
