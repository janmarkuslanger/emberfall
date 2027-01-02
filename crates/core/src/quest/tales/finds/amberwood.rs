//! Finds in the Amberwood.

use super::super::prelude::*;

pub const DO_NOT_DRINK_THE_WINE: Quest = Quest {
    title: "Do Not Drink the Wine",
    genre: Genre::Mystery,
    giver: Liriel,
    find: found(
        "A dead courier",
        Clue::Body,
        Wayside(Elarion, Silverbough, 55),
        "A courier lies by the side of the road, and the wolves have been there before you. They had no use for his bag. There is a single letter in it, and the ink is hardly dry.\n\n'To the bride, at Silverbough. To be delivered before the evening.'",
        WineLetter,
    ),
    level: 5,
    accept: "Somebody has to deliver it.",
    stages: &[
        stage(
            "A dead courier carried a letter for a bride in Silverbough, south-east of Elarion. It tells her not to drink the wine. Bring it to her, and have a look at that wine.",
            &[
                Talk(
                    Liriel,
                    &[
                        You("A courier had this for you. He is dead."),
                        Them(
                            "'Do not drink the wine.' How dramatic. Who would write a thing like that on my... oh.",
                        ),
                        You("You know the hand."),
                        Them(
                            "It is mine. That is how I make a W. My teachers hated it. I have never written this.",
                        ),
                        You("Is there wine at the wedding?"),
                        Them(
                            "One cup, for the bride. Evander brings it to me himself. It is a custom in his family, and he is very particular about it.",
                        ),
                    ],
                ),
                look(
                    "Look at the wine for the bride",
                    Clue::Glint,
                    At(Silverbough, (-1, -5)),
                    "A long table under the trees, with wreaths and forty cups. One of them stands apart, under a cloth. It is made of amber. What is in it smells of honey, and then of nothing at all. For a moment you forget what you came here to do.",
                ),
            ],
        ),
        stage(
            "The bride wrote the warning herself and remembers nothing of it. The letter names a place: the Amber Barrow, south-west of Silverbough. Dig in front of the slab on the right.",
            &[
                Fight(
                    "Calm those who lie in the barrow",
                    At(AmberBarrow, (-3, -4)),
                    &[Wight, Wight, Wight],
                ),
                find(
                    "Dig for the tin box",
                    Clue::Box,
                    At(AmberBarrow, (4, -3)),
                    "One hand deep, just as it says. The box is wrapped in a wedding ribbon. No, in two of them, and they are not the same age.",
                    LirielsNotes,
                ),
            ],
        ),
        stage(
            "It is Liriel's third wedding, and each time it was to the same man. He has a wine that takes away whole years. It comes from Ottoline in Hollowmere, far in the south-west. Ask her about it.",
            &[Receive(
                Ottoline,
                &[
                    You("You sell a wine that makes people forget."),
                    Them(
                        "To widows. To soldiers. One cup, and the worst year of your life is a nice empty space. And to one gentleman from Silverbough, every twelfth autumn.",
                    ),
                    You("You knew what he did with it."),
                    Them(
                        "Not the first time. The second time she stood here, at this very table, and wept, and paid me to send off a letter if he ever came again. I have been ashamed since then, and I have gone on selling. One can do both.",
                    ),
                    You("Can it be undone?"),
                    Them("No. What is gone is gone. But it works on men as well. Here. No charge."),
                ],
                SecondCup,
            )],
        ),
        stage(
            "Nothing will bring Liriel's years back. But you have her own notes, and a second cup of the wine. The guests are already sitting down in Silverbough. Talk to her.",
            &[Decide(
                Liriel,
                &[
                    Them(
                        "I have flowers in my hair, and everybody is here. Please tell me that it was a joke.",
                    ),
                    You("You have married him twice before."),
                    Them(
                        "Evander? But I have only known him for a year. He came up to me by the well, and he knew at once what I like. Which songs. Which flowers. He said that I do not care for pears.",
                    ),
                    You("And do you?"),
                    Them("I... have never tried one. He said that I do not like them."),
                ],
                &[
                    reply(
                        "Read this. You wrote it for yourself.",
                        "Give me a moment. I write rather well, do I not? Poor woman. Poor me. Would you stay close to me while I take these flowers out?",
                        To::Stage(4),
                    ),
                    reply(
                        "Swap the cups. Let him forget, for once.",
                        "That is a terrible thing to do to somebody. I know that, because he has done it. Give it to me. I will hold his hand while he drinks.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage(
            "Liriel has read her own notes and is taking the flowers out of her hair. Somebody should tell the groom.",
            &[Talk(
                Evander,
                &[
                    Them(
                        "You have been in the box. I ought to have dug it up. I always think of it when it is too late.",
                    ),
                    You("She wanted to leave you. Twice."),
                    Them(
                        "In autumn. People say such things in autumn. I only took away the bad years. I have kept the good ones, for both of us. Do you know how lonely it is to be the only one who remembers a marriage?",
                    ),
                    You("She is leaving now."),
                    Them("Yes. This is usually where I pour the wine."),
                ],
            )],
        ),
        stage(
            "Liriel wants to go to the Warden's Lodge, north of Silverbough, where nobody asks questions. Evander's servants have run on ahead to bring her back. Get her past them.",
            &[Fight(
                "Send Evander's servants home",
                At(WardensLodge, (4, -4)),
                &[Bandit, Bandit, BanditArcher],
            )],
        ),
        stage_to(
            "Liriel is safe at the Warden's Lodge. Say goodbye to her.",
            &[Talk(
                LirielAtLodge,
                &[
                    Them(
                        "I have eaten a pear. On the way, behind your back, like a thief. It was excellent.",
                    ),
                    You("What will you do now?"),
                    Them(
                        "Find out what else I like. And I have buried a new box. It says: you were brave once, and somebody walked beside you. I wanted to have that in writing. Just in case.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Evander has emptied the amber cup. Go and see what is left of him.",
            &[Talk(
                Evander,
                &[
                    Them("Good evening! What a lovely party. Whose is it?"),
                    You("Yours."),
                    Them(
                        "Really? Then I ought to say a few words. Who is the woman with the flowers? She is looking at me as if I had done something.",
                    ),
                    You("You did."),
                    Them(
                        "Oh dear. Was it bad? She is very beautiful. You do not happen to know whether she likes pears?",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Liriel lives at the edge of the wood and is surprised how much she likes. In Silverbough, Evander still lays the table for two. He is the only one who knows why.",
            130,
            320,
        ),
        ending(
            "He asked her to dance, like a stranger. She said no, like somebody who knew him. People in Silverbough say that he is much easier to live with these days.",
            160,
            300,
        ),
    ],
    company: &[fellow(
        Liriel,
        5,
        5,
        &[
            "I know the songs, you see. But I do not know who taught them to me.",
            "Three wedding dresses. At least I know now why this one fitted so well.",
            "Is that a pear tree? No, do not stop. I only asked.",
        ],
    )],
    road: &[meet(
        3,
        Attack(
            "Two men step out from between the trees. They have been told what you carry.",
            &[Bandit, BanditArcher],
        ),
    )],
    ..SIMPLE
};

pub const AN_EYE_FOR_THE_BEAR: Quest = Quest {
    title: "An Eye for the Bear",
    genre: Genre::Treasure,
    giver: Wenzel,
    find: found(
        "Something hard in the stomach of the bear",
        Clue::Glint,
        Carried(Bear, BearclawDen),
        "There is something hard in the stomach of the bear. It is an eye, and it looks at you.\n\nIt is made of glass, brown, and very well done. At the back there is a tiny screw.",
        GlassEye,
    ),
    level: 8,
    accept: "Nobody throws an eye away without a reason.",
    stages: &[
        stage(
            "A bear has eaten a glass eye with a note inside. The water with two moons can only be the Mirror Pool, north-west of Elarion. Look under the stone that looks like a sheep.",
            &[find(
                "Look under the stone at the Mirror Pool",
                Clue::Box,
                At(MirrorPool, (-4, -4)),
                "It does look a little like a sheep, if one closes one eye. Under it is a tin, and in the tin are half a coin, cut through with a chisel, and another strip of paper.",
                HalfCoin,
            )],
        ),
        stage(
            "The money is not at the pool, of course. The second note sends you to the Fallen Sanctum, north of Elarion, to a saint who has lost her head.",
            &[
                Fight(
                    "Clear the way to the saint",
                    At(FallenSanctum, (-3, -5)),
                    &[Wight, Wight, Spider, Spider],
                ),
                look(
                    "Put your arm into the saint",
                    Clue::Papers,
                    At(FallenSanctum, (5, -5)),
                    "You put your arm in up to the shoulder. The saint is empty, except for a goat's hair, a crumb of cheese and a slip of paper: 'Somebody needed it more than we do. Do not be angry, Dietmar. You were always so angry.'\n\nThe slip is the back of a bill. Two cheeses, Hollowmere.",
                ),
            ],
        ),
        stage(
            "The treasure has gone to somebody who needed it more. The bill comes from Hollowmere, a hamlet far to the south of Elarion. Look for a man with one eye.",
            &[Talk(
                Wenzel,
                &[
                    Them("Before you say anything: is that my eye?"),
                    You("I took it out of a bear."),
                    Them(
                        "I threw it at her. She was standing there, and so was I, and I had nothing else in my hands. It was a good throw, for a man who cannot tell near from far.",
                    ),
                    You("And the money?"),
                    Them(
                        "Six thousand. The winter wages of forty woodcutters, twenty-two years ago. Dietmar had the knife, and I had the idea. I am not going to tell you that I was young. I was thirty-four.",
                    ),
                    You("What became of the woodcutters?"),
                    Them(
                        "Their village went hungry. You are standing in it. I have been giving it back since then. At night, a coin at a time, into the shoes by the doors. Nobody knows. Please.",
                    ),
                ],
            )],
        ),
        stage(
            "Wenzel says that he has been paying back what he stole for twenty years, in secret. See whether that is true. Look at the shoes of Hollowmere, and ask old Mabyn.",
            &[
                look(
                    "Look at the shoes by the door",
                    Clue::Glint,
                    At(Hollowmere, (-1, -6)),
                    "A pair of children's shoes, very clean. There is no coin in them. There is one next to them, one behind the flowerpot, and one has rolled under the step. On the ground are the marks of two knees.",
                ),
                Talk(
                    Mabyn,
                    &[
                        You("Do you know where the coins by your shoes come from?"),
                        Them("From the shoe fairy, naturally."),
                        You("Mabyn."),
                        Them(
                            "He has one eye, child. He misses. Every Saturday for twenty years I have heard a coin roll over my porch, and a grown man whisper a very bad word. We have known since the second winter.",
                        ),
                        You("And nobody has said anything?"),
                        Them(
                            "My brother did not live through the first one. I wanted to say a great deal. Then I thought, let him finish. There cannot be much left. Do not spoil it for him, will you?",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "All of Hollowmere knows, except for Wenzel. And you have asked a great many people about a man with a glass eye. Talk to him.",
            &[Decide(
                Wenzel,
                &[
                    Them(
                        "You have left a trail of questions from here to the city. Dietmar can follow a trail. He is at the Poachers' Camp, and he wants his half.",
                    ),
                    You("How much is left?"),
                    Them(
                        "Four hundred. It was for the weaver's girl, she is getting married. Then I would have been done. I had been looking forward to that.",
                    ),
                ],
                &[
                    reply(
                        "Then we will wait for him together.",
                        "You would do that? I ought to warn you. I am not much use on the left side.",
                        To::Stage(5),
                    ),
                    reply(
                        "Give me the four hundred. I will take it to him.",
                        "He will not be content, but he may go away. Take the coin, too. It is his half. I have always kept my word. It is the only thing I did keep.",
                        To::Stage(7),
                    ),
                    reply(
                        "I will keep what is left. For my trouble.",
                        "Oh. Well. Fair enough. Somebody has to be the bear.",
                        To::End(2),
                    ),
                ],
            )],
        ),
        stage(
            "Dietmar is on his way to Hollowmere, and he is not coming alone. Wait for him by the houses.",
            &[Fight(
                "Receive Dietmar and his friends",
                At(Hollowmere, (5, -5)),
                &[Bandit, Bandit, Bandit, BanditArcher],
            )],
        ),
        stage_to(
            "Dietmar will not ask for his half again. Tell Wenzel.",
            &[Talk(
                Wenzel,
                &[
                    Them(
                        "How quiet it is. I had forgotten what it is like when one does not have to listen.",
                    ),
                    You("They know, Wenzel. They have known since the second winter."),
                    Them(
                        "They... but I crawled! I am sixty years old, and I have crawled under that woman's window on my stomach! Every Saturday!",
                    ),
                    You("They did not want to spoil it for you."),
                    Them("Give me a moment. I only have the one eye, and it is full."),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Wenzel has given you the last four hundred and half a coin. Dietmar waits at the Poachers' Camp, east of Hollowmere.",
            &[Decide(
                Dietmar,
                &[
                    Them("You are not Wenzel. Wenzel would have tripped over that rope."),
                    You("He sends you your half."),
                    Them("This is four hundred. Where is the rest?"),
                    You("In forty pairs of shoes."),
                    Them(
                        "He has given it BACK? Twenty-two years I have been sleeping in hedges, and he gave it back?",
                    ),
                ],
                &[
                    reply(
                        "He has kept half a coin for you. Take it and go.",
                        "He kept it. All that time. Sentimental old fool. Tell him... no. Tell him nothing. He would only cry.",
                        To::End(1),
                    ),
                    reply(
                        "On second thoughts, you get nothing.",
                        "I was hoping that you would say that. Boys!",
                        To::Stage(8),
                    ),
                ],
            )],
        ),
        stage_to(
            "Dietmar wants more than he was given. Show him that there is no more.",
            &[Fight(
                "Defeat Dietmar and his men",
                At(PoachersCamp, (4, -3)),
                &[Bandit, Bandit, BanditArcher, BanditArcher],
            )],
            To::Stage(6),
        ),
    ],
    endings: &[
        ending(
            "On the next Saturday there was a coin in the shoe by Wenzel's own door. Somebody had aimed very carefully.",
            220,
            520,
        ),
        ending(
            "Dietmar was seen on the road to the east, with half a coin on a string around his neck. The weaver's girl was married in borrowed shoes, and there was nothing in them.",
            240,
            480,
        ),
        ending(
            "It is a good sum. In Hollowmere they still put their shoes out on Saturdays. Nobody has told them.",
            620,
            300,
        ),
    ],
    ..SIMPLE
};

pub const MUST_BE_LAUGHING: Quest = Quest {
    title: "Must Be Laughing",
    genre: Genre::Rescue,
    giver: Oswin,
    find: found(
        "A strip of good paper",
        Clue::Papers,
        Carried(BanditArcher, PoachersCamp),
        "The archer has kept a strip of good paper in his glove. It smells of resin. It is a shopping list, and whoever wrote it has a beautiful hand.\n\nYou read it twice, because the first time you cannot believe the last line.",
        CollectorsOrder,
    ),
    level: 14,
    accept: "Find out whether a child is missing.",
    stages: &[
        stage(
            "Somebody has ordered a laughing girl, about seven years old. Goods were to be paid for under the arch of the Fallen Sanctum, north of Elarion. And Rhosyn, in the Warden's Lodge east of the city, will know whether a child is missing.",
            &[
                Talk(
                    Rhosyn,
                    &[
                        You("Is a child missing?"),
                        Them(
                            "Pim. The charcoal burner's girl, two days ago. I have every warden out, and four dogs. How do you know that?",
                        ),
                        You("Somebody has ordered her."),
                        Them("Say that again. No. Do not."),
                        Them(
                            "Her father is outside, by the fire. Oswin. There is a scholar with him, a Doctor Amadis, who was passing through. A kind man. He held the lantern for us all night long.",
                        ),
                    ],
                ),
                look(
                    "Look under the arch of the Fallen Sanctum",
                    Clue::Box,
                    At(FallenSanctum, (-6, -5)),
                    "A crate stands under the arch, lined with straw and velvet. It has the size of a child. Drops of honey-coloured resin have run down the boards, and in every drop stands an ant, perfectly upright, as if somebody had told it to.",
                ),
            ],
        ),
        stage(
            "The girl is called Pim. Her father Oswin waits by the fire at the Warden's Lodge, and with him is Doctor Amadis, a scholar who knows about resin. Talk to both of them.",
            &[
                Talk(
                    Oswin,
                    &[
                        Them(
                            "She laughs at everything. At beetles. I have told her a hundred times, not so loud, you will call the wolves.",
                        ),
                        You("Was there anybody with her?"),
                        Them(
                            "She was at the Mirror Pool, with her skipping rope. There was no scream. I would have heard a scream. I only heard her laugh, and I thought, good. She is having fun.",
                        ),
                    ],
                ),
                Talk(
                    Amadis,
                    &[
                        Them(
                            "A dreadful thing. Amadis, doctor of natural history. I study what resin does to time. May I see that paper? Ah. 'The ears were wrong.' What a strange remark.",
                        ),
                        You("Who would write such a thing?"),
                        Them(
                            "Somebody who cannot bear it that things come to an end, I should think. Let me go with you. I do not sleep well while there is a child out there in the damp.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Pim was last seen at the Mirror Pool, north-west of Elarion. Doctor Amadis comes with you. Look for her tracks.",
            &[look(
                "Look for Pim's tracks",
                Clue::Tracks,
                At(MirrorPool, (4, -4)),
                "Small shoes and a skipping rope, round and round. Then the small shoes walk beside a pair of good boots, and now and then they hop. Nobody has dragged her.\n\nA honey sweet lies in the grass, half eaten, in golden paper.",
            )],
        ),
        stage(
            "Pim went along with somebody of her own free will. The poachers bring their goods through the Amber Barrow, south of Elarion. Stop them, and search their cart.",
            &[
                Fight(
                    "Stop the poachers at the barrow",
                    At(AmberBarrow, (-4, -6)),
                    &[Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Search the poachers' cart",
                    Clue::Papers,
                    At(AmberBarrow, (2, -7)),
                    "Under the straw lies a catalogue, bound in leather. There are thirty entries, and after every one of them stands a feeling.",
                    CollectorsCatalogue,
                ),
            ],
        ),
        stage(
            "Thirty people have been turned into a collection, and the last place in it is still empty. Doctor Amadis has been watching you read. Talk to him.",
            &[Decide(
                AmadisAtBarrow,
                &[
                    Them("You have gone very quiet. Did you find something in that cart?"),
                    You("A catalogue."),
                    Them(
                        "I see. And what did you feel, when you read it? Forgive me. It is a habit of mine. I always ask that.",
                    ),
                ],
                &[
                    reply(
                        "You offered me a honey sweet. In golden paper.",
                        "I did. That was careless. I do like to share. You must understand that I have never hurt a single one of them. They are the only people in the world who will never be sad again.",
                        To::Stage(5),
                    ),
                    reply(
                        "Nothing. I am tired. Let us rest here. (Follow him when he leaves.)",
                        "Very wise. I will take the first watch. You look so peaceful when you sleep, I am sure.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage(
            "Doctor Amadis is the collector, and he does not mean to come along quietly.",
            &[Betrayal(
                AmadisAtBarrow,
                TurnedMage,
                &[Bandit, BanditArcher],
                Surrender,
            )],
        ),
        stage_to(
            "Amadis has given up. Make him say where the girl is.",
            &[Talk(
                AmadisAtBarrow,
                &[
                    You("Where is she?"),
                    Them(
                        "In the last chamber of Whisperroot. She will be standing in it up to her knees by now. It rises so slowly. I wanted to have time for the eyes. If you run, she will only lose her shoes.",
                    ),
                    You("Pray that it is only the shoes."),
                    Them(
                        "She laughed at me, you know. Not at a beetle. At me. I had forgotten what it is like to be funny.",
                    ),
                ],
            )],
            To::Stage(8),
        ),
        stage(
            "In the middle of the night, Amadis got up and crept away. He has gone into Whisperroot Cave, south-west of Elarion. Stop him before he reaches the last chamber.",
            &[Betrayal(
                AmadisInCave,
                TurnedMage,
                &[Spider, Spider, Spider],
                Death,
            )],
        ),
        stage(
            "Pim is in the last chamber of Whisperroot Cave, south-west of Elarion. Hurry.",
            &[look(
                "Get Pim out of the resin",
                Clue::Glint,
                Cave(WhisperrootCave, 5),
                "She stands in a basin of warm amber, up to her knees, with a candle in front of her. She is not laughing.\n\n'He said that I must think of something funny,' she whispers. 'And now I cannot think of anything.'\n\nYou lift her out. Her shoes stay where they are. All around you, in the light of the candle, stand thirty people, and every one of them looks as if somebody has just called their name.",
            )],
        ),
        stage(
            "Pim is safe. But thirty people still stand in the last chamber of Whisperroot Cave, and none of them can go home. Decide what becomes of them.",
            &[choose(
                "Decide about the collection",
                Clue::Glint,
                Cave(WhisperrootCave, 5),
                "A novice of the temple, hoping. Two lovers, startled. An old woman with a loaf of bread, content. They have little brass plates at their feet, but no names on them. Only numbers.\n\nThe fire under the basin is still burning. Amber burns very well.",
                &[
                    reply(
                        "Burn it. Nobody should have to be looked at for ever.",
                        "It burns with a low, golden flame and smells of summer. One after the other, they stop being beautiful. Pim holds on to your hand and watches. 'Now they may go home,' she says.",
                        To::Stage(10),
                    ),
                    reply(
                        "Put out the fire. Somebody is still looking for each of them.",
                        "You smother the fire and leave the candle where it is, so that it will not be dark for them. Pim waves to the old woman with the bread. 'She looks nice,' she says.",
                        To::Stage(11),
                    ),
                ],
            )],
        ),
        stage_to(
            "The collection is ash. Bring Pim to her father, at the Warden's Lodge east of Elarion.",
            &[Talk(
                Oswin,
                &[
                    Them("Pim. PIM. Where are your shoes?"),
                    You("She will need new ones."),
                    Them("She can have mine. She can have everybody's."),
                    Them(
                        "There is smoke over Whisperroot. It smells like... I do not know. Like being a boy. What was in there?",
                    ),
                    You("People. They have gone home now."),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The wardens will see to those in the cave. Bring Pim to her father, at the Warden's Lodge east of Elarion.",
            &[Talk(
                Oswin,
                &[
                    Them("Pim! Where are your... never mind. Never mind the shoes."),
                    You("There are thirty others down there. They should be fetched."),
                    Them(
                        "Rhosyn has gone already. Half the city is going. There is an old man in front, in his slippers. His wife went out for bread, in the year of the great storm. He wants to know whether she still has it.",
                    ),
                    You("She has."),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Pim laughs again, but only when she knows everybody in the room. In Elarion, people still ask where thirty of their neighbours went, and you are the only one who could tell them.",
            420,
            1100,
        ),
        ending(
            "Elarion counts its dead, and that autumn it had to count thirty more. Nobody complained. It is better to know. The bread, they say, was still warm.",
            380,
            1200,
        ),
    ],
    company: &[
        fellow(
            Amadis,
            2,
            3,
            &[
                "Would you like a honey sweet? They are good for the nerves.",
                "A fly in amber still has its last meal in its stomach. Is that not a comfort?",
                "Such a light step she has. Had, I nearly said. One must not lose hope.",
                "We ought to hurry. Joy does not keep, in children.",
            ],
        ),
        fellow(
            Pim,
            10,
            11,
            &[
                "Do you have a beetle? I think that a beetle would help.",
                "He was so nice. That is what I do not understand. He was so nice.",
                "My feet are sticky.",
            ],
        ),
    ],
    ..SIMPLE
};
