//! Around Greywater, Qaresh, Ironmoor and Highspire.

use crate::quest::tales::prelude::*;

pub const A_BERTH_ON_THE_MARIGOLD: Quest = Quest {
    title: "A Berth on the Marigold",
    genre: Genre::Delivery,
    giver: Carrow,
    level: 6,
    offer: &[
        Them(
            "Mind the rope, love. Captain Ysolt Carrow, of the Marigold. I have three empty berths and a bad conscience. Do you know how many people in this fen would give their left arm to get away from here?",
        ),
        You("And you take them along?"),
        Them(
            "For nothing. My mother sat on this pier with me for two years, and no captain ever looked down. I swore that I would look down.",
        ),
        You("What do you need me for?"),
        Them(
            "They do not trust a ship that costs nothing. I cannot blame them. But they will trust you. You have an honest face, and you have blood on your boots from helping people. Just tell them that it is true.",
        ),
    ],
    accept: "I will find your passengers.",
    stages: &[
        stage(
            "Captain Carrow gives poor people a free passage to a better life. Persuade Jennet, a widow in Reedham, and Piran, a smith without a forge in Candlewick, both east of Greywater.",
            &[
                Talk(
                    Jennet,
                    &[
                        You("Captain Carrow has a berth for you. It costs nothing."),
                        Them("Nothing costs nothing. What do you say, you? Not the captain. You."),
                        You("I have looked her in the eye. I believe her."),
                        Them(
                            "My husband lies in the bog, and my sister lives across the water. I have not dared to want anything for so long. Good. If you say so. I shall only take my sewing box.",
                        ),
                    ],
                ),
                Talk(
                    Piran,
                    &[
                        You("There is a ship, Piran. And smiths are needed over there."),
                        Them(
                            "My forge is in the swamp. Up to the chimney. I have been making candle holders for two years. Do you know what that does to a man?",
                        ),
                        You("The Marigold sails on the next tide."),
                        Them(
                            "Then I will be on it! Here, I want you to have a candle holder. It is the last one of my life. I will write to you, do you hear? I will write you a letter as soon as I am there.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Jennet and Piran are on their way to the harbour. Report to Captain Carrow in Greywater.",
            &[Receive(
                Carrow,
                &[
                    You("Jennet and Piran are coming."),
                    Them(
                        "They are already on board! She has cried, and he has hammered on my anchor to see if it is any good. You have done a good thing. Not many people can say that in the evening.",
                    ),
                    You("When will they write?"),
                    Them(
                        "Oh, letters take their time. Here, so that you have something until then. An old lady gave it to me for the passage, and I do not want it. I do this for my mother.",
                    ),
                ],
                SilverThimble,
            )],
        ),
        stage(
            "The silver thimble that Captain Carrow gave you bears the letters J. T. The Wreckers' Camp, south-west of Greywater, sells what the sea brings in. Search it.",
            &[
                Fight(
                    "Get past the wreckers",
                    At(WreckersCamp, (-3, -4)),
                    &[Bandit, BanditArcher],
                ),
                look(
                    "Search the goods",
                    Clue::Box,
                    At(WreckersCamp, (4, -3)),
                    "A sewing box. The thread is sorted by colour, and the place for the thimble is empty. Next to it stand eleven others, twelve, twenty. Walking sticks. Children's shoes, tied together in pairs.",
                ),
                find(
                    "Read the list on the barrel",
                    Clue::Papers,
                    At(WreckersCamp, (4, 2)),
                    "The ink on the last page is still wet. Somebody keeps very tidy books here.",
                    MarigoldLedger,
                ),
            ],
        ),
        stage(
            "The ledger has an entry from today. Read it. It leads to the Smugglers' Hole, west of Greywater.",
            &[
                Fight(
                    "Defeat the guards",
                    Cave(SmugglersHole, 2),
                    &[Bandit, Bandit, BanditArcher],
                ),
                Talk(
                    PiranInChains,
                    &[
                        You("Piran! Hold still, I will get you out of these chains."),
                        Them(
                            "You. I wanted to write to you. Jennet says that you did not know. I say so, too. We have agreed on that. Say that it is true.",
                        ),
                        You("It is true. Where is Jennet?"),
                        Them(
                            "In the back, with the old ones. She sings to them. Go and get the captain. She counts us in the evening and is so friendly about it. She asks if the chains rub. Two hundred and six, she says. You are in her book as well, you know. Under 'expenses'.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Two hundred and six people are in the ledger, and you have spoken for the ship yourself. Captain Carrow is standing on the quay of Greywater, as friendly as ever. Decide how much you let her know.",
            &[Decide(
                Carrow,
                &[
                    Them(
                        "There is my honest face! I was just thinking of you. I have one more berth. It is a small one, but it would just fit you.",
                    ),
                    You("And does it cost nothing?"),
                    Them(
                        "Not a thing. My mother always said that one must not leave anybody standing on the pier. Will you come? We are loading at the Leaning Stones this evening, north of the city. It is quieter there.",
                    ),
                ],
                &[
                    reply(
                        "I have been in the cave. Piran was going to write to me.",
                        "Ah. What a shame. The smiths always fetch the most. Do you know what we never had on that pier, my mother and I? A price. It would have been so much easier.",
                        To::Stage(5),
                    ),
                    reply(
                        "This evening, at the Leaning Stones. I will be there.",
                        "I knew it! Do not bring much. They never need much, over there.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Captain Carrow has let go of the rope and drawn her cutlass, in the middle of the city.",
            &[Betrayal(Carrow, TurnedBlade, &[], Flight)],
            To::Stage(9),
        ),
        stage(
            "Captain Carrow is waiting at the Leaning Stones, north of Greywater, with chains under a blanket. Go there. She believes that you believe her.",
            &[Talk(
                CarrowAtStones,
                &[
                    Them(
                        "On time, and alone. I like you so much. Would you put your weapon over there? It is only for the crossing. Somebody always falls on something.",
                    ),
                    You("Two hundred and six. I make it two hundred and seven."),
                    Them(
                        "So you can read. I did say that they should not put the barrel so close to the path. Well, love. Then the hard way. Try not to hit the face, boys, that one is worth gold.",
                    ),
                ],
            )],
        ),
        stage(
            "Captain Carrow and her men want to take you alive.",
            &[Betrayal(
                CarrowAtStones,
                TurnedBlade,
                &[Bandit, Bandit],
                Death,
            )],
        ),
        stage_to(
            "Carrow is dead. Jennet has gone back to Reedham. Visit her.",
            &[Talk(
                Jennet,
                &[
                    You("I told you that I believed her. I am sorry."),
                    Them(
                        "I asked you, and you answered honestly. That was all right. It just was not true. Is that my thimble?",
                    ),
                    You("She gave it to me. For my good deed."),
                    Them(
                        "Then give it here. And now listen to me. Piran can steer, he says, and the ship is empty. It is a good ship. We have talked about it. There are two hundred and six people to bring back. Your berth would cost nothing.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Captain Carrow has run from the quay, and not alone. A boat is waiting for her at the Leaning Stones, north of Greywater. Piran has seen whom she took with her.",
            &[Decide(
                CarrowAtStones,
                &[
                    Them(
                        "That is close enough, love! Jennet does not swim. None of them do, it is the first thing I ask. She has a stone tied to her foot, and I have got one hand on the rope.",
                    ),
                    You("It is over, Carrow. Everybody in the city has seen you."),
                    Them(
                        "Then I need a new city. They all need somebody who takes people along. I will row out, and when I am past the sandbank, I will let her go. My word on it. You have always believed me.",
                    ),
                ],
                &[
                    reply(
                        "Row. But she stays here, on the stones.",
                        "See? You can be reasoned with. There you are, Jennet, back on your pier. Tell them that I looked down.",
                        To::End(1),
                    ),
                    reply(
                        "Jennet! Your scissors!",
                        "What scissors? She has only got that silly sewing... You little witch, that was my good rope!",
                        To::Stage(10),
                    ),
                ],
            )],
        ),
        stage_to(
            "Jennet has cut the rope and is out of reach. Captain Carrow is standing with her back to the water.",
            &[Betrayal(CarrowAtStones, TurnedBlade, &[], Death)],
            To::Stage(8),
        ),
    ],
    endings: &[
        ending(
            "The Marigold sails again, under a smith who gets seasick and a widow who keeps the book. She writes down who has come home. They are at forty-one.",
            280,
            460,
        ),
        ending(
            "Jennet is mending nets in Reedham again, and Piran has raised the Marigold's anchor to go and look for the others. Far down the coast, a friendly captain has three empty berths and a bad conscience.",
            200,
            340,
        ),
    ],
    company: &[
        ally(PiranInChains, 5, 5, &["That is for the candle holders!"]),
        ally(
            PiranInChains,
            7,
            7,
            &["I was behind the third stone. I am with you!"],
        ),
        ally(
            PiranInChains,
            9,
            10,
            &[
                "She has got Jennet. I saw them go through the north gate.",
                "Jennet has her sewing box with her. She would not let go of it.",
                "I want to write only one letter in my life, and it is going to be a good one.",
            ],
        ),
    ],
    ..SIMPLE
};

pub const A_KEY_FOR_YASMIN: Quest = Quest {
    title: "A Key for Yasmin",
    genre: Genre::Rescue,
    giver: Firouz,
    level: 7,
    offer: &[
        Them(
            "You there! You have a weapon, and I have gold. They have taken my daughter. My Yasmin. Nine days ago, from the middle of my own caravan. She is afraid of the dark, do you understand? She is twenty-four and sleeps with a lamp.",
        ),
        You("Who took her?"),
        Them(
            "The raiders from the dunes. They want the key to my vault. Forty years of work. They can have it. But they will kill her as soon as they hold it in their hands. I am a merchant, I know what a seller without goods is worth.",
        ),
        You("So you want her back before you pay."),
        Them(
            "I want her back. In any order. Her maid Shadi was there, she is at the Oasis of Salim and does not stop shaking.",
        ),
    ],
    accept: "I will bring her back to you.",
    stages: &[
        stage(
            "Raiders have abducted Yasmin, the daughter of the merchant Firouz. Question her maid Shadi at the Oasis of Salim, west of Qaresh, and look at what is left of the caravan at Caravan's End, further west.",
            &[
                Talk(
                    Shadi,
                    &[
                        You("You were with Yasmin when they came?"),
                        Them(
                            "I was lying under the wagon. I only saw feet. They ran past the silk, and past the spices, straight to her.",
                        ),
                        You("Did she scream?"),
                        Them(
                            "She called out. She called, 'the left one first'. I have thought about it every night. I suppose that one says strange things when one is afraid. She is so good to me. She has given me all her rings, on the evening before.",
                        ),
                    ],
                ),
                look(
                    "Look at Yasmin's wagon",
                    Clue::Box,
                    At(CaravansEnd, (-4, -4)),
                    "The door has an iron bolt, on the inside. It is undamaged, and it has been pushed back. Yasmin's lamp is on the shelf. It is full to the brim, and the wick has never been lit.",
                ),
            ],
        ),
        stage(
            "The raiders live in the Dune Raiders' Camp, north of the Oasis of Salim. Look for traces of Yasmin.",
            &[
                Fight(
                    "Defeat the raiders on guard",
                    At(DuneRaidersCamp, (0, -4)),
                    &[Bandit, Bandit, BanditArcher],
                ),
                find(
                    "Search the largest tent",
                    Clue::Papers,
                    At(DuneRaidersCamp, (4, 3)),
                    "The best carpet in the camp, and a mirror. There is a plan of a house in Qaresh on the table. The guards are marked on it, with their names and with the hour at which each of them gets tired.",
                    PlanOfTheHouse,
                ),
            ],
        ),
        stage(
            "Yasmin was not at the camp, but tracks lead to the Bones of the Giant, in the far west. Somebody is being held there.",
            &[Talk(
                YasminAtBones,
                &[
                    Them(
                        "Who is there? Are you from my father? Oh, please, the knot, it is so tight. They have gone for water. There were ten of them, and I have counted every step.",
                    ),
                    You("You are free. Come, I will take you home."),
                    Them(
                        "No! They have a man in our house. If I come back without the key being paid, he kills my father that same night. I have heard them say it. Please. You have to fetch the key. Tell him 'pomegranate', then he will know that it is from me.",
                    ),
                    You("And where do I bring it?"),
                    Them(
                        "To the Temple of the Buried Sun, in the east. I will hide there. You are the first person in nine days who has not lied to me. I will not forget that.",
                    ),
                ],
            )],
        ),
        stage(
            "Yasmin says that one of the raiders is in her father's house, and that Firouz dies if the ransom is not paid. Get the key from Firouz in Qaresh. The word is 'pomegranate'.",
            &[Receive(
                Firouz,
                &[
                    You("She is alive. She says, 'pomegranate'."),
                    Them(
                        "Pomegranate! When she was small, I hid one for her in the vault every year on her birthday. Nobody else knows that. Is she eating? Has she got a lamp?",
                    ),
                    You(
                        "She wants the key. Somebody in your house is supposed to be working for the raiders.",
                    ),
                    Them(
                        "In my house? I have known them all for twenty years. But if she says so. Take it. Take it! What should I do with a vault? I only ever filled it for her.",
                    ),
                ],
                VaultKey,
            )],
        ),
        stage(
            "You have the key to Firouz's vault. Yasmin is waiting at the Temple of the Buried Sun, east of Qaresh.",
            &[Decide(
                YasminAtTemple,
                &[
                    Them(
                        "You have it. I can see it in your walk. He did not hesitate at all, did he? He never does. He cries and pays. Give it to me.",
                    ),
                    You("Your rope marks are gone."),
                    Them(
                        "Are they? It is the good oil. Do not look at me in that way. You have done everything right. Just hold out your hand.",
                    ),
                ],
                &[
                    reply(
                        "Here. Take it, and let us go home.",
                        "Home. Twenty-four years in a box with a lamp, and every year a pomegranate. Thank you. You were really very nice. Boys? The left one first.",
                        To::Stage(5),
                    ),
                    reply(
                        "The bolt was on the inside, Yasmin. You opened the door yourself.",
                        "So somebody does look at bolts, after all. I had planned this for three years. He would have put a new lamp into a new wagon, and I would have gone on sitting in it. I am sorry that it is you.",
                        To::Stage(6),
                    ),
                    reply(
                        "I know what you are doing. What is my share?",
                        "Oh! That is a surprise. A third, and you go back and tell him that I died bravely. He will believe it from you. He loves to cry.",
                        To::Stage(8),
                    ),
                ],
            )],
        ),
        stage_to(
            "Yasmin has the key, and behind you her raiders have climbed down from the columns.",
            &[Betrayal(
                YasminAtTemple,
                TurnedArcher,
                &[Bandit, Bandit, BanditArcher],
                Surrender,
            )],
            To::Stage(9),
        ),
        stage_to(
            "Yasmin had hoped that she would not need the bow. Her raiders are not here yet.",
            &[Betrayal(YasminAtTemple, TurnedArcher, &[Bandit], Surrender)],
            To::Stage(9),
        ),
        stage(
            "Firouz is waiting in Qaresh, with a lamp in the window. Decide what he should know about his daughter.",
            &[Decide(
                Firouz,
                &[Them(
                    "You are alone. No. Do not say it yet. Let me sit down first. So. Was she afraid?",
                )],
                &[
                    reply(
                        "No. She led them, Firouz. She planned all of it herself.",
                        "She planned it? Three years? With the guards, and the hours? So she did listen, when I explained the business to her. I always thought that she was bored. My clever girl. Go now, please.",
                        To::End(0),
                    ),
                    reply(
                        "No. She was very brave, and it was quick.",
                        "Brave. Yes. She was always brave, only in the dark she was not. I shall leave the lamp burning. It does not cost much. Thank you for staying with her.",
                        To::End(1),
                    ),
                ],
            )],
        ),
        stage_to(
            "You have made a bargain. Tell Firouz in Qaresh what Yasmin wants him to hear.",
            &[Talk(
                Firouz,
                &[
                    You("She is dead. She died bravely."),
                    Them("And the key? No, never mind the key. Did she say anything?"),
                    You("She said, 'pomegranate'."),
                    Them(
                        "She thought of me. You cannot know what that means. They have emptied the vault, last night, all of it. They only left something lying in the middle. I thought that it was from you. A pomegranate. It is so kind of you.",
                    ),
                ],
            )],
            To::End(2),
        ),
        stage(
            "Yasmin has dropped her bow. She is kneeling in the sand and has turned her face to the light. Decide what happens to her.",
            &[Decide(
                YasminAtTemple,
                &[
                    Them(
                        "All right. All right! You have won. Do whatever you like, but do not bring me back to that house. Nine nights I slept under the sky. Without a lamp. I was not afraid for a single moment.",
                    ),
                    You("He would have given you everything."),
                    Them("He did. Everything except the door."),
                ],
                &[
                    reply(
                        "Then tell him that. To his face. I will stand next to you.",
                        "He will cry. And he will offer me a bigger house. And then... I have never got further than that, in my head. Good. But I walk in front.",
                        To::End(3),
                    ),
                    reply(
                        "Go. Leave the key here, and do not come back.",
                        "You are letting me... There. The key. What will you tell him? No. Do not say it. He will believe whatever you say, he is like that.",
                        To::Stage(7),
                    ),
                    reply(
                        "Too many people are dead for that.",
                        "I never counted them. I see. That is what he always said about the business: one has to count everything.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Firouz has sold the vault and explains the business to other people's daughters now. He lets them open the doors themselves.",
            320,
            560,
        ),
        ending(
            "In Qaresh, a lamp burns in a window every night. Nobody has had the heart to ask Firouz for whom.",
            360,
            520,
        ),
        ending(
            "The raiders of the dunes have a new leader, and she pays on time. Your third was delivered in a fruit basket.",
            700,
            200,
        ),
        ending(
            "Firouz cried. Then he listened, for a whole night, and the lamp burned down without anybody noticing. The sign above the shop in Qaresh bears two names now. Hers comes first.",
            340,
            600,
        ),
    ],
    road: &[meet(
        1,
        Attack(
            "Raiders! One of them shouts: 'The left one first!'",
            &[Bandit, Bandit],
        ),
    )],
    ..SIMPLE
};

pub const THREE_KEYS: Quest = Quest {
    title: "Three Keys",
    genre: Genre::Treasure,
    giver: Quirin,
    level: 8,
    offer: &[
        Them(
            "Can you cook? No? Thank heavens, we have somebody for that already. Quirin, doctor of dead languages, dismissed twice. Under the Monks' Ossuary lies a treasury with three locks. I know where the keys are.",
        ),
        You("And why are you telling me?"),
        Them(
            "Because I have bad eyes, a sellsword who never says a word and a cook who never stops talking. What I lack is somebody who comes back out of a hole. We divide by four. I have it in writing, I adore things in writing.",
        ),
        You("Do you trust the other two?"),
        Them("Hark frightens me. But Tilly makes dumplings. One has to begin somewhere."),
    ],
    accept: "Four parts, then. I am in.",
    stages: &[
        stage(
            "Quirin, a dismissed scholar, is looking for the treasury of the monks. Get to know the others in Cloudrest: Hark, the sellsword, and Tilly, the cook.",
            &[
                Talk(
                    Hark,
                    &[
                        You("We are going to travel together."),
                        Them("Hm."),
                        You("Is there anything that I should know?"),
                        Them(
                            "Sleep with your back to something. I do not know these people. I do not know you, either. Somebody went through my bag last night and folded everything again. Neatly.",
                        ),
                    ],
                ),
                Talk(
                    Tilly,
                    &[
                        You("You are the cook?"),
                        Them(
                            "Cook, seamstress, doctor and mother of the company! Sit down, you are as thin as a rake. Do not mind Hark, he had a bad childhood. He told me about it. Well, no, he did not, but one can see it.",
                        ),
                        You("Have you known Quirin for long?"),
                        Them(
                            "For three weeks, and already I cut his meat for him. He is as blind as a mole without his glasses, the poor dear. He tells me everything. Here, take a dumpling. Take two!",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The first key lies in the Howling Den, north of Cloudrest. Get it.",
            &[
                Fight(
                    "Drive off the pack",
                    At(HowlingDen, (-1, -4)),
                    &[Wolf, Wolf, Wolf],
                ),
                find(
                    "Search the monk's bones",
                    Clue::Bones,
                    At(HowlingDen, (3, 2)),
                    "A monk, long dead, curled up like a child. The iron key hangs around his neck, and his hand is closed around it. The wolves have gnawed on everything else.",
                    IronKey,
                ),
            ],
        ),
        stage(
            "You have the first key. The company is camping at the Frozen Falls, north of Highspire.",
            &[
                look(
                    "Go to Quirin's tent",
                    Clue::Body,
                    At(FrozenFalls, (-4, 3)),
                    "Quirin is lying on his blanket, and Hark's knife is sticking in his chest. There is hardly any blood. He was dead before the knife came. His glasses are on his nose, upside down. Next to him stands a cup. It has been washed.",
                ),
                Talk(
                    HarkAtFalls,
                    &[
                        You("That is your knife."),
                        Them("Yes."),
                        You("Is that all?"),
                        Them(
                            "It has been gone since Cloudrest. I said that somebody went through my bag. If I had wanted to kill him, then he would be lying on his face, and you would never have found a knife. Believe it or not. I am going to sleep with my back to the rock.",
                        ),
                    ],
                ),
                Talk(
                    TillyAtFalls,
                    &[
                        You("What happened here?"),
                        Them(
                            "I only went for water! And when I came back, he was lying there, and that brute sat by the fire and ate. My dumplings! Oh, the poor dear, and he had said it was the best evening of his life.",
                        ),
                        You("Did he say anything about the keys?"),
                        Them(
                            "That the second one is in the Echo Caverns, right at the back. He had just told me. I will not stay alone with Hark. I will go ahead to the ossuary and hide. Do be careful, sweetheart. Have you eaten?",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Quirin is dead, with Hark's knife in his chest. The second key lies deep in the Echo Caverns, south-east of the Frozen Falls.",
            &[
                Fight(
                    "Fight your way through",
                    Cave(EchoCaverns, 2),
                    &[Spider, Spider, Wight],
                ),
                find(
                    "Look at the altar",
                    Clue::Glint,
                    Cave(EchoCaverns, 4),
                    "A bronze key on a stone table. It has company: Quirin has been here before you, half blind, on his own, with a candle. He has left a letter under it, for the one who comes back out of holes.",
                    QuirinLetter,
                ),
            ],
        ),
        stage(
            "You have two keys and a letter from a dead man. Read it, and think of everything that you have seen in the tent. Tilly is waiting at the Monks' Ossuary, south-east of Cloudrest, with the third key.",
            &[Decide(
                TillyAtOssuary,
                &[
                    Them(
                        "Sweetheart! Quick, come here to me. Hark is down there. He followed me, I have hit him on the head with the ladle and tied him up. I have got the third key! It was under his shirt. Give me yours, I have such small hands, I will unlock it.",
                    ),
                    You("Did Quirin sleep with his glasses on?"),
                    Them(
                        "What a question. Always, the poor dear. I put them on his nose for him myself.",
                    ),
                ],
                &[
                    reply(
                        "Poor Tilly. Here are the keys. I will keep an eye on Hark.",
                        "You are a treasure. Turn round, then, and watch him closely. Closer. There is somebody standing behind him, do you see? They are always so cold, these monks. But they do as they are told.",
                        To::Stage(5),
                    ),
                    reply(
                        "You put them on upside down. And you washed the cup.",
                        "Did I? Oh, how silly of me. One wants to leave everything nice. Thirty-one kitchens, and nobody ever looked at the washing-up. And I had made dumplings for you.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Tilly rang the dead out of their niches with her ladle, and Hark is lying between them with his hands tied.",
            &[Betrayal(TillyAtOssuary, TurnedMage, &[Wight, Wight], Death)],
            To::Stage(7),
        ),
        stage_to(
            "Tilly has put down the ladle and wiped her hands on her apron. She does not look like a cook any more.",
            &[Betrayal(TillyAtOssuary, TurnedMage, &[], Death)],
            To::Stage(8),
        ),
        stage_to(
            "Tilly is dead, but the monks reached Hark first. Open the treasury.",
            &[look(
                "Open the three locks",
                Clue::Box,
                At(MonksOssuary, (4, 4)),
                "Inside there is gold, not much, and a shelf with four places. Quirin's contract is in your bag: divided by four. You lay three parts next to Hark. He has his back to the wall. Somebody must have pushed him there, or he did it himself.",
            )],
            To::End(1),
        ),
        stage_to(
            "Tilly is dead. Hark is sitting against the wall of the ossuary, with a bump on his head.",
            &[Talk(
                HarkAtOssuary,
                &[
                    Them("Hm."),
                    You("She poisoned him. She would have done the same to us."),
                    Them(
                        "I know. I never ate the dumplings. I told nobody. That was wrong. I thought, it is none of my business. Then he lay there.",
                    ),
                    You("There is gold for two."),
                    Them(
                        "For four. He had it in writing. He has a sister, she cleans at the university. I will bring it to her. I will tell her something about him. I am not good at it. Could you come along?",
                    ),
                ],
            )],
            To::End(0),
        ),
    ],
    endings: &[
        ending(
            "Hark told Quirin's sister about the best evening of his life. It took him an hour, and he used forty words. She has kept the contract.",
            420,
            620,
        ),
        ending(
            "The gold was divided by four. One part went to a cleaning woman at the university, one bought a stone for a man whose surname nobody knew.",
            300,
            560,
        ),
    ],
    company: &[
        ally(
            Hark,
            1,
            1,
            &[
                "Hm.",
                "My knife is gone. Since yesterday. I am only saying it.",
                "You walk well. Quirin walks like a cupboard.",
            ],
        ),
        fellow(
            Tilly,
            1,
            1,
            &[
                "Is it far? I have packed dumplings for everybody!",
                "Thirty kitchens I have worked in. They were all so sad when I left. Well, those who still could be.",
                "Hark is looking at me again. Do you not think that he looks at people strangely?",
            ],
        ),
    ],
    road: &[meet(
        3,
        Runner(
            HarkAtFalls,
            &[
                Them("Hm. Wait. You walk fast."),
                You("Did you follow me?"),
                Them(
                    "Yes. I am no good at talking. So. There was a cup. Somebody washed it. I do not wash cups. That is all.",
                ),
                You("Why did you not say so at the camp?"),
                Them("You did not ask about the cup. You asked about the knife. Everybody does."),
            ],
        ),
    )],
    ..SIMPLE
};

pub const SUPPER_AT_THE_LAST_LANTERN: Quest = Quest {
    title: "Supper at the Last Lantern",
    genre: Genre::Mystery,
    giver: Severin,
    level: 8,
    offer: &[
        Them(
            "Have you come up by the western road? Did you see a man with a lute? Curly hair, laughs at his own jokes? My brother Linus. He wanted to be here for my birthday. That was in autumn.",
        ),
        You("The road is dangerous."),
        Them(
            "That is what the watch says. Toll takers, they say, or the cold. But he wrote to me from Last Lantern, that is the last hamlet before the climb. 'The old woman cooks like mother.' He was only one day away from me.",
        ),
        You("And nobody saw him after that?"),
        Them("Nobody. I have asked everybody. Everybody tells me about the soup."),
    ],
    accept: "I will go and ask about more than the soup.",
    stages: &[
        stage(
            "Severin's brother Linus disappeared on the western road to Highspire. His last letter came from Last Lantern, far in the south-west. Talk to the old couple there, Adelind and Poldi.",
            &[
                Talk(
                    Adelind,
                    &[
                        Them(
                            "Is somebody there? You must speak, dear, my eyes have been gone for years. Come in out of the cold. I have soup on the fire, I always have soup on the fire.",
                        ),
                        You("I am looking for a man with a lute. Linus."),
                        Them(
                            "The one who laughed! Oh, he sang for me until midnight. And in the morning he was gone, without a goodbye. They all are. Poldi says that young people are like that nowadays. It makes me a little sad, I must say.",
                        ),
                    ],
                ),
                Talk(
                    Poldi,
                    &[
                        You("Do you remember a man with a lute?"),
                        Them(
                            "I do. I lit his way myself, up to the bend. He went off in the dark, whistling. I told him, wait for the morning. They never listen.",
                        ),
                        You("Your wife says that all of them leave without a goodbye."),
                        Them(
                            "I do not wake her. She sleeps so badly. We have been married for fifty-two years, you know. I would do anything for that woman. Go and ask the toll takers, they have their camp in the north-east. But be careful. I would hate it if something happened to you.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Poldi suspects the toll takers, who have their camp north-east of Last Lantern. One of them, Gils, has run away from there and is hiding at the Monks' Ossuary, further east.",
            &[Talk(
                Gils,
                &[
                    You("Your people rob travellers on the western road."),
                    Them(
                        "We used to! We take a toll. Nobody has come up that road for a year who still had anything. Or who was still walking. We have even lost three of ours there. They only wanted to warm themselves. They talked about some soup.",
                    ),
                    You("Do you want to say that somebody else is robbing them?"),
                    Them(
                        "I say that I am a robber, and I am afraid of that road. Something is buried in the snow behind the last lamp. Our dog brought me a hand. It had been washed.",
                    ),
                ],
            )],
        ),
        stage(
            "Robbers are afraid of the road to Last Lantern. Dig in the snow there, behind the last lamp.",
            &[
                look(
                    "Dig behind the last lamp",
                    Clue::Bones,
                    At(LastLantern, (6, 5)),
                    "A lute without strings. Underneath there are boots, in pairs, greased against the wet. Forty pairs. They all stand in a row with their toes towards the house, as if somebody were expected back.",
                ),
                find(
                    "Look at what is hidden under the sill",
                    Clue::Papers,
                    At(LastLantern, (-6, 4)),
                    "A guest book. One hand has written down what the guests said, a wavering one, by touch. Another hand has added something in the margin, small and tidy, for every single guest.",
                    GuestBook,
                ),
            ],
        ),
        stage(
            "Forty pairs of boots, and a guest book in two different hands. Read it. Poldi has seen you dig. Talk to him.",
            &[Talk(
                Poldi,
                &[
                    Them(
                        "Quiet, please. She is asleep. So you have found it. I am glad. I am so glad that it is over. It is not her fault, you must believe me. She does not know what is in the pot.",
                    ),
                    You("Then who does it?"),
                    Them(
                        "There is something under the barn, in the old cellar. It came in the hungry winter. It makes me do it. I have the key. If you kill it, then it is over, and she never has to know. Please. I am an old man. I cannot do it by myself.",
                    ),
                    You("Show me the cellar."),
                    Them(
                        "Wait until dark. Come to the edge of the hamlet, over there. And eat something beforehand. You will need it.",
                    ),
                ],
            )],
        ),
        stage(
            "Poldi says that something in the cellar forces him to murder. He wants to take you there. Meet him at the edge of Last Lantern.",
            &[Decide(
                PoldiAtCellar,
                &[
                    Them(
                        "Here it is. Just lift the hatch, and then down the ladder. I will hold the lamp for you, like for the others. Mind your head.",
                    ),
                    You("There is no lock on this hatch, Poldi. What did you need a key for?"),
                    Them("Did I say key? One gets old. After you. It is only eleven steps."),
                ],
                &[
                    reply(
                        "There is nothing down there, is there? There is only you.",
                        "In the hungry winter, she weighed no more than a bird. She cried because she had nothing to offer to anybody. Then somebody knocked. She was so happy that evening. She has never been hungry since. I would do it again, every one of them.",
                        To::Stage(5),
                    ),
                    reply(
                        "Hold the lamp steady. I am going down.",
                        "That is right. Nice and slowly. You are a good weight. Forgive me. She is so looking forward to having company tomorrow.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Poldi has blown out the lamp. He has done this forty times.",
            &[Betrayal(PoldiAtCellar, TurnedBlade, &[], Death)],
            To::Stage(7),
        ),
        stage(
            "Poldi has struck at you from behind and missed by a hand's breadth. What he threw into the cellar has heard the noise, and is climbing up.",
            &[Betrayal(PoldiAtCellar, TurnedBlade, &[Wight, Wight], Death)],
        ),
        stage(
            "Poldi is dead. Adelind is standing at the door of Last Lantern and listens into the dark.",
            &[Decide(
                Adelind,
                &[Them(
                    "Poldi? Is that you? No. That is not his step. You are the kind one from before. It is so quiet out there. Where is my husband, dear?",
                )],
                &[
                    reply(
                        "He is dead, Adelind. And you have to know what was in the pot.",
                        "I have cooked all my life, child. Do you think that I do not know what I am stirring? I told myself that it was venison. Every evening, I told it to myself. Would you put out the fire, please? I do not want to smell it any more.",
                        To::Stage(8),
                    ),
                    reply(
                        "He went up the road, in the dark. Without a goodbye.",
                        "Without waking me. Yes. He never wakes me. Then I shall keep the soup warm for him. Are you hungry, dear? No? Nobody is, today.",
                        To::Stage(9),
                    ),
                ],
            )],
        ),
        stage_to(
            "Adelind knew. Tell Severin at the gate of Highspire what became of his brother.",
            &[Talk(
                Severin,
                &[
                    You(
                        "Linus is dead. He sang for an old woman until midnight, and she liked it very much.",
                    ),
                    Them("He would have wanted to know if she laughed at the jokes."),
                    You("She did."),
                    Them("And what was it, in the end? The toll takers? The cold?"),
                    You("The soup."),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Adelind is waiting for her husband. Tell Severin at the gate of Highspire what became of his brother.",
            &[Talk(
                Severin,
                &[
                    You("Your brother was murdered at Last Lantern. The man who did it is dead."),
                    Them(
                        "The old man? He wrote to me! He wrote how sorry he was, and that Linus had such a fine voice. And the old woman?",
                    ),
                    You("She is blind. She is keeping the soup warm."),
                    Them(
                        "Somebody has to go and see to her, then. Somebody has to cook something else for her. I suppose that I have nothing on until spring.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The fire at Last Lantern is out. Adelind was found in the morning, next to a grave that she had dug with her hands. She had taken his boots off him and greased them.",
            320,
            620,
        ),
        ending(
            "A man from Highspire now lives at Last Lantern. He cooks badly. The old woman says so, too, and asks for a second helping.",
            320,
            640,
        ),
    ],
    company: &[fellow(
        Gils,
        2,
        2,
        &[
            "I am only coming along because it is worse alone. I will show you where, and then I am gone.",
            "If anybody offers us soup, I shall scream.",
            "Our dog will not go near that house. He eats everything. Everything.",
            "There, the last lamp. Somebody lights it every evening. For whom, if nobody ever comes through?",
        ],
    )],
    ..SIMPLE
};

pub const ONE_OF_THEM_IS_LYING: Quest = Quest {
    title: "One of Them Is Lying",
    genre: Genre::Intrigue,
    giver: Thekla,
    level: 9,
    offer: &[
        Them(
            "Halt. You have arms, and you do not wear a uniform. I need exactly that. Sergeant Thekla Brand. I am taking a prisoner to the gallows, and I have run out of soldiers.",
        ),
        You("What has he done?"),
        Them(
            "Poisoned the garrison of the Broken Fort. Nineteen people, at supper. My people. Lorcan Reed, the quartermaster. He says it was me.",
        ),
        You("And was it you?"),
        Them(
            "You ask that as if you would know a lie if you heard one. Talk to him. He is tied to a post at the Herder's Hut. Everybody who talks to him believes him. I want somebody to talk to him and then go and look all the same.",
        ),
    ],
    accept: "I will talk to him, and then I will go and look.",
    stages: &[
        stage(
            "Nineteen soldiers were poisoned in the Broken Fort. Sergeant Thekla accuses the quartermaster Lorcan, and he accuses her. Talk to him at the Herder's Hut, north-west of Ironmoor.",
            &[Talk(
                Lorcan,
                &[
                    Them(
                        "Let me guess. She has told you that everybody believes me. It is clever, is it not? Now you will distrust me just because I am convincing.",
                    ),
                    You("Did you poison them?"),
                    Them(
                        "I ate at the same table. I was sick for three days. Who was not sick? The sergeant. Who had the key to the cider store? The sergeant. Who burnt papers in the yard the morning after? I lay on the ground and watched her do it.",
                    ),
                    You("Why should she do that?"),
                    Them(
                        "Ask her about her brother. I do not want you to free me. I want you to go there and look into the cask with the sweet apples. Then decide. I will wait here. I have little choice.",
                    ),
                ],
            )],
        ),
        stage(
            "Both of them want you to look around the Broken Fort, far to the south beyond the Sky Altar.",
            &[
                look(
                    "Examine the casks",
                    Clue::Box,
                    At(BrokenFort, (-4, -4)),
                    "Three casks of cider, two sour and one sweet. The sweet one stinks of bitter almonds. There are nineteen cups on the ground. The twentieth stands on the shelf, and it is dusty.",
                ),
                look(
                    "Look at the ashes in the yard",
                    Clue::Ashes,
                    At(BrokenFort, (3, -6)),
                    "Letters, burnt in a hurry. On one scrap a line has survived: '... cannot stay with the company, Thekla, please do not report me, you are my sister ...'",
                ),
                find(
                    "Search the store room",
                    Clue::Papers,
                    At(BrokenFort, (5, 3)),
                    "The store book has been kept with great care. The entries lean to the left. Only on the last page, somebody has torn something out and then gone on writing as if nothing had happened.",
                    StoreBook,
                ),
            ],
        ),
        stage(
            "Thekla burnt letters from her brother, who has deserted. He is hiding with the other deserters in their camp, north of Ironmoor. Wob, the cook of the fort, has got away to Longgrass Farm in the south.",
            &[
                Talk(
                    Wob,
                    &[
                        You("You were the cook at the Broken Fort."),
                        Them(
                            "I do not cook any more. I do not even eat in company. They sang, and then they stopped singing, one after another, from left to right.",
                        ),
                        You("Who tapped the cask?"),
                        Them(
                            "The quartermaster. He always does, he is such a generous man. He raised his cup to us. I do not remember that he drank. And the sergeant was on the wall. She never eats before the others have finished.",
                        ),
                        You("Was Lorcan sick as well?"),
                        Them(
                            "He lay on the ground. But he had folded his coat under his head first.",
                        ),
                    ],
                ),
                Fight(
                    "Get past the sentries of the deserters",
                    At(DesertersCamp, (0, -5)),
                    &[Bandit, BanditArcher],
                ),
                find(
                    "Search the brother's tent",
                    Clue::Papers,
                    At(DesertersCamp, (-4, 3)),
                    "Thekla's brother is not here any more. He has left half of a letter behind. The writing leans to the left.",
                    HalfLetter,
                ),
            ],
        ),
        stage(
            "You have heard both of them, and you have a store book and half a letter. Compare them. Then return to the Herder's Hut and tell Thekla who of them is lying.",
            &[Decide(
                TheklaAtHut,
                &[Them(
                    "You were gone for a long time. Good. So you really looked. I have burnt my brother's letters. I would do it again. Everything else is as I told you. So? Do I hang him, or do you hang me?",
                )],
                &[
                    reply(
                        "You are lying. Untie him, Sergeant.",
                        "I see. He is very good. All right. I am tired, and I did say that I would listen. Here is the knife. Cut him loose yourself. I shall stand over there, and I shall not look.",
                        To::Stage(4),
                    ),
                    reply(
                        "He had folded his coat. Keep the rope tight.",
                        "The coat. Nineteen people, and it is the coat. Thank you. Stand behind me, please. He has been very quiet for the last hour, and I do not like it when he is quiet.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "You believe Lorcan. Cut his ropes at the Herder's Hut.",
            &[Talk(
                Lorcan,
                &[
                    You("You are free."),
                    Them(
                        "Thank you. I knew that you would look closely. That was the risk, you see. You looked very closely, and then you believed me anyway. The coat did not bother you?",
                    ),
                    You("What coat?"),
                    Them(
                        "They paid me two hundred a head. It is a good price, but one has to do the sums properly. Nineteen in the fort. The sergeant makes twenty. She did not even turn round, she trusted your judgement so much. And you make twenty-one.",
                    ),
                ],
            )],
        ),
        stage_to(
            "Lorcan is free, he has Thekla's sword, and there is blood on it already.",
            &[Betrayal(Lorcan, TurnedBlade, &[], Flight)],
            To::Stage(9),
        ),
        stage_to(
            "Lorcan had cut through his ropes long ago and was only waiting for the right moment. His friends have come for him as well.",
            &[Betrayal(
                Lorcan,
                TurnedBlade,
                &[Bandit, BanditArcher],
                Death,
            )],
            To::Stage(8),
        ),
        stage_to(
            "Lorcan is dead, and Thekla is lying by the fence of the Herder's Hut. She is still breathing.",
            &[Talk(
                TheklaAtHut,
                &[
                    You("I was wrong."),
                    Them(
                        "Yes. But you looked. It is more than the others did. Do not take that face with you, it does not help anybody.",
                    ),
                    You("I will get you to a doctor."),
                    Them(
                        "No. Sit down. I have to name them for you, all nineteen, so that somebody else knows the order. They always sang from left to right. Anders. Birk. Little Tom...",
                    ),
                ],
            )],
            To::End(1),
        ),
        stage_to(
            "Lorcan is dead. Talk to Thekla at the Herder's Hut.",
            &[Talk(
                TheklaAtHut,
                &[
                    Them(
                        "No gallows, then. I would have liked it to be read out. All nineteen names, in front of people. That is what I walked all this way for.",
                    ),
                    You("Then read them out. I am people."),
                    Them(
                        "You. Yes. All right. Would you stand up for it? Thank you. Anders. Birk. Little Tom, who was not little. They always sang from left to right.",
                    ),
                    You("And your brother?"),
                    Them(
                        "I am going to look for him now. And I shall report him. And then I shall wait with him until it is over. One can do both.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Lorcan has run to those who paid him, at the Deserters' Camp north of Ironmoor. Thekla is lying by the fence, and she has pointed after him.",
            &[Betrayal(
                LorcanAtCamp,
                TurnedBlade,
                &[Bandit, BanditArcher],
                Death,
            )],
            To::Stage(7),
        ),
    ],
    endings: &[
        ending(
            "Every year in autumn, a sergeant reads nineteen names aloud in the yard of the Broken Fort. Last year, a man without a uniform stood next to her.",
            380,
            720,
        ),
        ending(
            "You are the only one left who knows the order. Anders, Birk, little Tom. You catch yourself humming it on the road, from left to right.",
            300,
            640,
        ),
    ],
    company: &[ally(
        TheklaAtHut,
        6,
        6,
        &["Nineteen, Lorcan! I shall count them for you!"],
    )],
    road: &[meet(
        3,
        Runner(
            Wob,
            &[
                Them("Hey! Hey, you! I have run all the way, and I am not built for it."),
                You("Have you remembered something?"),
                Them(
                    "The cups. I washed them every evening, I know how many there were. Twenty. Nineteen on the ground, you say? Then ask yourself whose was still on the shelf. The sergeant has a tin one. She always has it on her belt.",
                ),
            ],
        ),
    )],
    ..SIMPLE
};
