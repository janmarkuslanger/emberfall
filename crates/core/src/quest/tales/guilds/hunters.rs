//! The hunters of Frosthold, who take what the winter can spare.

use super::prelude::*;

pub const SEVEN_PACES: Quest = Quest {
    title: "Seven Paces",
    genre: Genre::Hunt,
    giver: Hallbera,
    level: 3,
    offer: &[
        Them("Stop. Right there. How far is it from you to me?"),
        You("Seven paces."),
        Them(
            "A wolf needs one breath for that. How many did you need for the answer? Three. You would be dead, and I would have to clean the floor.",
        ),
        You("I want to hunt with you."),
        Them(
            "Then learn to look. There is a pack south-west of here, by the Trapper's Cabin. Read the tracks first. Then hunt. People who do it the other way round are called food.",
        ),
    ],
    accept: "First look, then hunt.",
    stages: &[
        stage(
            "The Hunters' Guild of Frosthold is putting you to the test. Read the tracks by the Trapper's Cabin, south-west of the city.",
            &[look(
                "Read the tracks",
                Clue::Tracks,
                At(TrappersCabin, (-3, -5)),
                "Five wolves, one behind the other, each in the footprints of the one before. The last one is different. She stops often, and her trail is deeper than it should be for her size. Beside it, hardly to be seen, run three trails no larger than a coin.",
            )],
        ),
        stage(
            "You have read the tracks of the pack. Now hunt wolves, and keep in mind what you have seen.",
            &[Kill(Wolf, 4)],
        ),
        stage(
            "Four wolves are dead. Report to Hallbera in the guild hall of Frosthold.",
            &[Decide(
                Hallbera,
                &[
                    Them("Four. I can smell it. But there were five."),
                    You("How do you know?"),
                    Them("I looked. I always look. So. Which one is still running, and why?"),
                ],
                &[
                    reply(
                        "The last one. She has three pups with her.",
                        "Three. I had counted two. Hm. Hm! Then there will be wolves next winter as well, and somebody who can count them. Sit down. Not there, that is Kolgrim's.",
                        To::End(0),
                    ),
                    reply(
                        "The fastest one, I suppose.",
                        "The slowest. She was carrying three pups through the snow, and you walked past that in your big boots. But you let her go, even if you do not know it. We can work with luck. We start tomorrow, with looking.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "You belong to the hunters. In the spring, somebody sees four wolves by the Trapper's Cabin, one large and three small. Nobody reaches for a bow.",
            130,
            250,
        ),
        ending(
            "You belong to the hunters. Every morning, Hallbera puts something on the table, takes it away again and asks what it was.",
            90,
            250,
        ),
    ],
    ..SIMPLE
};

pub const SOMEBODY_ELSES_SNARES: Quest = Quest {
    title: "Somebody Else's Snares",
    genre: Genre::Bounty,
    giver: Hallbera,
    requires: &[QuestId::SevenPaces],
    level: 5,
    offer: &[
        Them("Hold out your hand. Feel that? Wire."),
        You("A snare."),
        Them(
            "One that does not kill. It holds on. Whatever gets into it has the whole night to think about it. Tove found eleven of them, with a fox in one, and the fox had... never mind.",
        ),
        Them(
            "Nobody here uses wire. Find out who does, and bring it to an end. How is up to you. I want to know what sort of person you are.",
        ),
    ],
    accept: "I will find whoever sets them.",
    stages: &[
        stage(
            "Somebody is setting cruel wire snares around Frosthold. Ask Tove, the tracker, in the guild hall, and look at the place she found near the Frostfang Den in the west.",
            &[
                Talk(
                    Tove,
                    &[
                        You("What do the snares tell you?"),
                        Them(
                            "He has never done this before. They hang too high for a hare and too low for a deer. And he walks there by night, in shoes with a hole in them, and each time he carries nothing home.",
                        ),
                        Them(
                            "Somebody who knows how to hunt would not be so cruel. And somebody cruel would not be so bad at it.",
                        ),
                    ],
                ),
                Fight(
                    "Drive off what the snares have drawn",
                    At(FrostfangDen, (-3, -4)),
                    &[Wolf, Wolf, Wolf],
                ),
                find(
                    "Examine a snare",
                    Clue::Glint,
                    At(FrostfangDen, (4, -4)),
                    "Fence wire, untwisted by hand. The handle is wrapped in a stocking, for a foot not longer than your finger. Chaff sticks to it. There is only one farm this far north: Highcroft, in the south.",
                    WireSnare,
                ),
            ],
        ),
        stage(
            "The wire comes from a fence, and the chaff from a barn. Look around Highcroft Farm, south of Frosthold.",
            &[look(
                "Look at the fence",
                Clue::Tracks,
                At(HighcroftFarm, (1, -5)),
                "A piece of the fence is missing, and somebody has mended the hole very neatly with string. Footprints with a hole in the sole lead to the barn. Smaller ones run around them in circles. One pair, two, five.",
            )],
        ),
        stage(
            "The trail ends in the barn of Highcroft Farm. Speak to whoever is hiding there.",
            &[Decide(
                Ivar,
                &[
                    Them("Not so loud. They have only just fallen asleep. All five."),
                    You("These are yours."),
                    Them(
                        "Yes. I am a roofer. There was a roof in Ironmoor, and I fell off it. Nobody takes a roofer who limps. I have seen once how a snare is made. I thought that it was quick. Is it not quick?",
                    ),
                    You("No."),
                    Them("No. I heard the fox. I have been hearing it ever since."),
                ],
                &[
                    reply(
                        "Come to the guild. They will show you how to do it properly.",
                        "With my leg? To the hunters? I... could I bring the children? They are very quiet. They have had to practise.",
                        To::Stage(3),
                    ),
                    reply(
                        "Take the snares down, all of them, and never do it again.",
                        "All of them. Tonight. I know where they are, I have counted them every night. And then? No. That is not your business. You are right.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "Ivar and his five children are on their way to Frosthold. Somebody should tell Hallbera before they get there.",
            &[Talk(
                Hallbera,
                &[
                    You("It was a roofer with five children. I have invited them."),
                    Them("You have what? This is a guild, and not a... how old is the youngest?"),
                    You("About two."),
                    Them(
                        "Two. Hm. Our roof leaks. It has been leaking over my bed for nine winters. He can sit while he teaches the others how to hammer. And I will teach him how to do it quickly. Nobody has to hear a fox like that.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Ivar is going to take the snares down. Report to Hallbera in Frosthold.",
            &[Talk(
                Hallbera,
                &[
                    You("They are coming down. It was hunger, and nothing else."),
                    Them(
                        "It usually is. And now he has neither snares nor supper, and his conscience is clean. That is something. You cannot eat it.",
                    ),
                    Them(
                        "Tove has put half a deer in front of the barn. She says that it fell off the sledge. You could have thought of that. Next time, you will.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The roof of the guild hall does not leak any more. Five children sit under the table and read the tracks of everybody who comes in.",
            150,
            300,
        ),
        ending(
            "There are no more snares around Frosthold. Every few weeks, something falls off a sledge near Highcroft.",
            170,
            280,
        ),
    ],
    ..SIMPLE
};

pub const THE_BEAR_WITH_THE_BELL: Quest = Quest {
    title: "The Bear With the Bell",
    genre: Genre::Mystery,
    giver: Hallbera,
    requires: &[QuestId::SomebodyElsesSnares],
    level: 8,
    offer: &[
        Them("Do you believe in ghosts?"),
        You("I have met some."),
        Them(
            "Then you will be disappointed. People in the south hear a bell by night, and in the morning a door is missing. At Highcroft they are already talking about a dead goatherd. It is a bear.",
        ),
        You("With a bell?"),
        Them(
            "Somebody must have put it on him. And I would like to know who is so stupid, or so fond of him. It is usually both.",
        ),
    ],
    accept: "I will follow the bell.",
    stages: &[
        stage(
            "A bear with a bell is breaking down doors south of Frosthold. Look at the traces at Highcroft Farm.",
            &[look(
                "Look at the broken door",
                Clue::Tracks,
                At(HighcroftFarm, (-4, 1)),
                "He did not break it down. He leaned against it, the way one leans against a door at home that sticks. Then he ate the porridge, and nothing else. On the doorframe there is hair, and old, grey rope fibre. The trail leads south-west, to the Moonlit Ring.",
            )],
        ),
        stage(
            "The bear knows what a door is. His trail leads to the Moonlit Ring, south-west of Frosthold.",
            &[
                Fight(
                    "Drive off the spiders",
                    At(MoonlitRing, (-3, -5)),
                    &[Spider, Spider, Spider],
                ),
                find(
                    "Search the bear's bed",
                    Clue::Glint,
                    At(MoonlitRing, (4, -4)),
                    "The collar has finally torn. It was let out five times, each time with a neat new hole. Two words are burnt into the leather, very small: 'DO NOT'. Below that there was no room left. You have seen that handwriting, on the track boards of the guild.",
                    BearBell,
                ),
            ],
        ),
        stage(
            "The collar was made by Tove. She is in the guild hall of Frosthold.",
            &[Decide(
                Tove,
                &[
                    You("He has lost his bell."),
                    Them(
                        "Oh. Then it has got too small after all. His mother... that was me. I mean, I shot her. I did not see that there was somebody behind her. He was no bigger than a cat.",
                    ),
                    Them(
                        "I raised him in the shed. The bell was so that nobody shoots him by mistake. Now he is looking for a door, and every door has people behind it. Say it. I know what one does with a bear that is not afraid any more.",
                    ),
                ],
                &[
                    reply(
                        "We take him far into the north, where there are no doors.",
                        "He will follow me. He always does. But there are wolves up there, and he has never had to fight for anything. Will you walk in front?",
                        To::Stage(3),
                    ),
                    reply(
                        "It has to be done. But you need not be the one.",
                        "No. It was me the first time, so it is me this time. But come along. He should hear a voice that does not shake.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "You and Tove are taking the bear north. Wolves have his scent near the Frostfang Den, west of Frosthold.",
            &[Fight(
                "Keep the wolves off the bear",
                At(FrostfangDen, (-4, -4)),
                &[Wolf, Wolf, Wolf, Wolf],
            )],
            To::Stage(5),
        ),
        stage_to(
            "Tove has called the bear to the Moonlit Ring, south-west of Frosthold. He came at once. Then something else came as well.",
            &[
                look(
                    "Stand beside Tove",
                    Clue::Blood,
                    At(MoonlitRing, (-4, -3)),
                    "She sings something while she does it, a song for putting children to bed. He has laid his head on her knee. It is over at once. She is very good at it, that is the terrible part.",
                ),
                Fight(
                    "Keep the wolves away from the two of them",
                    At(MoonlitRing, (3, -5)),
                    &[Wolf, Wolf, Wolf],
                ),
            ],
            To::Stage(6),
        ),
        stage_to(
            "The bear has gone on without looking back. Tell Hallbera in Frosthold.",
            &[Talk(
                Hallbera,
                &[
                    You("He is in the north. Without a bell."),
                    Them("And Tove?"),
                    You("She stood there until it was dark."),
                    Them(
                        "I knew about the shed. A whole winter of honey, and not one of us has a cough. I wanted to see what she would do when he got big. She has put the bell above her bed. We will not mention it.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The bear is dead. Tell Hallbera in Frosthold.",
            &[Talk(
                Hallbera,
                &[
                    You("It is done. She did it herself."),
                    Them(
                        "Yes. I saw her come in. She walked like somebody who has carried a thing for six years and then put it down in the wrong place.",
                    ),
                    Them(
                        "There will be no more doors. And nobody in this guild shoots before they have looked at what stands behind. That is a rule now. It is called Tove's rule. She does not know that yet.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "In World's End, far up in the north, somebody has found their porridge eaten and the door closed again. Politely.",
            260,
            450,
        ),
        ending(
            "Sometimes one can hear a bell in the guild hall by night. It hangs above Tove's bed, and there is a draught.",
            260,
            450,
        ),
    ],
    company: &[
        ally(
            Tove,
            3,
            3,
            &[
                "He is behind us. Do not turn round, it makes him shy.",
                "I have taught him 'sit'. I do not know what good I thought that would do.",
                "When he was small, he was afraid of the kettle.",
            ],
        ),
        ally(
            Tove,
            4,
            4,
            &[
                "He came as soon as I called. Of course he did.",
                "Do not say anything nice, please. Not now.",
            ],
        ),
    ],
    ..SIMPLE
};

pub const THE_MAN_WHO_WENT_AHEAD: Quest = Quest {
    title: "The Man Who Went Ahead",
    genre: Genre::Rescue,
    giver: Hallbera,
    requires: &[QuestId::TheBearWithTheBell],
    level: 12,
    offer: &[
        Them("Kolgrim sets out tonight. Do not look over there. Talk to me about the weather."),
        You("It is cold. Where is he going?"),
        Them(
            "To the Frostvein Cavern. Every winter, before we hunt there, he goes ahead on his own for two days. Then he comes back and says that the way is clear. And it is always clear.",
        ),
        Them(
            "Last year he came back with white hair. He says that it was flour. Give him a head start, and then follow him. He will be furious. I would rather have him furious.",
        ),
    ],
    accept: "He will not notice me until it is too late.",
    stages: &[
        stage(
            "Every winter, Kolgrim goes ahead to the Frostvein Cavern, north-east of Frosthold, and nobody knows what he does there. Look at his camp outside the cave.",
            &[look(
                "Look at the camp",
                Clue::Ashes,
                At(FrostveinCavern, (3, -4)),
                "One bedroll, and four cups. They are old cups from the guild hall, and there are names scratched into the bottoms: Arni. Sif. Brand. You have read these names before. They are written on the wall of the hall, under 'They stayed in the snow'.",
            )],
        ),
        stage(
            "Kolgrim has set out cups for three dead hunters. Follow him into the Frostvein Cavern.",
            &[
                Fight(
                    "Fight your way in",
                    Cave(FrostveinCavern, 3),
                    &[Wolf, Wolf, Wight],
                ),
                find(
                    "Read the slate on the wall",
                    Clue::Papers,
                    Cave(FrostveinCavern, 4),
                    "One line for every winter, twelve of them. The first ones are in a steady hand.",
                    KolgrimsTally,
                ),
            ],
        ),
        stage(
            "Kolgrim has been laying the dead of the guild to rest for twelve years, and has told nobody. He is sitting in the last chamber.",
            &[Talk(
                KolgrimInCave,
                &[
                    Them("Go home. The way is clear."),
                    You("You are bleeding."),
                    Them(
                        "Sif was faster this year. She was always faster. They get up when it gets really cold. They do not know anybody. And at home her mother still sets the table for her, on feast days. What should I say? That she walks around in here and bites?",
                    ),
                    Them(
                        "There are four of them now. I can hear them. I can stand up. If you give me a hand.",
                    ),
                ],
            )],
        ),
        stage(
            "The dead of the guild are coming. Lay them to rest, together with Kolgrim.",
            &[Fight(
                "Lay the hunters to rest",
                Cave(FrostveinCavern, 5),
                &[Wight, Wight, Wight, Wight],
            )],
        ),
        stage(
            "Kolgrim is at home and in bed. Hallbera wants to know why he goes ahead every year. He has asked you not to tell.",
            &[Decide(
                Hallbera,
                &[
                    Them(
                        "He says that he fell on the ice. He even says it well. So. What is in there?",
                    ),
                    You("The way is clear."),
                    Them("That is what he always says, too. I am asking you."),
                ],
                &[
                    reply(
                        "Arni, Sif and Brand. They get up every winter, and he lays them down again.",
                        "Twelve years. On his own. And he put up with it that I called him vain. Next winter, we all go. Every one of us. And their mothers, if they want to. There will be enough cups.",
                        To::End(0),
                    ),
                    reply(
                        "Nothing that you need to see. But next year, I go with him.",
                        "Hm. That is not an answer, that is a promise. I know the difference. Good. Then there are two of you who fell on the ice. Tell him he can keep his flour.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "The next winter, thirty people walk to the Frostvein Cavern and sing. Nobody gets up that night. Perhaps somebody only had to come.",
            400,
            850,
        ),
        ending(
            "Kolgrim does not sit on his own in the evenings any more. You do not talk about it. Sometimes he puts two cups on the table, and that is enough.",
            400,
            850,
        ),
    ],
    company: &[ally(
        KolgrimInCave,
        3,
        3,
        &[
            "The tall one is Arni. He owes me a knife.",
            "Be gentle with Sif. I know how that sounds.",
        ],
    )],
    ..SIMPLE
};

pub const THE_OLD_GREY: Quest = Quest {
    title: "The Old Grey",
    genre: Genre::Hunt,
    giver: Hallbera,
    requires: &[QuestId::TheManWhoWentAhead],
    level: 16,
    offer: &[
        Them("You have never asked about my eye."),
        You("I thought that you would tell me when you want to."),
        Them(
            "Thirty winters ago. A grey wolf, as big as a calf. I had him in front of my spear, and I talked. I wanted to say something fine. He did not wait for the end of it.",
        ),
        Them(
            "He is alive. He has been seen in the White Maw, far up in the ice. I am seventy-one. I cannot go alone any more, and I will not go with somebody who talks.",
        ),
    ],
    accept: "I will not say a word.",
    stages: &[
        stage(
            "The wolf that took Hallbera's eye thirty years ago is still alive. Tove has read his tracks. Ask her in the guild hall of Frosthold what to expect.",
            &[Talk(
                Tove,
                &[
                    You("What do his tracks say?"),
                    Them(
                        "That he is very old. He drags his hind legs. He should be dead, a wolf like that does not last a week on his own.",
                    ),
                    You("But he is not on his own."),
                    Them(
                        "No. There are five others, always around him. And now it gets strange. They lay meat down in front of him. Chewed. I have not told Hallbera that. Look after her. She has put on her good coat, and she only does that for funerals.",
                    ),
                ],
            )],
        ),
        stage(
            "Hallbera is coming along. The White Maw lies far to the north-west of Frosthold, beyond World's End. Get past the pack.",
            &[Fight(
                "Get past the pack",
                At(WhiteMaw, (-3, -6)),
                &[Wolf, Wolf, Wolf, Wolf, Wolf],
            )],
        ),
        stage(
            "The pack is scattered. The Old Grey has stayed. He is lying at the back of the White Maw.",
            &[choose(
                "Step up to the Old Grey",
                Clue::Tracks,
                At(WhiteMaw, (3, -6)),
                "He is enormous, and there is nothing left of him. He has no teeth. His eyes are white. He lifts his head, smells, and finds Hallbera. And then he wags his tail, once, the way one nods to somebody across a tavern. Hallbera has raised her spear. It is shaking. She looks at you. She says nothing at all.",
                &[
                    reply(
                        "Push the spear down, gently.",
                        "She lets you. She stands there for a long time. Then she takes off her good coat and puts it over him, because the wind comes in from that side. 'I had such a fine speech,' she says on the way out. 'Thirty years I have worked on it.'",
                        To::Stage(3),
                    ),
                    reply(
                        "Nod to her.",
                        "It takes one breath. Seven paces. She has never been better. Then she sits down next to him in the snow and puts her hand between his ears, where it is still warm. 'There,' she says. 'Now neither of us has to wait any longer.'",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "You have left the Old Grey to his pack and the snow. Hallbera wants to speak to you in the guild hall of Frosthold.",
            &[Talk(
                Hallbera,
                &[
                    Them(
                        "They fed him. All those years. He was no use to anybody any more, and they chewed his meat for him. I have been thinking about that all the way home.",
                    ),
                    Them(
                        "I do not see well. I do not hear well either, I only never told anybody. Somebody has to be my eye now. That is what a Master of the Hunt does. The title is a good deal older than you think.",
                    ),
                    You("You want to give up the guild?"),
                    Them(
                        "I want to sit by the fire, and have you chew for me. Do not laugh. Yes. Laugh.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The Old Grey is dead. Hallbera wants to speak to you in the guild hall of Frosthold.",
            &[Talk(
                Hallbera,
                &[
                    Them(
                        "I have hung up the spear. Not him. I left him up there, under the snow. He was not a trophy. He was the only one who remembered how fast I used to be.",
                    ),
                    Them(
                        "It is odd. I have been angry for thirty years. I get up in the morning and look for it, like a slipper. From today, you are Master of the Hunt. I will sit here and tell everybody that I was faster.",
                    ),
                    You("Were you?"),
                    Them("No. He was."),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "That spring, a pack is seen near World's End. The one in front is pulling something behind it through the snow. It looks like a coat.",
            480,
            1250,
        ),
        ending(
            "In the guild hall, two marks are carved into the post by the door, seven paces apart. Every new hunter has to walk from one to the other. In one breath.",
            480,
            1250,
        ),
    ],
    company: &[ally(
        Hallbera,
        1,
        2,
        &[
            "Your breathing is too loud. Mine as well. We shall have to live with that.",
            "I have been here before. There was less of me that hurt.",
            "If I start to make a speech, kick me.",
        ],
    )],
    ..SIMPLE
};
