//! Ten quests that begin in Qaresh or close to it.

use crate::quest::tales::prelude::*;

pub const SIX_NOT_SEVEN: Quest = Quest {
    title: "Six, Not Seven",
    genre: Genre::Hunt,
    giver: Jamshid,
    level: 6,
    offer: &[
        Them(
            "You have killed things. It is in your walk. I need six scorpions dead. The nest south of the walls has grown down to the road.",
        ),
        You("Why six?"),
        Them(
            "With none, nobody buys my high boots. With too many, nobody is left to buy any. Last month I lost three customers in one week. Six, please. Not seven.",
        ),
    ],
    accept: "Six. I will count.",
    stages: &[
        stage(
            "Jamshid the bootmaker wants six scorpions dead, and no more. They breed in the Scorpion Nest south of Qaresh, but they are found all over the dunes.",
            &[Visit(ScorpionNest), Kill(Scorpion, 6)],
        ),
        stage(
            "The road is as safe as Jamshid wants it to be. Tell him.",
            &[Talk(
                Jamshid,
                &[
                    You("Six. It may have been seven. One of them was behind me."),
                    Them(
                        "Seven. Well. They have large families. Did you look at the holes? Small ones around a big one? Then it will be fine.",
                    ),
                    You("Your own leg is made of wood."),
                    Them(
                        "From the knee down. I was wearing low shoes. Every boot in this stall is one finger higher than that scar. Here is your money.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(85, 145)],
    ..SIMPLE
};

pub const THE_MAN_WHO_MOVED_THE_CAIRNS: Quest = Quest {
    title: "The Man Who Moved the Cairns",
    genre: Genre::Bounty,
    giver: Sohrab,
    level: 7,
    offer: &[
        Them(
            "You can follow a road? So could eleven carters this year. They went from stone to stone, as they were taught, and the stones led them into a raiders' camp.",
        ),
        You("Somebody moves the way-stones."),
        Them(
            "Zubin. He leads the Dune Raiders, north of Salim. There is a bounty on him, and I should like to be the one who pays it. Do not ask me why.",
        ),
    ],
    accept: "I will find Zubin.",
    stages: &[
        stage(
            "Zubin of the Dune Raiders moves the way-stones so that caravans walk into his camp. It lies north of the Oasis of Salim, north-west of Qaresh.",
            &[
                Fight(
                    "Defeat Zubin and his guards",
                    At(DuneRaidersCamp, (0, -3)),
                    &[Bandit, Bandit, BanditArcher],
                ),
                find(
                    "Search Zubin's tent",
                    Clue::Papers,
                    At(DuneRaidersCamp, (-4, 2)),
                    "No gold. A measuring cord, knotted at every pace, an old warden's badge, and a book that somebody has kept dry with great care.",
                    CairnBook,
                ),
            ],
        ),
        stage(
            "Zubin wrote down the true place of every stone that he moved, and he once wore a warden's badge. Bring the book to Sohrab in the barracks of Qaresh.",
            &[Hand(
                Sohrab,
                &[
                    You("He is dead. He kept a book. And he had your badge."),
                    Them(
                        "Not mine. His own. He taught me how to build a cairn: big stone in the north, so that a blind man can read it with his hands.",
                    ),
                    You("He says that the city owed him something."),
                    Them(
                        "Nine years of water. The hall struck him off for asking too loudly. I signed as a witness. I had a wife and a new house, and he had only right on his side.",
                    ),
                    Them(
                        "Every stone, to the pace. With this I can put them all back in one winter. He always was thorough. Take the bounty. I do not want it in the building.",
                    ),
                ],
                CairnBook,
            )],
        ),
    ],
    endings: &[ending(
        "By spring, every stone between Salim and Qaresh stood where it belonged. The last one has a name scratched on its north side, low down, where only a blind man would find it.",
        110,
        170,
    )],
    ..SIMPLE
};

pub const AN_HOUR_THAT_RUNS_LONG: Quest = Quest {
    title: "An Hour That Runs Long",
    genre: Genre::Gathering,
    giver: Nouri,
    level: 6,
    offer: &[
        Them(
            "I need two bags of sand. Yes, I know what we are standing on. That is dust with ambitions. I need the white from the Singing Caves and the grey from under the Giant.",
        ),
        You("What are you making?"),
        Them(
            "An hourglass. My husband is in the sick-house. The physician gives us one hour a day, and he turns the glass himself. He is a very exact man.",
        ),
    ],
    accept: "I will bring you both.",
    stages: &[
        stage(
            "Nouri the glassblower needs white sand from the Singing Caves in the east and grey sand from the Bones of the Giant, far in the west.",
            &[
                find(
                    "Fill a bag in the Singing Caves",
                    Clue::Glint,
                    Cave(SingingCaves, 2),
                    "The sand lies here in ripples, like water that was told to wait. It hums when you put your hand in.",
                    SingingSand,
                ),
                find(
                    "Fill a bag at the Bones of the Giant",
                    Clue::Bones,
                    At(BonesOfTheGiant, (-1, 1)),
                    "You dig between two ribs, each as long as a boat. The grey grains are heavy, and no two of them are alike.",
                    GiantSand,
                ),
            ],
        ),
        stage(
            "You have both kinds of sand. Nouri waits at the market of Qaresh.",
            &[Talk(
                Nouri,
                &[
                    You("White and grey. What does the grey one do?"),
                    Them(
                        "It is rough. It clings to the neck of the glass. Three parts white to look honest, one part grey. By the sun, my hour will last an hour and a quarter.",
                    ),
                    You("And the physician?"),
                    Them(
                        "Last week he asked me whether the old glass was not running a little fast. Then he asked me whether I could make another. He is a very exact man.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "The glass was turned forty-one times. After that, Nouri gave it to the sick-house, for the next one who needs it.",
        80,
        155,
    )],
    ..SIMPLE
};

pub const THE_GUIDE_WHO_STAYED_HOME: Quest = Quest {
    title: "The Guide Who Stayed Home",
    genre: Genre::Rescue,
    giver: Laleh,
    level: 6,
    offer: &[
        Them(
            "You look as if you come back from places. I sold a way to a boy called Munir. To the last water in the Singing Caves. He said three days. That was six days ago.",
        ),
        You("You are a guide. Why do you not go and look?"),
        Them(
            "Because I have never been outside that gate. Not once. You are the first person I have told. Now please, hurry.",
        ),
    ],
    accept: "I will bring him back.",
    stages: &[
        stage(
            "Laleh sells ways that she has never walked. Find out who told her of the last water in the Singing Caves. Her notes are in her house in the west of the city. Ziyad, a talkative camel driver, sits in the western inn.",
            &[
                find(
                    "Look through Laleh's notes",
                    Clue::Papers,
                    Room(Qaresh, TownHouse, 43, (0, 3)),
                    "Maps to the ceiling, drawn from nothing but talk, and nearly all of them better than any you have bought. By the door stands a pair of walking boots, oiled every week. The soles are like new.",
                    WaysOfLaleh,
                ),
                Talk(
                    Ziyad,
                    &[
                        You("You told Laleh about water in the Singing Caves."),
                        Them("I did? Ah. The caves. Left after the second chamber, and keep left."),
                        You("Have you been there?"),
                        Them(
                            "I have been to the mouth. It sang, and I left. But she was writing it all down with such big eyes. Nobody had ever written me down before. So I went on for a bit.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "There is no last water. Ziyad made it up, and Munir went to look for it. Find him in the Singing Caves, east of Qaresh.",
            &[
                Fight(
                    "Clear the way",
                    Cave(SingingCaves, 3),
                    &[Scorpion, Scorpion, Scorpion],
                ),
                Talk(
                    Munir,
                    &[
                        Them(
                            "I kept left! I kept left eleven times! I have drawn the same rock eleven times, look, and it gets better every time.",
                        ),
                        You("There is no water here."),
                        Them(
                            "There is, a little. It drips. One has to lick the wall. Did Laleh send you? She must be worried. She knows this place like her own kitchen.",
                        ),
                        You("The way out is free now. Walk ahead of me."),
                    ],
                ),
            ],
        ),
        stage(
            "Munir is safe, and he still believes that Laleh has walked every way she sells. Talk to her.",
            &[Decide(
                Laleh,
                &[
                    You("He is alive. Ziyad invented the water."),
                    Them(
                        "I wrote 'must ask again', and I did not ask again. My father was a guide. He went out through that gate when I was seven. I have stood in front of it in his boots. My feet do not do it.",
                    ),
                ],
                &[
                    reply(
                        "Then tell your customers. They have a right to know whose eyes they are buying.",
                        "They will laugh. No. The ones who laugh are the harmless ones. Fetch me a board and some paint, before I think about it.",
                        To::End(0),
                    ),
                    reply(
                        "Put on the boots. We walk as far as the first stone, and then back.",
                        "Now? Then do not talk, and do not let me hold your hand unless I ask. I am asking.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "A board hangs over Laleh's stall: I HAVE BEEN NOWHERE. I HAVE ASKED EVERYBODY TWICE. She lost half of her customers. Nobody has been lost since.",
            130,
            225,
        ),
        ending(
            "It is two hundred paces to the first stone. Laleh was sick on the way there and sang on the way back. In her book, the first journey is now written in another ink.",
            110,
            245,
        ),
    ],
    ..SIMPLE
};

pub const ONE_SKIN_OF_WATER: Quest = Quest {
    title: "One Skin of Water",
    genre: Genre::Delivery,
    giver: Nadira,
    level: 7,
    offer: &[
        Them(
            "Thirty years ago, a storm caught our caravan. A boy called Yusuf gave me his last water and told me that he was not thirsty. I have owed him one skin ever since.",
        ),
        You("One skin. That is easily paid."),
        Them(
            "A water debt doubles every year. That is the law, and nobody can forgive it, not even he. It ends when he drinks what I send. He has sent it back twenty-nine times.",
        ),
    ],
    accept: "I will take it to him.",
    stages: &[
        stage(
            "Nadira owes Yusuf of Salim one skin of water. The debt ends when he drinks. Fill a skin at the deep pool of Qaresh, and fetch her letter.",
            &[
                find(
                    "Fill a skin at the pool",
                    Clue::Glint,
                    At(Qaresh, (2, 15)),
                    "The water is black and so cold that it hurts your hand. A bailiff writes down your name, the hour and the amount. Then he watches the last drops run off your fingers.",
                    DebtSkin,
                ),
                Receive(
                    Nadira,
                    &[
                        Them(
                            "Here is the letter. There is one every year. Nothing of importance in it. Knees and cinnamon.",
                        ),
                        You("Does he write back?"),
                        Them(
                            "He sends the skin back. With a fig in the neck, as a stopper. Every time a fresh one.",
                        ),
                    ],
                    NadiraLetter,
                ),
            ],
        ),
        stage(
            "Bring the water to Yusuf, the gardener in the Oasis of Salim west of Qaresh. The debt is only paid when he drinks.",
            &[Decide(
                Yusuf,
                &[
                    You("Nadira sends you a skin of water, and a letter."),
                    Them(
                        "Give me the letter. The knees again. Good. I mean, not good. You can take the water back with you.",
                    ),
                    You("You only have to drink it, and she owes you nothing."),
                    Them(
                        "And then? Why would she write to somebody whom she owes nothing? I have read thirty of these. I am not a brave man. That night was the only time.",
                    ),
                ],
                &[
                    reply(
                        "Drink. She has been carrying this for thirty years. Then write to her yourself.",
                        "Myself? What about? I have only figs. Hm. She did ask about the figs once. Hold this. Good gods, it is cold.",
                        To::Stage(2),
                    ),
                    reply(
                        "Then give me a fig. I will take it back.",
                        "You are a decent sort. Take the big one from the south side. And tell her. No. Just give her the fig.",
                        To::Stage(3),
                    ),
                ],
            )],
        ),
        stage_to(
            "Yusuf has drunk, and the debt is paid. Tell Nadira.",
            &[Talk(
                Nadira,
                &[
                    You("He drank it. All of it. You are free."),
                    Them("Free. So that is that. I had thought that it would feel like less."),
                    You("He asks whether he may write to you. He says that it will be about figs."),
                    Them(
                        "About figs! That fool. Thirty years. Help me up. No, not to the bench. To the stable. I want to know what a seat to Salim costs.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Yusuf would not drink. Bring the skin and the fig back to Nadira.",
            &[Talk(
                Nadira,
                &[
                    You("He would not drink. He sends a fig."),
                    Them("From the south side. He always takes them from the south side."),
                    You("You could go and see him."),
                    Them(
                        "And say what? No. As long as I owe him, I cannot die, it would be indecent. Next year, then. Here, this is for your feet.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The clerk struck out a number as long as his arm. In Salim, two old people argue about figs in the evening, and neither of them owes the other anything.",
            120,
            220,
        ),
        ending(
            "The debt doubled at midsummer. Nadira has already begun the next letter. It is longer than the others.",
            100,
            205,
        ),
    ],
    ..SIMPLE
};

pub const THE_STAR_THAT_CAME_LATE: Quest = Quest {
    title: "The Star That Came Late",
    genre: Genre::Exploration,
    giver: Mahin,
    level: 7,
    offer: &[
        Them(
            "The Drover's Star rises late. A hair in spring, two hairs now. Every caravan in the Sunscar steers by my tables, and my tables are wrong, or the sky is.",
        ),
        You("What does the other tower say?"),
        Them(
            "Hormoz says that it rises early. By just as much. We have not spoken for a year. I need somebody with good legs who has no opinion about stars.",
        ),
    ],
    accept: "I have no opinion at all.",
    stages: &[
        stage(
            "Mahin in the east tower says that the Drover's Star rises late. Hormoz in the west tower of Qaresh says that it rises early. Hear him, and look at her instrument.",
            &[
                look(
                    "Look at Mahin's instrument",
                    Clue::Glint,
                    Room(Qaresh, Tower, 1, (-2, 4)),
                    "A bronze ring on a stone foot, true to a hair. Mahin has cut a notch wherever the star came up. The notches creep to one side, one a month, as evenly as if they were being pulled.",
                ),
                Talk(
                    Hormoz,
                    &[
                        You("Mahin says that the star is late."),
                        Them(
                            "Mahin is thirty-four and has a new ring. My ring is two hundred years old, and it says early. Two hairs. I told her so in writing, with a diagram of a fool.",
                        ),
                        You("You are both off by the same amount."),
                        Them(
                            "So we are. I had not. Hm. Somebody else ought to look. Somebody far away from her, and from me, and from this street.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "One tower sees the star too late, the other too early. Ask where there is no tower: at the old shadow stone in the Temple of the Buried Sun, and with Varro of Ashen Watch in the Ashlands.",
            &[
                look(
                    "Read the shadow stone",
                    Clue::Glint,
                    At(TempleOfTheBuriedSun, (2, 3)),
                    "You wait behind a column until dusk. A line was cut into the stone six hundred years ago, for this star and this week. The star comes up exactly on the line. It is neither early nor late.",
                ),
                Talk(
                    Varro,
                    &[
                        You("You watch the sky from here. When does the Drover's Star rise?"),
                        Them(
                            "In the notch of the black ridge, when the fire has burnt down by half. It did so last year, and it did so yesterday. It is the only thing here that keeps its word.",
                        ),
                        You("In Qaresh, they say that it has moved."),
                        Them(
                            "I was sent away by clever people in high houses, too. Ask them when they last looked down.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The star is where it has always been, so the fault lies in Qaresh. Varro said that they should look down. Examine the foot of both towers.",
            &[
                look(
                    "Examine the foot of the east tower",
                    Clue::Tracks,
                    At(Qaresh, (17, 34)),
                    "A crack runs around the lowest course, wide enough for a finger. You hang a stone on a cord from the ledge. The whole tower leans to the west. Towards the pool.",
                ),
                look(
                    "Examine the foot of the west tower",
                    Clue::Tracks,
                    At(Qaresh, (-17, 34)),
                    "The same crack, newly filled with plaster, and open again. This tower leans to the east. Towards the pool as well. Between the two, the ground has sunk like an old bed.",
                ),
            ],
        ),
        stage(
            "The star is honest. Both towers lean towards the pool, because the ground around it is sinking. Tell Mahin.",
            &[Talk(
                Mahin,
                &[
                    You("The star is on time. Your tower leans. So does his, the other way."),
                    Them(
                        "Towards each other. A year of letters, with diagrams, and all the while we were. Good. I can work that out of the tables. No caravan needs to get lost.",
                    ),
                    You("Why does the ground sink?"),
                    Them(
                        "Ground that is wet stands up. Ground that dries lies down. I have told the hall. They thanked me and asked me to look at the sky. Farid the advocate was the only one who wrote it down.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "The new tables carry two names, Hormoz and Mahin, in the order of their age. They had a door cut for a bridge between the towers. In some years, it will not have to be very long.",
        150,
        250,
    )],
    ..SIMPLE
};

pub const NOTHING_GOES_INTO_THE_GROUND: Quest = Quest {
    title: "Nothing Goes into the Ground",
    genre: Genre::Treasure,
    giver: Anahit,
    level: 8,
    offer: &[
        Them(
            "Do you see the silver comb on that man's table? One tooth is missing. I broke it when I was six. I put that comb into my husband's hand in spring, and then they closed the grave.",
        ),
        You("You are sure?"),
        Them(
            "I combed his beard with it. Kaveh wants forty silver. I do not want the comb. I want to know who opened the grave, and whether they were rough with him.",
        ),
    ],
    accept: "I will find out.",
    stages: &[
        stage(
            "The comb that Anahit buried with her husband is for sale at Kaveh's stall. Ask him where it came from, and ask Sohrab in the barracks about grave robbers.",
            &[
                Talk(
                    Kaveh,
                    &[
                        You("Where did you get the comb?"),
                        Them(
                            "Tomb robbers. Everyone knows that. They come at night, they have scarves, I do not ask. It is all old stuff. Three hundred years. Four, for you.",
                        ),
                        You("It went into the ground in spring."),
                        Them(
                            "Then it aged badly. Listen. I buy from a box. The box stands at my door every new moon, and I put water-tokens in it. No coin. Tokens! What robber wants to be paid in water?",
                        ),
                    ],
                ),
                Talk(
                    Sohrab,
                    &[
                        You("Who is robbing the graves of this city?"),
                        Them(
                            "Nobody. We ride past the burial ground at every new moon. In two years, not one seal has been broken. I would swear to it.",
                        ),
                        You("And yet I have seen what was inside."),
                        Them(
                            "Then it got out without using the door. The ground is at the Tombs of the Nine, on the shadow side. Look for yourself. The new ones are at the front.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "No grave has been broken open, they say, and yet the grave goods are sold for water. Look at the grave of Anahit's husband, on the shadow side of the Tombs of the Nine in the far east.",
            &[look(
                "Open the grave",
                Clue::Bones,
                At(TombsOfTheNine, (-2, -2)),
                "The seal is whole. You lift the slab as gently as you can. He lies there washed and wrapped, his hands folded with great care around nothing. No robber was here. Whoever took the comb took it before the grave was closed.",
            )],
        ),
        stage(
            "The comb never went into the ground. Only one man is alone with the dead before the grave is sealed: Qasim, the washer, in the western temple of Qaresh.",
            &[Receive(
                Qasim,
                &[
                    You("You took the comb out of his hand."),
                    Them(
                        "Yes. I have been waiting for somebody to ask. Nine years. People ask me whether the dead suffered. Nobody ever asks me anything else.",
                    ),
                    You("You sell what people give to their dead."),
                    Them(
                        "For water, in the back lanes. There are houses in this city that buy bread and lick the jug. Here is the book. It is all in there. Read it before you shout at me.",
                    ),
                ],
                WashersBook,
            )],
        ),
        stage(
            "Qasim sells grave goods and gives the water to the poorest. According to his book, Anahit herself lived on it while her husband was ill. She does not know. Talk to her.",
            &[Decide(
                Anahit,
                &[
                    You("Nobody opened the grave. He lies there as you left him."),
                    Them("Then how did the comb get out?"),
                ],
                &[
                    reply(
                        "Qasim took it. Here is his book. Look for your own name.",
                        "Twelve skins. He said that the temple had some left over. Mehri's ear-rings. She wore them at my wedding. Leave me alone for a while. And leave me the book.",
                        To::End(0),
                    ),
                    reply(
                        "Qasim the washer took it, and sold it. He does it to everybody.",
                        "To everybody. And he held my hands and told me that my husband looked peaceful. I am going to the hall. I am going to shout all the way there.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Anahit said nothing to anyone. Since then, a box stands in the western temple, and those who bury somebody are asked. Most of them leave something. The comb was the first thing in it.",
            150,
            260,
        ),
        ending(
            "Qasim was driven out through the gate with empty hands. All of Qaresh was there, except for the people of the back lanes. In the summer, they buried eleven of their own, with very little in their hands.",
            160,
            235,
        ),
    ],
    ..SIMPLE
};

pub const THE_CARAVAN_THAT_CAME_TWICE: Quest = Quest {
    title: "The Caravan That Came Twice",
    genre: Genre::Mystery,
    giver: Kamila,
    hails: true,
    level: 8,
    offer: &[
        Them(
            "You! You are on no list of mine, that makes you useful. Do you see those nine people? I am supposed to let them in. I cannot. They are already here.",
        ),
        You("They are standing outside your book."),
        Them(
            "Bashir's caravan arrived eight days ago. Thirty-one names, and thirty-one people who answered to them. Now these nine come in on foot and give me nine of the same names.",
        ),
        Them(
            "One half of them is lying. If I send the wrong half away, I send them into the desert. I have been a clerk for twenty years, and I have never had to decide anything.",
        ),
    ],
    accept: "I will find out which half.",
    scene: &[
        (Clue::Sack, At(Qaresh, (-7, -33))),
        (Clue::Tracks, At(Qaresh, (-6, -37))),
    ],
    stages: &[
        stage(
            "Nine people at the gate of Qaresh claim names that already arrived eight days ago. Hear Soraya, who leads them, and Bashir, the caravan master, in his warehouse near the gate.",
            &[
                Talk(
                    Soraya,
                    &[
                        You("The clerk says that you have already arrived."),
                        Them(
                            "Then I would like to know where I am sleeping. We are Bashir's people. A storm took half of the water, and he left fourteen of us at the Bones of the Giant. He was going to send some back.",
                        ),
                        You("You are nine."),
                        Them(
                            "We are nine now. Daoud the camel driver died with his head on my knees. Ask that clerk whether he has arrived, too.",
                        ),
                    ],
                ),
                Talk(
                    Bashir,
                    &[
                        You("There are people at the gate who say that you left them behind."),
                        Them(
                            "Raiders. They stole my second roll in Salim, with every name in it. They have had days to learn it by heart. Next they will weep. Do not let them in, they open the gate at night.",
                        ),
                        You("So nobody is missing?"),
                        Them(
                            "Thirty-one went out, and thirty-one came in. It is in the book of the gate. A master who leaves people behind never gets a drop of water here again. Do you think that I would dare?",
                        ),
                    ],
                ),
                look(
                    "Look at the newcomers' baggage",
                    Clue::Sack,
                    At(Qaresh, (-7, -33)),
                    "Three empty skins, scraped out from the inside. A child's shoes, mended with camel hair. No weapons. If these are raiders, they are the worst you have ever seen.",
                ),
            ],
        ),
        stage(
            "Soraya says that Daoud the camel driver is dead. But somebody answered to that name at the gate eight days ago. Look for him in the eastern inn, and have a look around Bashir's warehouse.",
            &[
                Talk(
                    Mansur,
                    &[
                        You("Are you Daoud, the camel driver?"),
                        Them("That is me. Bad knee and all. Which one was it? The left one."),
                        You("A woman at the gate has buried you."),
                        Them(
                            "What? No. He said that they had run off! One silver and a hot meal, he said, just answer to a name at a gate. There were fourteen of us, from Salim. I even practised the limp. Is he really dead?",
                        ),
                    ],
                ),
                look(
                    "Search Bashir's warehouse",
                    Clue::Sack,
                    Room(Qaresh, Warehouse, 1, (3, 5)),
                    "Pepper, blue cloth and lamp oil, all of it untouched by any storm. In the corner lie fourteen bundles of clothes, each with a name on it. They have been folded very neatly. Somebody could not bring himself to throw them away.",
                ),
            ],
        ),
        stage(
            "Bashir hired fourteen people in the Oasis of Salim to answer to the names of those he had left behind. Ask Ruqaya at the oasis what he said there, and look for proof at the Bones of the Giant, farther to the west.",
            &[
                Talk(
                    Ruqaya,
                    &[
                        You("Bashir's caravan came through here. How many were they?"),
                        Them(
                            "Seventeen, and they drank like forty. I asked him: is there anyone behind you? One always asks that here. It is the whole law.",
                        ),
                        You("What did he say?"),
                        Them(
                            "He looked at his feet, and he said no. I had twelve men and six camels standing ready. It is three days. We would have been in time. A week later, nine ghosts came out of the west. I have not slept well since.",
                        ),
                    ],
                ),
                find(
                    "Search the camp under the ribs",
                    Clue::Body,
                    At(BonesOfTheGiant, (1, -2)),
                    "Four graves, dug with cooking pots. Beside them sits a man with his back against a rib. He is still wearing his apron. Under his hands lies a book.",
                    CaravanDaybook,
                ),
            ],
        ),
        stage(
            "Ruqaya would have sent water, if Bashir had only told her. He kept quiet, for fear of losing his right to trade. Confront him in his warehouse.",
            &[Decide(
                Bashir,
                &[
                    You("Idris the cook kept the daybook. To the end."),
                    Them(
                        "I did the sum. Water for seventeen. I did it three times. If I had stayed, all thirty-one would lie there now. Tell me where the sum is wrong!",
                    ),
                    You("The sum was right. And then, in Salim, somebody asked you a question."),
                    Them(
                        "Yes. I have said 'yes' to her every night since then. It is such a short word.",
                    ),
                ],
                &[
                    reply(
                        "You will say it once more. In the hall, in front of everybody.",
                        "The goods will go to the city then. That is the law. They will not get a single copper, do you know that? But good. Let somebody else do the sums.",
                        To::Stage(4),
                    ),
                    reply(
                        "Sign everything over to those nine. Then go, and never lead anybody anywhere again.",
                        "All of it? The cloth alone is worth. Yes. All of it. Give me the pen. My hand is quite steady, look. That is what is wrong with me.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Bashir will confess. Tell Tahmina, the Mistress of the Measure, in the great hall of Qaresh.",
            &[Talk(
                Tahmina,
                &[
                    You("Here is the daybook, and there is the man. He does not deny it."),
                    Them(
                        "Abandoning people is no crime in the desert. Keeping quiet about it is the worst that we know. His goods belong to the city. He will draw water for the back lanes, by hand, one year for each of the five.",
                    ),
                    You("And the nine?"),
                    Them(
                        "The law gives them their names back, and nothing else. I have read it twice to find more. Let them sleep in my stables. I have not said that as Mistress of anything.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Bashir has signed everything over. Bring the news to Soraya at the gate.",
            &[Talk(
                Soraya,
                &[
                    You("The caravan is yours. Yours, and that of the other eight."),
                    Them("And he?"),
                    You("He went out through the gate an hour ago. With one skin."),
                    Them(
                        "He walked past us? I did not see him. No. I did see somebody. He put something next to the boy, and I thought that it was alms. It was a full skin. So he has none.",
                    ),
                ],
            )],
        ),
        stage_to(
            "Kamila still needs an answer for her book.",
            &[Talk(
                Kamila,
                &[
                    You("The nine are who they say they are. Let them in."),
                    Them(
                        "And the thirty-one from last week? What shall I write? It has to add up. It always has to add up.",
                    ),
                    You("Write that they have come back."),
                    Them(
                        "'Came back.' There is no column for that. I will draw one. Here is your money, and I have not asked you who just walked out of my gate.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Every dawn, Bashir carries water into the lanes behind the tannery. He counts aloud, and he always stops at fourteen. Soraya's people went west again that month, as somebody else's hands.",
            220,
            390,
        ),
        ending(
            "Soraya leads the caravan now. At every well, she is asked whether there is anyone behind her, and she walks back a little way to look before she answers. Nobody has ever found Bashir.",
            270,
            370,
        ),
    ],
    ..SIMPLE
};

pub const SHORT_BY_A_FINGER: Quest = Quest {
    title: "Short by a Finger",
    genre: Genre::Intrigue,
    giver: Farid,
    requires: &[QuestId::TheStarThatCameLate],
    level: 9,
    offer: &[
        Them(
            "You found out why the towers lean. Then listen. Every dawn, Zaynab reads the rod in the pool. As many fingers as she calls out, so much water is shared out that day. Her word is our coin.",
        ),
        You("And you doubt her word."),
        Them(
            "For eleven years she has been calling it one bad winter. My client Parvin measures her share at home, and it is short. By one part in thirty. Always. Somebody is stealing a finger of water from the whole city.",
        ),
    ],
    accept: "I will find your finger.",
    stages: &[
        stage(
            "Farid believes that the Reader of the Mark cheats the city out of a thirtieth of its water. Look at the rod in the pool, talk to Zaynab and her apprentice Omid, and to the farmer Parvin north-east of Qaresh.",
            &[
                look(
                    "Examine the rod",
                    Clue::Glint,
                    At(Qaresh, (-3, 15)),
                    "A bronze rod, set into the lowest step, with a line for every finger. The water stands at twenty-nine. Next to it, in the stone, are older lines, rubbed almost flat. You count them twice. There the water stands at thirty.",
                ),
                Talk(
                    Zaynab,
                    &[
                        You("Has this rod ever been changed?"),
                        Them(
                            "Never. It is as old as the steps. Bronze does not lie, and it does not gossip. You could learn from it.",
                        ),
                        You("Parvin says that her share is short."),
                        Them(
                            "Parvin lost forty palms, and she needs somebody to have done it. I do not mind. I am old, and my back is broad.",
                        ),
                    ],
                ),
                Talk(
                    Omid,
                    &[
                        You("Has the rod ever been changed?"),
                        Them(
                            "Once. In the week when Zaynab took over from old Jalil. It was being cleaned, she said. I was the boy who held the lamp. It was lighter when it came back.",
                        ),
                        You("Did you tell anybody?"),
                        Them(
                            "I am telling you. Every dawn she reads it out, and then she looks at me as if I had said something. I have never said anything.",
                        ),
                    ],
                ),
                Talk(
                    Parvin,
                    &[
                        You("How do you know that your share is short?"),
                        Them(
                            "I have a cistern with straight walls and a stick. I do not need an advocate for that, I need one for being believed. Three hundred skins are mine by right. I get two hundred and ninety.",
                        ),
                        You("And the palms?"),
                        Them(
                            "Ten skins a week is what forty palms drink. My grandmother planted them. I cut them down myself, so that no one else had to.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The rod was recut when Zaynab took over from Jalil eleven years ago. Ask Tahmina in the great hall what becomes of the missing water, and find Jalil in the Well-Keeper's House, south-west of Qaresh.",
            &[
                Talk(
                    Tahmina,
                    &[
                        You("One finger of water a day is not shared out. Where does it go?"),
                        Them(
                            "Nowhere. There is no such finger. I have walked through every cistern in the city. If somebody were stealing that much, they would have to keep a lake.",
                        ),
                        You("Why was Jalil dismissed?"),
                        Them(
                            "He drank, and he told everybody that the pool was dying. With a cup of wine in each hand. I was the one who sent him away. I was very sure of myself that year.",
                        ),
                    ],
                ),
                Talk(
                    Jalil,
                    &[
                        You("Zaynab has recut your rod."),
                        Them(
                            "Has she? Good girl. They threw me out, and she cried at the gate, and I told everybody that she had stolen my place. We thought that up together. It was the best thing we ever did.",
                        ),
                        You("Where does the water go?"),
                        Them(
                            "Where does it go! It stays where it is. Nobody takes it out. That is the whole trick. Read my book, it is under the bed. Then go and see the temple in the east, and count the steps of the well. I had to sit down when I did.",
                        ),
                    ],
                ),
                find(
                    "Look under Jalil's bed",
                    Clue::Papers,
                    Room(WellKeepersHouse, House, 0, (0, 3)),
                    "A book wrapped in oilcloth, between empty jugs. One line for every dawn. In the first years, the hand is firm.",
                    ReadersBook,
                ),
            ],
        ),
        stage(
            "Nobody steals the missing finger. It stays in the pool, and the pool has been falling for forty years. Jalil says that the answer is at the well in the Temple of the Buried Sun, far to the east.",
            &[
                find(
                    "Go down to the old well",
                    Clue::Papers,
                    At(TempleOfTheBuriedSun, (-2, -3)),
                    "Steps lead down to a floor of cracked mud. Each step bears a year. For a hundred years, a single step is enough for five of them. Then, all at once, there are forty steps without any date. At the bottom lies a tablet.",
                    LastReader,
                ),
                look(
                    "Look at the boats",
                    Clue::Bones,
                    At(TempleOfTheBuriedSun, (3, -4)),
                    "Half buried in the sand lie wash-tubs, two boats and a row of stone coffins, all of them sealed with pitch. They were never used for the dead. Somebody filled them with water, and it dried up anyway.",
                ),
            ],
        ),
        stage(
            "When the old city learned that its well was dying, everybody drew as fast as they could, and it was dry by harvest. Zaynab knows that. Talk to her at the pool.",
            &[Decide(
                Zaynab,
                &[
                    You("I have been to the other city. I have seen the coffins."),
                    Them(
                        "Then you know why I do not sleep. One part in thirty, every day. It gives us twenty years more. I worked it out with Jalil, on the back of a wine bill. Nobody has ever voted for it.",
                    ),
                    You("Forty palms, Zaynab."),
                    Them(
                        "And a tannery, and two bakers, and a man who hanged himself over ten skins. I have a list. You are the third person on earth who knows. What are you going to do with it?",
                    ),
                ],
                &[
                    reply(
                        "The hall has to hear it. It is their water, and their ruin.",
                        "That is what the other one thought, too. Give me until tomorrow. No. Come along, now, before I find a reason.",
                        To::Stage(4),
                    ),
                    reply(
                        "Keep your rod. I have found nothing.",
                        "Then you have a list now as well. It starts with Parvin. I am sorry. It gets a little lighter when one is not alone with it. Only a little.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Zaynab will speak in front of the hall. Go to Tahmina.",
            &[Talk(
                Tahmina,
                &[
                    You(
                        "The missing finger is in the pool. Read the tablet before you call anybody.",
                    ),
                    Them(
                        "Eleven years. Under my nose. I would have had Jalil's head for this, if I had listened to him. Close the doors. All of them. And double the guard on the steps.",
                    ),
                    You("Will you keep it secret?"),
                    Them(
                        "No. I will tell them tonight, with the bread, and I will cut my own share first. By half. Then we shall see whether we are better than the people with the boats.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Zaynab's secret is yours now. Tell Farid that there is nothing to find.",
            &[Talk(
                Farid,
                &[
                    You("The rod is true. Parvin's cistern must be leaking."),
                    Them(
                        "Hm. I have listened to liars for twenty years. You do it like somebody who is not used to it. Your ears move.",
                    ),
                    You("Let it rest, Farid."),
                    Them(
                        "I am going to lose this case, then. My first one. I hope that it was worth it. Somebody has to tell Parvin, and I think that it should not be me.",
                    ),
                ],
            )],
        ),
        stage_to(
            "Somebody has to tell Parvin of Datepalm Farm that her case is lost.",
            &[Talk(
                Parvin,
                &[
                    You("There will be no trial. I have found nothing."),
                    Them(
                        "Nothing. I have a stick and a straight wall, and you have found nothing.",
                    ),
                    Them("Look at me. Is there a reason?"),
                    You("Yes."),
                    Them("Is it a good one?"),
                    You("Yes."),
                    Them(
                        "Then I hate it even more. Go on, take some dates with you. They are from the last row. I planted it in the year when I still did not measure.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "On the first night, they fought on the steps, and three people died. On the second, somebody began to call out the shares. Zaynab still reads the rod, a true one now, and four hundred people read along.",
            310,
            430,
        ),
        ending(
            "Parvin sold half of the farm. Every dawn, Zaynab calls out a number that is wrong by a finger, and nobody will ever thank her. In autumn, somebody planted forty palm shoots on Datepalm Farm. By night, and very badly.",
            280,
            440,
        ),
    ],
    ..SIMPLE
};

pub const NINE_TOMBS_TEN_NAMES: Quest = Quest {
    title: "Nine Tombs, Ten Names",
    genre: Genre::Mystery,
    giver: Shirin,
    requires: &[QuestId::NothingGoesIntoTheGround],
    level: 10,
    offer: &[
        Them(
            "You opened a grave and closed it again properly. That is rare. So I will show you something. Nine founders found the water and built this city. Nine tombs. Every child can count to nine.",
        ),
        You("And?"),
        Them(
            "I have been cleaning this wall for two years. There are ten names on it. The tenth is under plaster, and the plaster is almost as old as the wall. Somebody changed their mind very early.",
        ),
    ],
    accept: "I will find out who the tenth was.",
    stages: &[
        stage(
            "Under the plaster in the eastern temple of Qaresh is a tenth name, next to those of the nine founders. Look at the wall. Ask Behnam, the head of the First House, in the great hall. And Nadira by the pool knows the old songs.",
            &[
                look(
                    "Examine the wall",
                    Clue::Glint,
                    Room(Qaresh, Temple, 0, (-3, 9)),
                    "Nine names, deep and even, all by the same hand. The tenth has been hacked away with a chisel: S, then nothing, then RA. Before every other name is a little crown. Before this one is a bucket.",
                ),
                Talk(
                    Behnam,
                    &[
                        You("Who was the tenth founder?"),
                        Them(
                            "There was none. There was a thief. She crept into the camp of the Nine and fouled the water, and they drove her away. My father showed me the place on the wall when I was ten. One does not talk about it.",
                        ),
                        You("If there was none, why is she on the wall?"),
                        Them(
                            "As a warning. Then they thought better of it. Does that girl in the temple have nothing else to clean?",
                        ),
                    ],
                ),
                Talk(
                    Nadira,
                    &[
                        You("Do you know a song about the Nine?"),
                        Them(
                            "For skipping rope. 'Nine came crawling, tongues all black. Samra took them on her back. Nine drank deep and shut the door. Who is knocking? Count once more.'",
                        ),
                        You("And what do you count then?"),
                        Them("Ten, of course. You are out if you say nine."),
                    ],
                ),
            ],
        ),
        stage(
            "The song calls the tenth Samra, and says that she saved the Nine. Behnam calls her a thief. Ask the dead. The Tombs of the Nine lie in the far east of the Sunscar.",
            &[
                find(
                    "Search the ninth tomb",
                    Clue::Bones,
                    At(TombsOfTheNine, (5, -5)),
                    "The ninth is the smallest. Robbers took the gold long ago and left what they could not sell. Under the skull is a lump of clay with writing on it, pressed by somebody who was in a hurry.",
                    NinthTablet,
                ),
                look(
                    "Look at the stone outside the ring",
                    Clue::Glint,
                    At(TombsOfTheNine, (-8, 2)),
                    "A rough stone, far enough away not to belong. There is a bucket scratched into it. Nobody lies beneath it. In front of it is a bowl with water in it. It is fresh. Somebody walks all the way out here to fill it.",
                ),
            ],
        ),
        stage(
            "Samra sold the Nine her water for one bucket in ten, for all time. They shut her out. She hid the stone with the contract 'where the rock sings'. But somebody has been listening to your questions.",
            &[
                Fight(
                    "Defeat the men at the cave",
                    At(SingingCaves, (0, -3)),
                    &[Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Search the deepest chamber",
                    Clue::Box,
                    Cave(SingingCaves, 5),
                    "Here, the wind comes up through the rock, and the whole cave hums one long note. Behind a loose slab stands a wooden bucket, dry as bone. In it lies a flat stone with nine seals.",
                    SamraStone,
                ),
            ],
        ),
        stage(
            "The contract is real. A tenth of the water of Qaresh belongs to Samra's children. Somebody puts fresh water on her stone. At Caravan's End, in the far west, lives a goatherd called Tala who has a bucket over her door.",
            &[Decide(
                Tala,
                &[
                    You("Was it you who filled the bowl at the tombs?"),
                    Them(
                        "My cousin, this year. We take turns. It is eleven days on foot. My grandmother said that we owe it to somebody called Samra. She did not know why, either.",
                    ),
                    You(
                        "It is the other way round. Qaresh owes you. One bucket in ten. Here it is, in stone.",
                    ),
                    Them(
                        "One in ten. We pay for water there. I sold my mother's goats for water there. How many of us are left, forty? They would have to give us more than we can drink. They would rather kill us.",
                    ),
                ],
                &[
                    reply(
                        "Then let them say so aloud. Come with me, and read it out in the hall.",
                        "I cannot read. But I can hold it up. I will go and wash. No, I will not. They can look at me as I am.",
                        To::Stage(4),
                    ),
                    reply(
                        "Keep the stone hidden. But I will see to it that her name goes back on the wall.",
                        "Her name. Yes. I can sleep with that. The stone goes back under the goats' trough. If they ever forget her again, my daughter can dig it up.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Tala wants to claim Samra's tenth in the great hall of Qaresh. Stand by her in front of Tahmina.",
            &[Talk(
                Tahmina,
                &[
                    You("Nine seals and a thumb. Compare them with the ones on your doors."),
                    Them(
                        "I do not have to. I have been sealing with one of them for twelve years. Behnam, sit down. Sit down, or I will ask you in front of everybody who paid the men at the cave.",
                    ),
                    You("What does the law say?"),
                    Them(
                        "That a water debt doubles every year, and that nobody can forgive it. Three hundred years. We do not owe them a tenth. By our own law, we owe them the city.",
                    ),
                    Them(
                        "What does one say to somebody like that? Madam. Would you like to sit down? Would you like something to drink?",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Samra's name belongs back on the wall. Tell Shirin in the eastern temple.",
            &[Talk(
                Shirin,
                &[
                    You("Her name was Samra. She showed them the water. Cut it deep."),
                    Them("And what is the source? I have to write down a source."),
                    You("A skipping song."),
                    Them(
                        "You have found more than that. You have stone dust on both hands. No, do not tell me. Behnam would ask me, and I blush. A skipping song, then. It has lasted longer than the plaster.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Tala took one bucket in ten and not a drop more, and the law on water debts was struck out that same night. Some people spit when the goatherds come in through the gate. They come anyway, every week, with a bucket.",
            320,
            450,
        ),
        ending(
            "There are ten names on the wall now. Behnam had a curtain hung in front of it. The children pull it aside to skip rope there. At Caravan's End, they still pay for every skin.",
            280,
            440,
        ),
    ],
    ..SIMPLE
};
