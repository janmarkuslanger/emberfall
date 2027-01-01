//! Ten quests that begin in Aldermark or close to it.

use crate::quest::tales::prelude::*;

pub const THE_HORSE_CAME_HOME_ALONE: Quest = Quest {
    title: "The Horse Came Home Alone",
    genre: Genre::Rescue,
    giver: Fride,
    hails: true,
    offer: &[
        Them(
            "You! Are you going out there again? That mare came through the gate at dawn. No cart, no driver. There is blood on her flank, and it is not hers.",
        ),
        You("Whose is it?"),
        Them(
            "My brother Tiele drives her. He never lets go of that horse. He sings to her. He has never sung to me.",
        ),
        Them(
            "The guard says that a horse is not a witness. But there is resin on her legs, and the only pines on his round are at the woodcutter's cabin in the west.",
        ),
    ],
    accept: "I will look for your brother.",
    scene: &[
        (Clue::Blood, At(Aldermark, (5, -41))),
        (Clue::Tracks, At(Aldermark, (3, -41))),
    ],
    stages: &[
        stage(
            "A cart horse came back to Aldermark without her driver. Look for Tiele at the woodcutter's cabin west of the city.",
            &[
                look(
                    "Look at the cart",
                    Clue::Tracks,
                    At(WoodcuttersCabin, (4, -4)),
                    "The cart lies in the ditch, with everything still on it. The traces were cut through with a knife, in one go, from the driver's seat. No robber ever sat there.",
                ),
                Fight(
                    "Drive off the wolves",
                    At(WoodcuttersCabin, (0, -3)),
                    &[Wolf, Wolf, Wolf],
                ),
                Talk(
                    Tiele,
                    &[
                        You("Tiele? Your sister sent me. Who cut the traces?"),
                        Them("I did. Many wolves, one mare, one knife. She is faster without me."),
                        You("You let her go and stayed here?"),
                        Them(
                            "We have been paying for that mare for six years. Two more, and she is ours. If they had eaten her, Fride would be paying for a dead horse. I am cheaper. I did the sum twice.",
                        ),
                        Them(
                            "The leg is bound. I will limp home behind you. Tell Fride to leave the lamp on.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Tiele is hurt but alive. He cut the mare loose himself, so that she would get away. Tell Fride at the gate.",
            &[Talk(
                Fride,
                &[
                    You("He is alive. He cut her loose himself. He says that he is cheaper."),
                    Them(
                        "He has never been able to count. Six years I have been cursing that horse in front of him. I thought he knew how I meant it.",
                    ),
                    Them(
                        "Here, this was for next month. The creditors can wait. I am going to fetch that idiot, and he is going to sit in the cart.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "Two summers later, the mare was paid off. Tiele limps, and she walks slowly beside him, although nobody taught her to.",
        55,
        95,
    )],
    ..SIMPLE
};

pub const THE_KING_WITH_MANY_FACES: Quest = Quest {
    title: "The King with Many Faces",
    genre: Genre::Exploration,
    giver: Burkhart,
    offer: &[
        Them(
            "You see the king over there? Bronze. Good King Osmund. On Monday he was a woman with a wart. Yesterday he had a harelip. He has had twenty-two faces since spring.",
        ),
        You("Somebody is having fun."),
        Them(
            "Lady Philippa is not. She paid for this park. She wants somebody in the stocks by Sunday, and if I have no name for her, she will use mine.",
        ),
    ],
    accept: "I will find out who does it.",
    stages: &[
        stage(
            "The bronze king in the new park of Aldermark has another face every few days. Examine him and ask the lamplighter.",
            &[
                look(
                    "Look the king in the face",
                    Clue::Glint,
                    At(Aldermark, (-46, 33)),
                    "Today he is an old man with one eye closed. It is yellow clay over the bronze, thin as skin and still damp, with chaff in it. Behind the ear, somebody has scratched a number: 22 of 31.",
                ),
                Talk(
                    Ludger,
                    &[
                        You("You light the lamps here. Who climbs up to the king at night?"),
                        Them(
                            "No idea. The four lamps around him go out twice a week. The wind. And I take a long time to come back. My knees.",
                        ),
                        You("There has been no wind all week. Do you know today's face?"),
                        Them(
                            "That is Arend, the cobbler. Lark Row, third door. It was about where you are standing. He did my boots.",
                        ),
                        Them(
                            "The clay is from Goldenfield. I did not say that. I said something about my knees.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The faces belong to people from Lark Row, which was torn down for the park. The yellow clay comes from Goldenfield Farm, south-west of the city.",
            &[
                look(
                    "Examine the clay pit",
                    Clue::Tracks,
                    At(GoldenfieldFarm, (0, -7)),
                    "A neat hole, cut with a spade. The ruts of a handcart lead back to the city. Whoever pushes it has to rest every thirty steps. Each time, there are two dents side by side, where somebody knelt down.",
                ),
                Talk(
                    Alric,
                    &[
                        You("Who digs for clay here?"),
                        Them(
                            "Notburga, the potter. Every new moon. She used to send a boy. Now she has no boy and comes herself.",
                        ),
                        You("Where does she live?"),
                        Them(
                            "Somewhere at the southern wall in Aldermark, past the gate and to the right, in a log house. She pays in mugs. I have eleven mugs and two hands.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Notburga the potter lives in a log house at the southern wall of Aldermark, to the east of the gate.",
            &[
                look(
                    "Look at the shelf",
                    Clue::Glint,
                    Room(Aldermark, House, 0, (-3, 4)),
                    "Faces, drying in rows. A man with a broken nose. Twins. A girl with a gap in her teeth, laughing. Under each of them is a slip of paper with a door number.",
                ),
                Receive(
                    Notburga,
                    &[
                        You("You are putting faces on the king."),
                        Them(
                            "He has a good head for it. Large, and nothing in it. Lark Row had thirty-one doors. They told the council that it was empty.",
                        ),
                        You("And it was not."),
                        Them(
                            "They said we could come back when it was finished. Then they planted birches. Nine faces are left. After that, he can have his own again.",
                        ),
                        Them(
                            "Take this one along, if the gardener needs proof. Number thirty-one. That is me. I cannot get the mouth right. I do not know what it ought to say.",
                        ),
                    ],
                    ClayFace,
                ),
            ],
        ),
        stage(
            "Notburga gives the king the faces of those who lost their homes to the park. Decide what Burkhart gets to hear.",
            &[Decide(
                Burkhart,
                &[
                    You("I know who it is, and I know why."),
                    Them(
                        "Then I have to take the name to Lady Philippa. That was the deal. You know, I planted every one of these trees. I found a child's spoon while digging, and I thought nothing of it.",
                    ),
                ],
                &[
                    reply(
                        "Then look at this face, and leave your ladder out at night.",
                        "So that is her. Number thirty-one. Nine more nights, then. I shall tell the lady that I have gone deaf as well as stupid. Here is what I have.",
                        To::End(0),
                    ),
                    reply(
                        "You get no name. But it has to stop. The stocks would kill her.",
                        "Her? I did not hear that. Good. I shall tell the lady that it was boys, and that they have run away. Tomorrow the king will be a king again.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "On the last night, the king looked at the noble quarter with the face of an old woman. She had got the mouth right. There are thirty-one stones between the birches now. Burkhart says that they mark the roots.",
            90,
            190,
        ),
        ending(
            "The king has his own face back. Nobody can say what it looks like. Nine clay faces are still standing on a shelf at the southern wall, turned to the window.",
            130,
            160,
        ),
    ],
    ..SIMPLE
};

pub const THE_UNREAD_LETTER: Quest = Quest {
    title: "The Unread Letter",
    genre: Genre::Delivery,
    giver: Immo,
    offer: &[
        Them(
            "You have good boots. I have one case left and perhaps a month to live. Will you lend me the boots?",
        ),
        You("What kind of case?"),
        Them(
            "Thirty years ago, I hanged a farmhand called Lorenz for burning down the barn at Highcroft. Two people swore to it. Last week, I found a third statement in the file. It was still sealed.",
        ),
        Them(
            "I opened it and read as far as the name. Then I closed it again. I have sentenced four hundred people, and I did not dare to read a letter.",
        ),
    ],
    accept: "I will read it, and I will ask those who are left.",
    stages: &[
        stage(
            "Old Judge Immo has found a statement that nobody read before a man was hanged. Take it from him.",
            &[Receive(
                Immo,
                &[
                    Them(
                        "Here. The two who swore were Ingmar at Highcroft Farm, who was a child then, and Hanno at Saltmeadow. The letter is from a Gerda of Millbrook.",
                    ),
                    Them(
                        "Tell them that the court is asking again. And tell them that this time it is listening.",
                    ),
                ],
                UnreadStatement,
            )],
        ),
        stage(
            "Gerda wrote that Lorenz was with her on the night of the fire. Speak to Ingmar at Highcroft Farm, Hanno at Saltmeadow Farm and Gerda in Millbrook.",
            &[
                Talk(
                    Ingmar,
                    &[
                        You(
                            "You swore that you saw Lorenz with a torch. Judge Immo is asking again.",
                        ),
                        Them(
                            "I was eight. I saw a torch. My father said that it was Lorenz, and my father was never wrong, least of all when he was loud.",
                        ),
                        You("What did you really see?"),
                        Them(
                            "My father's boots. The barn was empty that year. The city paid for a fire, but it did not pay for a bad harvest. I have ploughed around that spot for thirty years.",
                        ),
                    ],
                ),
                Talk(
                    Hanno,
                    &[
                        You("You swore that Lorenz had boasted about the fire."),
                        Them(
                            "He said that he was burning. In the tavern, with his fourth beer. I told the court exactly that.",
                        ),
                        You("Burning for whom?"),
                        Them(
                            "For a woman in Millbrook. He would not say her name. I left that part out. I was seventeen, and he had laughed at my hat. Gods. It was about a hat.",
                        ),
                    ],
                ),
                Talk(
                    Gerda,
                    &[
                        You("Somebody has found your letter to the court."),
                        Them(
                            "Which letter? Oh. That one. I stood at the bridge that Friday, in my good shoes, and waited for them to fetch me. I thought they had read it, and it was not enough.",
                        ),
                        You("Nobody had read it."),
                        Them("Nobody? Thirty years I have thought that I had written it badly."),
                    ],
                ),
            ],
        ),
        stage(
            "The child was told what he had seen, the other witness was jealous, and the only true statement was never opened. Immo is waiting for his answer.",
            &[Decide(
                Immo,
                &[
                    You("I have spoken to all three of them."),
                    Them(
                        "And you walk slowly. People with good news walk faster. Say it anyway. I have said it to four hundred people, and I always looked at the wall.",
                    ),
                ],
                &[
                    reply(
                        "Lorenz was innocent. The proof lay in your file.",
                        "Thank you. Clerk! No, I have no clerk anymore. Then you write it down: the court was wrong. Four words. I had to turn eighty-one to learn how they are spelled.",
                        To::End(0),
                    ),
                    reply(
                        "They contradict each other. Nobody can know anymore.",
                        "Doubt. That is a kind thing to bring to an old man. Kindness tastes a little of tin, did you know? Your money is on the bench. Leave me the letter. No? Good.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Immo read it out at the market himself, in the rain. Gerda had come, in her good shoes. He died within the week, sitting upright, and his door was open.",
            90,
            190,
        ),
        ending(
            "Judge Immo died in his sleep. In the books of the court, Lorenz is still guilty, and in Millbrook an old woman is still asking herself which word was the wrong one.",
            120,
            150,
        ),
    ],
    ..SIMPLE
};

pub const THE_MAN_WHO_HANGED_TWICE: Quest = Quest {
    title: "The Man Who Hanged Twice",
    genre: Genre::Bounty,
    giver: Ruthard,
    level: 2,
    offer: &[
        Them(
            "Raff Kessler. Robbery, and a dead carter. Hanged on the third of the month, at the oak in the west. Seen on the fifth, on the western road, with a purse that was not his.",
        ),
        You("So the hanging went wrong."),
        Them(
            "The court does not make mistakes. The rope did. In my books he is dead, and I want my books to be right again.",
        ),
        Them(
            "He keeps going back to the oak. I would like to know why. One does not go back there for the view.",
        ),
    ],
    accept: "I will put your books in order.",
    stages: &[
        stage(
            "Raff Kessler survived his own hanging and has gone back to robbing. He has been seen at the Hangman's Oak, west of Aldermark.",
            &[
                Fight(
                    "Defeat Raff Kessler and his friends",
                    At(HangmansOak, (0, -2)),
                    &[Bandit, Bandit, BanditArcher],
                ),
                find(
                    "Search the roots of the oak",
                    Clue::Papers,
                    At(HangmansOak, (2, 0)),
                    "A hollow with eleven coins in it, freshly counted, and a slip of paper beside them. Raff did not come here to rob anybody. He came to pay the second half.",
                    HangmansReceipt,
                ),
            ],
        ),
        stage(
            "The hangman of Aldermark has been selling rotten ropes to the condemned for nineteen years. Ruthard is waiting for your report in the barracks of the noble quarter.",
            &[Decide(
                Ruthard,
                &[
                    You("Kessler is dead. This time for good."),
                    Them(
                        "Good. I cannot pay you for him, a dead man has no bounty. It will say 'new rope' in the books. So, why did he go back there?",
                    ),
                ],
                &[
                    reply(
                        "To pay your hangman for a rotten rope. Here is the receipt.",
                        "That is his hand. He is the godfather of my daughter. Nineteen years, and I always told him that he was buying cheap. You should have let me go on believing that.",
                        To::End(0),
                    ),
                    reply(
                        "Habit, perhaps. Your ropes are old. Somebody should see to that.",
                        "I have been telling the council for years. Hm. You have a piece of paper sticking out of your pocket. No, leave it there. I have bad eyes.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Aldermark has a new hangman. His ropes are excellent.",
            110,
            95,
        ),
        ending(
            "The council paid for new rope. It is of remarkably poor quality, and nobody can say who chose it.",
            75,
            130,
        ),
    ],
    ..SIMPLE
};

pub const THE_SECOND_CELLAR_DOOR: Quest = Quest {
    title: "The Second Cellar Door",
    genre: Genre::Hunt,
    giver: Kunne,
    level: 2,
    offer: &[
        Them(
            "You have a sword, and you look hungry. I can do something about the one if you do something about the other. There are dead men in my house.",
        ),
        You("Whose dead men?"),
        Them(
            "Nobody's. That is what is wrong with them. They lay under the city wall, and the rain washed them out. They came up through the cellar. I cook for ninety people, and my pot is in there.",
        ),
    ],
    accept: "I will get your pot back.",
    stages: &[
        stage(
            "The dead have come up into Mother Kunne's house at the southern wall, west of the gate. Ninety people are waiting for their soup.",
            &[
                Fight(
                    "Lay the dead to rest",
                    Room(Aldermark, TownHouse, 27, (0, 3)),
                    &[Wight, Wight],
                ),
                look(
                    "Look down into the cellar",
                    Clue::Tracks,
                    Room(Aldermark, TownHouse, 27, (-3, 4)),
                    "The dead came through a hole in the wall. But there is also a second door down there, low and well oiled, and flour lies on its threshold. The dead did not make that one.",
                ),
            ],
        ),
        stage(
            "The house is quiet again. Tell Mother Kunne.",
            &[Talk(
                Kunne,
                &[
                    You("They are at rest. Your cellar has a second door."),
                    Them("So it has. It keeps the soup warm."),
                    You("There is flour on the threshold."),
                    Them(
                        "It is a house where people eat, dear. Sit down and take a bowl. Ask me again when you have been hungry for a whole winter.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "The soup was good. There was more bread in it than such a house can afford.",
        60,
        105,
    )],
    ..SIMPLE
};

pub const THE_WOMAN_IN_NO_REGISTER: Quest = Quest {
    title: "The Woman in No Register",
    genre: Genre::Mystery,
    giver: Theda,
    level: 2,
    offer: &[
        Them("Excuse me. Can you see me? Good. That makes one."),
        You("Why should I not see you?"),
        Them(
            "I have kept the registers of this city for eleven years. On Tuesday, somebody else sat at my desk, and my key did not fit my door. They say that there has never been a Theda Lorch.",
        ),
        Them(
            "I asked them to look me up. I am not in there. No birth, no wages, no rent. It is very good work. I would not have found the gap myself.",
        ),
    ],
    accept: "I will find out where you went.",
    stages: &[
        stage(
            "Theda has been erased from the registers of Aldermark. Look at the register next to the Great Hall, and ask the keeper Balduin, the innkeeper Rosamund at the western wall and Matthis the baker.",
            &[
                look(
                    "Examine the register of births",
                    Clue::Papers,
                    Room(Aldermark, TownHouse, 3, (-4, 3)),
                    "One winter, twenty-nine years ago. The ink on this page is younger than on its neighbours. An old page was cut out with a ruler, and a new one sewn in. One entry catches your eye: 'Klara Rennick, a tinker's child.' Nobody ever noted what became of her.",
                ),
                Talk(
                    Balduin,
                    &[
                        You("Theda Lorch. How long did she work for you?"),
                        Them(
                            "I do not know that name. I have kept this archive for forty-one years. I would remember.",
                        ),
                        You("She says that you hide your plum brandy behind the tax rolls."),
                        Them(
                            "She told you that? She. Everybody knows that. Please leave. If you mean well by her, then leave.",
                        ),
                    ],
                ),
                Talk(
                    Rosamund,
                    &[
                        You("Theda Lorch rents the house next door from you."),
                        Them("That house has been empty since spring. Damp."),
                        You("There is a new lock on a damp, empty house?"),
                        Them(
                            "An old gentleman paid for the lock. And for the rest of the year, and for my memory. Ink up to his elbows. He cried, if you want to know. I took it for a love affair. Here is the key.",
                        ),
                    ],
                ),
                Talk(
                    Matthis,
                    &[
                        You("Do you know a Theda Lorch?"),
                        Them(
                            "Rye, no seeds, every morning at six. Who says that she does not exist? She owes me four coppers. People who do not exist do not owe anything.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Somebody with ink on his arms paid for the silence of Theda's landlady. Search Theda's house beside the tavern at the western wall.",
            &[find(
                "Search Theda's house",
                Clue::Papers,
                Room(Aldermark, TownHouse, 49, (-2, 4)),
                "The bed is made, and the cup is washed. Under the mat lies a letter that was pushed through the door on the day before she vanished. She has never seen it.",
                NoticeOfSuccession,
            )],
        ),
        stage(
            "Theda was about to inherit her father's debts, and nineteen years in the quarry with them. The notary Sievert has his house south-east of the market.",
            &[Talk(
                Sievert,
                &[
                    You("You are looking for Theda Lorch."),
                    Them(
                        "I have a debt and no debtor. The law says: 'children who are entered in the registers.' In all the registers of this city, nobody of that name was ever born. A beautiful piece of work. I would like to shake the author's hand.",
                    ),
                    You("You know who it was."),
                    Them(
                        "I am paid to look for her. Nobody is paying me to find her. In the war, the archive was hidden in Hollowroot Cave, south of here. Balduin was the boy with the lantern. I only mention it.",
                    ),
                ],
            )],
        ),
        stage(
            "In the war, the archive was hidden in Hollowroot Cave, south of Aldermark. Perhaps Balduin still hides things there.",
            &[
                find(
                    "Open the old chest of the archive",
                    Clue::Box,
                    Cave(HollowrootCave, 4),
                    "Between mouldy tax rolls lies a page with one clean edge. 'Theda, daughter of Matz Lorch, quarryman.' It has been wrapped in waxed cloth, like something that one means to come back for.",
                    CutPage,
                ),
                find(
                    "Look behind the roots",
                    Clue::Papers,
                    Cave(HollowrootCave, 3),
                    "A tin box that smells of plum brandy. Inside is a note that is addressed to nobody in particular.",
                    BalduinNote,
                ),
            ],
        ),
        stage(
            "Balduin erased Theda to keep her out of the quarry. He did not tell her. Ask him why.",
            &[Talk(
                Balduin,
                &[
                    You("You could not burn the page."),
                    Them(
                        "No. Sit down. She came to me at eighteen and corrected a date in my own birth entry. I have no children. I had a clerk.",
                    ),
                    You("Why did you not tell her?"),
                    Them(
                        "She would have packed her shoes and gone. You do not know her. She believes in what is written.",
                    ),
                    You(
                        "She stands in front of your door and asks strangers whether they can see her.",
                    ),
                    Them("I thought of the law. I thought of the ink. I did not think of that."),
                ],
            )],
        ),
        stage(
            "You have the page with Theda's name on it. With it, she is a debtor. Without it, she is nobody. Let her decide, but she will ask you.",
            &[Decide(
                Theda,
                &[
                    You(
                        "Balduin cut you out, so that you would not inherit your father's debt. Nineteen years in the quarry. This is your page.",
                    ),
                    Them(
                        "He taught me to write a T like this one. So I am free, as long as I am nobody. What would you do?",
                    ),
                ],
                &[
                    reply(
                        "Take your name back. And then fight the debt in court.",
                        "I have copied that law twice. There is a mistake in paragraph six. Nobody ever asked me. Take him the page, please. I want him to sew it in himself.",
                        To::Stage(6),
                    ),
                    reply(
                        "Stay nobody. I will burn the page.",
                        "Burn it, then. No, let me look at it once more. There. It is odd how little smoke that makes. Will you say my name now and then, when you come by?",
                        To::End(1),
                    ),
                    reply(
                        "A Klara Rennick is in the register. Nobody noted what became of her.",
                        "The tinker's child. I always wondered. Then somebody will finally write it down: she became a clerk. Good day. My name is Klara. I shall have to practise that.",
                        To::End(2),
                    ),
                ],
            )],
        ),
        stage_to(
            "Theda wants her name back. Bring Balduin the page that he cut out.",
            &[Hand(
                Balduin,
                &[
                    You("She wants you to sew it back in. Yourself."),
                    Them("Then they will come for her."),
                    You("She says that there is a mistake in paragraph six."),
                    Them(
                        "Paragraph six. 'Shall' instead of 'may'. She is right. I have read that law for forty-one years. Give me the needle. And tell her that her desk is free.",
                    ),
                ],
                CutPage,
            )],
            To::End(0),
        ),
    ],
    endings: &[
        ending(
            "The case lasted for two years. The mistake in paragraph six freed Theda, and two hundred others from the quarries. Sievert lost, and sent her a pair of sturdy shoes.",
            160,
            290,
        ),
        ending(
            "Every morning at six, Matthis puts a loaf of rye without seeds on the counter and says a name out loud. It is the only place where it is still kept.",
            170,
            270,
        ),
        ending(
            "Klara Rennick is the best clerk that the archive has ever had. Sometimes she does not look up when she is called.",
            180,
            280,
        ),
    ],
    ..SIMPLE
};

pub const THE_KINDER_WILL: Quest = Quest {
    title: "The Kinder Will",
    genre: Genre::Intrigue,
    giver: Detmar,
    level: 3,
    offer: &[
        Them(
            "My uncle Gantz made the best gloves in this city. He counted the candle ends and the peas. Now he is dead, and his will leaves everything to the housekeeper.",
        ),
        You("Perhaps he liked her."),
        Them(
            "He did not like anybody. He once sent me a bill for a birthday. I say that the will is forged, and I want to hear it from somebody who is not a cousin of mine.",
        ),
    ],
    accept: "Show me this will.",
    stages: &[
        stage(
            "Detmar believes that his uncle's will was forged. Get a copy from him, and talk to the daughter Irmgard and the housekeeper Berthild in Gantz's house.",
            &[
                Receive(
                    Detmar,
                    &[
                        Them("Here, the copy. Read what he left me. A glove. The left one."),
                        You("There is a witness. Wunibald."),
                        Them(
                            "His journeyman for nineteen years. He moved to Hearthvale after the burial. The house is right over there, if you want to ask the women.",
                        ),
                    ],
                    WillOfGantz,
                ),
                Talk(
                    Irmgard,
                    &[
                        You("Your father left you nothing. 'At her own wish.'"),
                        Them(
                            "I have a trade and two hands. What would I do with a house that size?",
                        ),
                        You("And he left your cousin a single glove."),
                        Them(
                            "The left one. Yes. That sounds like him, does it not? I thought. I mean, when I read it, I thought that it sounds like him.",
                        ),
                    ],
                ),
                Talk(
                    Berthild,
                    &[
                        You("He left you everything. Did that surprise you?"),
                        Them(
                            "In thirty-one years, he never thanked me. He said: 'Berthild, the soup.' And then he writes that he would have liked to be a warm man. I have read it so often that it is coming apart at the fold.",
                        ),
                        Them("Please do not tell me that something is wrong with it."),
                    ],
                ),
            ],
        ),
        stage(
            "Wunibald, the only witness of the will, now lives in Hearthvale, south-west of Aldermark.",
            &[Talk(
                Wunibald,
                &[
                    You("Is this the will that you witnessed?"),
                    Them(
                        "I signed something in spring. Three sentences. His hands shook so badly that I had to hold the paper. This one is much longer. And they have spelled me with a W.",
                    ),
                    You("Is that wrong?"),
                    Them(
                        "No, it is right. That is what is wrong with it. He wrote me with a V for nineteen years. Irmgard is the only one in that house who gets it right.",
                    ),
                    Them(
                        "He put the real one into the big wooden hand in the workshop. And he laughed. I had never heard that before.",
                    ),
                ],
            )],
        ),
        stage(
            "Gantz hid his real will in a wooden hand. It must still be in his house.",
            &[find(
                "Search the wooden hand",
                Clue::Box,
                Room(Aldermark, TownHouse, 20, (-4, 3)),
                "In the hollow palm lies a rolled sheet. Around it somebody has stuffed practice pages, written by a woman: 'I have not been a warm man', eleven times over. From the eleventh on, the hand looks like that of Gantz.",
                WillInTheHand,
            )],
        ),
        stage(
            "Irmgard forged the will and left herself nothing. The real one would put Berthild, who is her mother, out on the street. Detmar is waiting for an answer.",
            &[Decide(
                Detmar,
                &[
                    You("I have seen all that there is to see."),
                    Them(
                        "And? I am no monster. If it is real, I will take my glove and go. But I will not be made a fool of.",
                    ),
                ],
                &[
                    reply(
                        "The will is genuine. He was a cold man who regretted it.",
                        "Regretted it. Him. So he did like somebody, in the end. You know, this glove is the first thing that he ever gave me. It even fits. Here, for your trouble.",
                        To::End(0),
                    ),
                    reply(
                        "It is forged. This is the real one.",
                        "'If Irmgard keeps her, all goes to Detmar.' She will keep her. Of course she will. So by Sunday I shall have three houses. Why do I not feel like it?",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Irmgard eats with Berthild every evening. Sometimes, on the stairs, when nobody is listening, she tries out a certain word. She has not used it yet.",
            95,
            240,
        ),
        ending(
            "Detmar got the houses, and two women moved into a room at the southern wall. It is damp, and somebody laughs in there. Detmar often walks past and does not go in.",
            160,
            200,
        ),
    ],
    ..SIMPLE
};

pub const SWORDS_AT_FIRST_LIGHT: Quest = Quest {
    title: "Swords at First Light",
    genre: Genre::Intrigue,
    giver: Gisbert,
    level: 4,
    offer: &[
        Them("My work is simple. I carry two swords out onto the grass and one man home. This time, both of them came to me, one after the other, and asked whether I could not lose the swords."),
        You("Then why do they fight?"),
        Them("Lord Ruprecht is sixty-one, Leander of Thann is nineteen. Each has a letter from the other about Leander's dead father. Whoever takes the first step back is a coward."),
        Them("But a stranger may be rude enough to ask questions. I have until I find the whetstone. I am looking for it very slowly."),
    ],
    accept: "Keep looking. I will ask around.",
    stages: &[
        stage(
            "Lord Ruprecht and young Leander are to fight a duel that neither of them wants. Both live in the last row of the noble quarter. Talk to them and look at the letters.",
            &[
                Talk(
                    Ruprecht,
                    &[
                        You("Did you write to Leander that his father was no hero?"),
                        Them("Konrad of Thann fell beside me on the old battlefield, with a spear in his hand. I have said so for eleven years. I have never written anything else."),
                        You("Then tell the boy that."),
                        Them("I did. He asked me why I look at the floor when I say it."),
                    ],
                ),
                look(
                    "Examine the letter on Ruprecht's desk",
                    Clue::Papers,
                    Room(Aldermark, TownHouse, 68, (-4, 2)),
                    "'You let my father die, and I want to hear you say it. Leander.' The writer pressed hard on every stroke, like a child or an old man. In the fold there is chaff, and the paper tastes of salt.",
                ),
                Receive(
                    Leander,
                    &[
                        You("You do not want this duel."),
                        Them("If I do not fight, I believe what it says. That is how it works, is it not? Here, read it. I know it by heart."),
                        Them("He used to teach me chess. He always let me win and thought that I did not notice. And tomorrow I am supposed to. Yes."),
                    ],
                    LetterToLeander,
                ),
                Talk(
                    Hiltrud,
                    &[
                        You("Do you believe what the letter says about your husband?"),
                        Them("I do not visit his grave. Nobody has ever asked me why, and I was grateful for that."),
                        Them("Before a duel, both men have to swear to the cause, out loud. Whoever wrote this does not want blood. They want an oath. My husband's squire knew the old laws. Wendel. He works at Saltmeadow Farm now."),
                    ],
                ),
            ],
        ),
        stage(
            "One hand wrote both letters, and it may be that of Wendel, the old squire, at Saltmeadow Farm. Konrad's grave is on the Old Battlefield, north-east of the city.",
            &[
                look(
                    "Examine Konrad's grave",
                    Clue::Bones,
                    At(OldBattlefield, (2, 0)),
                    "A stone with the arms of Thann. The roots of an old thistle run straight through the earth in front of it. Nobody has ever dug here. Nobody is lying here.",
                ),
                Talk(
                    Wendel,
                    &[
                        You("You wrote both letters. Do you want them to kill each other?"),
                        Them("I want Ruprecht to open his mouth. He cannot say that sentence again under oath. Konrad walked into the woods before the battle. Ruprecht rode after him. In the morning, only one of them was there."),
                        You("You think that he murdered him."),
                        Them("I have thought so for eleven years. His horse came back with bark on its flank. Look under the oak in the west. I have stood in front of it nine times and never had a spade with me."),
                    ],
                ),
            ],
        ),
        stage(
            "Konrad's grave is empty. Wendel believes that Ruprecht murdered him and buried him at the Hangman's Oak, west of Aldermark.",
            &[find(
                "Dig at the Hangman's Oak",
                Clue::Bones,
                At(HangmansOak, (-1, -3)),
                "A man lies here under an officer's cloak, with his hands folded. The neck is broken. He was hanged, and then somebody buried him like a brother. A flask lies on his chest, and in it is a letter.",
                KonradLetter,
            )],
        ),
        stage(
            "Konrad deserted, and Ruprecht had him hanged. Konrad himself asked him to lie about it. Speak to Ruprecht.",
            &[Talk(
                Ruprecht,
                &[
                    You("You buried him in your own cloak."),
                    Them("Ah. So you have been to the oak. Four others were watching, to see what it costs to leave. I gave the order at dawn. I was not late. The line held until noon."),
                    You("And then you lied."),
                    Them("The widow of a deserter gets no bread, and his son gets no name. So he fell beside me. Every year he fell a little more bravely."),
                    Them("I will let the boy run his sword through me before he hears that from me. Please."),
                ],
            )],
        ),
        stage(
            "Leander has a right to the truth, and Ruprecht would rather die than tell it. Talk to Leander before first light.",
            &[Decide(
                Leander,
                &[
                    You("Your father's squire wrote both letters. And I know where your father is lying."),
                    Them("Then it is not where I have been taking the flowers. Tell me. No. Wait. Now. Tell me."),
                ],
                &[
                    reply(
                        "He left the line. Ruprecht had to hang him, and has lied for you since.",
                        "He asked him to do that? And I have been practising for three weeks to kill the only man who. Give me the letter. Where is this oak?",
                        To::Stage(5),
                    ),
                    reply(
                        "He fell bravely. Ruprecht came too late, and he is still ashamed of it.",
                        "Too late? Is that what he is looking for on the floor? I would have killed him for being late. I have to go over there. I have to take the chess board.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Leander knows the truth. Ask Gisbert what happened at first light.",
            &[Talk(
                Gisbert,
                &[
                    You("Did you need the swords?"),
                    Them("Both of them came. The boy held out a letter and did not say a word. The old man read it, and I looked at the birds for quite a while."),
                    Them("Then they asked me for a spade. They went west, and the squire was carrying the stone. I have been doing this for thirty years. It was my best duel."),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Leander believes that Ruprecht only came too late. Ruprecht should know what he is being forgiven for.",
            &[Talk(
                Ruprecht,
                &[
                    You("He thinks that you were late."),
                    Them("He was here. He said that he forgives me. I have been given absolution for the one thing that I did not do wrong that morning."),
                    Them("You meant well. So did I, back then. Take the sword. I do not want it in the house when he comes for chess."),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "There is a stone with the arms of Thann under the Hangman's Oak now. On some evenings, an old man and a young one sit there and play chess. Nobody lets anybody win.",
            240,
            360,
        ),
        ending(
            "The duel was called off. Leander tells everybody how his father fell, a little more bravely every year. Ruprecht looks at the floor, and Hiltrud looks at Ruprecht.",
            160,
            340,
        )
        .with(WeaponId::Greatsword),
    ],
    ..SIMPLE
};

pub const A_DOORSTEP_FROM_RAVEN_KEEP: Quest = Quest {
    title: "A Doorstep from Raven Keep",
    genre: Genre::Rescue,
    giver: Annelore,
    level: 4,
    offer: &[
        Them(
            "My Jobst is a mason. Well, he fetches stone. There is a ruin in the north-east where it lies around ready cut, and the gentry do not ask. Three men went to Raven Keep, and two came back.",
        ),
        You("What do those two say?"),
        Them(
            "That the stones asked for their names. Then they got drunk, and since then they say nothing at all. I have asked the guard. They say that it is not their wall.",
        ),
    ],
    accept: "I will look for Jobst.",
    stages: &[
        stage(
            "The mason Jobst has not come back from Raven Keep, north-east of Aldermark, where he was fetching stone.",
            &[
                Talk(
                    Jobst,
                    &[
                        Them("Do not pull at me! I am not stuck. I gave my word."),
                        You("To whom?"),
                        Them(
                            "To them. In spring, we took a slab from here. It is lying in front of Lady Philippa's house in the noble quarter. They want it back, and I am the pledge.",
                        ),
                        You("What if it does not come back?"),
                        Them(
                            "There is a place free on the wall, they say. Night watch. They were very polite about it. I would rather go home.",
                        ),
                    ],
                ),
                look(
                    "Examine the open tomb",
                    Clue::Bones,
                    At(RavenKeep, (-4, 1)),
                    "A tomb without a lid. The marks of the crowbar are still bright. The dead man inside has drawn up his knees. It looks as if he were cold.",
                ),
            ],
        ),
        stage(
            "The slab from Raven Keep is Lady Philippa's new doorstep. Her house is in the front row of the noble quarter in Aldermark.",
            &[
                Talk(
                    Philippa,
                    &[
                        You("Your doorstep is a gravestone."),
                        Them("My doorstep cost eleven in silver."),
                        You(
                            "There is a name on the underside. You have been walking over him since spring.",
                        ),
                        Them(
                            "I have had the chimney swept three times, because the hall would not get warm. Take it. Take it at once. And look at the bench in the garden, would you? No. Do not tell me.",
                        ),
                    ],
                ),
                find(
                    "Lift the doorstep",
                    Clue::Glint,
                    At(Aldermark, (21, 25)),
                    "It is heavier than it ought to be, until you say out loud where you are taking it. On the underside, under the mortar: 'Roderic, who held the gate'.",
                    GraveSlab,
                ),
            ],
        ),
        stage(
            "Take Roderic's slab back to Raven Keep and close his tomb.",
            &[look(
                "Close the tomb",
                Clue::Bones,
                At(RavenKeep, (-4, 1)),
                "The slab slides into place without a sound. The cold leaves the courtyard like a long breath. Somewhere above you, on the wall, somebody knocks twice on wood, as guards do when all is well. Jobst is already running.",
            )],
        ),
        stage(
            "Jobst is free. Talk to Annelore.",
            &[Talk(
                Annelore,
                &[
                    You("Did he come home?"),
                    Them(
                        "In the night. He ate a whole loaf, standing up. Now he sleeps, with the candle lit. He has told the guild that he will only cut new stone from now on.",
                    ),
                    You("That is good, is it not?"),
                    Them(
                        "It is half the money. Ask me in winter. No. It is good. Here, take this, before I start counting.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "The noble quarter is missing a doorstep, two benches and a bird bath. Nobody has reported anything stolen. It is said to be warmer up there this year.",
        150,
        250,
    )],
    ..SIMPLE
};

pub const WHAT_THE_GRANARY_ATE: Quest = Quest {
    title: "What the Granary Ate",
    genre: Genre::Mystery,
    giver: Ekkehard,
    requires: &[QuestId::TheSecondCellarDoor],
    level: 5,
    offer: &[
        Them(
            "Seven hundred sacks are in the book. Three hundred and eighty-nine are in the hall. Somebody is eating the city's winter.",
        ),
        You("And you have only noticed it now?"),
        Them(
            "One does not count grain every day. One trusts it. There must be a hole somewhere, a tunnel, thieves. The council comes to count on Monday. I would like to have a thief by then.",
        ),
    ],
    accept: "I will look for your thief.",
    stages: &[
        stage(
            "More than three hundred sacks are missing from the granary of Aldermark, in the south-west of the city. Ekkehard, its master, speaks of a tunnel. Search the building.",
            &[
                look(
                    "Search behind the empty bins",
                    Clue::Tracks,
                    Room(Aldermark, Warehouse, 1, (-4, 2)),
                    "A loose slab, and under it a crawlway that leads east, along the city wall. There are prints of floury hands on the stones, small ones, at different heights. One could push a bag through here. Never a sack, and never three hundred.",
                ),
                find(
                    "Read the granary book",
                    Clue::Papers,
                    Room(Aldermark, Warehouse, 1, (4, 2)),
                    "It lies open on the counter, as if somebody had wanted it to be read. The last page is strange. Who takes grain out at night, by the cart, 'for airing'?",
                    GranaryBook,
                ),
            ],
        ),
        stage(
            "The crawlway leads to Mother Kunne's cellar, but ten carts left the granary at night. Ask Kunne, and ask Berta at Oakhill Farm, who lives on the eastern road, and Captain Corvin in the barracks.",
            &[
                Talk(
                    Kunne,
                    &[
                        You("I have been hungry enough. Where does your second door lead?"),
                        Them(
                            "You know where. Eleven sacks in three winters, by the bag. Ninety bowls a day. I have counted every single bag, because one day somebody will ask me about it, and I want to have the right number.",
                        ),
                        You("Three hundred and eleven are missing."),
                        Them("Then somebody has been much hungrier than we are, dear."),
                    ],
                ),
                Talk(
                    Berta,
                    &[
                        You("Ekkehard says that no cart has left the granary since the harvest."),
                        Them(
                            "Then I dreamt ten of them. Three nights, no lanterns, axles down to the ground. Going east! Grain goes into the city in autumn. It does not come out again.",
                        ),
                        Them(
                            "After my field, they turned off to the highwaymen. Nobody shouted. Nobody was robbed. I have never heard a robbery that quiet.",
                        ),
                    ],
                ),
                Talk(
                    Corvin,
                    &[
                        You("The granary book mentions nights when the gate was open for carts."),
                        Them(
                            "With Ekkehard's seal. I let them through. You have to know that we had seen no pay since spring. Two of my men had already talked about opening the gate to whoever pays.",
                        ),
                        Them(
                            "And then, in one week, all of it came. In old silver, in a flour bag. I did not ask. A captain ought to ask.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Ten carts of grain went to the highwaymen, and soon after that the watch was paid in old silver. Search the Highwaymen's Camp east of Oakhill Farm.",
            &[
                look(
                    "Look under the tarpaulins",
                    Clue::Sack,
                    At(HighwaymensCamp, (-3, -2)),
                    "Sacks with the seal of Aldermark, stacked as neatly as in a granary. About two hundred and sixty. Somebody is baking here. It smells better than at the market.",
                ),
                find(
                    "Search the counting tent",
                    Clue::Papers,
                    At(HighwaymensCamp, (4, -2)),
                    "Half a letter, used to light a pipe and put out again. The handwriting is very tidy. Every line is ruled.",
                    EkkehardLetter,
                ),
                Fight(
                    "Defeat the guards of the grain",
                    At(HighwaymensCamp, (0, -5)),
                    &[Bandit, Bandit, BanditArcher],
                ),
            ],
        ),
        stage(
            "Ekkehard himself sold the grain to the highwaymen, and paid the watch with it. Confront him in the granary.",
            &[Talk(
                Ekkehard,
                &[
                    You("There is your thief. He writes a very tidy hand."),
                    Them(
                        "Ah. I had hoped that they would burn it. If the watch had walked away, those same men would be inside the walls by the first snow. And they would not have paid.",
                    ),
                    You("You sent me to find somebody to hang for it."),
                    Them(
                        "I hoped that it would be somebody whom nobody knows. Then I saw the prints on the stones. They are so small. I have not slept since. Go to Amalberga, in the Great Hall. I will wait here. I still have to sweep.",
                    ),
                ],
            )],
        ),
        stage(
            "Ekkehard sold three hundred sacks, and Kunne took eleven. Councillor Amalberga in the Great Hall has to be told something.",
            &[Decide(
                Amalberga,
                &[
                    You(
                        "Count before Monday. And read the four letters that your granary master wrote to you.",
                    ),
                    Them(
                        "There were four? I remember his handwriting. Tell me plainly what I am going to find, and who is to blame. I need to hear it before the others start shouting.",
                    ),
                ],
                &[
                    reply(
                        "Ekkehard sold the grain to pay the watch. And there is a tunnel to the southern rows.",
                        "Then I need the watch, a mason, and somebody to stand behind Ekkehard while he writes. Everything by the book. You have been very thorough. I wish that it felt better.",
                        To::Stage(5),
                    ),
                    reply(
                        "Ekkehard sold the grain. There is nothing else to find.",
                        "You hesitated just now. No, I do not want to know. One culprit is enough for one Monday. The watch will fetch the sacks, and then it will fetch him.",
                        To::Stage(6),
                    ),
                    reply(
                        "The highwaymen took it. Let the watch fetch it back, and pay them on time.",
                        "The watch fetches the grain that. I see. I have read a lot of reports in my life, and that is the first one with mercy in it. I will find those letters. And I will answer them.",
                        To::End(2),
                    ),
                ],
            )],
        ),
        stage_to(
            "The council knows everything. Go and see Mother Kunne at the southern wall.",
            &[Talk(
                Kunne,
                &[
                    You("They know about the door."),
                    Them(
                        "The mason was here. A nice boy. He asked me whether he should leave one brick loose. I said no, child, or they will have your hand.",
                    ),
                    Them(
                        "I have ninety bowls and enough for fifty. You are good at counting. Tell me which forty I should put away.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Ekkehard will be arrested, and nobody has asked about the tunnel. Tell Mother Kunne.",
            &[Talk(
                Kunne,
                &[
                    You("Nobody is going to look for your door."),
                    Them(
                        "They led him past here. He looked at my house for a long time. With that, he could have bought himself a year or two. He only said: 'Good evening, Mother Kunne.'",
                    ),
                    Them(
                        "I will send him a bowl, up there in the tower. It has to be said that it was his flour.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The sacks came back, all but forty. Ekkehard still keeps the book, with a guard at his shoulder. The granary was full that winter, and in the southern rows people died with their backs to its wall.",
            300,
            400,
        ),
        ending(
            "Ekkehard now keeps the books of the prison. They have never been so accurate. Every evening he is sent a bowl of soup, and nobody asks who pays for the bread in it.",
            260,
            430,
        ),
        ending(
            "The watch brought the sacks back in a single night, singing. It has been paid on the first of the month ever since. Every evening, Ekkehard counts the grain, out loud, until he gets to the end.",
            280,
            420,
        ),
    ],
    ..SIMPLE
};
