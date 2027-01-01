//! Finds on the Drowned Coast.

use super::super::prelude::*;

pub const IF_FOUND_RETURN: Quest = Quest {
    title: "If Found, Please Return",
    genre: Genre::Intrigue,
    giver: Treleaven,
    find: found(
        "A brass tag on a chain",
        Clue::Glint,
        Carried(Drowned, SunkenAbbey),
        "The drowned man has a new rope around his waist and a net over his shoulder. In the net are three silver candlesticks.\n\nA brass tag hangs from his neck. Somebody has polished it lately.",
        BrassTag,
    ),
    level: 7,
    accept: "Return him, then. Or at least the tag.",
    stages: &[
        stage(
            "One of the Drowned in the Sunken Abbey wore a brass tag. It belongs to a salvage company, and the yard is at Saltreed Farm, to the east. Return it to Treleaven, and have a look around.",
            &[
                Talk(
                    Treleaven,
                    &[
                        Them(
                            "Number Twelve! You have brought him... oh. Only the tag. That is a shame. He was so reliable.",
                        ),
                        You("He was dead."),
                        Them(
                            "He was when I hired him. Well. Shortly afterwards. Clause nine: the employment does not end with the breath. They go down, they come up, they bring silver. Nobody has ever complained.",
                        ),
                        You("Can they?"),
                        Them("There is a box for suggestions. Over there. I am a modern employer."),
                    ],
                ),
                look(
                    "Look into the box for suggestions",
                    Clue::Box,
                    At(SaltreedFarm, (6, -5)),
                    "It is a good, solid box, and it is full. All the slips are wet. They are written in different hands, some neat, some hardly to be read, and they all say the same.\n\n'May we stop.'",
                ),
            ],
        ),
        stage(
            "Treleaven lets his drowned divers go on working. His daughter Endelyn keeps the books, in the barn of Saltreed Farm. Talk to her, and read one of those contracts.",
            &[
                Talk(
                    Endelyn,
                    &[
                        Them("If you want to hire on: do not. I am not supposed to say that."),
                        You("You keep the books."),
                        Them(
                            "Twenty-three divers. I write down what they bring, and what they are owed. Nobody collects it. The sum is on the last page, and it does not let me sleep.",
                        ),
                        You("Your father seems to sleep well."),
                        Them(
                            "He cried at every funeral. Then he found out that they come back if one reads the roll on the shore in the evening. And he did not have to cry any more. That is all it was, at first.",
                        ),
                    ],
                ),
                find(
                    "Read the divers' contract",
                    Clue::Papers,
                    Room(SaltreedFarm, Barn, 0, (-2, 4)),
                    "Ten clauses on good paper. The last one has been underlined, and somebody has written something in the margin.",
                    DiversContract,
                ),
            ],
        ),
        stage(
            "The divers may stop when the golden altar of the abbey is ashore, and there has never been a golden altar. Somebody should hear their side of it. Go to the Sunken Abbey, west of the farm.",
            &[Fight(
                "Get past those who are still at work",
                At(SunkenAbbey, (-3, -6)),
                &[Drowned, Drowned, Drowned],
            )],
        ),
        stage(
            "One of the Drowned has not attacked you. He is standing by the wall of the abbey, and he is whistling. His tag says Number One.",
            &[Talk(
                Kitto,
                &[
                    Them(
                        "Number... One. Kitto. Kitto Penrose. It is slow. The words are... full of water.",
                    ),
                    You("Do you want to go on with this?"),
                    Them(
                        "There is no altar. We have looked. Four years. Everybody knows. But it says, when it is done. And we signed.",
                    ),
                    You("What brings you back?"),
                    Them(
                        "The roll. He reads the roll, and one says 'here'. One cannot help it. You would say it, too. If nobody said my name... I think I could lie down.",
                    ),
                ],
            )],
        ),
        stage(
            "The dead come because their names are read out. As long as Treleaven has the roll, they will get up in the evening. Talk to him at Saltreed Farm.",
            &[Decide(
                Treleaven,
                &[
                    Them("You have spoken to Number One? How is he? He used to whistle."),
                    You("He still does. He wants to lie down."),
                    Them("He never said anything."),
                ],
                &[
                    reply(
                        "There is no altar. Burn the roll, and let them go.",
                        "It is a good business, you know. But if I burn it, then I have buried them. All twenty-three. Then I have to... yes. All right. You do it. Read it out one last time. I cannot.",
                        To::Stage(5),
                    ),
                    reply(
                        "Then pay them. For every single day.",
                        "Endelyn has the sum? Of course she has. Nine hundred and... that is the yard. That is the house, and the horse, and the yard. Yes. I suppose that it is.",
                        To::Stage(6),
                    ),
                    reply(
                        "Silver is silver. What do you pay for the next tag?",
                        "Ah! A person of business! Ten for each tag, and the candlesticks are yours. Do use the box, if you have any suggestions.",
                        To::End(2),
                    ),
                ],
            )],
        ),
        stage_to(
            "You have the roll of the divers. Go to the shore by the Sunken Abbey and read it out, for the last time.",
            &[look(
                "Read out the roll at the abbey",
                Clue::Papers,
                At(SunkenAbbey, (6, -3)),
                "Twenty-three names, and twenty-three times somebody in the reeds says 'here'. At the bottom, Endelyn has added a line. You read that, too.\n\n'Thank you. That is all.'\n\nNobody moves. Then Number One begins to whistle, and they turn round and walk back into the water. This time nobody counts them.",
            )],
            To::End(0),
        ),
        stage(
            "Treleaven sells his yard to pay the dead. But in the night, the wreckers broke in. They did not want the silver. They took the roll, and with it twenty-three men who never complain. Their camp is south of the farm.",
            &[
                Fight(
                    "Put an end to the wreckers' plans",
                    At(WreckersCamp, (-4, -4)),
                    &[Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Find the roll of the divers",
                    Clue::Papers,
                    At(WreckersCamp, (4, -6)),
                    "They have read it out already. They have added three names at the bottom, in red. None of them is a wrecker's.",
                    DiversRoll,
                ),
            ],
        ),
        stage_to(
            "You have the roll again. Endelyn should have it, in the barn of Saltreed Farm.",
            &[Hand(
                Endelyn,
                &[
                    You("It is the last one. There is no copy."),
                    Them(
                        "Good. Then I will do it properly. First I read the name, then I say what they are owed, and then I put it down by the water. Twenty-three little heaps. It will take all night.",
                    ),
                    You("And your father?"),
                    Them(
                        "He is carrying the bags. He has started to cry again. I think that it is a good sign.",
                    ),
                ],
                DiversRoll,
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Treleaven stands on the shore in the evenings, and says nothing. Sometimes somebody whistles out there. It might be the wind.",
            200,
            480,
        ),
        ending(
            "In the morning, the money still lay by the water, twenty-three little heaps. But there was a shell on top of each of them. Endelyn has filed them under receipts.",
            160,
            540,
        ),
        ending(
            "You get ten for every tag. The slips in the box have changed. They are asking for you by name now.",
            480,
            280,
        ),
    ],
    ..SIMPLE
};

pub const NINE_BOTTLES: Quest = Quest {
    title: "Nine Bottles",
    genre: Genre::Mystery,
    giver: Tressa,
    find: found(
        "A bottle in the reeds",
        Clue::Glint,
        Lies(At(EelersHut, (-5, -4))),
        "A bottle has been caught in the reeds. There is a paper in it, and somebody has scratched a number into the glass: four.",
        BottleFour,
    ),
    level: 9,
    accept: "Somebody needs help.",
    stages: &[
        stage(
            "A man is trapped in a cave by the sea and writes letters in bottles. This is the fourth. Look for the others before you go: the water carries everything to Leech Hollow, in the east, and to the Leaning Stones, north of Greywater.",
            &[
                find(
                    "Search the water at Leech Hollow",
                    Clue::Glint,
                    At(LeechHollow, (4, -4)),
                    "Another bottle. This one is older, and the number on it is a two. The same hand, and the same man. He has only just fallen in.",
                    BottleTwo,
                ),
                find(
                    "Search the water at the Leaning Stones",
                    Clue::Glint,
                    At(LeaningStones, (3, -4)),
                    "A third bottle, with a seven on it. The glass has been scratched in a hurry. And the handwriting is a different one.",
                    BottleSeven,
                ),
            ],
        ),
        stage(
            "The seventh bottle says that it is a trap. There is no man with a broken leg, there is only one who writes. The cave is the Smugglers' Hole, west of Greywater. Decide how you want to go in.",
            &[choose(
                "Look at the entrance of the cave",
                Clue::Tracks,
                Cave(SmugglersHole, 0),
                "It is just as in the letters. A rope hangs down, and there is a lamp, so that nobody falls. Somebody is groaning further in, and he does it rather well.\n\nThe seventh letter speaks of a sea door at the back.",
                &[
                    reply(
                        "Go in by the front, and call out to him.",
                        "The groaning stops. 'Places, please,' says somebody, quite calmly.",
                        To::Stage(2),
                    ),
                    reply(
                        "Climb round, and come in by the sea door.",
                        "It is cold, and it stinks of fish. But the men by the lamp are sitting with their backs to you. One of them is reading something to the others, and one is wiping his eyes.",
                        To::Stage(3),
                    ),
                ],
            )],
        ),
        stage_to(
            "They were waiting for you, in the Smugglers' Hole. Fight your way through.",
            &[Fight(
                "Fight those who were waiting for you",
                Cave(SmugglersHole, 3),
                &[Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
            )],
            To::Stage(4),
        ),
        stage(
            "You are behind them, in the Smugglers' Hole, and they have not noticed.",
            &[Fight(
                "Interrupt the reading",
                Cave(SmugglersHole, 3),
                &[Bandit, Bandit, BanditArcher],
            )],
        ),
        stage(
            "The one who wrote the seventh letter must still be in the Smugglers' Hole, in the deepest chamber.",
            &[Talk(
                Tressa,
                &[
                    Them(
                        "You have read number seven! I only had the one bottle. I needed the other one for a guard.",
                    ),
                    You("Who writes the rest?"),
                    Them(
                        "Silvan. He sits at a table, with a glass of wine, and reads it to the others. They laugh at the sad parts. My brother came here with a rope in the spring. I came to look for my brother.",
                    ),
                    You("And where is this Silvan now?"),
                    Them(
                        "In the next chamber, pretending to be a prisoner. He has tied himself up. I think that he has always wanted to know whether it works.",
                    ),
                ],
            )],
        ),
        stage(
            "Silvan, who wrote the letters, sits in the next chamber and pretends to be a prisoner. Talk to him.",
            &[Decide(
                Silvan,
                &[
                    Them(
                        "Thank heaven! A rope! My leg, I fear, is... you are not looking at my leg.",
                    ),
                    You("I have read your letters."),
                    Them(
                        "Which one? Not the second, I hope. The second is weak. Four is good. 'I have eaten the candle.' I wept when I wrote that.",
                    ),
                    You("How many people have come?"),
                    Them(
                        "Forty-one. Forty-one people have read something that I wrote, and got up from the table, and left. Name me one poet who can say that of himself.",
                    ),
                ],
                &[
                    reply(
                        "The clerk of warrants will want to read you, too.",
                        "Hedrek? The man has no ear. May I at least write the confession myself?",
                        To::Stage(6),
                    ),
                    reply(
                        "You will write one more. To the families of those who came.",
                        "Forty-one letters. But I do not... I do not know how one writes it when it is true.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage_to(
            "Silvan is on his way to the barracks of Greywater, in the south-west of the city. See what the clerk Hedrek has to say.",
            &[Talk(
                Hedrek,
                &[
                    Them(
                        "Forty-one counts. And he has handed in his confession in verse. I have had to make a new form.",
                    ),
                    You("Will it do?"),
                    Them(
                        "He rhymes 'remorse' with 'of course'. He will hang for the other thing. But between you and me, he ought to hang for that.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Silvan sits in the Smugglers' Hole and writes forty-one letters. Tressa keeps an eye on him. Ask her how it is going.",
            &[Talk(
                Tressa,
                &[
                    You("How far has he got?"),
                    Them(
                        "The ninth. He has been at it for six hours. He has crossed out every beautiful word.",
                    ),
                    You("And your brother's?"),
                    Them(
                        "That was the first one. It says: 'He came at once.' Nothing else. I have read it about a hundred times. I hate it that it is good.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Silvan was hanged on a Monday. Hedrek has filed the confession, and now and then, when nobody is in, he takes it out and corrects it.",
            280,
            560,
        ),
        ending(
            "Forty-one families got a letter that autumn. Most of them have burnt it. But they all read it to the end first.",
            200,
            640,
        ),
    ],
    ..SIMPLE
};

pub const DO_NOT_BE_LATE: Quest = Quest {
    title: "Do Not Be Late",
    genre: Genre::Rescue,
    giver: Morwenna,
    find: found(
        "A dead man with a spade",
        Clue::Body,
        Wayside(SaltreedFarm, BogGraves, 50),
        "A man lies across the path, with a spade under his arm. Nobody has done him any harm. He has run until his heart stopped.\n\nIn his bag are a dry dress and a loaf of bread. The bread is hard. He has been lying here for two days. A note is pinned to the inside of his coat, where nobody could miss it.",
        ThursdayNote,
    ),
    level: 10,
    accept: "Run.",
    stages: &[
        stage(
            "Somebody was to be dug out on Thursday, to the left of the crooked stone, and it is no longer Thursday. That must be the Bog Graves, north-west of Saltreed Farm. Hurry.",
            &[
                Fight(
                    "Drive off what has heard it, too",
                    At(BogGraves, (4, -5)),
                    &[Drowned, Drowned, Drowned],
                ),
                find(
                    "Dig to the left of the crooked stone",
                    Clue::Glint,
                    At(BogGraves, (-4, -7)),
                    "A reed sticks out of the fresh earth, and beside it is a little bell on a string. The string is moving. But the bell makes no sound, because somebody has wrapped a fine silk handkerchief around it.\n\nYou dig. The lid opens by itself. 'JORY,' says the dead woman, 'it is SATURDAY!'\n\nThen she sees that you are not Jory.",
                    SilkHandkerchief,
                ),
            ],
        ),
        stage(
            "The woman from the grave is called Morwenna, and she is very much alive. Talk to her, by the Bog Graves.",
            &[Talk(
                Morwenna,
                &[
                    Them("You have my bread. You have his spade. Where is my brother?"),
                    You("He ran all the way. His heart gave out."),
                    Them(
                        "Jory? He has never run in his life. He... then he was not late. He was going to be on time, for once.",
                    ),
                    You("Why were you in there?"),
                    Them(
                        "I was married to Pascoe of Greywater until Tuesday. I am his third. The two before me fell down the same stairs. So I thought that I had better die before he sees to it. Poppy milk, a reed and a brother with a spade. It was a good plan.",
                    ),
                    Them(
                        "And who has wrapped up my bell? It rang for two days. I thought that I had gone deaf.",
                    ),
                ],
            )],
        ),
        stage(
            "Morwenna wants to know whether she was right, and she wants to hear what is being said about her. Go with her to her own wake, in Pascoe's house in the east of Greywater. Talk to him, and look at the stairs.",
            &[
                Talk(
                    Pascoe,
                    &[
                        Them(
                            "How kind of you to come. She would have been touched. You knew Morwenna?",
                        ),
                        You("I met her only recently."),
                        Them(
                            "Such a careful woman. And then her heart, overnight. And before that, Agnes, on the stairs. And Lamorna, on the stairs. I have had the carpenter in twice.",
                        ),
                        Them(
                            "And this lady is an aunt? I did not know that there was an aunt. Do sit down, madam. You look as if you had seen a ghost.",
                        ),
                    ],
                ),
                look(
                    "Look at the stairs",
                    Clue::Glint,
                    Room(Greywater, House, 24, (-2, 4)),
                    "There is a nail in the post of the third step, at the height of an ankle. Somebody has painted it the colour of the wood. A piece of thin grey thread is still tied to it, and the knot is a very good one.",
                ),
            ],
        ),
        stage(
            "There is a nail on the stairs, and the silk handkerchief from the grave has a P on it. Show it to Hedrek, the clerk of warrants, in the barracks of Greywater.",
            &[Hand(
                Hedrek,
                &[
                    You("This was wrapped around the bell on her grave. He heard her ring."),
                    Them(
                        "P. That may be Pascoe. It may be Petrok. A nail is a nail, and a thread is a thread. The only one who could complain of him is dead. I have a form for that, and it says: closed.",
                    ),
                    You("What if the dead woman complained in person?"),
                    Them(
                        "Then I should need a new form. But I would bring my own ink. I have waited eleven years for a word against that man.",
                    ),
                ],
                SilkHandkerchief,
            )],
        ),
        stage(
            "Hedrek would listen, if a dead woman complained. Morwenna hides in the temple, in the north-west of Greywater. Decide with her what is to be done.",
            &[Decide(
                MorwennaInTemple,
                &[
                    Them(
                        "I sat on my own sofa, and he offered me my own biscuits. He said that I was never any trouble. That was his speech. Never any trouble.",
                    ),
                    You("What do you want to do?"),
                    Them(
                        "I still have the dress from the grave. There is earth on it. And I know which step creaks.",
                    ),
                ],
                &[
                    reply(
                        "Haunt him. I will hold the lamp from below.",
                        "I have waited four days to use this voice. Tell your clerk to stand behind the door at midnight.",
                        To::Stage(5),
                    ),
                    reply(
                        "Take his money and go. Let him keep the grave.",
                        "That would be the sensible thing. And the next one? He has already asked the baker's daughter how she likes his house. Well. Be sensible, Morwenna. The key is under the clock.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "At midnight, Morwenna came down the stairs in her shroud, and the third step creaked. Talk to Pascoe. Hedrek is standing behind the door with his ink.",
            &[Talk(
                Pascoe,
                &[
                    Them(
                        "She was on the stairs. She had earth in her hair. She asked me how the carpenter was.",
                    ),
                    You("And what did you tell her?"),
                    Them(
                        "That I heard it. I went back on Friday, to put the flowers straight, and it rang. Such a small bell. I thought, what will people say? And I had my handkerchief with me.",
                    ),
                    You("You left her down there."),
                    Them(
                        "I did not do anything! That is what I told her. I never did anything. I only ever made sure that it was quiet. Why is that door open?",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Morwenna will take her share and disappear. The money is in Pascoe's house, in the east of Greywater. He is asleep.",
            &[find(
                "Take the money from behind the clock",
                Clue::Sack,
                Room(Greywater, House, 24, (-2, 2)),
                "A heavy purse, and next to it three wedding rings in a saucer. He has had them cleaned. There is room for a fourth.",
                PascoesPurse,
            )],
        ),
        stage_to(
            "Bring Morwenna the purse. She is waiting in the temple of Greywater.",
            &[Hand(
                MorwennaInTemple,
                &[
                    Them(
                        "All of it? Good. Half of this is for Jory. He gets a stone that is straight.",
                    ),
                    You("Where will you go?"),
                    Them(
                        "Somewhere without an upper floor. I shall write to the baker's daughter. I will sign it with my own name. She may make of that what she likes.",
                    ),
                ],
                PascoesPurse,
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Hedrek has a new form: 'Dead, complaining in person'. Morwenna was the first to sign it. Then she went to look for her brother, and she buried him on a Thursday.",
            260,
            700,
        ),
        ending(
            "The baker's daughter got a letter from a dead woman and laughed about it. Then she went to look at the stairs. She has married a fisherman, who lives in a boat.",
            420,
            600,
        ),
    ],
    company: &[fellow(
        Morwenna,
        2,
        3,
        &[
            "Do I look like an aunt? I am trying to look like an aunt.",
            "Two days. I have sung every song that I know. There are fewer than one thinks.",
            "Jory always carried the bag. I keep looking round for him.",
            "All this air. People have no idea how much of it there is.",
        ],
    )],
    ..SIMPLE
};

pub const A_VERY_GOOD_LIKENESS: Quest = Quest {
    title: "A Very Good Likeness",
    genre: Genre::Bounty,
    giver: Digory,
    find: found(
        "A dead bounty hunter",
        Clue::Body,
        Wayside(Candlewick, Reedham, 50),
        "A man in good leather lies among the reeds. The fen has got him, not a blade. In his breast pocket is a warrant that has been folded and unfolded many times.\n\nYou look at the drawing for a long while. It is a very good likeness.\n\nIt is you.",
        OwnWarrant,
    ),
    level: 12,
    accept: "I would know if I had done that.",
    stages: &[
        stage(
            "You are wanted in Greywater, and you have not done any of it. Ask the clerk Hedrek in the barracks, and old Bettris in Reedham, north-east of the city, who has seen you. And look at the barn there that you are said to have burnt.",
            &[
                Talk(
                    Hedrek,
                    &[
                        Them("How punctual. Most of them have to be carried in."),
                        You("I have not done any of this."),
                        Them(
                            "No. You were somewhere else at the time. I have three reports that complain of it. But eleven people have seen you, and they all describe the same boots.",
                        ),
                        Them(
                            "Bring me the other one. Until then, I would advise you not to be helpful in public.",
                        ),
                    ],
                ),
                Talk(
                    Bettris,
                    &[
                        Them(
                            "You have got a nerve! You took my lamp oil. And you had mended my roof first! Who mends a roof and then robs people?",
                        ),
                        You("Look closely. Was it me?"),
                        Them(
                            "Hm. You are taller. And you hummed, the other day. You were nicer, too. You had a chipped tooth, and you asked me if there was anything that needed doing.",
                        ),
                    ],
                ),
                look(
                    "Look at the burnt barn in Reedham",
                    Clue::Ashes,
                    At(Reedham, (9, -2)),
                    "There is not much left of it. But the gate was opened first, and there are hoofprints leading out: somebody has let the cows go. A piece of paper has been nailed to the post.\n\n'Sorry.'",
                ),
            ],
        ),
        stage(
            "Somebody goes around in your name, mends roofs and hums. Afterwards, things are missing. Other hunters have tracked him to the Leaning Stones, north of Greywater. Get there, and look at his camp.",
            &[
                Fight(
                    "Convince the hunters that they have the wrong one",
                    At(LeaningStones, (-4, -5)),
                    &[Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Search the camp",
                    Clue::Papers,
                    At(LeaningStones, (0, -4)),
                    "A blanket, half an onion, and a pair of boots that look very much like yours. Somebody has painted them to make them look worn. Beside them lies a notebook.",
                    HeroNotebook,
                ),
            ],
        ),
        stage(
            "The notebook is called 'How to Be a Hero'. Its author is sitting at the Leaning Stones, behind the largest one, and holds his hands over his head.",
            &[Talk(
                Digory,
                &[
                    Them("Please do not hit me, I am... oh no. Oh no, it is you."),
                    You("And who are you?"),
                    Them(
                        "You. I mean, Digory. A man bought me a beer once, because he thought that I was you. It was the best evening of my life. So the next morning I asked somebody if there was anything that needed doing.",
                    ),
                    You("And the barn? The toll?"),
                    Them(
                        "That was after I got companions. Heroes have companions! Crowe says so. I go in first, and ask about the well, and everybody comes out to look at me. And then the others come in from the back. I let the cows out. I always let the cows out.",
                    ),
                ],
            )],
        ),
        stage(
            "A robber named Crowe uses Digory to get people out of their houses. Digory has only just understood that. Decide what to do with him.",
            &[Decide(
                Digory,
                &[
                    Them(
                        "Crowe is at the Eeler's Hut, in the east. He is waiting for me. We were going to do Candlewick next. I was going to mend a fence there.",
                    ),
                    You("There is a price on my head because of you."),
                    Them(
                        "I know. Seven hundred! I was so proud. I am sorry. It is just a lot of money.",
                    ),
                ],
                &[
                    reply(
                        "Then play me once more, and take me to Crowe.",
                        "With you? Both of us? I... may I hum? I hum when I am afraid. I have been humming for a year.",
                        To::Stage(4),
                    ),
                    reply(
                        "You are coming with me to the clerk.",
                        "Yes. That is what you would do. I mean, it is what I would have done, if I were. Oh, you know what I mean.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "Crowe and his men are waiting at the Eeler's Hut, south-east of Greywater, for a hero who mends fences. They are about to meet two of them.",
            &[Fight(
                "Defeat Crowe and his men",
                At(EelersHut, (-4, -5)),
                &[Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
            )],
        ),
        stage(
            "Crowe will not rob anybody any more, and Digory has fought like... well, like you. Hedrek in the barracks of Greywater still needs somebody for his warrant.",
            &[Decide(
                Hedrek,
                &[
                    Them(
                        "Crowe, dead. Four others, dead. And there are two of you in my file. It makes the file untidy. Which one do I cross out?",
                    ),
                    You("Where is the boy?"),
                    Them("Outside. He is mending my gutter. Nobody has asked him to."),
                ],
                &[
                    reply(
                        "The other one drowned in the fen. I saw it myself.",
                        "Did he. Dead is one form. How considerate of you both. Then there is nobody on my roof, and I can stop worrying that he will fall off.",
                        To::End(0),
                    ),
                    reply(
                        "Neither. Write that the hero was helpful twice.",
                        "In two places at once. That will annoy whoever has to read it after me. I like it.",
                        To::End(1),
                    ),
                ],
            )],
        ),
        stage_to(
            "Bring Digory to Hedrek, in the barracks of Greywater.",
            &[Talk(
                Hedrek,
                &[
                    Them(
                        "So this is the original? No. The copy. I see what they mean about the boots.",
                    ),
                    You("He was used. A man named Crowe did the robbing."),
                    Them(
                        "I shall write that down. It makes two years out of ten. Alive is three forms, by the way. You could have saved me two of them.",
                    ),
                    You("He let the cows out."),
                    Them("Eighteen months, then. Can he do gutters?"),
                ],
            )],
            To::End(2),
        ),
    ],
    endings: &[
        ending(
            "In Candlewick there is a farmhand who mends roofs and hums. He never asks if anything needs doing. He just looks.",
            340,
            850,
        ),
        ending(
            "There are two of you on the roads now. If somebody thanks you for something that you have not done, smile, and ask about the cows.",
            340,
            850,
        ),
        ending(
            "The roof of the barracks is tight, for the first time in forty years. Hedrek says that they will be sorry to let him go. Crowe is still out there somewhere, looking for a hero.",
            500,
            700,
        ),
    ],
    company: &[
        ally(
            Digory,
            4,
            4,
            &[
                "Do you always walk in front? I have been walking in the middle. That was wrong, was it not?",
                "What do you do when somebody has nothing that needs doing? I never knew what to say then.",
                "Mm-hm-hmm. Sorry. Mm-hm.",
            ],
        ),
        fellow(
            Digory,
            6,
            6,
            &[
                "I could still mend that fence over there. It would only take a moment.",
                "Did you really slay the thing with the... no. It does not matter. I have told everybody that I did.",
            ],
        ),
    ],
    road: &[meet(
        6,
        Attack(
            "Crowe does not like to lose a hero. He has sent some people to fetch him back.",
            &[Bandit, Bandit, BanditArcher],
        ),
    )],
    ..SIMPLE
};
