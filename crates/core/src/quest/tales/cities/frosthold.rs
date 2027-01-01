//! Ten quests that begin in Frosthold or close to it.

use crate::quest::tales::prelude::*;

pub const THE_EMPTY_SLEDGE: Quest = Quest {
    title: "The Empty Sledge",
    genre: Genre::Rescue,
    giver: Jorunn,
    hails: true,
    level: 3,
    offer: &[
        Them(
            "You! Do you know anything about dogs? Those are ours. All six of them, with the sledge, and without my husband.",
        ),
        You("When was he due?"),
        Them(
            "Last night. Hallstein drives the road from Troll Pass. This time he had a passenger. A man in irons, for the Thane's rope.",
        ),
        You("And you think that the man got loose."),
        Them(
            "Everybody thinks so. Look at them, they are already taking their hats off. I do not want to think it. I want to know it.",
        ),
    ],
    accept: "I will look for your husband.",
    scene: &[
        (Clue::Sack, At(Frosthold, (-6, -35))),
        (Clue::Blood, At(Frosthold, (-7, -37))),
    ],
    stages: &[
        stage(
            "The dogs of the driver Hallstein came home without him. He had a prisoner on his sledge. Examine the sledge and ask at the gate.",
            &[
                look(
                    "Examine the sledge",
                    Clue::Sack,
                    At(Frosthold, (-6, -35)),
                    "The reins are not torn. They were cut, and then somebody knotted the ends so that no dog would get caught in them. Nobody takes the time for that who is running away. On the board is blood, a hand's breadth of it, frozen.",
                ),
                Talk(
                    Einar,
                    &[
                        You("The sledge. Did you see it come in?"),
                        Them(
                            "From the east, in a straight line, as if he were standing behind them. I had already raised my hand to greet him.",
                        ),
                        You("And the prisoner?"),
                        Them(
                            "Ormar. He killed a guard at a granary, for a sack of barley. Such a man leaves no witnesses. Although. Such a man would have kept the sledge.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Somebody cut the dogs loose so that they would find their way home. They came from the east, from Troll Pass.",
            &[
                look(
                    "Search the road at Troll Pass",
                    Clue::Tracks,
                    At(TrollPass, (-3, -5)),
                    "The runners leave the road at a right angle and end at the edge of a ravine. Down there lies a pair of irons, opened with the key. One single trail of boots leads away to the west, towards the Frostvein Cavern. It is very deep.",
                ),
                Fight(
                    "Drive off what is following the trail",
                    At(TrollPass, (-5, -6)),
                    &[Wolf, Wolf, Wolf],
                ),
            ],
        ),
        stage(
            "One trail leads to the Frostvein Cavern, too deep for one man alone.",
            &[Talk(
                Hallstein,
                &[
                    Them(
                        "Not so loud. He is asleep. He carried me for a day and a night, he has earned it.",
                    ),
                    You("The man in irons?"),
                    Them(
                        "I gave him the key, down in the ravine. I thought, then at least one of us. He took them off, looked at the pass and looked at my leg. Then he swore for quite a while. And then he picked me up.",
                    ),
                    You("Why did you leave the road at all?"),
                    Them(
                        "There was a lantern at the fork. In a snowfall you steer by the lantern. Only, there is no lantern at the fork. There never has been.",
                    ),
                ],
            )],
        ),
        stage(
            "Hallstein is alive, because his prisoner did not run. Talk to Ormar.",
            &[Decide(
                Ormar,
                &[
                    Them("There you are. I had hoped that you would be slower."),
                    You("You could have been over the pass by now."),
                    Them(
                        "I know. I have thought about nothing else. He is heavier than he looks, and he talks about dogs.",
                    ),
                    You("In Frosthold, they will hang you."),
                    Them(
                        "I hit the guard harder than I meant to. He had children. So do I, hence the barley. Count it whichever way you like, it does not come out even.",
                    ),
                ],
                &[
                    reply(
                        "The pass is open. I found the driver alone.",
                        "Alone. Yes. Tell him... no. Or do. Tell him that the grey one pulls to the left, and that I did listen.",
                        To::Stage(4),
                    ),
                    reply(
                        "Come with me. Hallstein will speak for you.",
                        "Ropes are hard of hearing. But he cannot walk, and you cannot carry him alone. Come on, take his other arm.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Ormar has gone over the pass. Bring Jorunn the news.",
            &[Talk(
                Jorunn,
                &[
                    You(
                        "He is alive. His leg is broken, and a sledge is on its way to him. He was alone when I found him.",
                    ),
                    Them("Alone. With a broken leg, in a cave half a day from the road. I see."),
                    You("Yes."),
                    Them(
                        "Then I would like to thank nobody. If you should run into nobody, tell him that there is a coat here that my brother has no more use for.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Ormar and Hallstein came to Frosthold arm in arm. Hear what Thane Sigrun has decided.",
            &[Talk(
                Sigrun,
                &[
                    Them(
                        "The driver talked for a quarter of an hour. I have never heard more than 'whoa' from him. After him, the guard's widow talked. She needed only one sentence.",
                    ),
                    You("The man carried him all the way to his own gallows."),
                    Them(
                        "That is why there is no gallows. He will drive a sledge for seven winters, and every coin of it goes to her. She spat at my feet. She is right, and I have still decided it that way.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Jorunn hung a coat on the last post before Troll Pass. A week later it was gone. In its place stood a sack of barley, and it had been paid for.",
            110,
            200,
        ),
        ending(
            "Ormar drives the road to the pass. The widow takes the money on the first of every month. She has never said a word to him, and he has never expected one.",
            150,
            180,
        ),
    ],
    ..SIMPLE
};

pub const THE_LANTERN_AT_THE_FORK: Quest = Quest {
    title: "The Lantern at the Fork",
    genre: Genre::Bounty,
    giver: Jorunn,
    requires: &[QuestId::TheEmptySledge],
    level: 4,
    offer: &[
        Them(
            "Hallstein steered by a lantern where there is none. I have asked the other drivers. Four sledges lost since the first snow, at the pass and down on the road by Crow's Rest. Always in a snowfall. Always found empty.",
        ),
        You("Somebody lights them off the road."),
        Them(
            "And then waits until the frost is done with them. You do not have to stab anybody. You only have to come by in the morning and pull off the boots.",
        ),
        Them(
            "We have put some money together. It is not for bringing them here alive. It is not against it either.",
        ),
    ],
    accept: "I will put the lantern out.",
    stages: &[
        stage(
            "Somebody lures sledges off the road with a false lantern and robs the frozen. Look around Crow's Rest, and ask Halvar there and Kettil, the trapper.",
            &[
                look(
                    "Search the roadside at Crow's Rest",
                    Clue::Glint,
                    At(CrowsRest, (-4, -5)),
                    "A pole has been rammed into the frozen ground, with a hook at the height of a driver's eyes. Under it are drops of lamp oil. From here it looks as if the road ran straight on. It does not.",
                ),
                Talk(
                    Halvar,
                    &[
                        You("Have you seen a light out there when it snows?"),
                        Them(
                            "Twice. And in the mornings my crows flew over there, and came back fat. I thought, a deer. Then I thought that I would rather not think any further.",
                        ),
                        You("You could have said something."),
                        Them(
                            "To whom? That is the trouble with forty years alone. One gets out of practice at being ashamed.",
                        ),
                    ],
                ),
                Talk(
                    Kettil,
                    &[
                        You("Has anybody tried to sell you boots?"),
                        Them(
                            "Three or four men, they bought dried meat off me. They paid with eight pairs. All good, all different sizes. I thought, a cobbler who died.",
                        ),
                        You("Where did they go?"),
                        Them(
                            "West, to the Frostfang Den. I told them about the wolves. They said the wolves knew them. I have not worn the boots since, I can tell you that.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The lantern men feed the wolves and hide near the Frostfang Den, far to the west.",
            &[
                Fight(
                    "Defeat Skuli and his lantern men",
                    At(FrostfangDen, (2, -4)),
                    &[Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Search their camp",
                    Clue::Sack,
                    At(FrostfangDen, (-3, -5)),
                    "Boots, sorted by size. A lantern with blue glass, polished until it shines. And a book such as every sledge driver keeps.",
                    SkuliTally,
                ),
            ],
        ),
        stage(
            "Skuli was a sledge driver himself once. Bring Jorunn the news.",
            &[Talk(
                Jorunn,
                &[
                    You("The lantern is out. This is their book."),
                    Them(
                        "'Fourteen sledges drove past us. I counted the lanterns.' Three winters ago, at the pass. Hallstein drove that winter.",
                    ),
                    You("Did he ever speak of it?"),
                    Them(
                        "Once. He said that he had seen somebody waving, and that it was so cold, and that the one behind him would surely stop. He was the ninth of fourteen. Here. Take the money, before I count it again.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "There is now a real lantern at the fork. The drivers take turns with the oil. And everybody stops for everybody, once even for a scarecrow.",
        150,
        240,
    )],
    ..SIMPLE
};

pub const ONE_GRAVE_TOO_MANY: Quest = Quest {
    title: "One Grave Too Many",
    genre: Genre::Mystery,
    giver: Hrolf,
    level: 4,
    offer: &[
        Them(
            "A hundred and twelve. That is what my book says. I walk the rows every morning and count, out of habit. Since the new moon, it is a hundred and thirteen.",
        ),
        You("Somebody will have died."),
        Them(
            "Somebody always dies. But then they come to me. I dig, Mother Solveig says her words, and I get two silver. For this one I got nothing.",
        ),
        Them(
            "Somebody has done my work at night, in frozen ground, and done it well. The dead have never frightened me. That does.",
        ),
    ],
    accept: "Show me the one too many.",
    stages: &[
        stage(
            "There is a grave in Frosthold that nobody admits to. Look at it, and ask who was about on the night of the new moon.",
            &[
                look(
                    "Examine the nameless grave",
                    Clue::Ashes,
                    At(Frosthold, (47, -36)),
                    "There is ash under the snow. A fire was lit here to soften the ground, the way soldiers do it in the field. No name, no flowers. But on the mound lies a crust of army bread, and it is from today.",
                ),
                Talk(
                    Solveig,
                    &[
                        You("Did you bury somebody at the new moon?"),
                        Them(
                            "No. But somebody knocked that night and paid for the bell. Three strokes, for a traveller. A young man, all alone, with a scarf up to his eyes.",
                        ),
                        You("Did he say who the traveller was?"),
                        Them(
                            "He said: somebody who was good at standing still. Then he put down a heap of copper. He had counted it beforehand. It must have been all he had.",
                        ),
                    ],
                ),
                Talk(
                    Sverre,
                    &[
                        You("You are out with your ladder every night. Who was at the graveyard?"),
                        Them(
                            "At the new moon? Two women with a hand sledge. Big shawls, heads down. They came all the way from the west, past every one of my lamps.",
                        ),
                        You("Did they say anything?"),
                        Them(
                            "I wished them a good evening. And one of them answered in the deepest bass I have ever heard.",
                        ),
                    ],
                ),
                Talk(
                    Einar,
                    &[
                        You("Did anybody leave the city on the night of the new moon?"),
                        Them(
                            "They asked me that the next morning already. The drillmaster from the western barracks did. I was to write down that somebody had gone over the wall.",
                        ),
                        You("And had somebody?"),
                        Them(
                            "It had snowed until midnight. I walked the whole wall. There was not one footprint outside. I told him that. He said: write it down anyway.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "A young man, two women, a deep voice. They all came from the west, and they softened the ground like soldiers. Hrolf has laid out a spade for you.",
            &[find(
                "Open the grave",
                Clue::Body,
                At(Frosthold, (47, -36)),
                "The coffin is a crate for spearheads, from the western barracks. In it lies a boy of perhaps eighteen, washed and combed, in an army blanket. No wound. No boots. His feet are black from the frost. His hand is closed around a wooden tag.",
                WoodenNine,
            )],
        ),
        stage(
            "The dead man is called Kolbein and had bunk nine in the western barracks. Ask the drillmaster and the recruits about him, and search his bunk.",
            &[
                Talk(
                    Bothvar,
                    &[
                        You("Who is Kolbein?"),
                        Them(
                            "A deserter. Over the wall, on the night of the new moon. It is in the roll. It happens. They come for the soup, and then they find out that there is a drill with it.",
                        ),
                        You("In which boots?"),
                        Them("In which... In his own, I suppose. What sort of question is that?"),
                    ],
                ),
                Talk(
                    Tjorvi,
                    &[
                        You("You are one of the recruits. How many are you?"),
                        Them("Nineteen! We have always been nineteen."),
                        You("You have a remarkably deep voice, Tjorvi. Do you own a shawl?"),
                        Them(
                            "I. It was. Please do not ask me. Ask Inga, next door. She can say it without crying. I have tried.",
                        ),
                    ],
                ),
                find(
                    "Search bunk nine",
                    Clue::Sack,
                    Room(Frosthold, Barracks, 2, (-4, 3)),
                    "The blanket is missing. In front of the bunk stands a pair of boots, freshly greased. Somebody does that every day. In the left one is a letter.",
                    KolbeinLetter,
                ),
            ],
        ),
        stage(
            "Kolbein never went anywhere: his boots are still standing by his bunk. Tjorvi says that Inga, in the other barracks of the west, can tell it.",
            &[Talk(
                Inga,
                &[
                    You("You and Tjorvi buried him. Why?"),
                    Them(
                        "Because he was to go into the ice pit, like the kitchen waste. So that nobody would ask. We wore shawls, and a third one went for the bell. Kolbein always gave me his crusts. I give them back.",
                    ),
                    You("How did he die?"),
                    Them(
                        "The cold drill. Barefoot, in your shirt, until you stop shivering. Brynja does that too, they say. Kolbein was the first to stop. Bothvar praised him! He said: look at him, this is how it is done.",
                    ),
                    You("And then?"),
                    Them(
                        "Then he fell over. Bothvar rubbed his feet the whole night and talked to him. In the morning he got up and wrote: deserted.",
                    ),
                ],
            )],
        ),
        stage(
            "Kolbein died in a drill that Bothvar had copied from Brynja. Ask her how it is really done.",
            &[Talk(
                Brynja,
                &[
                    You(
                        "When somebody stands in the snow for you, how do you know that it is enough?",
                    ),
                    Them(
                        "I have my hand on the back of their neck. As long as they shiver, they are alive. When it stops and the skin is warm, they have won. When it stops and the skin is cold, you have as long as a short prayer. Then they need a fire.",
                    ),
                    You("And somebody who has only watched you would not know that."),
                    Them(
                        "No. Somebody like that would think... Who is dead? No. Do not say it. Bothvar watched me, once. He asked nothing. Go to him before I do. I shall sharpen something first. That takes me about an hour.",
                    ),
                ],
            )],
        ),
        stage(
            "Bothvar did not know what he was doing, and hid it when he did. Confront him before Brynja comes.",
            &[Decide(
                Bothvar,
                &[
                    You("He did not go over the wall. He is lying in one of your crates."),
                    Them(
                        "I know where he is lying. I walk past there every morning. There is always bread on it. And every morning I think that today one of them is going to say it.",
                    ),
                    You("Why did you not say it?"),
                    Them(
                        "Twenty for the wall before the thaw, that was the order. I shod horses until autumn. Nobody told me how one makes soldiers. I thought that if they were hard, they would come back. That was all I wanted. That they come back.",
                    ),
                ],
                &[
                    reply(
                        "Go to the Thane. Say it aloud, in front of everybody.",
                        "In front of the nineteen as well? Yes. In front of them first. Hold the door open for me, will you? Otherwise I shall stay sitting here.",
                        To::Stage(6),
                    ),
                    reply(
                        "Correct the roll. Then go to his father, and tell him yourself.",
                        "To the father. I would rather have the rope. But you know that, that is why you say it. I will go on foot. And I will take him the boots.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage_to(
            "Bothvar has spoken before the whole hall. Hear what Thane Sigrun says.",
            &[Talk(
                Sigrun,
                &[
                    Them(
                        "He laid his belt on the floor and asked for nothing. Then the recruits stood up, all nineteen, and nobody knew whether for him or against him. I do not think that they knew it themselves.",
                    ),
                    You("What will happen to him?"),
                    Them(
                        "He goes to the wall. I still need twenty. The order was mine, by the way. I wrote 'twenty before the thaw' and never asked how.",
                    ),
                    Them(
                        "I have written to the father myself. Four times. The first three sounded like a Thane.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Bothvar has set out with a pair of boots over his shoulder. Tell Hrolf who is lying in his graveyard.",
            &[Talk(
                Hrolf,
                &[
                    You(
                        "He is called Kolbein. This evening nineteen people will come to bury him properly.",
                    ),
                    Them(
                        "Then it is a hundred and thirteen. Good. I mean, not good. But it adds up. What do I write under 'cause'?",
                    ),
                    You("Cold."),
                    Them(
                        "I nearly always write that here. It is never wrong, and it is never everything.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The stone says KOLBEIN, RECRUIT. In Frosthold, nobody has to stand in the snow any longer without a hand on the back of their neck.",
            220,
            370,
        ),
        ending(
            "On a farm in the south lives a goat called Kolbein. For some weeks now, a stranger has been mending the gate there. The old man watches him and says nothing. He has not sent him away.",
            200,
            390,
        ),
    ],
    ..SIMPLE
};

pub const ALL_QUIET_IN_THE_NORTH: Quest = Quest {
    title: "All Quiet in the North",
    genre: Genre::Intrigue,
    giver: Vigdis,
    level: 5,
    offer: &[
        Them("Can you read? Then read this to me. Aloud."),
        You("'All quiet in the north. Two men, one stove. Send oil and flour.'"),
        Them(
            "That came today, from our post at World's End. And this one last week. And this one the week before. I have laid them all out next to each other. Not a word is different. The stove has never smoked. Nobody has ever had a cold.",
        ),
        You("What does the Thane say?"),
        Them(
            "That no news is good news. I have been a scribe for nineteen years. Nobody is as quiet as that.",
        ),
    ],
    accept: "I will go and see how quiet it is.",
    stages: &[
        stage(
            "The outpost at World's End has been sending the same report for three winters. Read the reports in the hall, and ask who knew the two men there.",
            &[
                find(
                    "Look through the reports",
                    Clue::Papers,
                    Room(Frosthold, GreatHall, 0, (6, 8)),
                    "Hundreds of sheets, one like the other. Vigdis has tied a red thread around four of them. You take those with you.",
                    OutpostReports,
                ),
                Talk(
                    Ragna,
                    &[
                        You("You pack the sledge for the northern post. Who is up there?"),
                        Them(
                            "Aslak and Tore. Aslak is the one who worries. Tore was engaged when he left. To three women, as it turned out. They compared notes at that table over there.",
                        ),
                        You("Do they ever write to anybody?"),
                        Them(
                            "Not a line in three winters. All three would have taken him back, the fools. That is not a quiet man. That is a silent one.",
                        ),
                    ],
                ),
                Talk(
                    Brynja,
                    &[
                        You("Aslak and Tore. Which of them writes the reports?"),
                        Them(
                            "Aslak. Tore signs with a cross, and even that has a mistake in it. I trained them both.",
                        ),
                        You("This is from last week."),
                        Them(
                            "No. Aslak writes with his left hand and wipes across everything with his sleeve. I have never been able to read a guard roster of his. Look at this. Nothing is smeared.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The reports are no longer written by Aslak. Travel to World's End, in the Pale Waste far to the north, and ask for the two guards.",
            &[
                Talk(
                    Gudrid,
                    &[
                        You("I am looking for the two guards from Frosthold."),
                        Them(
                            "Out on patrol. You have only just missed them. They will not be back before... It can take a while, out there.",
                        ),
                        You("Both of them? At the same time?"),
                        Them("It is a large area."),
                    ],
                ),
                Talk(
                    Aki,
                    &[
                        You("Where are the soldiers, old man?"),
                        Them(
                            "Asleep! Good boys. They were on watch the whole night, so one lets them sleep. Did Gudrid not tell you?",
                        ),
                        You("She says that they are on patrol."),
                        Them(
                            "Ah. Then they are on patrol. Yes. On patrol, and asleep. They are very tired boys.",
                        ),
                    ],
                ),
                look(
                    "Search the guard post",
                    Clue::Papers,
                    Room(WorldsEnd, House, 1, (-1, 3)),
                    "Two cots, two cups, two pairs of skis, all freshly dusted. The stove has not been lit for years. On the table a sheet has been begun: 'All quiet in the nor'. The ink is still wet. Outside, a trodden path leads east, to the Graves of the First.",
                ),
            ],
        ),
        stage(
            "Nobody has lived in the guard post for years, but somebody writes reports there. A trodden path leads from it to the Graves of the First in the east.",
            &[find(
                "Look at the two new cairns",
                Clue::Bones,
                At(GravesOfTheFirst, (4, -4)),
                "Among the old mounds are two small ones, and each of them wears a helmet of Frosthold. A lamp burns between them, filled not long ago. Next to it, wrapped in oilcloth, lies a watch book.",
                AslakBook,
            )],
        ),
        stage(
            "Aslak and Tore are dead. Before he died, Aslak taught Gudrid his handwriting, so that the flour would keep coming. Go back to her.",
            &[Talk(
                Gudrid,
                &[
                    You("'She smears less than I do.'"),
                    Them(
                        "He was so pleased about that. He lay there and laughed until he coughed again. It was his idea. I want you to know that. It was also his flour.",
                    ),
                    You("And since then, you write every week."),
                    Them(
                        "A hundred and sixty times. There were eleven of us then. Now there are nine, in spite of the flour. Every time I thought, this time they will read it. And every time the sledge came.",
                    ),
                    You("Frosthold believes that it is being guarded."),
                    Them(
                        "If something comes out of the ice, we see it first. We also die of it first. What else is it that a post does?",
                    ),
                ],
            )],
        ),
        stage(
            "World's End has been living on the rations of two dead men. Vigdis is waiting for your report.",
            &[Decide(
                Vigdis,
                &[
                    Them("You have frost in your eyebrows. So you were really there."),
                    You("I was."),
                    Them("And? Is it quiet?"),
                ],
                &[
                    reply(
                        "Aslak and Tore are dead. Nine people have been living on their flour.",
                        "Nine. I had hoped for a lazy soldier. You know that I have to submit that. I am the one who asked. Come, tell her yourself. I will hold the sheet for you.",
                        To::Stage(5),
                    ),
                    reply(
                        "All quiet. Two men, one stove.",
                        "You say that badly. Like something that one has learnt by heart. Give me the reports. I shall go on reading them, every week. Very carefully.",
                        To::End(1),
                    ),
                ],
            )],
        ),
        stage_to(
            "Tell Thane Sigrun what has become of her northern post.",
            &[Talk(
                Sigrun,
                &[
                    Them(
                        "A hundred and sixty sledges, for two dead men. In the second winter we counted the loaves here, too. I remember each of those weeks.",
                    ),
                    You("They kept the watch. Better than anybody who did not read their reports."),
                    Them(
                        "That one hit. Good. Then they shall have it in earnest. Nine names on the roll, nine rations. But whoever is on my roll stays at their post. If something comes, they do not run. Not even the old man.",
                    ),
                    Them("Tell me whether that was mercy. I shall be awake anyway."),
                ],
            )],
            To::End(0),
        ),
    ],
    endings: &[
        ending(
            "World's End is now a post of nine, and may not be abandoned. The first report read: 'All quiet in the north. Nine men, one stove. Five of the men are women.'",
            200,
            400,
        ),
        ending(
            "Every week the same sheet arrives from the north. Vigdis dates it and files it. Once she wrote back. It said: 'I am glad that your cough is better.'",
            220,
            360,
        ),
    ],
    ..SIMPLE
};

pub const THE_LAMP_IN_THE_ICE: Quest = Quest {
    title: "The Lamp in the Ice",
    genre: Genre::Exploration,
    giver: Bothild,
    requires: &[QuestId::AllQuietInTheNorth],
    level: 7,
    offer: &[
        Them(
            "You have been to World's End, they say. Then you are the first who might be of use to me. My name is Bothild Fleetborn. Say it in the tavern, and somebody will spit.",
        ),
        You("What did you do?"),
        Them(
            "I was born. My grandfather was to fetch seed grain after the Hunger Winter. Three ships, sixty-five men, paid for with every ring in the city. He never came back. They say that he sold it in the south and grew fat on it.",
        ),
        You("Ships sink."),
        Them(
            "That is what I have been saying for seventy years. But up there, they say, three ships are stuck in the ice. And on one of them burns a lamp. After eighty years! Somebody must be there. I am too old to go on being angry with nobody.",
        ),
    ],
    accept: "I will find your grandfather's ships.",
    stages: &[
        stage(
            "Bothild wants to know what became of her grandfather Hakon and his three ships. Ask in the tavern and in the temple what Frosthold remembers.",
            &[
                Talk(
                    Ragna,
                    &[
                        You("What do people say about the grain fleet?"),
                        Them(
                            "They do not say it, they sing it. 'Hakon eats white bread in the south.' The whole room stamps along. It is a good song. I do not like that it is such a good song.",
                        ),
                        You("Does anybody know whether it is true?"),
                        Them(
                            "Bothild's father once stood up in the middle of it and asked that very thing. They threw him through that window there. He only ever came in once.",
                        ),
                    ],
                ),
                Talk(
                    Solveig,
                    &[
                        You("Does the temple know anything about Hakon's fleet?"),
                        Them(
                            "It is in the book of that year. Nobody has ever asked me. A gull came, half dead, with a strip of cloth on its leg: 'Four hundred sacks. Three days from you. Light a fire.'",
                        ),
                        You("And was a fire lit?"),
                        Them(
                            "For two nights. Then they needed the wood themselves. It says so there, in very small letters.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The fleet was only three days from home. In World's End, people are said to have seen the lamp. Ask there.",
            &[
                Talk(
                    Gudrid,
                    &[
                        You("I am looking for three ships in the ice."),
                        Them(
                            "To the west, where the sea used to be. Past the White Maw, and then on until you think that you have died. Do not go in a snowfall.",
                        ),
                        You("Has any of you been there?"),
                        Them(
                            "My grandfather went once, to see what could be had. He came back with empty hands and said: 'They are busy.' He never said another word about it.",
                        ),
                    ],
                ),
                Talk(
                    Aki,
                    &[
                        You("They say that the lamp has been burning for eighty years."),
                        Them(
                            "They say eighty because it sounds better. When I was a boy, there was no light. I would have seen it, I did nothing but stare out there. It has been burning for forty winters.",
                        ),
                        You("Then somebody lit it forty years ago."),
                        Them(
                            "And has filled it ever since. Dead men are good at many things. But they do not fetch oil.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The fleet lies far to the west in the Pale Waste. The lamp has only been burning for forty years. Search the three ships.",
            &[
                Fight(
                    "The crew is still guarding its cargo",
                    At(FrozenFleet, (0, -1)),
                    &[Wight, Wight, Wight, Wight],
                ),
                look(
                    "Look into the hold",
                    Clue::Sack,
                    At(FrozenFleet, (-4, -1)),
                    "Sacks up to the hatch, all with the seal of Frosthold. Around them sit the men, thin as rope, their backs to the grain. Nobody has even scratched at a seal. Only one sack, right at the front, is open. In it lies a silver coin.",
                ),
                find(
                    "Search the captain's cabin",
                    Clue::Papers,
                    At(FrozenFleet, (4, 0)),
                    "An empty bunk, neatly made. A plate, licked clean. On the table lies the log, and on the log lies the key to the hold.",
                    ShipLog,
                ),
                look(
                    "Examine the lamp",
                    Clue::Glint,
                    At(FrozenFleet, (-1, -5)),
                    "There is no miracle about it: a good lamp, a trimmed wick, whale oil, filled two days ago at most. From the bow, a ski track leads away to the south-west. It is as deep as a road. Somebody has been using it for half a lifetime.",
                ),
            ],
        ),
        stage(
            "The crew starved beside four hundred sacks of seed, because it was not theirs. The ski track of the lamp keeper leads south-west, to the Whaler's Hut.",
            &[Talk(
                Ossur,
                &[
                    Them("Sit down. Eat something. No, I am not having any. I ate yesterday."),
                    You("You keep the lamp burning."),
                    Them(
                        "I was twenty, my boat was gone, and I had been eating snow for nine days. Then I found the ships. I saw how they were sitting there. I saw what they were sitting in front of. And I opened a sack.",
                    ),
                    You("Otherwise you would have died."),
                    Them(
                        "So did they. That is just it. Since then, I eat every second day. On the others I owe something. So I carry oil over there. It does not make it any less, but it is a long way, and I am tired afterwards.",
                    ),
                    You("The captain is not on board. Where is he?"),
                    Them(
                        "Four of them went to the Blue Depths, to the east of here. I never went after them. I was afraid that he would ask me.",
                    ),
                ],
            )],
        ),
        stage(
            "Captain Hakon went into the Blue Depths with three men to look for a way home. Search the deepest chamber.",
            &[find(
                "Look for Captain Hakon",
                Clue::Body,
                Cave(BlueDepths, 5),
                "Four men on one rope. The last ice wall is covered in notches, up to the height of a man, then they stop. The captain sits below them, his face towards Frosthold. In his pockets there is not one single grain. In his coat is a letter.",
                HakonLetter,
            )],
        ),
        stage(
            "Hakon's letter contains a sentence that Ossur ought to hear.",
            &[Talk(
                Ossur,
                &[
                    You(
                        "I have found him. He wrote: 'Nobody is to be blamed who opens a sack after us.'",
                    ),
                    Them(
                        "It does not say that. Where? Show me the place. I cannot read, but show me. Which of these is 'nobody'?",
                    ),
                    You("This one."),
                    Them(
                        "It is quite a short word. Hm. I would like to sit for a moment. Is there any of that soup left?",
                    ),
                    Them(
                        "Listen. The ice is going, this spring or the next. The dogs can make the trip once. There is room for the sacks, or for the men. Not for both. I cannot decide that. I have taken enough from there.",
                    ),
                ],
            )],
        ),
        stage(
            "The sledges can only make the journey once before the ice breaks. Bothild shall decide with you what comes home.",
            &[Decide(
                Bothild,
                &[
                    You(
                        "He was three days from home. They had four hundred sacks with them, and they starved, because it was Frosthold's grain.",
                    ),
                    Them("All of it was still there?"),
                    You(
                        "All but one sack. Forty years later, it saved a man who would have died otherwise.",
                    ),
                    Them(
                        "Then at least somebody got something to eat. White bread in the south. Oh, you idiots. Seventy years. I knew it, and I did not know it, both at once.",
                    ),
                    You(
                        "The ice is breaking. The sledges can bring home the grain or the dead. Not both.",
                    ),
                ],
                &[
                    reply(
                        "Bring the grain. That is what they starved for.",
                        "All my life, I have wished for a grave to stand at. Yes. Bring the grain. If I chose him instead, he would throw me out of his house.",
                        To::End(0),
                    ),
                    reply(
                        "Bring the men. They have waited long enough.",
                        "Sixty-five. They will need names on them. I know them all, I had to listen for long enough to how they were spat on. And may the sea choke on the grain.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "The ice took three ships and all who were on them. In summer, rye stood behind the wall of Frosthold, as high as a man. Before the first loaf was cut, the whole city stood up. Nobody had asked them to.",
            320,
            450,
        ),
        ending(
            "Hrolf dug for eleven days and would not take any silver for it. The city carried the coffins, and nobody sang. In hard winters, somebody still works out how many loaves went down with the ships.",
            290,
            450,
        ),
    ],
    ..SIMPLE
};

pub const NOBODY_FALLS: Quest = Quest {
    title: "Nobody Falls",
    genre: Genre::Intrigue,
    giver: Arnkel,
    level: 3,
    offer: &[
        Them(
            "Nine evenings. Nine! The law says that if siblings quarrel over a house, they shall wrestle for it in the snow until one of them is down. And nobody is ever down.",
        ),
        You("Perhaps they are well matched."),
        Them(
            "He is half as heavy again as she is. And I have to stand there with the lantern until somebody falls. I can no longer feel my left foot, and I had grown fond of it.",
        ),
    ],
    accept: "I will find out who is cheating.",
    stages: &[
        stage(
            "Steinar and Ulfhild have been wrestling over their dead father's house for nine evenings, and nobody wins. Look at the ring and talk to both of them.",
            &[
                look(
                    "Examine the ring",
                    Clue::Tracks,
                    At(Frosthold, (-25, 15)),
                    "The snow has been trodden flat, but nobody has dug in a heel anywhere. In one place there is the print of two knees, and beside it that of another pair of boots. Somebody was about to fall, and was picked up again.",
                ),
                Talk(
                    Steinar,
                    &[
                        You("You cannot get your sister down?"),
                        Them("She is strong. You would not think so. Like a tree."),
                        You("Yesterday you were holding her up."),
                        Them(
                            "It was slippery. Ask her why she does not simply push! I stood on one leg. I had my eyes shut. I even coughed.",
                        ),
                    ],
                ),
                Talk(
                    Ulfhild,
                    &[
                        You("Your brother says that you are strong as a tree."),
                        Them(
                            "He is a bear. I do not stand a chance. I told Arnkel so on the very first evening, but he says that it does not count until I am on my back.",
                        ),
                        You("Do you want the house?"),
                        Them(
                            "Of course. Who would not? It is dry, it has a new floor, it... Why are you looking at me like that? Go and see for yourself. In the long row in the north-west, the third house after the tower. Nobody is at home. Nobody ever is.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Each of the two is trying to lose. Search their father's house for the reason. It stands in the long row in the north-west, the third one after the tower.",
            &[find(
                "Search Hroar's house",
                Clue::Papers,
                Room(Frosthold, TownHouse, 45, (-1, 3)),
                "Dust everywhere, except on one board by the table. It has been lifted often, and by two people: one used a knife and the other one their fingernails. Below it lies a sheet of paper.",
                HroarPaper,
            )],
        ),
        stage(
            "Hroar won the house with false dice. The widow of the man he cheated lives at Crow's Rest.",
            &[Talk(
                Alfdis,
                &[
                    You("Your husband once lost a house at dice."),
                    Them(
                        "In a single night. I called him a fool for it until he died. That was only six weeks, so after that I went on with it on my own. He used to sit in that chair.",
                    ),
                    You("The dice were false."),
                    Them("..."),
                    Them(
                        "Then he was not a fool. Thirty-one years. Every morning, over there, to the chair. 'Good morning, you fool.' What am I to do with a house? I have to apologise to a chair.",
                    ),
                ],
            )],
        ),
        stage(
            "Neither Steinar nor Ulfhild wants to be the one who has to give back a stolen house, or keep it. Arnkel is waiting for an answer.",
            &[Decide(
                Arnkel,
                &[
                    You(
                        "Nobody is cheating. Or rather, both of them are. They are both trying to lose.",
                    ),
                    Them("To lose? A house? With a new floor? In the name of all frost, why?"),
                ],
                &[
                    reply(
                        "Because it is not theirs. Read this. It belongs to a widow at Crow's Rest.",
                        "Hroar. I played with him that winter as well. I lost a cow. Well. Then the law has been standing beside the wrong ring for nine evenings. I shall send a sledge for her.",
                        To::End(0),
                    ),
                    reply(
                        "Because they are fond of each other. Let them share it.",
                        "Fond! The law does not provide for that. But my foot does. So be it, half each, and everybody goes home. What is the matter with them? I thought they would look happier.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Alfdis moved in with one chair. Steinar and Ulfhild carried it for her, and she lets them have the attic. Every morning, one can hear her through the floor: 'Good morning, you clever man.'",
            100,
            230,
        ),
        ending(
            "The siblings share the house. They never quarrel, and neither of them ever goes into the room with the new floor. At Crow's Rest, an old woman is still waiting for somebody to come back and explain it.",
            150,
            190,
        ),
    ],
    ..SIMPLE
};

pub const WHAT_THE_HEADSMAN_KEPT: Quest = Quest {
    title: "What the Headsman Kept",
    genre: Genre::Delivery,
    giver: Hallgrim,
    level: 5,
    offer: &[
        Them(
            "Do not give me your hand. Nobody does. I was the headsman here for thirty-four years. A good one. That means quick.",
        ),
        You("And what do you want from me?"),
        Them(
            "In the end, they all have something in their pockets, and then only I am there. Most of it I was able to give back. Three things are left. I am old, and I do not want them to be thrown out with the straw.",
        ),
        You("Why do you not take them round yourself?"),
        Them("Would you open the door to me?"),
    ],
    accept: "I will deliver them for you.",
    stages: &[
        stage(
            "Hallgrim has kept three things that belonged to the condemned. Take them with you, and let him tell you who they are for.",
            &[
                Receive(
                    Hallgrim,
                    &[
                        Them(
                            "This is the comb of a woman from World's End. She had a daughter, Gudrid. She combed her hair with it before we went out. I said that there was no hurry.",
                        ),
                        Them(
                            "The other two are over there. The flute goes to the singer Isolde, in the tavern in Saltmere. The paper goes to the scribe in our own hall. Yes, to Vigdis. Her father.",
                        ),
                        You("Does she know that it was you?"),
                        Them("We have been greeting each other for nineteen years. By nodding."),
                    ],
                    BoneComb,
                ),
                find(
                    "Take the flute from the shelf",
                    Clue::Box,
                    Room(Frosthold, House, 11, (-2, 4)),
                    "A flute made of birch. On the shelf beneath it, somebody has written in chalk: 'Asked whether he might finish the tune. Allowed. Was reprimanded for it.'",
                    BirchFlute,
                ),
                find(
                    "Take the folded paper",
                    Clue::Papers,
                    Room(Frosthold, House, 11, (2, 1)),
                    "A sheet, folded four times. On the shelf is written in chalk: 'Asked for paper and ink. Sat over it all night. Did not ask for more light.'",
                    FoldedPaper,
                ),
            ],
        ),
        stage(
            "Take the comb to Gudrid at World's End, the flute to Isolde in the tavern of Saltmere, and the paper to Vigdis in the great hall.",
            &[
                Hand(
                    Gudrid,
                    &[
                        You("This belonged to your mother. The headsman kept it."),
                        Them(
                            "She killed my father with the ice hook. He had earned it, and she told them so, and they wrote it down and hanged her all the same. And that man goes and looks after her comb.",
                        ),
                        You("He would like to know whether he may be forgiven."),
                        Them(
                            "Tell him that I hope he grows old. Very old. And that it is not a blessing. Now give it to me. My daughter has the same hair.",
                        ),
                    ],
                    BoneComb,
                ),
                Hand(
                    Isolde,
                    &[
                        You("Do you know this flute?"),
                        Them(
                            "That is Finn's. He played next to me for two summers. In the third, he went off with my purse. Did they hang him for a purse?",
                        ),
                        You("For a horse."),
                        Them("A horse! He could not even ride. Oh, Finn. Did he play, at the end?"),
                        You("The headsman let him finish the tune."),
                        Them(
                            "Then thank him from me. And tell him that the last note is always flat on this one. In case he has been wondering all these years.",
                        ),
                    ],
                    BirchFlute,
                ),
                Hand(
                    Vigdis,
                    &[
                        You("This is from your father. He sat over it all night."),
                        Them("It is empty."),
                        You("Empty?"),
                        Them(
                            "He could not write. He was ashamed of it. He never told anybody, not even the man who brought him the ink. He told me, when I was little. That is why I had to learn it.",
                        ),
                        Them(
                            "He tried all night. Look, here. And here. He held the pen on the paper, and it only made a dot.",
                        ),
                    ],
                    FoldedPaper,
                ),
            ],
        ),
        stage(
            "All three things have been delivered. Hallgrim wants to know what was said.",
            &[Decide(
                Hallgrim,
                &[
                    Them("And? Did they take them?"),
                    You("All three of them."),
                    Them(
                        "Did they say anything? I do not mean thanks. It is only that one wonders. Thirty-four years. Whether one did it properly.",
                    ),
                ],
                &[
                    reply(
                        "One thanked you. One wept. And one hopes that you will live for a very long time, and not out of kindness.",
                        "Yes. That last one I believe at once. I have been waiting for her. The thanks are worse, what does one do with those? Stay for a moment. Nobody has to say anything.",
                        To::End(0),
                    ),
                    reply(
                        "They thanked you. All three.",
                        "All three. That is kind of you. The condemned used to tell me that it did not hurt, before I had even begun. They meant it kindly too. I shall believe you. At least until evening.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Hallgrim has taken down the shelf. In the evenings, he leaves his door ajar. Nobody has come in yet. But the scribe has stopped outside twice now, and the second time she nodded for longer.",
            130,
            260,
        ),
        ending(
            "Hallgrim says that he sleeps well now. His neighbours see the light in his window until morning.",
            160,
            220,
        ),
    ],
    ..SIMPLE
};

pub const THE_THIRTIETH_TIME: Quest = Quest {
    title: "The Thirtieth Time",
    genre: Genre::Gathering,
    giver: Sverre,
    level: 3,
    offer: &[
        Them(
            "Twenty-nine winters, twenty-nine times. Once a year I go to Ragna at the inn and ask her to marry me. Once a year she says no.",
        ),
        You("And you still ask."),
        Them(
            "It would be rude to stop. But one does not ask with empty hands, and this year my knees will not carry me out to the frost blooms. Six would be decent. Five would look as if I had given up.",
        ),
    ],
    accept: "You shall have your six.",
    stages: &[
        stage(
            "Sverre, the lamplighter, needs six frost blooms for a proposal. They grow out in the snow.",
            &[Gather(6)],
        ),
        stage(
            "Six frost blooms, as decent as can be. Take them to Ragna in the tavern and ask on Sverre's behalf.",
            &[Talk(
                Ragna,
                &[
                    You("These are from Sverre. He asks whether you..."),
                    Them(
                        "No. Tell him no, as always. And that there is mutton, and he is to come before it gets cold. His bowl is where it always is.",
                    ),
                    You("He has his own bowl here?"),
                    Them(
                        "For twenty-six years. Listen. I have been a wife. It lasted for eleven months, then the ice took him. Being asked has lasted for twenty-nine winters. Do you think that I will put an end to that?",
                    ),
                    Them(
                        "Six, this time. Last year he had four, and a limp. Has he sent you because of his knees? He said that it was because of the weather.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "The blooms stand in Sverre's bowl, so he had to eat out of the pot. Since that evening, Ragna walks the last street with him, for the air, as she says. She holds the ladder.",
        80,
        150,
    )],
    ..SIMPLE
};

pub const THE_BEST_COAT: Quest = Quest {
    title: "The Best Coat",
    genre: Genre::Hunt,
    giver: Thorgerd,
    level: 6,
    offer: &[
        Them("Wolf, fox, seal. Everything you see. Bear I do not sell."),
        You("There is an empty hook. It says 'bear' above it."),
        Them(
            "My husband wore the last one. My best work. With the head on, and the teeth, and the paws for gloves. His own brother shot him in it, at sixty paces. He was so proud of the shot. He shouted across to me.",
        ),
        Them(
            "At the White Maw, up in the Pale Waste, there are bears. I want three fewer of them. I want no skins. I want that nobody up there has to look twice.",
        ),
    ],
    accept: "Three fewer bears. I will see to it.",
    stages: &[
        stage(
            "Thorgerd wants three bears dead and does not want their skins. Some of them live at the White Maw, in the Pale Waste.",
            &[Kill(Bear, 3)],
        ),
        stage(
            "Tell Thorgerd that there are three bears fewer.",
            &[Talk(
                Thorgerd,
                &[
                    You("Three bears. I left the skins where they were."),
                    Them(
                        "Good. That will not help, will it? I thought that I would notice something. That it would get lighter.",
                    ),
                    You("What about his brother?"),
                    Them(
                        "He comes every evening and stands outside the shop. He does not come in. I have made him a coat. Red, from top to bottom. One can see it for a mile. Would you put it outside for him? I cannot do that yet. The sewing was all right.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "On the ice in the north, people now wear red. Thorgerd charges nothing for the dye. The hook is still empty, but somebody has taken down the sign.",
        110,
        170,
    )],
    ..SIMPLE
};

pub const EYVINDS_WINNINGS: Quest = Quest {
    title: "Eyvind's Winnings",
    genre: Genre::Treasure,
    giver: Eyvind,
    level: 5,
    offer: &[
        Them(
            "Suppose you had won sixty silver off three whalers, with their own dice. Where would you hide it, so that no whaler would ever look?",
        ),
        You("Far away."),
        Them(
            "With the dead! In the Graves of the First, up in the Pale Waste, in the second mound. They are superstitious, and I am not. I was not.",
        ),
        You("What happened?"),
        Them(
            "I went to fetch it in autumn. I put my arm in up to the shoulder. And something took me by the wrist and put my hand back outside. Quite gently. Like somebody putting a cat out. A third of it is yours.",
        ),
    ],
    accept: "I will put my hand in, then.",
    stages: &[
        stage(
            "Eyvind has hidden his winnings in the Graves of the First in the Pale Waste, in the second mound. Something there would not give them back to him.",
            &[find(
                "Reach into the second mound",
                Clue::Bones,
                At(GravesOfTheFirst, (-2, 3)),
                "Your fingers find the purse at once. It has been put within easy reach. The coins in it have been stacked by size, and on top lies a die made of bone, yellow with age. It shows a six.",
                DicePurse,
            )],
        ),
        stage(
            "Take the purse to Eyvind, in the tavern in the west of Frosthold.",
            &[Hand(
                Eyvind,
                &[
                    You("Your purse. There was a die in it. It showed a six."),
                    Them(
                        "I did not put a die in there. Fifty-nine, sixty. Sixty-one? Eighty. A hundred and... There is more in it than I put in.",
                    ),
                    You("Then you have won again."),
                    Them(
                        "No, no, no. I know what that is. I have done it to others often enough. First you let him win. That is not a present, that is somebody who wants to go on playing.",
                    ),
                    Them(
                        "Take it. All of it! I have never seen it. And I do not play anymore. Hear that, everybody? I do not play anymore!",
                    ),
                ],
                DicePurse,
            )],
        ),
    ],
    endings: &[ending(
        "Eyvind has not touched a die since. But now and then one rolls across his table, and nobody has thrown it. It always shows a six. He always looks away.",
        110,
        150,
    )],
    ..SIMPLE
};
