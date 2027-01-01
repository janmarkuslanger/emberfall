//! Ten quests that begin in Ironmoor or close to it.

use crate::quest::tales::prelude::*;

pub const BEAR_SOUP: Quest = Quest {
    title: "Bear Soup",
    genre: Genre::Hunt,
    giver: Mechthild,
    level: 5,
    offer: &[
        Them(
            "Do you know how many strikers one turnip feeds? Eleven. I have got it down to eleven. They thank me for it, and that is the worst part.",
        ),
        You("What do you need?"),
        Them(
            "Meat. Far to the south-west, past Windhollow, lies Grizzly Hollow. The bears there are fat this year, in spite of everything. I do not ask on what.",
        ),
    ],
    accept: "I will see what is on the menu.",
    stages: &[
        stage(
            "Mechthild cooks for the strikers of Ironmoor and has run out of everything. There are bears in Grizzly Hollow, far to the south-west beyond Windhollow.",
            &[
                Fight(
                    "Hunt the fat bears of Grizzly Hollow",
                    At(GrizzlyHollow, (0, 1)),
                    &[Bear, Bear],
                ),
                look(
                    "Look at what the bears left",
                    Clue::Sack,
                    At(GrizzlyHollow, (2, -2)),
                    "Two carter's whips and a torn sack of barley with a ladle chalked on it. The carters were on their way to Mechthild. You take the whips along for their families.",
                ),
            ],
        ),
        stage(
            "There is meat for a hundred bowls. Tell Mechthild, and tell her about the carters.",
            &[Talk(
                Mechthild,
                &[
                    You("Two bears. A cart is bringing them in. And these whips were lying there."),
                    Them(
                        "Lutger's. And the boy's. They were carrying barley for me. I had told everybody that they had run off with it.",
                    ),
                    You("They were almost there."),
                    Them(
                        "Their wives get the first two bowls. Then the left side of the room, then the right. Yes, the guild men too. A hungry man with a club is worse than a fed one.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "The soup lasted six days. On the seventh, both sides of the room washed the bowls.",
        100,
        165,
    )],
    ..SIMPLE
};

pub const THE_DARK_HE_KNOWS: Quest = Quest {
    title: "The Dark He Knows",
    genre: Genre::Rescue,
    giver: Jockel,
    level: 5,
    offer: &[
        Them(
            "Have you seen a pony? Small, black, blind as a stone? Nineteen years below ground. Then Number Four went on strike, and we brought them all up here to the grass.",
        ),
        You("And he did not like the grass?"),
        Them(
            "He screamed. Wind, birds, everything. He broke the fence and ran for the only dark he could smell. The Deep Seam, east of here. It has been closed for two years, and there are wolves in it.",
        ),
    ],
    accept: "What is he called?",
    stages: &[
        stage(
            "Penny, a blind pit pony, has fled from the daylight into the Deep Seam, the old mine east of Ironmoor.",
            &[
                look(
                    "Look for hoofprints",
                    Clue::Tracks,
                    Cave(DeepSeam, 0),
                    "Small, round hooves, and not one wrong step. He went around every pit and ducked under every beam. Wolves walked behind him. They fell into things.",
                ),
                Fight("Drive off the wolves", Cave(DeepSeam, 1), &[Wolf, Wolf]),
                look(
                    "Find Penny",
                    Clue::Tracks,
                    Cave(DeepSeam, 2),
                    "He stands in an old stable cut into the rock, in the third stall, in front of an empty manger. He is waiting for the shift to begin. When you take the halter, he leads you out.",
                ),
            ],
        ),
        stage(
            "Penny led you out of the mine, and not the other way round. Talk to Jockel about what is to become of him.",
            &[Decide(
                Jockel,
                &[
                    You(
                        "He is at the gate with a sack over his head. He was standing in his old stall.",
                    ),
                    Them(
                        "Third from the left. He always knew. When my lamp went out, I held on to his tail, and he took me home. Eleven times. And I thought I was doing him a kindness.",
                    ),
                    Them(
                        "The old herder in the west would take him. Or I ask the guild for the stable at the pit head. It is dark there, and it stinks of oil. What would you do?",
                    ),
                ],
                &[
                    reply(
                        "Let him have his dark. He has earned it.",
                        "Then I will hang blankets over the windows. And I will sit with him when the hammers start again. He likes to hear them.",
                        To::End(0),
                    ),
                    reply(
                        "Take him to the herder. Slowly, and by night.",
                        "By night. Yes. First the smell, then the wind, and the sun last of all. I will hold on to his tail, if it helps.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Penny stands in the dark stable and turns his head when the shift bell rings. Visitors find it sad. Jockel does not.",
            100,
            170,
        ),
        ending(
            "It took him until the new moon to lie down in the grass. He died there in the autumn, with the sun on him. Nobody knows whether he minded.",
            100,
            170,
        ),
    ],
    ..SIMPLE
};

pub const WHAT_THE_SEA_SAYS: Quest = Quest {
    title: "What the Sea Says",
    genre: Genre::Delivery,
    giver: Egidius,
    level: 5,
    offer: &[
        Them(
            "Sit where I can see you. I have stone in my lungs. The healer gives me until the first snow, and she is an optimist.",
        ),
        You("Can I do anything?"),
        Them(
            "Fifty years I have heard rock. Rock only ever says one thing. They say that in Saltmere, in the west, there are shells in which one can hear the sea. I would like to know what it talks about.",
        ),
    ],
    accept: "I will bring you one.",
    stages: &[
        stage(
            "Old Egidius is dying of stone lung and would like to hear the sea. Find a large shell on the waterfront of Saltmere, far to the west beyond Kestrel Ford.",
            &[find(
                "Look for a shell in Saltmere",
                Clue::Glint,
                At(Saltmere, (24, -6)),
                "Between nets and fish scales lies a whelk as large as two fists. You hold it to your ear. It sounds like a shaft when the pumps are running. Just like that, and like nothing else.",
                WhelkShell,
            )],
        ),
        stage(
            "The shell sounds exactly like a mine. Bring it to Egidius in Ironmoor.",
            &[Decide(
                Egidius,
                &[
                    You("Here it is. From the waterfront of Saltmere."),
                    Them("It is pink. Nobody told me that it would be pink."),
                    Them(
                        "My ears are no good anymore. Too much powder. I can feel that it hums, but I do not hear what. You have heard it. What does it say?",
                    ),
                ],
                &[
                    reply(
                        "It sounds like Number Four when the pumps are running.",
                        "Like the... Ha! Ha. Fifty years. So I was at the seaside all along. Oh, do not make me laugh, it costs me a week.",
                        To::End(0),
                    ),
                    reply(
                        "It says that there is a lot of room, and that nobody is in a hurry.",
                        "A lot of room. Yes. I thought it might be something like that. Put it on the pillow. On the left. I sleep on the left.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Egidius told the joke to everybody who came to sit with him. He died in the middle of it. They say that it was the best he ever told it.",
            90,
            170,
        ),
        ending(
            "They buried Egidius with the shell at his left ear. On the stone, he had them write: 'Gone where there is room.'",
            90,
            170,
        ),
    ],
    ..SIMPLE
};

pub const THE_NEAT_DEAD: Quest = Quest {
    title: "The Neat Dead",
    genre: Genre::Bounty,
    giver: Dankmar,
    hails: true,
    level: 5,
    offer: &[
        Them("Stop right there! Do not step on him. That is the fourth one this month."),
        You("Who is he?"),
        Them(
            "A robber. They are all robbers. Somebody kills them at night and puts them down in front of my gate. Washed, with their hands folded, and a coin on each eye.",
        ),
        You("It sounds as if somebody were doing your work."),
        Them(
            "That is exactly what the whole city is saying. There is a price on the head of a deserter who creeps around out there, Radomir. I think it is him. Bring him to me, and my men may laugh again.",
        ),
    ],
    accept: "I will look into it.",
    scene: &[(Clue::Body, At(Ironmoor, (4, -41)))],
    stages: &[
        stage(
            "Somebody lays dead robbers before the gate of Ironmoor, washed and with folded hands. Look at the latest one, and ask the carter Ewert, who was attacked on the road.",
            &[
                look(
                    "Look at the dead robber",
                    Clue::Body,
                    At(Ironmoor, (4, -41)),
                    "One thrust with a spear, from the front, the way the watch teaches it. In his pocket is a pebble from the north, and ash from a large camp. The coins on his eyes are the pay of a watchman. Exactly one day's worth.",
                ),
                Talk(
                    Ewert,
                    &[
                        You("You were attacked and are still alive."),
                        Them(
                            "Three of them had me off the cart already. Then a fourth comes out of the grass. Watch coat, but the badge was cut off. It took him less time than it takes me to tell it.",
                        ),
                        You("What did he say?"),
                        Them(
                            "'Go home, Ewert, your axle is cracked.' He knew my name. And he was right about the axle. I did not tell Dankmar that. There is a rope on offer for that man.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The robbers come from the Deserters' Camp in the north. Find out what they want in Ironmoor.",
            &[find(
                "Search the Deserters' Camp",
                Clue::Papers,
                At(DesertersCamp, (2, -2)),
                "Under a flat stone by the fire lies a plan of the city gate. Somebody has crossed out the name of the man who drew it, several times, and through the paper.",
                PayDayPlan,
            )],
        ),
        stage(
            "Radomir drew the plan for a raid on the wage cart, and then changed sides. He is hiding in a barn inside the walls. The one by the paddock in the north-west is close to nothing and nobody.",
            &[Decide(
                Radomir,
                &[
                    You("You have hay on your coat, Radomir."),
                    Them(
                        "And you have found the plan. Good. Then somebody else knows that they come on Friday, and I may sleep for once.",
                    ),
                    You("Why did you desert?"),
                    Them(
                        "In the first week of the strike, we were lined up in front of the hall. Dankmar said 'aim'. My sister was standing in the second row. I put the spear down and walked. He never said 'loose'. I learned that later.",
                    ),
                    Them(
                        "So I went to those fellows up north, because I was angry. I drew them the gate. And then I thought of Ewert and his stupid axle. Somebody has to stand here.",
                    ),
                ],
                &[
                    reply(
                        "Then stand there by daylight. Come with me to Dankmar.",
                        "With the rope already hanging? Well. I am tired of soup through a knothole. But you go first, and you keep your hands where he can see them.",
                        To::Stage(3),
                    ),
                    reply(
                        "Give me your coat. Tonight, Radomir died.",
                        "Died. That is the best offer I have had all year. Take it. Tell my sister that I liked the soup. Not what was in it. Just the soup.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "Radomir is ready to give himself up. Speak for him with Sergeant Dankmar.",
            &[Talk(
                Dankmar,
                &[
                    You(
                        "Here is your deserter. And here is a plan for Friday. Without him, you would have had six dead men at this gate. Your own.",
                    ),
                    Them("He put down his spear in front of the whole company."),
                    You("And you never said 'loose'."),
                    Them(
                        "No. I stood there with the word in my mouth. I have been hunting him ever since, because he had understood me before I did. Damn it. Take the rope down, somebody!",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Show Sergeant Dankmar the coat and the plan for Friday.",
            &[Talk(
                Dankmar,
                &[
                    You(
                        "That is his coat. You will not find the rest of him. He left you this plan.",
                    ),
                    Them("Friday. The hay cart. I see. And the coat has no hole in it."),
                    You("No."),
                    Them(
                        "Strange how men die. Here is the bounty. If a fifth one should be lying here tomorrow, I will assume that it was the weather.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The court took Radomir's badge and gave him a year of night watches. He asked whether that was meant to be the punishment.",
            140,
            240,
        ),
        ending(
            "On the board of shame in the barracks, Radomir's name is struck out as dead. Every Friday there is a bowl of soup on the sill below it, and every Saturday it is empty.",
            160,
            220,
        ),
    ],
    ..SIMPLE
};

pub const BELLS_IN_THE_SLAG: Quest = Quest {
    title: "Bells in the Slag",
    genre: Genre::Exploration,
    giver: Wendelin,
    level: 5,
    offer: &[
        Them(
            "Thirty years I have been tipping slag on the green hill outside the east wall. Not one person has ever told me that it was a hill with a name.",
        ),
        You("What happened?"),
        Them(
            "The heap slid last week. There were stones underneath, in a ring. And this lay on them. I have not slept since. It is not haunted, or anything. I would prefer that.",
        ),
    ],
    accept: "Show me what you found.",
    stages: &[
        stage(
            "The slag tipper Wendelin has found something under the heap.",
            &[Receive(
                Wendelin,
                &[
                    Them(
                        "A bridle. Silver bells, nineteen of them, I have counted. The smiths would give me a year's pay for it. My wife has already picked out a stove.",
                    ),
                    You("And you are giving it to me?"),
                    Them(
                        "Ask the riders in Windhollow who it belonged to. Ask for the old one, Oyun. And tell her... no. I do not know what one says. Just give it to her.",
                    ),
                ],
                BellBridle,
            )],
        ),
        stage(
            "Bring the bridle to Oyun, the elder of Windhollow, south-west of Ironmoor.",
            &[Decide(
                Oyun,
                &[
                    You("This was lying under the slag. The man who found it cannot sleep."),
                    Them(
                        "Nineteen bells. One for every summer. This is the bridle of Checheg, the khan's youngest. She fell, and they laid her on the hill where she could see the horses. Then came your wall, and then your heap.",
                    ),
                    You("What should happen to it?"),
                    Them(
                        "Her father lies in the mound in the north-east. One could bring her to him, as far as it is still possible. But the dead there do not let anybody in.",
                    ),
                    Them(
                        "And Naran has just turned nineteen and rides with a rope, because we sold our silver for grain. I am too old to decide this. I would only cry. You say it.",
                    ),
                ],
                &[
                    reply(
                        "It belongs to her father. I will carry it to the mound.",
                        "Then go by day, and say her name at the edge. Checheg. They may not listen. But they should hear it once from a stranger.",
                        To::Stage(2),
                    ),
                    reply(
                        "Bells want to be ridden. Naran should have it.",
                        "Hm. She would have said that too, the little one. Give it to Naran yourself. From me, she would only be afraid to take it.",
                        To::Stage(3),
                    ),
                ],
            )],
        ),
        stage_to(
            "Bring Checheg's bridle to her father in Khan's Mound, north-east of Ironmoor.",
            &[
                Fight(
                    "Stand your ground against the khan's guard",
                    At(KhansMound, (0, 1)),
                    &[Wight, Wight],
                ),
                look(
                    "Lay down the bridle",
                    Clue::Glint,
                    At(KhansMound, (-3, 1)),
                    "You lay the bridle on the oldest stone and say the name. For the first time the bells ring without you standing still. All nineteen, one after the other. Then the grass grows quiet, as if a horse had stopped.",
                ),
            ],
            To::End(0),
        ),
        stage_to(
            "Naran should have the bridle. She is with the horses on the southern side of Windhollow.",
            &[Hand(
                Naran,
                &[
                    You("This belonged to Checheg. Oyun thinks that it should be ridden again."),
                    Them(
                        "That is silver. That is... she was nineteen. Do you know what it means among us, to ride with someone's bells? She rides along. I can never again let myself fall.",
                    ),
                    You("You do not have to take it."),
                    Them("I already have."),
                ],
                BellBridle,
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Wendelin sleeps again. He now tips his slag on the other side of the road. When the guild asked why, he told them her name. They wrote it down as the name of a hill.",
            130,
            250,
        ),
        ending(
            "On still evenings one hears bells before the east wall of Ironmoor. Wendelin puts his cart down then and takes his cap off. He has never told his wife what the stove rode away on.",
            130,
            230,
        ),
    ],
    ..SIMPLE
};

pub const THE_STRIKE_CHEST: Quest = Quest {
    title: "The Strike Chest",
    genre: Genre::Treasure,
    giver: Rask,
    requires: &[QuestId::BearSoup],
    level: 6,
    offer: &[
        Them(
            "You brought us the bears for the soup, so you are one of us, or close enough. I need somebody who does not belong to any bench. The strike chest is empty.",
        ),
        You("How much?"),
        Them(
            "Three hundred silver, from four hundred families. It was in the cellar of the tavern. The landmaster's people were drinking right above it that evening. If this gets out, they will burn down the hall.",
        ),
    ],
    accept: "I will look for it before anything burns.",
    stages: &[
        stage(
            "The strikers' money has vanished from the tavern in Ironmoor. Look at the chest, and ask the innkeeper Mechthild.",
            &[
                look(
                    "Examine the strike chest",
                    Clue::Box,
                    Room(Ironmoor, Tavern, 0, (6, 2)),
                    "The lock is whole, and it was opened with a key. Somebody wiped the bottom with a wet cloth, out of habit. In one corner the cloth has missed a few husks of barley.",
                ),
                Talk(
                    Mechthild,
                    &[
                        You("Who has the key to the chest?"),
                        Them(
                            "Rask. Only Rask. But there were two riders here that evening, in big coats. They stood by the cellar stairs for a long time. I would look among the riders.",
                        ),
                        You("Rask says it was the landmaster's men."),
                        Them(
                            "Does he? Well. It was dark. And loud. Perhaps they were large men in general.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "There was barley in the chest. The nearest barley grows on Longgrass Farm, south-east of Ironmoor.",
            &[
                Talk(
                    Swantje,
                    &[
                        You("Has anybody bought barley from you? A lot of it?"),
                        Them(
                            "Sixty sacks. I am not supposed to say who. I had to swear it on my hens.",
                        ),
                        You("How was it paid?"),
                        Them(
                            "In copper and small silver. It took half the night to count. Some of the coins were still black. That was no merchant's money. I felt bad and put in two sacks extra.",
                        ),
                    ],
                ),
                look(
                    "Look around the barn",
                    Clue::Sack,
                    Room(LonggrassFarm, Barn, 0, (-1, 1)),
                    "Forty sacks are still waiting to be fetched. On every one, somebody has chalked a ladle. You have seen that ladle before, on a torn sack in Grizzly Hollow.",
                ),
            ],
        ),
        stage(
            "The ladle is Mechthild's sign. Talk to her. People also say that the smithy on the eastern side of the market is waiting for the strike money. Find out what for.",
            &[
                Talk(
                    Mechthild,
                    &[
                        You("Sixty sacks of barley, Mechthild."),
                        Them(
                            "Swantje and her hens. Yes. I had a second key made while he was asleep on my table. I have known that boy since he was this tall.",
                        ),
                        You("It was not your money."),
                        Them(
                            "No. It was bread money, and he had made something else of it. Ask in the smithy, across the market, what he ordered there. Then come back and call me a thief. I can live with it, and so can four hundred families.",
                        ),
                    ],
                ),
                find(
                    "Search the smithy on the eastern side of the market",
                    Clue::Papers,
                    Room(Ironmoor, Smithy, 3, (1, 2)),
                    "A stack of ash poles leans against the wall, all of them as long as a man is tall. No farmer has ever needed fence rails like these.",
                    PikeOrder,
                ),
            ],
        ),
        stage(
            "Rask wanted to buy forty pikes with the strike money, and Mechthild bought barley instead. Decide what Rask gets to hear.",
            &[Decide(
                Rask,
                &[
                    You("I have found your fence rails, Rask."),
                    Them(
                        "Have you? Then you also know that they have sixty men with helmets. Nine weeks! They are waiting for us to starve politely. What was I supposed to buy? Flowers?",
                    ),
                    You("Did the four hundred families know?"),
                    Them("I was going to tell them. Afterwards. So. Where is the money?"),
                ],
                &[
                    reply(
                        "In sixty sacks of barley. Mechthild took it. Put it to a vote.",
                        "Mechthild. She used to cut my bread for me. All right, a vote. Hands up, pikes or barley. I will even read out my own order. But do not ask me to eat with her again.",
                        To::End(0),
                    ),
                    reply(
                        "Gone. But if you let the pikes go, there will be bread.",
                        "You know it, and you are not telling me. So it is somebody I would forgive. That is worse. Fine. No pikes. Tell this somebody that I would have liked to be asked.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Three hundred and twelve hands for barley, forty for pikes. Rask stepped down the same evening. Somebody smashed Mechthild's windows, and somebody else repaired them.",
            150,
            250,
        ),
        ending(
            "The strike held out on barley soup until the guild gave way by half a token. Rask eats in the tavern every day and pays every time, and he looks at Mechthild until she looks away.",
            140,
            260,
        ),
    ],
    ..SIMPLE
};

pub const THE_UNSIGNED_SWORD: Quest = Quest {
    title: "The Unsigned Sword",
    genre: Genre::Mystery,
    giver: Kunhild,
    level: 6,
    offer: &[
        Them("You know swords. Look at the one on the last hook. It hung there when I unlocked the door on Monday. It is better than anything I have made in ten years."),
        You("Who forged it?"),
        Them("Nobody. I have asked every smith in Ironmoor. For a piece like that, the guild makes you a master on the spot, and they all swear that they have never seen it. Nobody lies to avoid an honour. So it is not one."),
    ],
    accept: "I will find out who is so modest.",
    stages: &[
        stage(
            "A masterpiece without a mark hangs in Kunhild's smithy in Ironmoor, and nobody admits to it. Look at the sword, then ask the chain maker Ruland and the apprentice Gesa.",
            &[
                look(
                    "Examine the unsigned sword",
                    Clue::Glint,
                    Room(Ironmoor, Smithy, 0, (3, 6)),
                    "A broad blade for two hands. The steel was folded, and under the polish run pale rings, each hooked into the next. Like links. The leather on the grip is sewn with the stitch used for miners' boots, and something hard is underneath.",
                ),
                Talk(
                    Ruland,
                    &[
                        You("What do you think of the sword next door?"),
                        Them("No mark, no master, no business on a wall. That is the law. It ought to be melted down. Today. I have offered her money for the iron, twice its weight."),
                        You("You have not even looked at it?"),
                        Them("What for? I make chains."),
                    ],
                ),
                Talk(
                    Gesa,
                    &[
                        You("You sweep that smithy every night. Who hung up the sword?"),
                        Them("I have never seen it before. Terrible work. Look how the links show through the left side, there, just below the guard."),
                        You("You have never seen it, but you know where the links are."),
                        Them("I have to sweep now."),
                    ],
                ),
            ],
        ),
        stage(
            "The sword was forged from links of a chain. In spring the cage of shaft Number Four fell, and what was left of it lies in the warehouse farthest to the east.",
            &[find(
                "Examine the fallen cage",
                Clue::Papers,
                Room(Ironmoor, Warehouse, 2, (0, 2)),
                "Bent bars, and three pairs of boots that nobody has collected. The chain is coiled up neatly beside them. On every link, on the inside where no one looks, a stamp: SECOND IRON. NOT FOR MEN. A bill is tied to it.",
                ChainBill,
            )],
        ),
        stage(
            "Ruland sold bad iron as good, and the link that broke has disappeared. Gesa knows more than she says.",
            &[Talk(
                Gesa,
                &[
                    You("Three pairs of boots, Gesa. Whose are they?"),
                    Them("The middle ones are my brother's. I did the soles. I took the links on the night after the fall, before Ruland could. He came for them an hour later. I was lying under the cage and held my breath."),
                    You("Why did you make a sword of them?"),
                    Them("Who listens to an apprentice with a piece of iron? He would have thrown it into the fire, and that would have been that. But nobody melts down a good sword. I had to make it so good that they would keep it."),
                    Them("His stamp is still whole. It is under the leather. I left it in the tang."),
                ],
            )],
        ),
        stage(
            "The chain maker's own stamp is hidden under the grip of the sword. Kunhild sits on the court of the guild. Tell her.",
            &[Decide(
                Kunhild,
                &[
                    You("Your sword is a witness. It was the chain of Number Four."),
                    Them("Ruland. We learned at the same anvil. The guild owed him for three seasons, did you know that? You cannot buy first iron with a promise."),
                    You("He stamped the truth on the iron and wrote the lie on the bill."),
                    Them("So that somebody would notice. Nobody did. If I take the leather off in court, he will never touch a fire again. And he makes every chain in this city. Without him nobody goes down, and nobody gets paid."),
                ],
                &[
                    reply(
                        "Take the leather off. In court, in front of everybody.",
                        "Yes. Yes, of course. Then you should have it afterwards. It has said what it had to say, and I could not stand to look at it every morning.",
                        To::End(0),
                    ),
                    reply(
                        "Let him forge every chain anew. First iron, at his own cost.",
                        "He will work until he drops, and I shall test every link myself. It is the better bargain for those who ride down tomorrow. But you will be the one to tell Gesa.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Ruland was struck from the guild, and the shafts stood still for seven weeks. Gesa was made a master at seventeen. She asked to have the three names engraved instead of her own.",
            60,
            260,
        )
        .with(WeaponId::Greatsword),
        ending(
            "No chain has broken in Ironmoor since. Ruland sleeps four hours a night. Gesa has left for another city, and the sword still hangs there, unsigned. Nobody dares to buy it.",
            160,
            230,
        ),
    ],
    ..SIMPLE
};

pub const TWO_YEARS_OF_KNOCKING: Quest = Quest {
    title: "Two Years of Knocking",
    genre: Genre::Mystery,
    giver: Ortrun,
    level: 6,
    offer: &[
        Them(
            "It comes at night, and only when the wind is asleep. Three, two, three. In the mine that means: men alive.",
        ),
        You("Where does it come from?"),
        Them(
            "From Number Two. The way in is the Deep Seam, out east, but it runs under this street. They closed it two years ago on my Jorun and ten others. The guild calls them missing. Missing men have no widows, and nobody digs.",
        ),
        You("Nobody lives for two years behind a rockfall."),
        Them(
            "I know that. I am a widow, not a fool. But somebody is knocking. And if it is not Jorun, then I want to know who dares.",
        ),
    ],
    accept: "I will find out who is knocking.",
    stages: &[
        stage(
            "Two years ago, eleven men stayed behind in the Deep Seam. Now somebody there is knocking the signal for 'men alive'. Ask the shift master Volkhard, and Old Wick in the lamp store.",
            &[
                Talk(
                    Volkhard,
                    &[
                        You("What happened in Number Two?"),
                        Them(
                            "Firedamp, in the middle of the night shift. Nobody got out. The storm door was open, and whoever could run, ran. They could not. It was over in a minute.",
                        ),
                        You("And the knocking?"),
                        Them(
                            "Rock settles. Water drips. Tell Ortrun that she should sleep. I told her so myself. I tell her every week.",
                        ),
                    ],
                ),
                Talk(
                    OldWick,
                    &[
                        You("You gave out the lamps that night."),
                        Them(
                            "Eleven. I was still there when the bell rang. Three strokes. That is the order to shut the storm door, so it cannot have been open, can it? Somebody must have stood there and turned the wheel.",
                        ),
                        You("Volkhard says that it was open."),
                        Them(
                            "Volkhard was up here with the bell rope. My tally lies on the counter. I do not say anything out loud. But I cannot help it if somebody reads.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Volkhard says that the storm door was open. Old Wick heard the order to shut it. Read the lamp tally on the counter of the lamp store.",
            &[find(
                "Read the lamp tally",
                Clue::Papers,
                Room(Ironmoor, Warehouse, 1, (4, 2)),
                "A thick book, as black as the lamps. It falls open by itself at one particular night.",
                LampTally,
            )],
        ),
        stage(
            "Lamp number seven came back, and so did the man who carried it: Veit. Go down into the Deep Seam, east of Ironmoor, and look for the storm door.",
            &[
                look(
                    "Examine the storm door",
                    Clue::Tracks,
                    Cave(DeepSeam, 3),
                    "An iron door, shut and bolted from this side. A hammer hangs on a nail beside it, its handle polished by a hand. The iron is dented in one place, hundreds of times. At the foot lie fresh straw, sheep's wool and the rind of a cheese. Somebody knocks from out here. You draw the bolt.",
                ),
                Fight(
                    "Hold out against what rises behind the door",
                    Cave(DeepSeam, 4),
                    &[Wight, Wight],
                ),
                find(
                    "Look for the night shift",
                    Clue::Bones,
                    Cave(DeepSeam, 5),
                    "They are sitting side by side with their backs to the wall, ten of them, their caps on their knees. None of them is lying at the door. On a nail, at the height of the eyes, hangs a slate.",
                    ShiftSlate,
                ),
            ],
        ),
        stage(
            "Veit shut the door on ten men and has been knocking from the outside ever since. Sheep's wool and cheese point to Herder's Hut, west of Ironmoor.",
            &[
                Talk(
                    Togan,
                    &[
                        You("I am looking for a man named Veit."),
                        Them(
                            "No Veit here. Only a guest who came over the hill two years ago and would not let go of a lamp wheel that was not in his hands. Every new moon he goes off with a cheese and comes back with torn knuckles.",
                        ),
                        You("You never asked him?"),
                        Them(
                            "With us, one waits until a man has finished. He is inside. Go gently.",
                        ),
                    ],
                ),
                Talk(
                    Veit,
                    &[
                        You("Three, two, three. That was you."),
                        Them(
                            "Somebody was supposed to hear it and open up. I cannot. I go as far as the wheel, and then my hands stop. Three bells, shut the door. Behind me was the whole day shift, two hundred men. I was nineteen. I turned it.",
                        ),
                        Them(
                            "They knocked. And then, after an hour, they stopped. All at once. I have been thinking about that for two years. Why all at once?",
                        ),
                        You("Because they had agreed on it. They left you a slate. Listen."),
                        Them(
                            "... 'Go home.' He wrote that? Jorun wrote that? Read it again. No. Do not. Read it again.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Veit acted on an order, and Volkhard has been lying about the door for two years. Confront him in Ironmoor.",
            &[Talk(
                Volkhard,
                &[
                    You("Three bells. You rang them."),
                    Them(
                        "I rang them. Ten men or two hundred and ten. I had as long for it as you have just had to read my face.",
                    ),
                    You("Why did you lie?"),
                    Them(
                        "Because the boy vanished. If I say that the door was shut, they ask who shut it. I thought, let them call me careless. Let them call the rock a murderer. He should at least be able to come home. He never did.",
                    ),
                    Them(
                        "Would I ring again? Yes. Do you want to know what is the worst about it? Nobody has ever asked me that. You are the first.",
                    ),
                ],
            )],
        ),
        stage(
            "You know who is knocking, and who rang the bell. Ortrun is waiting. Decide how much of it she should carry.",
            &[Decide(
                Ortrun,
                &[
                    You(
                        "I was behind the door. They are all there, side by side. Jorun sat on the left, next to Emil.",
                    ),
                    Them(
                        "In the blue jug. I looked everywhere, but not in the jug. He wrote that down? He could write so badly.",
                    ),
                    You("The guild will have to bring them up now."),
                    Them("And the knocking? You have seen it. I can tell. Who was it?"),
                ],
                &[
                    reply(
                        "Veit. He shut the door, on orders. He could not forgive himself.",
                        "Veit. He used to eat at my table. Little Veit, with the ears. He sits up there, and I lie down here, and both of us listen to the same hammer. Where is my shawl? How far is it?",
                        To::End(0),
                    ),
                    reply(
                        "A loose chain in the draught. It is quiet now.",
                        "A chain. I see. You lie almost as badly as Volkhard. But you went down there, and he did not. So I will let you have your chain.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "At the burial of the ten, Veit stood at the very back. Ortrun went and fetched him to the front by the ear. At Volkhard's place at the grave there was a gap, until she waved him over too.",
            260,
            420,
        ),
        ending(
            "The ten were laid to rest on a Sunday, and the knocking has stopped. Some nights, Ortrun taps on the floor herself. Three, two, three. She waits for a while, and then she goes to sleep.",
            280,
            390,
        ),
    ],
    ..SIMPLE
};

pub const WAGES_FOR_THE_DEAD: Quest = Quest {
    title: "Wages for the Dead",
    genre: Genre::Intrigue,
    giver: Irmela,
    requires: &[QuestId::TwoYearsOfKnocking],
    level: 7,
    offer: &[
        Them(
            "You were the one who found the men of Number Two. We buried all ten of them on Sunday. I sang. I sang rather badly.",
        ),
        You("I am sorry. Was one of them yours?"),
        Them(
            "No. That is not it. On Friday, all ten of them collected their wages. They signed for them.",
        ),
    ],
    accept: "Let me see that book.",
    stages: &[
        stage(
            "Ten dead miners have drawn their wages in Ironmoor. Get the wage book from the clerk Irmela, then hear the treasurer Pankraz and the widow Ortrun.",
            &[
                Receive(
                    Irmela,
                    &[
                        Them(
                            "Bench seven. Forty-one names. I have looked them up, and the men of Number Two are only the newest. Some of these have been dead for nine years. They are very punctual.",
                        ),
                        You("Who else has seen this?"),
                        Them(
                            "The treasurer. He smiled and gave me the afternoon off. I have worked here for three years. He has never given anybody an afternoon.",
                        ),
                    ],
                    WageBook,
                ),
                Talk(
                    Pankraz,
                    &[
                        You("Dead men are signing your books."),
                        Them(
                            "A slip of the pen. One copies last week's page, and the week before had copied it too. It will be put right. Irmela is young. She believes that a mistake must have a culprit.",
                        ),
                        You("And the money?"),
                        Them(
                            "Goes to the families, naturally. Out of the widows' fund, as it always has.",
                        ),
                    ],
                ),
                Talk(
                    Ortrun,
                    &[
                        You("Do you get anything from the widows' fund?"),
                        Them(
                            "What fund? They closed it in the month after Number Two. Walburga read it out herself, and she did not look at us while she did it.",
                        ),
                        You("What do you live on, then?"),
                        Them(
                            "On a sock. It hangs on the back door every Friday, with silver in it, a little one. I thought that it was the temple. One does not ask a sock.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Pankraz says that the widows' fund pays. Ortrun says that it was closed, and that a sock with silver hangs on her door. Ask the sexton Humbert about it, and Rask about the wages of the living.",
            &[
                Talk(
                    Humbert,
                    &[
                        You("Is it the temple that gives silver to the widows?"),
                        Them(
                            "The temple has a leaking roof and one and a half bells. I wish it were us. I have been thanked for it so often that I have begun to nod.",
                        ),
                        You("Forty-one names. Do you know them?"),
                        Them(
                            "I dug for every one of them. Except for old Mewes, he fell into the melt. Whoever wrote this list did not copy it from my register. He has the names of the children on it. He must have gone from door to door.",
                        ),
                    ],
                ),
                Talk(
                    Rask,
                    &[
                        You("Are your people being paid correctly?"),
                        Them(
                            "Now you are asking? One token in ten is missing. Every Friday, on every bench. 'Wear and tear of the scales', says the treasurer. That is why we put down the hammers. Not for a better life. For the tenth token!",
                        ),
                        You("Where do the tokens go?"),
                        Them(
                            "They are worth nothing outside the wall. Except at Kestrel Ford, in the west. There is an old woman there who changes them.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "One token in ten goes missing from the wages of the living. Guild tokens can only be changed into silver at Kestrel Ford, west of Ironmoor.",
            &[
                Fight(
                    "Deal with the men who lie in wait at the ford",
                    At(KestrelFord, (0, -6)),
                    &[Bandit, Bandit, BanditArcher],
                ),
                Receive(
                    MotherQuill,
                    &[
                        You("Somebody from Ironmoor changes tokens here. A great many of them."),
                        Them(
                            "Every Thursday. He comes on foot, at his age, and he is afraid of the cows. Those fellows by the water have got wind of him. They do not belong to him. He would not know how to hire anybody.",
                        ),
                        You("Who is he?"),
                        Them(
                            "I do not ask for names. But I write things down. Take the slip. And do not be too quick with him. In forty years, he is the only one who ever brought his own socks.",
                        ),
                    ],
                    QuillSlip,
                ),
            ],
        ),
        stage(
            "An elderly man with ink on his cuffs fills forty-one little bags with silver. That fits the treasurer. His house stands in the south-east of Ironmoor, in the middle of the row behind the slag yard.",
            &[find(
                "Search the house of the treasurer",
                Clue::Papers,
                Room(Ironmoor, TownHouse, 16, (2, 3)),
                "One room, one chair, one bowl. The roof is new. In the drawer are single socks, washed and sorted by size. Underneath lies a list in a hand that you know from forty-one signatures.",
                WidowsList,
            )],
        ),
        stage(
            "Pankraz lets the dead go on working, so that their families can eat. The living pay for it, and one in ten he keeps. Talk to him.",
            &[Talk(
                Pankraz,
                &[
                    You("I have seen the socks, Pankraz."),
                    Them("Ah. Then you have also seen the goose."),
                    You("Why did you not ask the living?"),
                    Them(
                        "I did ask. Two years ago, in the hall. Who will give one token in ten for the widows? Do you know how many hands there were? Nine. Out of four hundred. So I stopped asking.",
                    ),
                    You("And your own share?"),
                    Them(
                        "At first I took nothing. Then it rained in. I told myself that a thief with a wet bed helps nobody. It is astonishing how correct that sounds. Go on. Go up to her. I will wait here and finish the page.",
                    ),
                ],
            )],
        ),
        stage(
            "You have the book, the slip and the list. Walburga, the mistress of the guild, will want to know who has been robbing her. Decide what you tell her.",
            &[Decide(
                Walburga,
                &[
                    You("It is about bench seven."),
                    Them(
                        "There is no bench seven. There was a strike over missing tokens, and it has cost me nine weeks. If you know where they went, then say it, and say it in one sentence.",
                    ),
                    You("You closed the widows' fund."),
                    Them(
                        "I closed it because otherwise I would have had to close Number Three. Ninety men. I have done the sum every night since, and it always comes out the same. Well?",
                    ),
                ],
                &[
                    reply(
                        "Your treasurer stole them. Here is the proof.",
                        "Pankraz? Thirty years in this hall, and he waters my plants. Guards! The tokens will be paid back to the living, down to the last one. No. Nobody has said anything about the widows. Why do you look at me like that?",
                        To::End(0),
                    ),
                    reply(
                        "They went where your fund should have gone. Open it again.",
                        "You drive a hard bargain for people who cannot pay you. All right. One more hour a week for everybody, and I shall say what for. Pankraz will run it, unpaid, with that clerk beside him. She can count.",
                        To::End(1),
                    ),
                    reply(
                        "The scales were wrong. They have been put right.",
                        "The scales. For two years. I see that somebody has taught you how to lie in numbers. Go. And tell the scales that from now on I will be looking at them on Fridays.",
                        To::End(2),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Pankraz got four years, in a cell with a dry roof. The strikers cheered. On Friday, forty-one back doors stood open until late into the night.",
            320,
            360,
        ),
        ending(
            "On Fridays, the last hour is called 'the sock'. Many curse it, and nobody leaves early. Ortrun checks the sums of the treasurer every month. She has not yet forgiven the goose.",
            240,
            440,
        ),
        ending(
            "Irmela found bench seven empty and bench eight newly set up, with forty-one names on it. She looked at it for a long time. Then she corrected the hook on the R.",
            270,
            400,
        ),
    ],
    ..SIMPLE
};

pub const THE_WHITE_GRASS: Quest = Quest {
    title: "The White Grass",
    genre: Genre::Intrigue,
    giver: Falko,
    requires: &[QuestId::BellsInTheSlag],
    level: 8,
    offer: &[
        Them(
            "You brought that bridle back to the riders. Then they will talk to you. With me, they only look at my boots.",
        ),
        You("What do you want from them?"),
        Them(
            "Every twelve years there is a race from the Sky Altar to our wall. Whoever wins gets the White Grass, the valley in between. This year I ride for the guild, against Naran. And now, three days before, her mare is lame.",
        ),
        You("That should suit you."),
        Them(
            "I have trained against that mare for a year. I do not want to win against a stretcher. And by tomorrow they will say in Windhollow that it was me. Find out who it was.",
        ),
    ],
    accept: "I will take a look at the mare.",
    stages: &[
        stage(
            "The race for the White Grass is close at hand, and the riders' best mare is lame. Examine her in Windhollow, and ask the elder Oyun and the rider Naran.",
            &[
                look(
                    "Examine the lame mare",
                    Clue::Blood,
                    At(Windhollow, (-4, -4)),
                    "She limps, but she lets you take the hoof. A nail sits in the soft part, straight and not very deep. It will have healed in two weeks. Whoever did this knew exactly how much it takes. And the mare held still for it.",
                ),
                Talk(
                    Oyun,
                    &[
                        You("Where was the mare when it happened?"),
                        Them(
                            "Tied up beside Naran's bed, as always before a race. Six dogs lie around that tent. They bark at the moon. That night, not one of them barked.",
                        ),
                        You("Whom do you suspect?"),
                        Them(
                            "The young ones say 'the guild' and sharpen things. I say: a dog does not bark at the hand that feeds it. But I say it quietly, because I do not want to have said it.",
                        ),
                    ],
                ),
                Talk(
                    Naran,
                    &[
                        You("Who was with your mare that night?"),
                        Them(
                            "Nobody. She was running loose, down by the stream. Anybody could have caught her. A man from the guild, probably.",
                        ),
                        You("Oyun says that she was tied up at your bed."),
                        Them("Oyun is old. Oyun mixes up the nights. Is there anything else?"),
                    ],
                ),
            ],
        ),
        stage(
            "Naran and Oyun contradict each other. The nail is from a smithy in Ironmoor. Ask the smith Kunhild about it, and Falko about the night.",
            &[
                Talk(
                    Kunhild,
                    &[
                        You("Is this one of your nails?"),
                        Them(
                            "Square head, drawn twice. Mine. I only make them for racing shoes. Falko gets them, and last week I sold a single one to a girl with grass on her boots.",
                        ),
                        You("A single one?"),
                        Them(
                            "I told her that one nail does not hold a shoe. She said that it only had to hold for three days. She paid far too much and was crying. I took it for the smoke.",
                        ),
                    ],
                ),
                Talk(
                    Falko,
                    &[
                        You("Have you seen Naran lately?"),
                        Them(
                            "Every night. We both train at the Sky Altar, and we both pretend that we do not see the other. But since last week she has not been riding. She sits there and digs among the offerings with her hands.",
                        ),
                        You("What is she looking for?"),
                        Them(
                            "It looked more as if she wanted to make sure that something is still there.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Naran bought the nail herself. She has hidden something at the Sky Altar, far to the south beyond Longgrass Farm.",
            &[find(
                "Dig among the offerings at the Sky Altar",
                Clue::Papers,
                At(SkyAltar, (1, -1)),
                "Ribbons, horse teeth, a child's first boot. Below them the earth is loose. A letter with the seal of the guild lies there, wrapped in a saddlecloth. It was not meant for anybody here.",
                FortContract,
            )],
        ),
        stage(
            "If Naran wins the race, hired men are to fall upon Windhollow the night after. She knows it. Talk to her.",
            &[Decide(
                Naran,
                &[
                    You("I have read the letter."),
                    Them(
                        "Their messenger watered his horse here. His bag was open. I am the only one in Windhollow who can read your writing. Lucky me.",
                    ),
                    You("So you drove the nail into your own mare."),
                    Them(
                        "She put her hoof into my lap. She thought I was going to help her. If we lose, we lose a valley. If we win, I lose four brothers. Grass grows back.",
                    ),
                    You("Why did you not tell Oyun?"),
                    Them(
                        "Because then they would ride to the fort with bows and songs, and die there. All of them. Tell me something better, if you have it.",
                    ),
                ],
                &[
                    reply(
                        "I do. First I empty the fort, and then you ride.",
                        "On what? On... Falko has a second horse. He would do it, the idiot. Go. If there is no more smoke over the fort by evening, I will be at the start.",
                        To::Stage(4),
                    ),
                    reply(
                        "Lose the race. I will keep your secret.",
                        "Good. Then say that it was a stone. A stone on the path. Nobody has to hate a stone.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "Captain Harm and his men are waiting in the Broken Fort, far to the south beyond the Sky Altar, for the night after the race.",
            &[
                Fight(
                    "Defeat Captain Harm and his sellswords",
                    At(BrokenFort, (0, 0)),
                    &[Bandit, Bandit, BanditArcher],
                ),
                look(
                    "Search the captain's camp",
                    Clue::Box,
                    At(BrokenFort, (2, -4)),
                    "A box with guild silver, half of it, as agreed. Next to it lie ten riders' hats, newly bought. They were to be found in Windhollow the morning after.",
                ),
            ],
        ),
        stage(
            "The fort is empty. The landmaster Ekkehart, who hired the captain, sits in the great hall of Ironmoor. Nobody else in the guild knows of it yet.",
            &[Decide(
                Ekkehart,
                &[
                    You("Captain Harm will not be coming. I still have your letter to him."),
                    Them(
                        "Close the door. Number Three has coal for two winters. After that, nine hundred families have a very fine wall and nothing to burn behind it. The next seam lies under the White Grass. I have measured it four times.",
                    ),
                    You("And the people who live there?"),
                    Them(
                        "Eighty people. With tents. I kept telling myself, tents can move. I have a daughter of that girl's age. I did not draw her on the map either.",
                    ),
                ],
                &[
                    reply(
                        "I will read out the letter at the finish. Let them race.",
                        "Then let me at least be gone before the horses arrive. I should like to see them run, mind you. In eleven years, I have only ever seen them on paper.",
                        To::End(0),
                    ),
                    reply(
                        "Sign a second letter. Dig under the grass, but heap nothing on it.",
                        "A shaft from this side, under their feet? It costs twice as much, and we would owe them rent. That is... possible. Nobody has ever asked me whether it was possible. Give me the pen.",
                        To::End(1),
                    ),
                ],
            )],
        ),
        stage_to(
            "Naran is going to lose the race, and nobody is to learn why. Tell Oyun about the stone on the path.",
            &[Talk(
                Oyun,
                &[
                    You("It was a stone, Oyun. On the path to the stream."),
                    Them("A stone. A square one, with a head?"),
                    You("A stone."),
                    Them(
                        "Then we will take down the tents. My mother was born in that valley, and I know where every one of us lies there. Tell the stone that I am not angry with it. It should sleep for once. It has not slept in a week.",
                    ),
                ],
            )],
            To::End(2),
        ),
    ],
    endings: &[
        ending(
            "Naran won by a neck on Falko's second horse, and nobody in Windhollow slept that night, for the first time out of joy. Number Three has coal for two winters. In Ironmoor, they have begun to count them.",
            260,
            450,
        ),
        ending(
            "The race is still held. The winner now gets a saddle. Deep under the White Grass one can hear the hammers, if one lies down in it, and the riders' children do nothing else.",
            310,
            420,
        ),
        ending(
            "Falko won and did not wave to anybody. The White Grass was black within the year. Naran rides at the very end of the herd, where the others cannot see her face, and all four of her brothers ride ahead.",
            280,
            380,
        ),
    ],
    ..SIMPLE
};
