//! Finds in the Sunscar.

use super::super::prelude::*;

pub const BE_GENTLE_WITH_THE_GLASS: Quest = Quest {
    title: "Be Gentle with the Glass",
    genre: Genre::Intrigue,
    giver: Mehri,
    find: found(
        "A letter from home",
        Clue::Papers,
        Carried(Bandit, DuneRaidersCamp),
        "The raider carried a letter under his shirt. It is written in a round, careful, old-fashioned hand, and it smells of cloves.\n\nIt begins with 'My dear boys'.",
        MothersLetter,
    ),
    level: 13,
    accept: "I would like to meet this mother.",
    stages: &[
        stage(
            "Somebody's mother tells the Dune Raiders when the caravans leave Qaresh. Ask Nouri, the glassblower at the market, about her camels, and Kamila, the clerk of the gate, who knows when they set out.",
            &[
                Talk(
                    Nouri,
                    &[
                        Them(
                            "My eleven camels? They came back, all eleven of them. Without the drivers.",
                        ),
                        You("Somebody asked the raiders to be gentle."),
                        Them(
                            "They used to be. For twenty years they took a tenth, and said thank you. I packed a bowl for them, on top, so that they did not have to search. Two years ago it changed. Since then they leave nobody to say thank you to.",
                        ),
                    ],
                ),
                Talk(
                    Kamila,
                    &[
                        You("Who gets to see your list of caravans?"),
                        Them(
                            "Nobody. I only read it out at the gate in the mornings. Loudly, because of Grandmother Mehri. She is a little hard of hearing.",
                        ),
                        You("Grandmother Mehri?"),
                        Them(
                            "She sits over there with her tea, every day, and knits scarves. She likes to hear who is travelling. She worries so much about the drivers.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "An old lady with a tea glass listens at the gate of Qaresh when the caravans are read out. Her name is Mehri. Sit down with her.",
            &[Receive(
                Mehri,
                &[
                    Them("Sit down, child. You are thin. Do you take cloves?"),
                    You("I have found a letter of yours."),
                    Them("Oh. Which of them had it? Was he wearing his scarf?"),
                    You("People have been killed, Mehri."),
                    Them(
                        "Not by my boys. I have seven. They take a tenth, as a decent tax collector would. Nobody is to be hurt, I am very strict about that. They write to me every month. Here, read for yourself. You will see what good boys they are.",
                    ),
                ],
                SonsLetters,
            )],
        ),
        stage(
            "For three years, the letters of Mehri's sons were written in seven different hands. For the last two years, there has been only one. Look around the Dune Raiders' Camp, north-west of Qaresh.",
            &[
                Fight(
                    "Clear the camp of the raiders",
                    At(DuneRaidersCamp, (-4, -6)),
                    &[Bandit, Bandit, Bandit, BanditArcher],
                ),
                look(
                    "Look behind the tents",
                    Clue::Bones,
                    At(DuneRaidersCamp, (4, -7)),
                    "Seven sticks have been put into the sand, in a row, and a scarf is tied to each of them. Red, green, blue, yellow, two brown ones and a striped one. Somebody found that funny.\n\nThe sand in front of them has sunk in. That was about two years ago.",
                ),
            ],
        ),
        stage(
            "Mehri's sons have been dead for two years, and somebody else answers her letters. She is sitting by the gate of Qaresh, with her tea. Decide what to tell her.",
            &[Decide(
                Mehri,
                &[
                    Them(
                        "You have been to see them! Are they eating? Did Firuz have the striped one on?",
                    ),
                    You("I have seen the scarves."),
                    Them("All seven of them? Good. The nights are cold out there."),
                ],
                &[
                    reply(
                        "Your sons are dead, Mehri. Since two years ago.",
                        "All seven? Firuz as well? I told him that it would keep out the cold. Give me a moment, child. And then you will tell me who has been writing to me.",
                        To::Stage(4),
                    ),
                    reply(
                        "They have gone away. Far away. They send their love.",
                        "Far away. That is nice. That is what I would have said, too. You are a good child, and a bad liar. If you meet the man who writes to me: tell him that he spells 'mother' wrong.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "Mehri has written one last letter: forty camels with silver, without guards, resting under the ribs of the giant. The raiders will all come. She insists on being there. Wait for them at the Bones of the Giant, in the far west.",
            &[Fight(
                "Receive the raiders",
                At(BonesOfTheGiant, (-4, -4)),
                &[Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
            )],
        ),
        stage_to(
            "The raiders are beaten. Mehri wants to see the one who wrote to her.",
            &[Talk(
                MehriAtBones,
                &[
                    Them("Is that him? He is so young. And he has no scarf."),
                    You("He killed your sons."),
                    Them(
                        "Yes. And then he wrote to me for two years. About the caravans, naturally. But he always asked me whether I was eating properly. He did not need to ask that. I have been thinking about it all the way here.",
                    ),
                    You("Do you want me to bury him?"),
                    Them("Help me up, child. I have brought something to put around his neck."),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Mehri did not believe you, and she is grateful. The man who answers her letters has moved his people to the Bones of the Giant, far to the west of Qaresh.",
            &[
                Fight(
                    "Put an end to the raiders",
                    At(BonesOfTheGiant, (-4, -4)),
                    &[Bandit, Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Search the leader's things",
                    Clue::Box,
                    At(BonesOfTheGiant, (-2, 4)),
                    "A tin box, lined with cloth. He has kept every one of her letters, in the right order, and the newest have been read so often that they come apart at the folds. On top lies a page that he has begun and never sent.",
                    UnsentLetter,
                ),
            ],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The caravans of Qaresh travel in peace again. Mehri still sits by the gate and listens to the list. Every driver who sets out gets a scarf from her, and nobody dares not to wear it.",
            360,
            950,
        ),
        ending(
            "Mehri goes on writing once a month. Nobody answers any more. She says that she did not expect it, they have gone so far away.",
            420,
            880,
        ),
    ],
    company: &[fellow(
        Mehri,
        4,
        4,
        &[
            "I have brought something for afterwards. Do you like sesame?",
            "I carried all seven of them through this sand, one after the other. They were heavy, too.",
            "Put something on your head, child. The sun is no joke.",
        ],
    )],
    ..SIMPLE
};

pub const A_FULL_SKIN: Quest = Quest {
    title: "A Full Skin",
    genre: Genre::Mystery,
    giver: Zal,
    find: found(
        "A man sitting in the sand",
        Clue::Body,
        Wayside(DatepalmFarm, SingingCaves, 50),
        "A man sits in the sand with his back very straight. He has died of thirst. One sees that at once.\n\nA waterskin lies in his lap. You lift it up, and it gurgles.\n\nIt is full.",
        TwelfthSkin,
    ),
    level: 16,
    accept: "Why did you not drink?",
    stages: &[
        stage(
            "A man has died of thirst with a full waterskin in his lap. He was on his way from Datepalm Farm to the Singing Caves. Ask the farmer Parvin whether she has seen him, and old Jalil, who keeps the dry well south-west of Qaresh and knows all the stories about water.",
            &[
                Talk(
                    Parvin,
                    &[
                        Them(
                            "Another one? They come by here every few years. Always alone, and always with a full skin. I offer them a cup, and they look at my well as if it had insulted them.",
                        ),
                        You("Where do they go?"),
                        Them(
                            "To the caves. I do not know what they want there. There are scorpions, and a liar in Qaresh tells everybody that there is water. None of them has ever come back for the cup.",
                        ),
                    ],
                ),
                Talk(
                    Jalil,
                    &[
                        Them(
                            "'I am the twelfth.' Oh dear. The Patient. I thought that they had died out. Well, they do. That is the trouble with them.",
                        ),
                        You("What are they?"),
                        Them(
                            "There is one well that never runs dry, and its keeper looks for an heir. Whoever carries water through the desert and does not drink may have it. I tried it myself when I was twenty. I drank after an hour. It was the wisest thing that I have ever done.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The Patient carry full waterskins through the desert to prove that they deserve a well. Twelve have set out. Look into the Singing Caves, east of Qaresh.",
            &[
                Fight(
                    "Clear the way through the caves",
                    Cave(SingingCaves, 2),
                    &[Scorpion, Scorpion, Scorpion],
                ),
                look(
                    "Look for the others",
                    Clue::Bones,
                    Cave(SingingCaves, 3),
                    "Eleven people sit along the wall, side by side, each with a full skin in the lap. They all got this far. Then they waited for somebody to tell them that they were allowed to drink now.\n\nIf you hold your breath, you can hear water running behind the rock.",
                ),
            ],
        ),
        stage(
            "Eleven of the Patient died a few steps from the water. Somebody must have heard them. Look in the deepest chamber of the Singing Caves.",
            &[Talk(
                Zal,
                &[
                    Them(
                        "A full skin! And you are not even swaying. You are the first one who arrives here in a good mood. How did you do it?",
                    ),
                    You("I drank my own water."),
                    Them("Your own?"),
                    You("I had brought some."),
                    Them(
                        "One may bring one's own? Two hundred years, and nobody has thought of that. I did not. I nearly died.",
                    ),
                    You("Eleven people did. Right behind that wall."),
                    Them(
                        "I know. I heard them. One is not allowed to help. Whoever cannot bear it would give the well away to the first one who weeps, and then it would be dry in a year, like all the others. That is what they told me. I was so proud.",
                    ),
                ],
            )],
        ),
        stage(
            "Old Zal guards a well that could water half the desert, and he lets nobody drink who asks. He is tired, and he needs an heir. Decide what is to become of the well.",
            &[Decide(
                Zal,
                &[
                    Them(
                        "You have brought a full skin. So it is yours now, by the law. I am ninety. I should like to lie down somewhere where it does not gurgle.",
                    ),
                    You("And what am I to do with it?"),
                    Them(
                        "Say no. Every day. One gets used to it. No, that is a lie. One does not.",
                    ),
                ],
                &[
                    reply(
                        "I know somebody better. She has never said no in her life.",
                        "Then she is exactly the wrong one. That is what the law says. I have kept the law for sixty years, and there are eleven people sitting behind that wall. Fetch her.",
                        To::Stage(4),
                    ),
                    reply(
                        "Let it run. All of it, today.",
                        "Open the sluice? It has not been opened since there were kings. They will not like it, those behind the wall. They died for it. But I would love to see it once.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "'Drink first, names later' is the law at the Oasis of Salim, west of Qaresh. Ruqaya, the well-wife there, made it. Ask her whether she wants another well.",
            &[Talk(
                Ruqaya,
                &[
                    Them(
                        "A well that never runs dry? And nobody drinks from it? What is it for, then?",
                    ),
                    You("For somebody who can say no."),
                    Them("Then I am no good to you. I could never do that. Ask anybody here."),
                    You("That is why I am asking you."),
                    Them(
                        "Hm. I have a niece who can keep an eye on this one. Tell your old man that I am coming. And tell him to drink something. I can hear from here that he has not.",
                    ),
                ],
            )],
        ),
        stage_to(
            "Ruqaya will take over the well. Tell Zal, in the Singing Caves, and give him the twelfth skin. He has not drunk from another's hand for sixty years.",
            &[Hand(
                Zal,
                &[
                    You("She is coming. And she says that you are to drink something."),
                    Them("That one? That is the skin of the twelfth."),
                    You("He carried it here. It would be a pity."),
                    Them(
                        "It is warm. It tastes of leather. Oh. Oh, that is good. Why did nobody tell me that it is good?",
                    ),
                ],
                TwelfthSkin,
            )],
            To::End(0),
        ),
        stage(
            "Zal will let you open the sluice, in the deepest chamber of the Singing Caves. But the eleven have got up. They died for this well, and they mean to guard it.",
            &[Fight(
                "Lay the Patient to rest",
                Cave(SingingCaves, 4),
                &[Wight, Wight, Wight, Wight],
            )],
        ),
        stage_to(
            "The eleven are lying still. Open the sluice in the deepest chamber of the Singing Caves.",
            &[look(
                "Open the sluice",
                Clue::Glint,
                Cave(SingingCaves, 5),
                "The wheel does not move. Then it does, and for a moment nothing happens at all. Zal takes off his shoes.\n\nIt comes with a sound like a great many people getting up from a table. It runs past the eleven, over their feet, and out into the sun. Zal stands in it up to his ankles, and he says 'yes'. He says it several times. He is practising.",
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "There is a cup on a chain in the Singing Caves now, and a sign: 'Drink first.' The well has sunk by the width of a finger. Ruqaya says that she will worry about it when it is a hand.",
            420,
            1250,
        ),
        ending(
            "For one summer, the desert between the caves and Datepalm Farm was green. People still talk about it. In the autumn the well was dry. Nobody died of thirst that year, and one may look at it either way.",
            500,
            1200,
        ),
    ],
    ..SIMPLE
};

pub const TRAPS_IN_ORDER: Quest = Quest {
    title: "Traps, in Order",
    genre: Genre::Treasure,
    giver: Sidonie,
    find: found(
        "A skeleton with a note",
        Clue::Bones,
        Lies(At(TempleOfTheBuriedSun, (-6, -5))),
        "A skeleton sits in front of the temple, in a coat with a great many pockets. A sheet of paper has been pinned to its chest with a hatpin, like a note for the milkman.",
        TrapList,
    ),
    level: 18,
    accept: "One of these is wrong. Let us see which.",
    stages: &[
        stage(
            "The Temple of the Buried Sun is full of traps, and there is a list of them. One line of it is a lie. See what killed the man who believed it, and look for the one who wrote it: her old camp must be by the Tombs of the Nine, to the south.",
            &[
                look(
                    "Look at the skeleton in the coat",
                    Clue::Body,
                    At(TempleOfTheBuriedSun, (-6, -5)),
                    "His boots are whole, and nothing is broken. He walked out of there on his own feet and sat down. But his teeth are black, and a little piece of red clay is stuck between them.",
                ),
                Fight(
                    "Clear the old camp by the tombs",
                    At(TombsOfTheNine, (5, -7)),
                    &[Scorpion, Scorpion, Scorpion],
                ),
                find(
                    "Search the old camp",
                    Clue::Papers,
                    At(TombsOfTheNine, (-6, -6)),
                    "A tent pole, a rusty pan and two cups. Under the pan is a diary, and it stops in the middle of a page.",
                    SidoniesDiary,
                ),
            ],
        ),
        stage(
            "You have the list, the diary and a dead man with black teeth. The first trap in the Temple of the Buried Sun is the floor.",
            &[choose(
                "Cross the floor of the temple",
                Clue::Glint,
                At(TempleOfTheBuriedSun, (-2, -6)),
                "The flagstones are carved. On some of them is a face, with its eyes shut. On the others is an open hand.\n\nThe list says: walk on the faces, never on the hands.",
                &[
                    reply(
                        "Walk on the faces.",
                        "It feels very rude. But nothing happens, except that one of them seems to sigh.",
                        To::Stage(3),
                    ),
                    reply(
                        "Walk on the hands.",
                        "The first hand holds you. So does the second one. The third one closes.",
                        To::Stage(2),
                    ),
                ],
            )],
        ),
        stage(
            "The hands have let go of you again, but they have woken somebody.",
            &[Fight(
                "Fight those who sleep under the floor",
                At(TempleOfTheBuriedSun, (-2, -6)),
                &[Wight, Wight, Wight],
            )],
        ),
        stage(
            "You are past the floor. The second trap is a shelf with two cups.",
            &[choose(
                "Take one of the cups",
                Clue::Glint,
                At(TempleOfTheBuriedSun, (2, -6)),
                "Two cups, both full to the brim, and a door that will not open until one of them is empty. One is made of gold, the other of red clay. There is a piece missing from the rim of the clay one.\n\nThe list says: take the clay one.",
                &[
                    reply(
                        "Drink from the clay cup.",
                        "It tastes of almonds. You spit it out again at once, and your knees do not believe that you were quick enough. The smell brings something out of the walls.",
                        To::Stage(4),
                    ),
                    reply(
                        "Drink from the golden cup.",
                        "Water. A little stale. Something behind the door goes 'click', and it sounds disappointed.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage(
            "It was the clay cup that was wrong. The smell has called the scorpions, and your legs are not quite your own.",
            &[Fight(
                "Keep on your feet",
                At(TempleOfTheBuriedSun, (2, -6)),
                &[Scorpion, Scorpion, Scorpion, Scorpion],
            )],
        ),
        stage(
            "The door is open. Behind it is a wall with a mouth in it, and the mouth asks questions.",
            &[choose(
                "Answer the voice",
                Clue::Glint,
                At(TempleOfTheBuriedSun, (6, -1)),
                "'HAVE YOU COME TO STEAL FROM ME?' asks the mouth in the wall. It asks it very slowly. It must be a long time since anybody was here.\n\nThe list says: when it asks you something, lie.",
                &[
                    reply(
                        "No. I have come to dust.",
                        "The mouth thinks about it. 'AT LAST,' it says.",
                        To::Stage(7),
                    ),
                    reply(
                        "Yes.",
                        "'THANK YOU FOR BEING HONEST,' says the mouth. Then it opens much wider, and it is hot in there.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "The mouth in the wall values honesty. It still does not let thieves pass.",
            &[Fight(
                "Put out what has come from the mouth",
                At(TempleOfTheBuriedSun, (6, -1)),
                &[EmberFiend, EmberFiend, EmberFiend],
            )],
        ),
        stage(
            "You are through. In front of the last chamber, somebody is sitting on a folding chair. She is very old, and she wears a hat without a hatpin.",
            &[Decide(
                Sidonie,
                &[
                    Them(
                        "I heard the cup. I come here every year and listen whether somebody gets past the cup. How did you know?",
                    ),
                    You("He had clay between his teeth."),
                    Them(
                        "I always put the lie in second place. Always. Forty years of marriage, and he knew that. It was how we played. I thought that he would read it, and smile, and take the gold one, and that he would be a little bit annoyed.",
                    ),
                    You("He believed you."),
                    Them(
                        "The one time. He never believed a word I said. It is all in there, by the way. Crowns, mostly. Do not look up, there really is something wrong with the sun.",
                    ),
                ],
                &[
                    reply(
                        "Half each. That is how the two of you did it, I suppose.",
                        "He took sixty and gave me forty, and called it half. Give me the hatpin. You may keep the crowns.",
                        To::End(0),
                    ),
                    reply(
                        "You will have to tell that to the road wardens.",
                        "I should like that. I have been waiting for somebody to ask for eleven years. Will they have chairs?",
                        To::Stage(8),
                    ),
                ],
            )],
        ),
        stage_to(
            "Sidonie has gone to the barracks of Qaresh and has told everything. Ask Sohrab, the captain of the road wardens, what will become of her.",
            &[Talk(
                Sohrab,
                &[
                    Them(
                        "I do not know what to charge her with. She lied to her husband. If that were a crime, I should need a bigger prison.",
                    ),
                    You("What does she say?"),
                    Them(
                        "That she wants to be sentenced. I offered to let her go, and she would not get up. So I have given her a cell with a window, and she does my lists. I have to check the second line of each.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Somebody has buried the man with the many pockets. There is a stone with his name on it, his years and a line about how much he was loved. It is the second line, and somebody has scratched a question mark after it.",
            900,
            1300,
        ),
        ending(
            "You have carried four crowns out of the temple, and Qaresh has kept three of them. Sidonie has been in her cell for a month. The door is not locked. She says that she knows.",
            520,
            1500,
        ),
    ],
    ..SIMPLE
};

pub const NUMBER_FORTY_ONE: Quest = Quest {
    title: "Number Forty-One",
    genre: Genre::Mystery,
    giver: Taraneh,
    find: found(
        "A scorpion with a number",
        Clue::Glint,
        Carried(Scorpion, ScorpionNest),
        "Somebody has painted a number on the shell of this scorpion, in red, with a fine brush. Forty-one.\n\nA silk thread is tied around one of its legs, and a little tag of paper hangs from it.",
        ScorpionTag,
    ),
    level: 20,
    accept: "Somebody is missing a scorpion.",
    stages: &[
        stage(
            "The scorpion was meant for the jeweller's wife in Qaresh. It seems to have got away. Ask Taraneh, who sells her husband's jewels at the market, whether she has received a blue box. And show the tag to Kianoush, the physician, who lives east of the market.",
            &[
                Talk(
                    Taraneh,
                    &[
                        Them(
                            "The blue box? It came on my birthday, without a name. There was a ring in it, and a hole in one corner. I thought of mice. My husband thought of a man.",
                        ),
                        You("There was supposed to be something under the ring."),
                        Them(
                            "Another one? Oh. OH. Like the cloth merchant? He had opened a present, too. Everybody said that it was the season. We do have a great deal of season lately.",
                        ),
                    ],
                ),
                Talk(
                    Kianoush,
                    &[
                        Them(
                            "Seven stings this year. I could save four of them. The antidote is dear to make, I am afraid. People have sold a field for it, and they kissed my hands. What do you have there?",
                        ),
                        You("A scorpion with a number."),
                        Them(
                            "How odd. May I keep it? No? Of course. Take care that it does not fall into the hands of a child. It is somebody's birthday every day.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Three people have died of scorpions that came in presents. Ask Sohrab, in the barracks of Qaresh, who else was stung. And look at the room of the cloth merchant, in the south of the city, who died of it.",
            &[
                Receive(
                    Sohrab,
                    &[
                        Them(
                            "Seven. I have written them down, one always writes it down. What they were given, when they were stung, when they paid for the antidote. I never saw anything in it. Do you?",
                        ),
                        You("Who pays for an antidote before he has been stung?"),
                        Them("Nobody. Show me that. ... Nobody."),
                    ],
                    StingList,
                ),
                look(
                    "Look around the cloth merchant's room",
                    Clue::Box,
                    Room(Qaresh, TownHouse, 13, (-2, 4)),
                    "An open box stands on the table, lined with silk. The lid has five tiny holes in it, drilled with a fine needle, so that something could breathe.\n\nNext to it is a bill for a bottle of antidote. It was never paid. The ink of 'last reminder' has soaked through the paper.",
                ),
            ],
        ),
        stage(
            "Those who bought the antidote lived. One of them had paid for it the day before. Somebody must breed the animals. Search the Scorpion Nest, south of Qaresh.",
            &[
                Fight(
                    "Get through the nest",
                    At(ScorpionNest, (-4, -5)),
                    &[Scorpion, Scorpion, Scorpion, Scorpion],
                ),
                find(
                    "Look behind the rocks",
                    Clue::Glint,
                    At(ScorpionNest, (3, -5)),
                    "Forty-four glass jars stand in the shade, each with a number and a lid with holes in it. The first forty are empty. There is a pot of red paint, a fine brush, and a silver spoon of the kind with which one measures out medicine.\n\nJar forty-two has been empty since this morning. Its tag has been left behind.",
                    BirthdayTag,
                ),
            ],
        ),
        stage(
            "Number forty-two is in a present for a child, and the party is today. It is the granddaughter of old Behnam, and the table stands in the great hall of Qaresh. Run.",
            &[choose(
                "Look at the presents",
                Clue::Box,
                Room(Qaresh, GreatHall, 0, (3, 4)),
                "Twelve presents on a long table. One of them has a yellow ribbon, and under the ribbon, if one knows what to look for, there are five tiny holes. Something is moving in it.\n\nThe guests have just begun to sing.",
                &[
                    reply(
                        "Throw it out of the window, at once.",
                        "It bursts on the stones outside, and there is a scream, and then a great silence. A little girl asks you why you have thrown away her birthday. At the back of the hall, a door closes. Somebody has left in a hurry.",
                        To::Stage(5),
                    ),
                    reply(
                        "Take it away quietly, and see who misses it.",
                        "The girl unpacks eleven presents. Eleven times, all of them look at the girl. Only one guest looks at the table and counts. He has a leather bag with him, and his hand is already on the clasp.\n\nIt is Kianoush, the physician.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage(
            "Kianoush had the antidote with him before anybody had been stung. He has gone home, to his house east of the market of Qaresh. Talk to him.",
            &[Decide(
                Kianoush,
                &[
                    Them(
                        "You took the present away. That was you. A great pity. I would have saved her, you know.",
                    ),
                    You("If Behnam had paid."),
                    Them(
                        "He would have given me half his water. I have delivered two hundred children in this city, and been paid in onions. Nobody wants to pay for not dying. They only pay when they can feel it.",
                    ),
                ],
                &[
                    reply(
                        "Sohrab is standing outside. Put down the bag.",
                        "Is he? Then I had better be quick. Do you know what is in the other half of this bag?",
                        To::Stage(6),
                    ),
                    reply(
                        "Show me the antidote. Drink some of it yourself.",
                        "Drink it? It is sugar and water. It was always sugar and water. I only had to decide who got the ones without venom. Why am I telling you this?",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "It was the physician, and he has run. He has gone to the Scorpion Nest, south of Qaresh, to get rid of the jars.",
            &[Betrayal(
                KianoushAtNest,
                TurnedMage,
                &[Scorpion, Scorpion, Scorpion],
                Death,
            )],
            To::Stage(8),
        ),
        stage(
            "Kianoush has opened his bag, and there was no medicine in it.",
            &[Betrayal(
                Kianoush,
                TurnedMage,
                &[Scorpion, Scorpion],
                Surrender,
            )],
        ),
        stage(
            "Kianoush has given up. He still has something to say.",
            &[Talk(
                Kianoush,
                &[
                    Them(
                        "Not all of it was my idea. Do you think that I know the jeweller's wife? Somebody came to me, and paid, and said: under the ring.",
                    ),
                    You("Who?"),
                    Them(
                        "I have kept a list. One always should. It is behind the bottles. Read it, and then tell me which of us should be sitting here on the floor.",
                    ),
                ],
            )],
        ),
        stage(
            "Kianoush bred scorpions for others, too, and he kept a list of his customers. It is in his house, east of the market of Qaresh.",
            &[choose(
                "Read the list of customers",
                Clue::Papers,
                Room(Qaresh, TownHouse, 44, (-2, 4)),
                "Nineteen names. A son who was tired of waiting. A partner. A jeweller, for a blue box. Half of the people on it sit in the great hall and weigh their words, and the other half are on their way to become like them.\n\nIf this gets out, there will not be a dinner in Qaresh for years at which anybody eats.",
                &[
                    reply(
                        "Give it to Sohrab. All nineteen.",
                        "Sohrab reads it standing up. Then he sits down. Then he asks you to lock the door from the inside.",
                        To::End(0),
                    ),
                    reply(
                        "Burn it, and let them know that you have read it.",
                        "You burn it in the courtyard of the great hall, at noon, one line at a time. Nineteen people find a reason to stand near the fire. None of them says anything. They are very polite to you.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "It took the road wardens three days and every pair of irons they had. Taraneh runs the jeweller's stall alone now. Business is good. She has stopped taking presents.",
            560,
            1750,
        ),
        ending(
            "Nobody has been stung in Qaresh since then. Nineteen people cross the street when they see you. Once a year, each of them sends Behnam's granddaughter a present, without a lid.",
            800,
            1550,
        ),
    ],
    ..SIMPLE
};
