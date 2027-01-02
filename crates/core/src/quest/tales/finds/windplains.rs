//! Finds on the Windplains.

use super::super::prelude::*;

pub const NOT_ONE_STONE: Quest = Quest {
    title: "Not One Stone",
    genre: Genre::Intrigue,
    giver: Oyun,
    find: found(
        "A dead rider",
        Clue::Body,
        Wayside(KestrelFord, Ironmoor, 40),
        "A young rider lies in the grass, with an arrow in his back. It has blue feathers, like those of the guild. The grass around him is trampled: his horse has stood here for a long time and kept the crows away.\n\nHe was carrying a letter. A cord with many knots is wrapped around it.",
        WarLetter,
    ),
    level: 11,
    accept: "If this arrives, there will be a war. And if it does not?",
    stages: &[
        stage(
            "A dead rider was carrying a declaration of war to Ironmoor, signed by Oyun, the elder of Windhollow. Ask her whether she means it. Windhollow is south-west of the city.",
            &[Talk(
                Oyun,
                &[
                    Them("That is Temur's cord. Where is Temur?"),
                    You("He is dead. He was carrying a declaration of war, with your name on it."),
                    Them(
                        "My name? I cannot write, child. None of us can. We tie. Give me that cord. My eyes are bad, but my fingers can read.",
                    ),
                    Them(
                        "'Come to the wedding. Bring the children. There will be too much to eat.' That is what I sent them. It took me nine years to tie that.",
                    ),
                    You("Where did he spend the night?"),
                    Them("At Kestrel Ford. He was nineteen. He had put flowers on the saddle."),
                ],
            )],
        ),
        stage(
            "Oyun had invited the guild to a wedding. Somebody at Kestrel Ford has turned the invitation into a war. Rainald the arms dealer put the rider up for the night. Talk to him, and have a look at his stove.",
            &[
                Talk(
                    Rainald,
                    &[
                        Them(
                            "Spears! Shields! Arrows by the hundred! Nothing for you? For your neighbour, then? Your neighbour is buying, you know.",
                        ),
                        You("A rider slept here, a few nights ago."),
                        Them(
                            "The boy with the flowers? Charming. I could not sell him anything. It was quite discouraging. It is a hard trade, peace. I have four thousand arrows in there, and the woodworm does not pay.",
                        ),
                    ],
                ),
                find(
                    "Look into the stove",
                    Clue::Ashes,
                    At(KestrelFord, (6, -2)),
                    "Blue feathers, a lump of sealing wax, and a bundle of paper that has only burnt at the edges. Somebody has written the same sentence on it, nineteen times, until it looked as if an old woman had done it.",
                    PractisedLetter,
                ),
            ],
        ),
        stage(
            "Rainald wrote the declaration of war himself. And he will not have relied on one messenger. Warn Walburga, the mistress of the guild, in the great hall of Ironmoor.",
            &[Decide(
                Walburga,
                &[
                    Them(
                        "You are late. I had one of those yesterday. 'Not one stone.' I have four hundred men with their lamps lit, and we march at dawn.",
                    ),
                    You("It was written by an arms dealer. Here. He practised."),
                    Them(
                        "Nineteen times. Hm. That is paper. I have just told four hundred angry people that they may be angry. I cannot go out there with paper.",
                    ),
                ],
                &[
                    reply(
                        "Then I will bring you the man himself.",
                        "Do that. Before dawn. I can make a speech until then. It will be the longest of my life, and I hate speeches.",
                        To::Stage(3),
                    ),
                    reply(
                        "Order every arrow he has. And have Oyun do the same.",
                        "For the same hour? At the same place? And then he stands there with his cart, in the middle... You are a wicked person. I shall have that written down in a friendly way.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage(
            "Walburga holds a speech, and it will not last for ever. Fetch Rainald from Kestrel Ford. He has hired guards, from his own stock.",
            &[Fight(
                "Get past Rainald's guards",
                At(KestrelFord, (5, -6)),
                &[Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
            )],
        ),
        stage_to(
            "Rainald sits in a cellar of Ironmoor. Talk to Walburga.",
            &[Talk(
                Walburga,
                &[
                    Them(
                        "I talked for five hours. At the end, I told them about my grandmother. Two of them wept. I think that it was the hour.",
                    ),
                    You("And the war?"),
                    Them(
                        "Is off. The girl who sweeps the hall is from the plains. She has read us the cord. 'There will be too much to eat.' Do you know that nobody has ever invited us anywhere?",
                    ),
                    You("Then you should go."),
                    Them("What does one bring?"),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Walburga has ordered all of Rainald's arrows, to be delivered at the Sky Altar. Oyun in Windhollow must order the same, for the same hour.",
            &[Talk(
                Oyun,
                &[
                    You("You need to buy four thousand arrows."),
                    Them(
                        "I need to bury a boy, and then I have a wedding. What would I do with arrows?",
                    ),
                    You(
                        "Nothing. You only need to stand there when they are delivered. So will the guild.",
                    ),
                    Them(
                        "Ah. We do that with wolves. One does not chase them. One only makes sure that everybody is looking. Tell him that I pay in horses. He will like that.",
                    ),
                ],
            )],
        ),
        stage_to(
            "Two hundred riders stand on one side of the Sky Altar, south-east of Windhollow, and four hundred miners on the other. In the middle is a man with a cart. Talk to him.",
            &[Talk(
                RainaldAtAltar,
                &[
                    Them(
                        "There has been a misunderstanding. Both parties have come at the same time. That is not how it is done.",
                    ),
                    You("They have compared their letters."),
                    Them(
                        "I see that. They are standing very close together. I have never seen them so close together. Is the old woman laughing?",
                    ),
                    You("She says that she still needs somebody to hold up the tents."),
                    Them("With what?"),
                    You("With four thousand arrows."),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The guild came to the wedding with eleven carts of coal and no idea how to dance. Temur's place at the table was kept free. Somebody had put flowers on it.",
            300,
            780,
        ),
        ending(
            "The wedding at Windhollow went on for nine days, and the tents were held up by arrows with blue feathers. Rainald had to dance with everybody. He is serving his time as a cook.",
            340,
            740,
        ),
    ],
    road: &[meet(
        2,
        Attack(
            "Three men with brand-new spears block the road. They still have the price on them.",
            &[Bandit, Bandit, BanditArcher],
        ),
    )],
    ..SIMPLE
};

pub const THE_FOOD_IS_GOOD: Quest = Quest {
    title: "The Food Is Good",
    genre: Genre::Delivery,
    giver: Emmo,
    find: found(
        "A bundle of letters",
        Clue::Papers,
        Carried(Bandit, DesertersCamp),
        "The deserter has a bundle of letters under his shirt, tied up with a bootlace. You count nineteen of them, to nineteen mothers.\n\nThey are all written in the same hand.",
        NineteenLetters,
    ),
    level: 15,
    accept: "They should arrive, all the same.",
    stages: &[
        stage(
            "Nineteen deserters write home, and all of them in the same hand. Look around the Deserters' Camp, north of Ironmoor, for whoever holds the pen.",
            &[
                Fight(
                    "Get past the guards",
                    At(DesertersCamp, (-4, -6)),
                    &[Bandit, Bandit, BanditArcher],
                ),
                look(
                    "Look behind the camp",
                    Clue::Bones,
                    At(DesertersCamp, (5, -6)),
                    "Nineteen graves in two straight rows, each with a board, each with a name. The same names are on the letters. The oldest of them are three years old.\n\nBeside them are a folding table, an inkwell and a list. 'Otmar: has a dog. Rupert: mother afraid of thunder. Kuno: cannot write. Be careful.'",
                ),
            ],
        ),
        stage(
            "All nineteen of them are dead, and somebody goes on writing to their mothers. Deliver the letters that you can: to Gunda in the south of Ironmoor, to Alrun at Kestrel Ford, and to Frauke at Longgrass Farm, east of Windhollow.",
            &[
                Talk(
                    Gunda,
                    &[
                        Them(
                            "From Rupert! Give it to me, give it to me. 'The boots are holding.' I gave him those boots! Everybody laughed, and I said, wait and see.",
                        ),
                        You("You hear from him every month?"),
                        Them(
                            "For three years. He asks every time whether there has been thunder. I read them out to the whole street. He used to be such a poor writer. The army has done him good.",
                        ),
                    ],
                ),
                Talk(
                    Alrun,
                    &[
                        Them(
                            "'Kiss the dog for me.' Yes. Well. The dog died two winters ago. I have not written that to him. I did not want to upset him, out there.",
                        ),
                        You("He would understand."),
                        Them(
                            "He would cry. Otmar cries over everything. Tell him that the dog is well. Tell him that he is fat.",
                        ),
                    ],
                ),
                Talk(
                    Frauke,
                    &[
                        Them(
                            "Ah. The letter. Put it with the others, please. Over there, in the basket.",
                        ),
                        You("You are not opening it?"),
                        Them(
                            "Later. My Kuno cannot write. He always drew me a hen, and that meant that he was well. Three years ago a letter came, and there was no hen.",
                        ),
                        You("You have known it all this time."),
                        Them(
                            "He takes such trouble, that boy. In the second letter he asked me what Kuno likes to eat, and he made it sound like a joke between us. I thought, he is alone out there, and has nobody to write to. So I have answered him. I put it under the stone at the Khan's Mound.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Frauke has known for three years that a stranger writes to her, and she answers him. Her letters go to the Khan's Mound, east of the Deserters' Camp. He must be there.",
            &[Fight(
                "Calm those who lie in the mound",
                At(KhansMound, (-4, -6)),
                &[Wight, Wight, Wight],
            )],
        ),
        stage(
            "A young man sits by the Khan's Mound with a board on his knees. He has ink on his nose.",
            &[Decide(
                Emmo,
                &[
                    Them(
                        "That is my bundle. Then Jost is dead. He only carried the post, you know. He could not even hold a sword. He held it like a ladle.",
                    ),
                    You("He attacked me."),
                    Them(
                        "Yes. He always did that when he was afraid. Did they get them? Did Kuno's mother get hers?",
                    ),
                    You("They got them. Why do you do this?"),
                    Them(
                        "There was a fever, and then there was the winter. I was the only one who could write, so each of them asked me: tell her that I am well. And I did. And then they were dead, and then it was the first of the month again.",
                    ),
                ],
                &[
                    reply(
                        "Write them the truth. I will carry it.",
                        "I have written the same letter six hundred times. I do not know how any other one begins. 'Dear Mother' is wrong, is it not? Wait. Give me until tonight.",
                        To::Stage(4),
                    ),
                    reply(
                        "Go on writing. I have not seen anything.",
                        "Then I need somebody for the post. And a new sentence about the rain. And there is a twentieth letter now. Jost had a mother, too.",
                        To::Stage(6),
                    ),
                    reply(
                        "Come along. Somebody is waiting for you, and she makes soup.",
                        "For me? Nobody is waiting for... Kuno's mother? She KNOWS? But she told me about the harvest. She has knitted me socks!",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage(
            "Emmo needs an evening to find a beginning. Get the letters from him.",
            &[Receive(
                Emmo,
                &[
                    Them(
                        "Here. They are short. They were all brave, in the letters before, so I have written what they were really like. Rupert snored. Otmar gave his blanket away.",
                    ),
                    You("That is better."),
                    Them(
                        "I have signed them with my own name. That was the hardest part. I had to think for a moment.",
                    ),
                ],
                TrueLetters,
            )],
        ),
        stage_to(
            "Bring the true letters to those who wait for them: Gunda in Ironmoor, and Alrun at Kestrel Ford.",
            &[
                Talk(
                    Gunda,
                    &[
                        Them("Another one, so soon? 'Dear Gunda.' Why does he write... oh."),
                        You("He died three years ago. In his boots."),
                        Them(
                            "'He snored so loudly that we put him outside, and he laughed about it.' Yes. That is him. In all those fine letters, that was never him. Would you read on? I cannot see it properly. And close the window. The whole street is listening.",
                        ),
                    ],
                ),
                Talk(
                    Alrun,
                    &[
                        Them("Three years. So he died before the dog."),
                        You("He gave away his blanket."),
                        Them(
                            "He would. Then the dog was with him the whole time, and I have been sitting here and worrying about how to tell him. What a fool I am. Will you sit with me for a while?",
                        ),
                    ],
                ),
            ],
            To::End(0),
        ),
        stage(
            "Emmo does not know anything about Jost's mother, only that she lives somewhere and worries. He has his board on his knees, and you were the last one to see her son. Help him.",
            &[choose(
                "Finish the letter to Jost's mother",
                Clue::Papers,
                At(KhansMound, (2, -8)),
                "'Dear Mother,' it says. 'I am well. The food is good.' Then there is a blot, where he has waited for you.\n\n'You were there,' says Emmo. 'What did he do, at the end? I do not want it to be a lie from start to finish.'",
                &[
                    reply(
                        "'I was very quick on my feet today.'",
                        "Emmo writes it down and looks at it for a long time. 'She will be so pleased,' he says. 'He was always the last.'",
                        To::End(1),
                    ),
                    reply(
                        "'I delivered everything that I was given.'",
                        "Emmo writes it down. 'That is even true,' he says. 'You have seen to that.' Then he dries the ink, very carefully, with his sleeve.",
                        To::End(1),
                    ),
                ],
            )],
        ),
        stage_to(
            "Emmo is frightened of meeting the woman to whom he has been writing for three years. Bring him to Frauke, at Longgrass Farm.",
            &[Talk(
                Frauke,
                &[
                    Them(
                        "So that is what you look like. You are far too thin for your handwriting.",
                    ),
                    Them("Wipe your nose. There is ink on it. Not with your sleeve. Like that."),
                    You("He did not know that you knew."),
                    Them(
                        "I did think that the socks would give it away. Kuno has enormous feet. Well, come in. The soup has been on the fire since the second letter.",
                    ),
                ],
            )],
            To::End(2),
        ),
    ],
    endings: &[
        ending(
            "Nineteen windows were dark for a while. In the spring, a bundle was left at the Khan's Mound: nineteen answers. They all begin with 'Dear Emmo'.",
            380,
            1100,
        ),
        ending(
            "Twenty mothers get a letter on the first of every month. Their sons are well. The food is good. It rained, but it is dry now.",
            440,
            1000,
        ),
        ending(
            "Emmo lives at Longgrass Farm and writes letters for everybody on the plains who cannot. He signs them with a hen.",
            340,
            1200,
        ),
    ],
    company: &[fellow(
        Emmo,
        7,
        7,
        &[
            "She once wrote that the brown cow is called Agathe. Do you think that I may ask after Agathe?",
            "What if she wants to know what he was like, at the end? He asked for dumplings. Is that a good thing to say?",
            "I am wearing the socks. They are much too big. I never wondered about that.",
        ],
    )],
    ..SIMPLE
};

pub const WE_WERE_TEN: Quest = Quest {
    title: "We Were Ten",
    genre: Genre::Mystery,
    giver: Wiltrud,
    find: found(
        "Nine little figures",
        Clue::Glint,
        Lies(At(SkyAltar, (-3, -4))),
        "Nine little figures stand on a flat stone by the altar. They are made of clay and straw, and they have real hair. Somebody has broken the necks of six of them.\n\nThe seventh wears an apron. The paint on it is still wet.",
        FigureWithApron,
    ),
    level: 19,
    accept: "Then there are three left.",
    stages: &[
        stage(
            "Of nine people, six are dead. The seventh figure is Wiltrud, the miller of Windhollow, north-west of the Sky Altar. The eighth is called Leberecht, and he lives there, too. Warn both of them.",
            &[
                Talk(
                    Wiltrud,
                    &[
                        Them(
                            "That is my apron. That is the stain from the plums. Who... where did you find that?",
                        ),
                        You("What does it mean, 'we were ten'?"),
                        Them(
                            "We were on the road from the city to the plains, twenty-five years ago. Ten of us, and a storm. Nine got home. 'He fell behind,' one says. One says it so often that one can see it.",
                        ),
                        You("What was his name?"),
                        Them("Ruben. He sang. I can still hear it when I do not pay attention."),
                        Them(
                            "None of us wanted to see the others again. Only Leberecht turned up here, last autumn. I would not have known him. Twenty-five years, and the cold does things to a face.",
                        ),
                    ],
                ),
                Talk(
                    Leberecht,
                    &[
                        Them(
                            "I am only the eighth? I had counted on being earlier. Forgive me. I make jokes when I am cold, and I am always cold.",
                        ),
                        You("What happened in that storm?"),
                        Them(
                            "He had a stone in his boot. He sat down and said, 'one moment'. And they all looked at each other, and nobody said anything, and they went on. He called after them for a long time. He thought that they had not heard him.",
                        ),
                        Them("Let me go with you. I would rather walk than wait."),
                    ],
                ),
            ],
        ),
        stage(
            "Nine people left the tenth behind in a storm. Leberecht comes with you and shows you the place. It is in Grizzly Hollow, south of Windhollow, under an overhanging rock.",
            &[
                Fight(
                    "Drive the bears out of the hollow",
                    At(GrizzlyHollow, (-4, -5)),
                    &[Bear, Bear],
                ),
                look(
                    "Look under the rock",
                    Clue::Bones,
                    At(GrizzlyHollow, (4, -5)),
                    "No skeleton. But there is a hearth, and the bones of hares, very old and gnawed quite clean. Somebody has scratched lines into the rock, one for each day, and you count ninety-one of them.\n\nRuben did not die in that storm.",
                ),
            ],
        ),
        stage(
            "Ruben survived. So somebody has had twenty-five years to think about it. The clay of the figures is red, and there is red clay by the Broken Fort, south-east of the Sky Altar. Look for the place where they are made.",
            &[
                Fight(
                    "Get past the robbers in the fort",
                    At(BrokenFort, (-5, -5)),
                    &[Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Search the workshop",
                    Clue::Box,
                    At(BrokenFort, (6, -4)),
                    "A bench, a bucket of clay and a box full of hair, sorted in little paper bags. There are fingerprints in the wet clay. They come from a thumb and two fingers. The other two are missing.\n\nA tenth figure stands at the back. It has been finished for years. It is sitting down, and it is holding one of its boots.",
                    TenthFigure,
                ),
            ],
        ),
        stage(
            "The ninth of them is Hartmut, who lives like a hermit behind the Herder's Hut, north-west of Ironmoor. Leberecht would rather wait outside. Talk to Hartmut.",
            &[Talk(
                Hartmut,
                &[
                    Them("Number nine. Yes. Come in, or stay out. It is all the same."),
                    You("Leberecht and Wiltrud are still alive. We came to warn you."),
                    Them(
                        "I took his coat. Nobody has told you that, I suppose. He was sitting there with his boot in his hand, and I said, let me hold that for you. I still have it. I have never been cold since then, and never warm either.",
                    ),
                    Them("And who is still alive, did you say?"),
                    You("Leberecht."),
                    Them(
                        "Leberecht died that same winter, in my arms, in a barn. We buried him as Ruben, so that there would be a grave. Who have you brought here?",
                    ),
                ],
            )],
        ),
        stage(
            "The real Leberecht has been dead for twenty-five years. The man who travels with you stands outside, by the fence of the Herder's Hut. He has his gloves on. He always has his gloves on.",
            &[Decide(
                LeberechtAtHut,
                &[
                    Them("Is he well? Has he still got it? The coat, I mean."),
                    You("You said 'they'. 'They all looked at each other.' Not 'we'."),
                    Them(
                        "Did I? One gets careless, in company. I have not had any for such a long time.",
                    ),
                ],
                &[
                    reply(
                        "You had a stone in your boot, Ruben.",
                        "It was a very small one. I have kept it. I only ever wanted one of them to turn round. You could still do that, you know. Turn round, and go.",
                        To::Stage(5),
                    ),
                    reply(
                        "I am going for a walk. For an hour, perhaps.",
                        "One moment, you mean. Yes. Thank you. It will not even take that long.",
                        To::End(2),
                    ),
                ],
            )],
        ),
        stage(
            "Ruben wants to get past you, to the last two. He has waited for twenty-five years.",
            &[Betrayal(LeberechtAtHut, TurnedBlade, &[], Surrender)],
        ),
        stage(
            "Ruben has dropped his knife. He is sitting by the fence of the Herder's Hut and holds one of his boots. Decide.",
            &[Decide(
                LeberechtAtHut,
                &[
                    Them(
                        "Do you know what is strange? Since the fourth I have not been able to hear their voices any more. Only my own. 'One moment.' I thought that it would be the other way round.",
                    ),
                    You("What did you want from them?"),
                    Them(
                        "That they come back. All the time, for ninety-one days. I had already forgiven them. I had even prepared something funny to say.",
                    ),
                ],
                &[
                    reply(
                        "Then stay sitting here. I will fetch Hartmut.",
                        "With the coat? I do not know whether... Will you wait here? You will not go away while I am putting my boot on?",
                        To::End(0),
                    ),
                    reply(
                        "Six people are dead. You are going to Ironmoor.",
                        "Yes. Walk a little more slowly, please. I have only six toes. But I can keep up. I have always been able to keep up. It was just a stone.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "They sat by the fence until it was dark, the two who are left and the one they had left behind. Nobody knows what was said. In the morning, Ruben went to the wardens by himself, and he was wearing a coat.",
            520,
            1750,
        ),
        ending(
            "The court of Ironmoor sat for two days. Wiltrud was there on both of them. When he was led away, he stopped at the door, and she called out to all the others to wait.",
            600,
            1650,
        ),
        ending(
            "When you came back, there were nine broken figures on the fence, and a tenth, which was standing. Nobody has ever seen him again. In the mill at Windhollow, somebody else grinds the corn.",
            700,
            1300,
        ),
    ],
    company: &[fellow(
        Leberecht,
        1,
        3,
        &[
            "Would you lend me your coat for a moment? No. No, keep it on. One should never let go of one's coat.",
            "Ninety-one. That is a long time to wait for somebody.",
            "The toes go first, and then the fingers. I have read that somewhere.",
            "You always look round to see if I am still there. That is nice of you.",
        ],
    )],
    ..SIMPLE
};

pub const SOMEBODY_HAS_TO_COME: Quest = Quest {
    title: "Somebody Has to Come",
    genre: Genre::Bounty,
    giver: Wolfram,
    find: found(
        "A kneeling knight",
        Clue::Body,
        Wayside(SkyAltar, BrokenFort, 50),
        "A knight in full armour kneels by the wayside, as if he were only resting for a moment. Every plate has been polished. When you touch his shoulder, his helmet comes off.\n\nHe is very old, and he has been dead for a week. In his gauntlet is a letter.",
        DuelLetter,
    ),
    level: 22,
    accept: "Somebody has to come.",
    stages: &[
        stage(
            "An old knight was on his way to a duel, and died. Somebody has polished him since then. Look for his people at the Broken Fort, and look at the Sky Altar, where the duel is to take place.",
            &[
                Talk(
                    Wolfram,
                    &[
                        Them("You have moved his head. I had only just got it to stay up."),
                        You("He is dead."),
                        Them(
                            "He died a week ago, in his sleep. He would be furious. I have been Sir Gernot's squire for forty years, and he has never been late. I thought, if I kneel him down by the road in his armour, nobody can say that he did not set out.",
                        ),
                    ],
                ),
                look(
                    "Look at the stone of the altar",
                    Clue::Glint,
                    At(SkyAltar, (4, -4)),
                    "Two columns of notches, one for each side. Two on the left, two on the right.\n\nBelow them is another tally, and it is much older. It goes on for a long way, in groups of five. Three hundred and twelve. After that, nobody was left to count, or somebody had a better idea.",
                ),
            ],
        ),
        stage(
            "Every ten years, two champions fight for the meadows by the ford, so that nobody else has to. Ask Swantje at Longgrass Farm, whose land lies between the two sides, what happens if nobody comes. And search Gernot's things at the Broken Fort.",
            &[
                Talk(
                    Swantje,
                    &[
                        Them(
                            "The Meadow War? My grandmother could count to three hundred and twelve, and no further. Then two people with some sense in them said: let two of us do it, and the rest can bring in the hay.",
                        ),
                        You("And if one of them does not come?"),
                        Them(
                            "Then it does not count. Then it is open who owns the meadows, and both sides have sharpened their scythes, just in case. Somebody has to come. It is nearly all the same who.",
                        ),
                    ],
                ),
                find(
                    "Search Gernot's chest",
                    Clue::Box,
                    At(BrokenFort, (-6, -3)),
                    "Three shirts, one of them mended by somebody who cannot sew. A comb. And a thin book in which he has written about each of the four duels. It is not about the meadows.",
                    GernotsNotes,
                ),
            ],
        ),
        stage(
            "Saran, the champion of the riders, will be at the Sky Altar at sunrise. Wolfram has brought the armour. Talk to him, at the Broken Fort.",
            &[Decide(
                Wolfram,
                &[
                    Them(
                        "It would fit you, more or less. I have taken him out of it, and I have asked him for forgiveness. If you keep the visor shut and say nothing, nobody will notice.",
                    ),
                    You("She has known him for forty years."),
                    Them("She has seen him for four mornings. But yes. She has known him."),
                ],
                &[
                    reply(
                        "Help me into it. Sir Gernot will be on time.",
                        "Lift your arm. The other one. He always sighed here. You do not have to, but it would be nice.",
                        To::Stage(3),
                    ),
                    reply(
                        "I will go as I am, and tell her.",
                        "Then take her this. It is the comb. I do not know why it should be the comb. He combed his hair for an hour each time, and then he put on the helmet.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "You are wearing the armour of a dead man, and it creaks. Saran is waiting at the Sky Altar.",
            &[Talk(
                Saran,
                &[
                    Them("You are on time. You always are. But you have not said good morning."),
                    You("..."),
                    Them(
                        "You are standing on the wrong leg, Gernot. Your knee has been bad for twenty years.",
                    ),
                    You("..."),
                    Them(
                        "I see. No, keep the visor shut. Please. Two hundred people are sitting behind that hill, and I do not want them to see my face now. When?",
                    ),
                    You("A week ago. In his sleep."),
                    Them("He would be furious. Draw."),
                ],
            )],
            To::Stage(5),
        ),
        stage(
            "Saran is waiting at the Sky Altar for a man who will not come. Tell her.",
            &[Talk(
                Saran,
                &[
                    You("Sir Gernot is dead. A week ago, in his sleep."),
                    Them("I have combed my hair. Seventy years old, and I have combed my hair."),
                    You("So did he. Every time. I have his comb here."),
                    Them(
                        "Give it to me. And now listen. The meadows do not care who is dead. Two hundred people sit behind that hill, and as many behind the other one, and they want to hear: won, or lost. Somebody has to stand there. Will you?",
                    ),
                    You("I will."),
                    Them("Then do it properly. He would notice."),
                ],
            )],
        ),
        stage(
            "The fifth duel at the Sky Altar. Saran is seventy years old, and she has been practising for ten.",
            &[Betrayal(Saran, TurnedBlade, &[], Surrender)],
        ),
        stage(
            "Saran has put down her sword. Behind the hills, two sides wait to hear who has won. Talk to her.",
            &[Decide(
                Saran,
                &[
                    Them("The left shoulder. I drop the left shoulder. He told you that?"),
                    You("He wrote it down. He did not want to mention it to you."),
                    Them(
                        "For forty years? That scoundrel! And I thought that I was letting him win.",
                    ),
                    You("He writes the same about you."),
                    Them(
                        "Oh. Then nobody has ever won at all. That is the best thing that I have heard in a long time. And what do we tell those people there?",
                    ),
                ],
                &[
                    reply(
                        "That you have won. He would have wanted it.",
                        "That makes three to two. He would be furious. Help me up. I want to cut the notch myself.",
                        To::End(0),
                    ),
                    reply(
                        "That the guild has won, and that it invites you to bring in the hay.",
                        "Together? They will have to talk to each other. They will find out that they all hate the same weather. Yes. Do that. It is time that somebody else came.",
                        To::End(1),
                    ),
                    reply(
                        "The truth. That he is dead, and that it was never about the meadows.",
                        "You want to tell four hundred people with scythes a love story? Well. Nobody has tried that yet.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage_to(
            "Most of them wept. A few of them did not want to have sharpened their scythes for nothing. Stop them, at the Sky Altar.",
            &[Fight(
                "Persuade those who would rather have a war",
                At(SkyAltar, (-4, -5)),
                &[Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
            )],
            To::End(2),
        ),
    ],
    endings: &[
        ending(
            "There are three notches on the right now. Saran has already started to practise for the next duel. Wolfram has offered to hold the sword for her. He says that he is used to waiting.",
            700,
            2000,
        ),
        ending(
            "The hay was brought in by both sides, in the rain. They quarrelled for four days, about whose fault the rain was. Nobody has sharpened a scythe since then, except for the grass.",
            640,
            2100,
        ),
        ending(
            "They have buried him by the altar, with his face to the plains. The meadows belong to nobody, and everybody mows them. People who want to get married go there first and ask the two of them for advice.",
            600,
            2250,
        ),
    ],
    ..SIMPLE
};
