//! The ropemakers of Saltmere, who do not make ropes.

use super::prelude::*;

pub const AN_HONEST_DAYS_WORK: Quest = Quest {
    title: "An Honest Day's Work",
    genre: Genre::Treasure,
    giver: Aleit,
    level: 3,
    offer: &[
        Them("You want a rope?"),
        You("No."),
        Them("Good. We do not have any. So you have heard that we make something else here."),
        You("I want to learn it."),
        Them(
            "In the Great Hall, on the high table, lies a silver spoon. Bring it to me. Do not break anything, do not hurt anybody, and if somebody asks, you are measuring the curtains.",
        ),
    ],
    accept: "What are the curtains like?",
    stages: &[
        stage(
            "The ropemakers of Saltmere are not ropemakers. Take the silver spoon from the high table in the Great Hall.",
            &[find(
                "Take the silver spoon",
                Clue::Glint,
                Room(Saltmere, GreatHall, 0, (4, 7)),
                "It is lying all by itself on a red cloth, and nobody is looking. Nobody at all. You have the spoon up your sleeve, and your heart is beating so loudly that somebody really ought to have complained.",
                SilverSpoon,
            )],
        ),
        stage(
            "You have the spoon. Bring it to Aleit in the ropemakers' hall in Saltmere.",
            &[Talk(
                Aleit,
                &[
                    Them("Very nice. Forty breaths, and only one floorboard. And now put it back."),
                    You("Back?"),
                    Them(
                        "Anybody can take something away. A dog can do that. Put it back so that nobody notices it was ever gone. That is the trade. The rest is greed.",
                    ),
                ],
            )],
        ),
        stage(
            "Aleit wants you to put the spoon back on the high table in the Great Hall of Saltmere, without anybody noticing.",
            &[choose(
                "Put the spoon back",
                Clue::Glint,
                Room(Saltmere, GreatHall, 0, (4, 7)),
                "The spoon is back in its place, a little to the left. There. Nobody has looked up. But next to it there is a purse now that was not there before. It is open, and it is full, and it is smiling at you.",
                &[
                    reply(
                        "Leave it where it is.",
                        "You measure the curtains, because one ought to do something, and go. Behind you, somebody lets out a long breath. You do not see who it was.",
                        To::Stage(3),
                    ),
                    reply(
                        "Take it along.",
                        "It slides into your sleeve as if it belonged there. Inside, there is a slip of paper between the coins. You read it in the street. It says: 'Oh dear.'",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "The spoon is back. Tell Aleit in the ropemakers' hall.",
            &[Talk(
                Aleit,
                &[
                    Them("There was a purse."),
                    You("There was. It looked as if somebody was going to be very sad about it."),
                    Them(
                        "Me. First rule: we do not take what lies around. That is not work, that is weather. Second rule: not from anybody who would miss it at supper. Joost will show you the other door. This one is only for customers.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The purse belonged to somebody who was expecting you. Go to Aleit in the ropemakers' hall.",
            &[Talk(
                Aleit,
                &[
                    Them("Eleven gold and a slip of paper. Put it there."),
                    You("How did you..."),
                    Them(
                        "I stood next to you. I was the curtain. First rule: we do not take what lies around. That is not work, that is weather. You may stay, because you blushed. The ones who do not blush join the council.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "You are a ropemaker now. Nobody in Saltmere ever finds out that the spoon was gone. It is the finest thing that you have never been able to tell anybody.",
            130,
            250,
        ),
        ending(
            "You are a ropemaker now. Whenever you come in, somebody puts a purse on the table and looks at the ceiling.",
            80,
            250,
        ),
    ],
    ..SIMPLE
};

pub const THE_PURSE_OF_WIDOW_MIES: Quest = Quest {
    title: "The Purse of Widow Mies",
    genre: Genre::Bounty,
    giver: Aleit,
    requires: &[QuestId::AnHonestDaysWork],
    level: 6,
    offer: &[
        Them("Somebody has robbed the widow Mies."),
        You("One of us?"),
        Them(
            "Nobody who wants to keep his fingers. Three coins. She was on her way to buy a fish. Who steals a fish from an old woman before she has even got it?",
        ),
        Them(
            "There are three strangers in the city who have never heard of a second rule. Explain it to them. And bring the purse.",
        ),
    ],
    accept: "I will explain it slowly.",
    stages: &[
        stage(
            "Three strangers have robbed the widow Mies. Ask her about it. She lives in one of the town houses of Saltmere.",
            &[Talk(
                Mies,
                &[
                    You("You have lost your purse."),
                    Them(
                        "I have not lost it. It was taken, very clumsily. My husband would have been ashamed of them. He was a locksmith, he had an eye for hands.",
                    ),
                    You("What was in it?"),
                    Them(
                        "Three coins, never mind those. And his key. It does not fit anything any more. They smelled of tar, and one of them said that the wreck was draughty.",
                    ),
                ],
            )],
        ),
        stage(
            "The thieves are camping by the Wreck of the Gull, south-east of Saltmere. Get the purse back.",
            &[
                Fight(
                    "Explain the second rule",
                    At(WreckOfTheGull, (-3, -4)),
                    &[Bandit, Bandit, BanditArcher],
                ),
                find(
                    "Look for the purse",
                    Clue::Sack,
                    At(WreckOfTheGull, (4, -3)),
                    "It lies on a heap with eleven others, and all of them are small and mended. They had thrown the key away, into the sand. You look for it longer than for anything else today.",
                    MiesPurse,
                ),
            ],
        ),
        stage(
            "You have the purse. Mies must not feel that she owes anybody anything. She lives in a town house in Saltmere.",
            &[choose(
                "Stand behind her chair",
                Clue::Sack,
                Room(Saltmere, TownHouse, 5, (-2, 3)),
                "Mies is humming and has her back to you. On the table there is one plate, and nothing on it. Her shawl hangs over the chair, and it has a deep pocket.",
                &[
                    reply(
                        "Slip the purse into her shawl, with more in it than before.",
                        "It weighs more than it used to. You are out of the door when you hear her say, quite loudly, to the empty room: 'Left hand. He would have liked that.'",
                        To::Stage(3),
                    ),
                    reply(
                        "Clear your throat and hand it to her.",
                        "She turns round, looks at the purse, and then at your hands. She looks at those for longer.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "Mies has found her purse. Tell Aleit in the ropemakers' hall.",
            &[Talk(
                Aleit,
                &[
                    Them(
                        "She was here. She bought a rope. From us! I had to send Joost to the harbour to get one.",
                    ),
                    You("What did she want with it?"),
                    Them(
                        "Nothing. She said that one has to support a trade like ours, so that it does not die out. And that somebody here has good hands. That was you, I hope.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Give Mies her purse.",
            &[Hand(
                Mies,
                &[
                    Them("You have counted it. I can tell. And you have put something in."),
                    You("It must have been like that before."),
                    Them(
                        "I was married to a locksmith for forty years, child. I know when somebody has been at something. Sit down. There is no fish. But there is tea, and I will tell you about the key.",
                    ),
                ],
                MiesPurse,
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "There is a rope in the window of the ropemakers now. It is the second one that they have ever had. They are rather proud of it.",
            160,
            340,
        ),
        ending(
            "Since then, there have always been two cups on Mies's table. The door is still open, but now that is on purpose.",
            160,
            340,
        ),
    ],
    ..SIMPLE
};

pub const A_KEY_FOR_EVERY_DOOR: Quest = Quest {
    title: "A Key for Every Door",
    genre: Genre::Treasure,
    giver: Aleit,
    requires: &[QuestId::ThePurseOfWidowMies],
    level: 9,
    offer: &[
        Them("You know the little key in the purse of Mies. It was the smaller one of two."),
        You("And the bigger one?"),
        Them(
            "Opens everything. Every door in Saltmere, every chest, every cell. Her husband made it in one winter, out of pure curiosity. Then he got frightened, and then he died.",
        ),
        Them(
            "I have known that for years, and I left it alone. But now somebody is asking about it in the taverns, and paying for the answers. So we have to be faster.",
        ),
    ],
    accept: "I will ask Mies.",
    stages: &[
        stage(
            "The locksmith of Saltmere once made a key that opens every door. Ask his widow Mies what became of it.",
            &[Talk(
                Mies,
                &[
                    You("Your husband made another key."),
                    Them(
                        "He did. He tried it on our own door first. Then on the neighbour's. Then he sat on the stairs and said: Mies, now nobody in this city is at home any more.",
                    ),
                    You("Where is it?"),
                    Them(
                        "In the sea, he said. But he could not throw anything away, he kept bent nails. He often went to the Tidewater Grotto that autumn. To fish. He did not own a rod.",
                    ),
                ],
            )],
        ),
        stage(
            "The locksmith went to the Tidewater Grotto, north-east of Saltmere, and he did not own a fishing rod. Look for the key there.",
            &[
                Fight(
                    "Get past the drowned",
                    Cave(TidewaterGrotto, 2),
                    &[Drowned, Drowned, Drowned],
                ),
                find(
                    "Open the tin box",
                    Clue::Box,
                    Cave(TidewaterGrotto, 4),
                    "It was wedged into a crack, high above the tide. The lock is a masterpiece, eleven bolts, one inside the other. It opens with the small key from the purse. He had given it to her, after all. He simply never told her what it was for.",
                    MasterKey,
                ),
            ],
        ),
        stage(
            "You have the key for every door. Aleit is waiting in the ropemakers' hall in Saltmere.",
            &[Decide(
                Aleit,
                &[
                    Them(
                        "Show me. Oh. Put it on the table. No, further away. I can hear my own lock.",
                    ),
                    You("With this, there is nothing that we could not open."),
                    Them(
                        "Exactly. Thirty years of practice, and a child could do it. What are we then? And what is a door? I am asking you, because I want it too much myself.",
                    ),
                ],
                &[
                    reply(
                        "Melt it down. Now, before we think about it.",
                        "Hold my hand while I do it. No, really. Hold it tightly.",
                        To::End(0),
                    ),
                    reply(
                        "Lock it away. One day, a door will be shut that must not be.",
                        "And who keeps the key to that? No, do not tell me. You do. And you do not tell me where. If I ask you, you are measuring the curtains.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "It has become a very small lump of metal. Aleit has had it made into a button. Some evenings, she turns it between her fingers, and then she goes and picks a lock by hand.",
            300,
            520,
        ),
        ending(
            "Nobody but you knows where the key is. Aleit asks you from time to time. You tell her about curtains.",
            300,
            520,
        ),
    ],
    road: &[meet(
        2,
        Attack(
            "Two men get up from behind a boat. 'The key,' says one of them. He has been sitting here for a while. Somebody must have told him where.",
            &[Bandit, BanditArcher],
        ),
    )],
    ..SIMPLE
};

pub const SOMEBODY_SINGS: Quest = Quest {
    title: "Somebody Sings",
    genre: Genre::Intrigue,
    giver: Aleit,
    requires: &[QuestId::AKeyForEveryDoor],
    level: 12,
    offer: &[
        Them("Close the door. No, the other one."),
        You("What has happened?"),
        Them(
            "The watch was here. At the second hour, eight of them. They did not search. They went straight to the third floorboard from the left and lifted it. There were four people in this city who knew about that board.",
        ),
        Them(
            "You, me, and two others. I do not want it to be true. So I am asking somebody who will tell me all the same.",
        ),
    ],
    accept: "I will find out who it is.",
    stages: &[
        stage(
            "The watch knew exactly where to look in the ropemakers' hall in Saltmere. Examine the place.",
            &[look(
                "Examine the third floorboard",
                Clue::Box,
                Room(Saltmere, GuildHall, 0, (-6, 2)),
                "Empty. But the board has a tiny notch, cut with a fine knife, so that one can find it in the dark. Whoever did that was never in a hurry. There is a bit of ink in the notch.",
            )],
        ),
        stage(
            "The watch pays informers, and it pays in writing. Look for the receipts in the barracks of Saltmere.",
            &[find(
                "Search the desk of the captain",
                Clue::Papers,
                Room(Saltmere, Barracks, 0, (4, 4)),
                "You are measuring the curtains. There are none, but by the time that occurs to anybody, you have the drawer open. Each receipt is signed with a little gull.",
                WatchReceipts,
            )],
        ),
        stage(
            "Somebody signs with a gull and sings for the watch. Mies hears a good deal from her window. Ask her, in her town house in Saltmere.",
            &[Talk(
                Mies,
                &[
                    You("Who goes to the barracks by night?"),
                    Them(
                        "I do not see well any more, only hands and feet. New boots. They squeak. He stops before he goes in, each time, and wipes his fingers on his coat. Like somebody who has been writing.",
                    ),
                    Them(
                        "He always looks up at me and waves. That is a polite person. It is a pity.",
                    ),
                ],
            )],
        ),
        stage(
            "New boots, and ink on his fingers. Look through the beds in the ropemakers' hall.",
            &[look(
                "Look under the beds",
                Clue::Sack,
                Room(Saltmere, GuildHall, 0, (6, 3)),
                "Under the second one stands a pair of old boots, neatly polished. Nobody throws away boots that good unless he has better ones. One of them has a passage to Dhow Harbour in it, for one person, for tomorrow. Somebody has drawn a gull on it.",
            )],
        ),
        stage(
            "Only one of the ropemakers writes all day. Speak to Aleit.",
            &[Talk(
                Aleit,
                &[
                    You("He draws gulls."),
                    Them(
                        "In the margins of the accounts. Yes. I always thought that it was pretty. He came to us when he was nine. I taught him his letters.",
                    ),
                    You("He is leaving tomorrow."),
                    Them("He is standing behind you. Joost. Put that down. Joost!"),
                ],
            )],
        ),
        stage(
            "Joost has drawn a knife, and he is between you and the door.",
            &[Betrayal(Joost, TurnedBlade, &[], Surrender)],
        ),
        stage(
            "Joost has dropped the knife. Aleit has turned away. It is up to you.",
            &[Decide(
                Joost,
                &[
                    Them(
                        "Eleven years of accounts about ropes that do not exist. Do you know what that does to somebody?",
                    ),
                    You("You sold us."),
                    Them(
                        "I sold a board. And then another one. I wanted a small house by the sea, with a table on which everything is true. I did not want anybody to be hanged. I did not ask, either.",
                    ),
                ],
                &[
                    reply(
                        "Go. The ship leaves tomorrow. Do not come back.",
                        "She has not looked at me. Tell her that the accounts are right. To the last coin. I would like her to know that.",
                        To::End(0),
                    ),
                    reply(
                        "The watch paid you in advance. They can have you.",
                        "With the receipts? All of them, with my gulls? They will have to explain those to the council. You have learned a lot here. Well. I shall have a table there, too.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Once a year, a letter comes from Dhow Harbour, without a word in it. Only a column of numbers that add up. Aleit checks them, every time.",
            380,
            800,
        ),
        ending(
            "The captain of the watch has had to retire, because of the receipts. Aleit keeps the accounts herself now. In the margins there is nothing at all.",
            430,
            800,
        ),
    ],
    ..SIMPLE
};

pub const THE_LAST_LOCK: Quest = Quest {
    title: "The Last Lock",
    genre: Genre::Treasure,
    giver: Aleit,
    requires: &[QuestId::SomebodySings],
    level: 16,
    offer: &[
        Them("What do you think that is, above my chair?"),
        You("A rope."),
        Them(
            "The rope. It has been hanging there since the founder. Every master tells the next one: nobody touches it. I have thought about Joost, and about what else I have never looked at. Would you?",
        ),
        You("You want me to touch the rope?"),
        Them("I want somebody to do it whom I trust. I shall look at the ceiling."),
    ],
    accept: "Then let us see what it is holding.",
    stages: &[
        stage(
            "Nobody has ever touched the rope in the ropemakers' hall in Saltmere. Take it down.",
            &[find(
                "Take down the rope",
                Clue::Box,
                Room(Saltmere, GuildHall, 0, (3, 9)),
                "It is hollow. Somebody has plaited it around a roll of paper, so finely that it must have taken him a year. So one of them could make ropes after all.",
                FoundersNote,
            )],
        ),
        stage(
            "The founder hid his last haul in the Hollow Tower, north of Saltmere. It has no door. Find the way in.",
            &[
                Fight(
                    "Get rid of the guards",
                    At(HollowTower, (-4, -5)),
                    &[Wight, Wight, Wight, BanditArcher],
                ),
                look(
                    "Look for the lock",
                    Clue::Tracks,
                    At(HollowTower, (5, -4)),
                    "There is no door, no crack and no keyhole. You walk round it three times. And then you do what you have learned: you look for what is out of place. One stone is worn smooth, at knee height. Here, somebody used to knock. So you knock.",
                ),
            ],
        ),
        stage(
            "The wall of the Hollow Tower has opened. See what the founder has stolen from every house in Saltmere.",
            &[choose(
                "Open the last chest",
                Clue::Box,
                At(HollowTower, (4, -7)),
                "No gold. Paper. Hundreds of sheets, all in the same style: debts. Every house in Saltmere owes something to somebody, with interest, and here are the only proofs. He stole them so that nobody could collect. They are still valid. The sheet on top says 'Mies'. Whoever owns this chest owns the city.",
                &[
                    reply(
                        "Burn all of it.",
                        "It burns with a small, blue flame, and for a long time. You hold up every sheet before you let go of it. Somebody should have read the names, once. At the end you are warm, and as poor as before.",
                        To::Stage(3),
                    ),
                    reply(
                        "Take it with you. Somebody might have to remind the council of something.",
                        "It is heavier than gold. On the way back, people greet you in the street, and you catch yourself thinking of a sum for each of them.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "The debts of Saltmere are ashes. Tell Aleit in the ropemakers' hall.",
            &[Talk(
                Aleit,
                &[
                    Them("You smell of smoke. What was in it?"),
                    You("The whole city. I have burnt it."),
                    Them(
                        "The greatest haul in the history of the guild, and nobody will ever know. And nobody will miss it at supper. Do you know that he had written down three rules? The third one was painted over. It says: 'Give it back.'",
                    ),
                    Them(
                        "Sit down in my chair. Go on. I have been looking at the ceiling for thirty years, now I want to see what it looks like from the side.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "You have the debts of a whole city under your arm. Show them to Aleit in the ropemakers' hall.",
            &[Talk(
                Aleit,
                &[
                    Them(
                        "That is Mies. That is the baker. That is... me. I had no idea. Twelve hundred.",
                    ),
                    You(
                        "Nobody needs to collect it. It is enough if the council knows that we could.",
                    ),
                    Them(
                        "That is what the lenders said, too. Every one of them. You are Master of Shadows from today, because nobody has ever stolen anything bigger. I shall sit opposite you, and watch your hands. Every evening. Until we are both quite sure.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "In Saltmere, nobody knows why the lenders have become so friendly. In the ropemakers' hall, a new rope hangs over the chair. It is hollow. What is in it, somebody else shall find out.",
            520,
            1250,
        ),
        ending(
            "The council of Saltmere has lowered the harbour tax, and nobody knows why. Aleit does. She has not taken her eyes off you since.",
            620,
            1250,
        ),
    ],
    ..SIMPLE
};
