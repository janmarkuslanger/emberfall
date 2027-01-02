//! The mercenaries of Ironmoor, who read the contract first.

use super::prelude::*;

pub const SIGN_HERE: Quest = Quest {
    title: "Sign Here",
    genre: Genre::Bounty,
    giver: Hauke,
    level: 5,
    offer: &[
        Them("Two arms, two legs. Can you read?"),
        You("Yes."),
        Them(
            "That puts you ahead of half of my people. We are looking for recruits. There is a contract, there is a job, and then we shall see whether there is a second job. Ilse has the paper.",
        ),
    ],
    accept: "Where do I sign?",
    stages: &[
        stage(
            "The Mercenaries' Guild of Ironmoor is hiring. Ilse, the quartermaster, has the contract. She is in the guild hall.",
            &[Receive(
                Ilse,
                &[
                    Them("Name, next of kin, size of boots. And here. Sign at the bottom."),
                    You("What does it say?"),
                    Them(
                        "You are asking me? Interesting. Most of them ask how much. It says what it says. I am not allowed to tell you more. I wrote it, so you can believe me that I would like to.",
                    ),
                ],
                MercenaryContract,
            )],
        ),
        stage(
            "You are under contract. Deserters are robbing the road north of Ironmoor. Attack their camp.",
            &[Fight(
                "Attack the deserters",
                At(DesertersCamp, (-3, -7)),
                &[Bandit, Bandit, BanditArcher],
            )],
        ),
        stage(
            "The road in the north is quiet again. Captain Hauke pays in the guild hall of Ironmoor.",
            &[Decide(
                Hauke,
                &[
                    Them("Three of them, clean work. Here is your pay, as agreed."),
                    Them(
                        "Is there anything that you would like to say about the contract? Anything at all?",
                    ),
                ],
                &[
                    reply(
                        "Clause seven. I pay for my own funeral, in advance?",
                        "HA! Ilse! Ilse, one has read it! That is the first one since spring. Double pay. Anybody can swing a sword. But whoever reads the small print comes home.",
                        To::End(0),
                    ),
                    reply(
                        "No. Everything is fine.",
                        "Everything is fine. Hm. Then I shall keep something back for your funeral. Clause seven. Do sit down and read it, now. Take your time. I shall wait for your face.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "You are a mercenary. Ilse has underlined your name in the book, twice. The others want you to read their letters to them.",
            240,
            300,
        ),
        ending(
            "You are a mercenary, and your funeral is paid for. It is going to be quite nice. There will be soup.",
            110,
            300,
        ),
    ],
    ..SIMPLE
};

pub const THE_WRONG_SIDE_OF_THE_BRIDGE: Quest = Quest {
    title: "The Wrong Side of the Bridge",
    genre: Genre::Delivery,
    giver: Hauke,
    requires: &[QuestId::SignHere],
    level: 8,
    offer: &[
        Them("An escort. One merchant, one chest, as far as Kestrel Ford. Easy money."),
        You("You are looking at me as if it were not."),
        Them(
            "He is paying too much. And he asked for somebody young. People who are afraid for their goods ask for somebody old. Gerhild goes with you. She is not young, and he was not pleased about it.",
        ),
    ],
    accept: "I will keep an eye on the chest. And on him.",
    stages: &[
        stage(
            "The merchant Wernher is paying a lot for an escort to Kestrel Ford. He is waiting in the guild hall of Ironmoor.",
            &[Talk(
                Wernher,
                &[
                    You("What is in the chest?"),
                    Them(
                        "Porcelain. Nine hundred gold's worth. It is insured. Not that this matters.",
                    ),
                    You("Is somebody after it?"),
                    Them(
                        "I do hope not! Although. If it came to that, you should run. Nobody would hold it against you. I have even put it in writing. Please do run.",
                    ),
                ],
            )],
        ),
        stage(
            "Take Wernher and his chest to Kestrel Ford, west of Ironmoor. Somebody is waiting there already.",
            &[Fight(
                "Defend the chest",
                At(KestrelFord, (-6, -6)),
                &[Bandit, Bandit, BanditArcher],
            )],
        ),
        stage(
            "The robbers knew exactly when you would come. The chest has burst open in the fight. Look at it.",
            &[find(
                "Look at the porcelain",
                Clue::Box,
                At(KestrelFord, (-5, -4)),
                "Stones. Round ones, from the river, each of them wrapped in straw with great care. One of the dead robbers has a purse on him, with the same merchant's knot as Wernher's own. They were not supposed to win. They were only supposed to be seen.",
                PaintedStones,
            )],
        ),
        stage(
            "Wernher wanted to be robbed. He has sat down on the other side of Kestrel Ford.",
            &[Decide(
                WernherAtFord,
                &[
                    Them("You did not run."),
                    You("You paid us to."),
                    Them(
                        "Everybody runs! I had the best porcelain in the country, and it went to the bottom of the sea, uninsured. So I insured some stones. Nobody was meant to be hurt. I asked for somebody young, because the young ones run so nicely.",
                    ),
                    Them(
                        "I have two daughters. Everybody says that, I know. I really do have them.",
                    ),
                ],
                &[
                    reply(
                        "You pay the guild what you owe it, and then you go home on foot.",
                        "With what... with the purse. Yes. And the coat. Do you want the coat? It is a good coat. I shall sell stones. Honest ones. People need stones.",
                        To::Stage(4),
                    ),
                    reply(
                        "You are coming back with us. The insurers want to talk to you.",
                        "In irons? Through the gate? Could we go by night? No. No, I suppose that I paid for daylight.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Wernher has paid what he had left. Report to Captain Hauke in Ironmoor.",
            &[Talk(
                Hauke,
                &[
                    You("He wanted us to run."),
                    Them(
                        "And you stayed, for a chest full of stones. That is the stupidest thing I have ever been proud of. Do you know what we sell? Not swords. We sell that we are still there afterwards.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Wernher is sitting in the cell. Report to Captain Hauke in Ironmoor.",
            &[Talk(
                Hauke,
                &[
                    Them(
                        "The insurers have sent a basket of fruit. A basket of fruit! Ilse has checked it for small print.",
                    ),
                    You("He has two daughters."),
                    Them(
                        "I know. They were here. I have given them his coat and some work in the kitchen. It is in the contract. I have just written it in.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "At Kestrel Ford, somebody sells stones now, smooth ones, each of them wrapped in straw. They are bought more often than one would think.",
            300,
            450,
        ),
        ending(
            "Wernher got two years. The guild's soup has been better since then. The younger daughter knows something about pepper.",
            340,
            450,
        ),
    ],
    company: &[
        ally(
            Gerhild,
            1,
            2,
            &[
                "He keeps looking over his shoulder. But he does not look frightened. He looks punctual.",
                "If it gets serious, stay close to the banner. I do not have it with me. Stay close to me.",
                "My mother wanted me to be a baker. One gets up just as early.",
            ],
        ),
        fellow(
            Wernher,
            1,
            2,
            &[
                "Porcelain! Carefully! Or not. As you like.",
                "You run well, do you? You look as if you would run well.",
                "It should be about here. I mean: it is a nice area.",
            ],
        ),
    ],
    ..SIMPLE
};

pub const BOTH_SIDES_PAID: Quest = Quest {
    title: "Both Sides Paid",
    genre: Genre::Intrigue,
    giver: Hauke,
    requires: &[QuestId::TheWrongSideOfTheBridge],
    level: 11,
    offer: &[
        Them(
            "I have a problem. Longgrass Farm has hired us against Windhollow. Sheep are disappearing.",
        ),
        You("And?"),
        Them(
            "And Windhollow has hired us against Longgrass Farm. Sheep are disappearing. Ilse was on holiday, I signed them both on the same day. By the contract, I have to attack myself on Thursday.",
        ),
        Them("Find me a way out that does not cost anybody's head. Mine first of all."),
    ],
    accept: "I will talk to both of them.",
    stages: &[
        stage(
            "Two sides have hired the guild against each other, because of the same sheep. Hear out Swantje at Longgrass Farm, south-east of Ironmoor, and Oyun in Windhollow, in the south-west.",
            &[
                Talk(
                    Swantje,
                    &[
                        You("You have hired the guild."),
                        Them(
                            "Nine sheep since the new moon. I find hoof prints, and in the morning there are riders on the hill, and they look down. What would you think?",
                        ),
                        You("Did you ask them?"),
                        Them("Ask them? They were on horses."),
                    ],
                ),
                Talk(
                    Oyun,
                    &[
                        You("You have hired the guild."),
                        Them(
                            "Eleven sheep. My riders keep watch on the hill every night. They see a light down at the farm, and somebody walking around with a fork. What would you think?",
                        ),
                        You("Did you ask them?"),
                        Them("They had a fork."),
                    ],
                ),
            ],
        ),
        stage(
            "Neither side has the sheep of the other. The tracks of something heavy lead south, to Grizzly Hollow.",
            &[
                Fight(
                    "Deal with the real thieves",
                    At(GrizzlyHollow, (-3, -5)),
                    &[Bear, Bear],
                ),
                look(
                    "Look around the hollow",
                    Clue::Bones,
                    At(GrizzlyHollow, (4, -4)),
                    "Wool, as deep as your ankles. Nine bells from Longgrass Farm, and eleven ribbons from Windhollow. They lie here quite peacefully, all mixed up. One ram is still alive. He is standing on a rock and looks offended.",
                ),
            ],
        ),
        stage(
            "Bears have taken the sheep of both sides. Captain Hauke has to decide what to tell the two of them. He is in the guild hall of Ironmoor.",
            &[Decide(
                Hauke,
                &[
                    Them("Bears. So I have been paid twice to fight a war against bears."),
                    You("And what do we do with the money?"),
                    Them(
                        "I could tell each of them that we have won. That would even be true. Ilse says that I should ask somebody with a conscience. I have asked around. It is you.",
                    ),
                ],
                &[
                    reply(
                        "Give both of them half back, and tell them the truth at one table.",
                        "At one table. With the fork? All right, without the fork. I shall bring the ram. Nobody can be angry when that ram looks at them.",
                        To::End(0),
                    ),
                    reply(
                        "Tell both of them that they have won. Then nobody has to apologize.",
                        "Two victories for the price of two. And both of them are going to be unbearable for a year. But alive. Ilse, two certificates, with a ribbon!",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Since then, a rider and a farmer keep watch on the hill together. They have little to say to each other. They have agreed on the ram, he belongs to both.",
            260,
            700,
        ),
        ending(
            "There is a certificate of victory on the wall at Longgrass Farm, and another one in Windhollow. It is better if nobody who has seen the one ever visits the other.",
            420,
            650,
        ),
    ],
    ..SIMPLE
};

pub const THE_COMPANY_THAT_DID_NOT_COME_BACK: Quest = Quest {
    title: "The Company That Did Not Come Back",
    genre: Genre::Mystery,
    giver: Hauke,
    requires: &[QuestId::BothSidesPaid],
    level: 14,
    offer: &[
        Them(
            "Do you hear that? No. You only hear it when the wind comes from the north-east. Drums.",
        ),
        You("Who is drumming?"),
        Them(
            "Nobody who is on our payroll. The herders say that somebody is standing guard on Khan's Mound. In our colours. And they ask for a password.",
        ),
        Them(
            "We have a First and a Second Company. I have been here for twenty years, and I have never asked why Ilse starts the next one at four.",
        ),
    ],
    accept: "I will ask for her.",
    stages: &[
        stage(
            "Somebody in the colours of the guild is standing guard on Khan's Mound, and there is no Third Company. Search the files in the guild hall of Ironmoor.",
            &[find(
                "Search the old files",
                Clue::Papers,
                Room(Ironmoor, GuildHall, 0, (-6, 2)),
                "Under 'T' there is a tin of tea. Under the tin lies a sheet of paper on which somebody has put down his cup for thirty-one years.",
                OrderOfTheThird,
            )],
        ),
        stage(
            "The Third Company was told to hold Khan's Mound, north-east of Ironmoor, until it was relieved. Nobody ever went.",
            &[Fight(
                "Get past the sentries",
                At(KhansMound, (-4, -9)),
                &[Wight, Wight, Wight],
            )],
        ),
        stage(
            "The sentries have let you through. Speak to their captain on Khan's Mound.",
            &[Talk(
                Odila,
                &[
                    Them("Halt. Password."),
                    You("Plum."),
                    Them(
                        "Correct. You are late. It is Thursday, is it not? We have had some losses. All of us, to be exact. But the mound is held. Nobody can say that the mound is not held.",
                    ),
                    Them(
                        "Where is the order of relief? Without an order, nobody leaves here. That is how it is written.",
                    ),
                ],
            )],
        ),
        stage(
            "Captain Odila will not give up her post without a proper order of relief. Ilse can write one, in the guild hall of Ironmoor.",
            &[Receive(
                Ilse,
                &[
                    You("I need an order of relief. For the Third Company."),
                    Them(
                        "For the... oh. Oh no. That was my first week. I was seventeen. They asked who was doing it, and I thought that somebody else was. I have thought that for thirty-one years.",
                    ),
                    Them(
                        "Forty people. I have been counting their boots every evening. I have never known why there was always one pair too many. Here. Signed. And their pay, to the last day.",
                    ),
                ],
                ReliefOrder,
            )],
        ),
        stage(
            "Bring the order of relief to Captain Odila on Khan's Mound, north-east of Ironmoor.",
            &[Hand(
                Odila,
                &[
                    Them("Signed. Sealed. And dated. That is a lot of Thursdays."),
                    You("I am sorry."),
                    Them(
                        "We thought that you had forgotten us. Then we thought: no, somebody would have told us. Company! You have heard it. We are relieved.",
                    ),
                ],
                ReliefOrder,
            )],
        ),
        stage(
            "The Third Company has been relieved. Its captain is waiting for a last order.",
            &[Decide(
                Odila,
                &[
                    Them(
                        "Now they are standing there and do not know what to do with their hands. They have been good at only one thing for a long time.",
                    ),
                    You("What do you want?"),
                    Them(
                        "I? Nobody has asked me that since I was made a captain. Say it as an order. We are better at that.",
                    ),
                ],
                &[
                    reply(
                        "Third Company: march home.",
                        "Home. Through the south gate, with drums. Could somebody leave it open for us? We do not need much room. We do not need supper, either.",
                        To::End(0),
                    ),
                    reply(
                        "Third Company: stand at ease. You may lie down.",
                        "You have heard it. Packs off. Boots off, too. Those go back to the guild, it is in the contract. Good night, all of you. I shall stay up a moment longer. I always do.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "One night, the gate of Ironmoor stands open, and the whole guild lines the street. Forty people march in, in step, and one can see the lamps through them. Nobody laughs. Ilse counts the boots. It comes out right.",
            450,
            1050,
        ),
        ending(
            "On Khan's Mound stand forty pairs of boots, in a row, and well polished. Nobody has taken any. In the guild hall, Hauke now asks after every order: 'And who is doing that?'",
            450,
            1050,
        ),
    ],
    ..SIMPLE
};

pub const THE_PRICE_OF_IRONMOOR: Quest = Quest {
    title: "The Price of Ironmoor",
    genre: Genre::Intrigue,
    giver: Hauke,
    requires: &[QuestId::TheCompanyThatDidNotComeBack],
    level: 18,
    offer: &[
        Them("I have an offer on the table. Four thousand gold. We could retire, every one of us."),
        You("For what?"),
        Them(
            "For being asleep. One night, the south gate, and nobody hears anything. A lady in travelling clothes. She is sitting in the tavern, and she has very clean nails.",
        ),
        Them(
            "I fight for whoever pays. That is what I always say. It is on the sign. I have been sitting here since noon, looking at that sign. Go and talk to her. I want to know what my people say when I am not there.",
        ),
    ],
    accept: "I will hear what she has to say.",
    stages: &[
        stage(
            "A lady called Ishild is offering four thousand gold if the guild leaves the gate of Ironmoor open for one night. Speak to her in the tavern.",
            &[Decide(
                Ishild,
                &[
                    Them(
                        "You are the one they listen to. I have asked around. Four thousand, half of it tonight.",
                    ),
                    You("And what happens to the city?"),
                    Them(
                        "It changes hands. Cities do that. Your people will not have a scratch. You are not from here, are you? Nobody in your guild is. What is Ironmoor to you?",
                    ),
                ],
                &[
                    reply(
                        "Two thousand tonight. Where do we get the plan?",
                        "I knew that I would like you. The plan is in the Deserters' Camp, north of here. Show them this ring. And do read it, I hear that you people do that.",
                        To::Stage(1),
                    ),
                    reply(
                        "There is a tavern in there where they know how I like my soup. No.",
                        "How very touching. Then we shall do it without you, and louder. Tonight, in fact. Finish your drink. It is paid for.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage(
            "Ishild believes that the guild can be bought. Get the plan from the Deserters' Camp, north of Ironmoor.",
            &[find(
                "Read the plan",
                Clue::Papers,
                At(DesertersCamp, (5, -7)),
                "It is a good plan. You read it twice, the way you have learned it, down to the smallest letters. The fourth hour is about you.",
                GatePlan,
            )],
        ),
        stage(
            "You know the plan, and they believe that the guild is asleep. Wait for them at the south gate of Ironmoor.",
            &[Fight(
                "Be awake",
                At(Ironmoor, (0, -34)),
                &[Bandit, Bandit, BanditArcher, BanditArcher],
            )],
        ),
        stage_to(
            "The gate has held, and nobody in the city has even woken up. Speak to Captain Hauke in the guild hall.",
            &[Talk(
                Hauke,
                &[
                    You("Here. The fourth hour."),
                    Them(
                        "'See to it that there is enough room in the ditch.' In such nice handwriting. I would have read it. I hope that I would have read it.",
                    ),
                    Them(
                        "And two thousand gold in advance! Ilse wants to frame it. I am going to change the sign. 'We fight for whoever pays' is coming off. I do not know yet what goes up. You are a captain now. You think of something.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Ishild's people are attacking the south gate of Ironmoor. Captain Hauke is coming with you. Nobody is paying him for it.",
            &[Fight(
                "Hold the gate",
                At(Ironmoor, (0, -34)),
                &[Bandit, Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
            )],
        ),
        stage_to(
            "The gate has held. Speak to Captain Hauke in the guild hall.",
            &[Talk(
                Hauke,
                &[
                    Them(
                        "My shoulder hurts, I have lost a tooth, and nobody is paying me. I have not felt this well in years.",
                    ),
                    You("Why did you come?"),
                    Them(
                        "You said no before you asked me. To four thousand! And then I thought: if somebody can say that on my behalf, then I can at least turn up. Ilse has put it down under 'Other'.",
                    ),
                    Them(
                        "From today, there are two captains in this house. You do the saying no. I shall take the soup.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The new sign says: 'We have read it.' People do not quite know what it means. But since then, they sleep better in Ironmoor.",
            700,
            1450,
        ),
        ending(
            "In the tavern of Ironmoor, there is a table that is always free. Nobody has written 'guild' on it. Everybody knows. The soup comes without asking, the way you like it.",
            520,
            1550,
        ),
    ],
    company: &[ally(
        Hauke,
        4,
        4,
        &[
            "I would like it to be noted that this is not in any contract.",
            "Left is yours, right is mine. The middle is negotiable.",
        ],
    )],
    ..SIMPLE
};
