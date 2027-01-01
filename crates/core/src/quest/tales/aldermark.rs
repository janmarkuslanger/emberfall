//! Quests that begin in Aldermark.

use super::prelude::*;

pub const BLOOD_ON_THE_COBBLES: Quest = Quest {
    title: "Blood on the Cobbles",
    genre: Genre::Mystery,
    giver: Runa,
    hails: true,
    offer: &[
        Them("Halt! You there, you just came through the gate. Did you see anyone run past you?"),
        You("No. What happened here?"),
        Them(
            "Joss the chandler. Stabbed between two lamps, and nobody saw a thing. Nobody ever does.",
        ),
        You("People talk more freely to a stranger than to a uniform. I could ask around."),
        Them(
            "Hm. You may have a point. Look at the body before we carry it off, and talk to those who stood nearby. I am Runa, sergeant of this gate.",
        ),
    ],
    accept: "I will find out who did this.",
    scene: &[
        (Clue::Blood, At(Aldermark, (-5, -18))),
        (Clue::Body, At(Aldermark, (-4, -17))),
    ],
    stages: &[
        stage(
            "Joss the chandler was stabbed near the gate of Aldermark. Look at the body and ask the people nearby.",
            &[
                look(
                    "Look at the body",
                    Clue::Body,
                    At(Aldermark, (-4, -17)),
                    "One thrust from behind, upwards, by someone who knew how. The purse is still full, so this was no robbery. Pine needles stick to the boots. There are no pines inside these walls.",
                ),
                Talk(
                    Elsbeth,
                    &[
                        You("You sell flowers right here. What did you see?"),
                        Them(
                            "Joss bought a white rose from me every week. For a grave, I always thought. This week he bought none. He kept looking over his shoulder.",
                        ),
                        You("Who was behind him?"),
                        Them(
                            "Fog and lamplight, dear. But whoever it was, Joss knew them. He did not even scream. He said 'so it is you'.",
                        ),
                    ],
                ),
                Talk(
                    Pip,
                    &[
                        Them("I see everything. Seeing is free. Telling costs a coin."),
                        You("A man is dead, Pip."),
                        Them(
                            "Fine. Joss went out of the gate every third night, to the old woodcutter's cabin in the west. I followed him once, for fun. He had a key and no wood.",
                        ),
                    ],
                ),
                Talk(
                    Matthis,
                    &[
                        You("Did Joss have enemies?"),
                        Them(
                            "He owed nobody and quarrelled with nobody. But last week somebody in my queue asked for him by another name. Joren. He went as white as my flour.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Joss once went by the name of Joren, and he often visited the woodcutter's cabin west of the city. Search it.",
            &[
                find(
                    "Search the cabin",
                    Clue::Papers,
                    Room(WoodcuttersCabin, House, 0, (1, 3)),
                    "A bed nobody slept in and a table with one chair. Under a loose board lies a letter, folded so often that it is falling apart.",
                    JossLetter,
                ),
                look(
                    "Look around outside",
                    Clue::Tracks,
                    At(WoodcuttersCabin, (-4, -3)),
                    "Boot prints all around the cabin, some old, some fresh. The left heel is split. Somebody stood here for many nights and watched the window.",
                ),
            ],
        ),
        stage(
            "Somebody who signs with D hunted Joss for years and demanded something back at the oak where thieves are hanged.",
            &[find(
                "Search the Hangman's Oak",
                Clue::Box,
                At(HangmansOak, (1, 1)),
                "In a hollow under the roots lies a soldier's medal, and with it a list of names. All but one are struck out. Joren is the last one crossed. The ink is still fresh.",
                ListOfNames,
            )],
        ),
        stage(
            "The only name on the list that is not struck out is Corvin. He commands the barracks of Aldermark.",
            &[Talk(
                Corvin,
                &[
                    You("Your name is on a list, Captain. So was Joren's."),
                    Them(
                        "Tanner's Bridge. I knew it would come back. We were thirteen, told to hold the bridge until the village behind it was empty. We ran. The village was not empty.",
                    ),
                    You("Who is D?"),
                    Them(
                        "A tanner and his wife burned there. They had a girl. Dagny. She would be thirty now.",
                    ),
                    You("Her left boot has a split heel."),
                    Them(
                        "Then I have bought a belt from her. The leatherworker at the market. I wondered who makes good leather and wears broken boots.",
                    ),
                ],
            )],
        ),
        stage(
            "Dagny, the leatherworker at the market, lost her family at Tanner's Bridge. Confront her.",
            &[Decide(
                Dagny,
                &[
                    You("Joren is dead, Dagny. And Corvin is the last one on your list."),
                    Them(
                        "Nineteen people were behind that bridge. I was nine. I heard all of them. Joren wore my father's medal to market as if he had earned it.",
                    ),
                    You("And now?"),
                    Them("Now you decide, it seems. I am tired of being the only one who does."),
                ],
                &[
                    reply(
                        "Come with me to Runa. Let a court hear all of it, the bridge too.",
                        "All of it? With Corvin in the room? Then I will come. Let them write down every name.",
                        To::Stage(5),
                    ),
                    reply(
                        "Leave tonight, and leave Corvin alive. Let it end here.",
                        "You would carry that for me? Then I will carry the rest. You will not see me again.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Dagny has given herself up. Tell Runa everything.",
            &[Talk(
                Runa,
                &[
                    You(
                        "Dagny killed him. This is why. Read the list, and then ask your captain about the bridge.",
                    ),
                    Them(
                        "I have served under that man for eight years. Thirteen names, and not one of them ever said a word. There will be a trial, and it will not only be hers.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Dagny is gone. Runa still waits for an answer.",
            &[Talk(
                Runa,
                &[
                    You("The killer is gone. I came too late."),
                    Them(
                        "Your boots are dry, and you do not look like someone who came too late. But I have a body, a list and a captain who suddenly wants to retire. Here is your pay. Do not tell me more.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The trial lasted nine days. For the first time, the names of Tanner's Bridge were read aloud in Aldermark.",
            160,
            260,
        ),
        ending(
            "The murder of Joss the chandler was never solved. Every spring, somebody lays nineteen white roses at a burnt bridge.",
            120,
            260,
        ),
    ],
    ..SIMPLE
};

pub const THE_QUIET_POISON: Quest = Quest {
    title: "The Quiet Poison",
    genre: Genre::Intrigue,
    giver: Odric,
    // Osric may not be around anymore afterwards.
    requires: &[QuestId::BloodOnTheCobbles, QuestId::TheMoneylendersLedger],
    level: 3,
    offer: &[
        Them("You found out about Joss. Good. Then find out about me. I am being poisoned."),
        You("You look alive enough."),
        Them(
            "Slowly. My hands shake, my hair falls out, and my physician says it is age. I am fifty-one. Somebody in this hall wants my chair without making a noise.",
        ),
    ],
    accept: "I will look into it quietly.",
    stages: &[
        stage(
            "Castellan Odric believes that he is being poisoned. Look at what he eats and talk to those around him.",
            &[
                look(
                    "Examine Odric's cup",
                    Clue::Glint,
                    Room(Aldermark, GreatHall, 0, (-4, 7)),
                    "A silver cup with a grey film at the bottom. It does not wash off. The wine beside it smells clean, so it is not the wine. It is the cup.",
                ),
                Talk(
                    Leofric,
                    &[
                        You("You are Odric's physician. What ails him?"),
                        Them(
                            "Age. Worry. Bad sleep. I prescribe rest, and he prescribes himself work.",
                        ),
                        You("Nothing else?"),
                        Them(
                            "If I suspected something else, I would say so to him and not to somebody with mud on their boots.",
                        ),
                    ],
                ),
                Talk(
                    Adela,
                    &[
                        You("You are the castellan's niece. Would you inherit?"),
                        Them(
                            "The chair, the debts and the cold feet. I told him to retire. I did not tell him to die.",
                        ),
                        You("Who touches his cup?"),
                        Them(
                            "I polish it. Every evening, with the powder Doctor Leofric gives me. He was so kind to ask for that little duty to be mine.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Adela polishes the cup with a powder that Doctor Leofric gives her. Get the powder examined by somebody who knows such things.",
            &[
                find(
                    "Take some of the polish",
                    Clue::Box,
                    Room(Aldermark, GreatHall, 0, (5, 8)),
                    "A little box of grey powder, half empty. The label says 'silver polish' in a very tidy hand.",
                    GreyPowder,
                ),
                Hand(
                    Ilvane,
                    &[
                        You("Can you tell me what this is?"),
                        Them(
                            "Do not breathe in. Widow's ash. It comes from one mushroom in one wood, and it takes half a year to kill. No polish in the world needs it.",
                        ),
                        You("Who could make it?"),
                        Them(
                            "Someone with a still and a license for dangerous herbs. There are two such people in Aldermark. I am the other one.",
                        ),
                    ],
                    GreyPowder,
                ),
            ],
        ),
        stage(
            "The powder is widow's ash, and only Doctor Leofric could have made it. Search his house for proof.",
            &[find(
                "Search Leofric's house",
                Clue::Papers,
                Room(Aldermark, TownHouse, 1, (-2, 3)),
                "Behind the medical books stands a small still. A letter lies in the drawer, sealed but never sent.",
                LeofricLetter,
            )],
        ),
        stage(
            "Leofric writes that he is being paid by Osric, the moneylender, who holds the debts of the city.",
            &[Talk(
                Osric,
                &[
                    You("You are paying a doctor to kill the castellan."),
                    Them(
                        "I am paying a doctor. What he writes in letters is between him and his imagination. Look at the books: Odric wants to cancel the debts of every farmer burnt out by bandits. Noble. It would ruin me, and then the bakers, and then the bread.",
                    ),
                    You("So he has to die?"),
                    Them(
                        "He has to sleep. A castellan who is too ill to sign is enough. I have no use for corpses. They pay no interest.",
                    ),
                ],
            )],
        ),
        stage(
            "Osric paid, Leofric mixed, Adela polished without knowing. Decide what Odric gets to hear.",
            &[Decide(
                Odric,
                &[
                    You("It was the cup. Your silver polish is poison."),
                    Them("My cup. Adela polishes my cup."),
                ],
                &[
                    reply(
                        "She knew nothing. Leofric made it, and Osric paid him.",
                        "Both of them? Then half the council will fall with them. So be it. Guards!",
                        To::End(0),
                    ),
                    reply(
                        "She knew nothing. It was Leofric. He acted alone.",
                        "Alone? Hm. You do not lie well, but I understand. If Osric falls, the city starves before winter does. He will owe me, and he will know why.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Leofric and Osric were led through the gate in chains. Bread grew dear that winter, but Odric's hands stopped shaking.",
            260,
            320,
        ),
        ending(
            "Leofric hanged. Osric quietly forgave the farmers' debts, and never again sat with his back to a door.",
            320,
            320,
        ),
    ],
    ..SIMPLE
};

pub const THE_FALSE_RELIC: Quest = Quest {
    title: "The False Relic",
    genre: Genre::Mystery,
    giver: Lioba,
    level: 2,
    offer: &[
        Them(
            "You see that shrine behind me? A thousand people kneel before it each year. They kneel before a piece of painted tin.",
        ),
        You("And where is the real one?"),
        Them(
            "The Lantern Heart was here at midwinter. I held it. At some point since then, it was replaced. Nobody may know, or the faithful will tear the city apart looking.",
        ),
    ],
    accept: "I will find your relic.",
    stages: &[
        stage(
            "The Lantern Heart of Aldermark's temple was replaced by a copy. Examine the copy and ask who had access.",
            &[
                look(
                    "Examine the false relic",
                    Clue::Glint,
                    Room(Aldermark, Temple, 0, (0, 8)),
                    "Tin, painted with great care. On the back is a tiny hammer mark: three strokes and a dot. A smith signs like that, even when it is unwise.",
                ),
                Talk(
                    Hollis,
                    &[
                        You("You sleep on the temple steps. Who comes at night?"),
                        Them(
                            "Rats, saints and one acolyte. Young Emmerich. He carried a bundle out, crying. Came back with a bundle, not crying.",
                        ),
                        You("When was that?"),
                        Them("The night it rained through the roof. End of winter."),
                    ],
                ),
            ],
        ),
        stage(
            "The mark of three strokes and a dot belongs to a smith. Dagmar in Aldermark's smithy may know it.",
            &[Talk(
                Dagmar,
                &[
                    You("Three strokes and a dot. Whose mark is that?"),
                    Them(
                        "Mine. Is that the lantern thing? The boy said it was for a play. Paid me in candles, the poor wretch.",
                    ),
                    You("He took the real one."),
                    Them(
                        "Gods. He said his sister was in the play too. He said she only had one more scene.",
                    ),
                ],
            )],
        ),
        stage(
            "Emmerich the acolyte took the relic, and it has something to do with his sister. Speak to him in the temple.",
            &[Talk(
                Emmerich,
                &[
                    You("Where is the Lantern Heart, Emmerich?"),
                    Them(
                        "You know. I am almost glad. My sister Lis has the grey cough. The healers gave up. The old books say the Heart burns sickness away. So I brought it to her.",
                    ),
                    You("And?"),
                    Them(
                        "She breathes easier. But men came for her two nights ago. They had heard about a glowing stone. They took both of them, to the grotto by the sea.",
                    ),
                ],
            )],
        ),
        stage(
            "Robbers hold Emmerich's sister and the relic in the Tidewater Grotto near Saltmere.",
            &[
                Fight(
                    "Defeat the relic thieves",
                    Cave(TidewaterGrotto, 4),
                    &[Bandit, Bandit, BanditArcher],
                ),
                find(
                    "Recover the Lantern Heart",
                    Clue::Glint,
                    Cave(TidewaterGrotto, 5),
                    "It is smaller than you thought, and warm as a living hand. Beside it sits a girl, wrapped in a blanket, who is not coughing.",
                    LanternHeart,
                ),
                Talk(
                    Lis,
                    &[
                        Them("Did my brother send you? Is he in trouble?"),
                        You("He will be. Can you walk?"),
                        Them(
                            "Since I held that stone, I can run. Go ahead. I know the way home. But please, whatever you do with it, tell them it worked.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "You have the relic. Lioba wants it back in the shrine. Emmerich's sister still needs it.",
            &[Decide(
                Lioba,
                &[
                    You(
                        "I have the Heart. Your acolyte took it, to save his sister's life. And it did.",
                    ),
                    Them(
                        "It healed her? In four hundred years, we never let a sick person touch it. We told them to kneel.",
                    ),
                ],
                &[
                    reply(
                        "Put it back. And let the sick touch it from now on.",
                        "The council will call it heresy. Then I will be a heretic with an open door. Give it here, friend, and tell Emmerich that he is late for prayers.",
                        To::End(0),
                    ),
                    reply(
                        "Keep the copy. Let Emmerich carry the real one to those who need it.",
                        "So we go on kneeling before tin, and the Heart walks from house to house? I think I have never heard a more honest plan. I saw nothing.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "The line before the temple now reaches around the market. Nobody kneels anymore. They hold out their hands.",
            170,
            280,
        ),
        ending(
            "There are stories of a young monk who visits the sick at night and leaves before dawn. The temple denies everything.",
            150,
            300,
        ),
    ],
    ..SIMPLE
};

pub const THE_MONEYLENDERS_LEDGER: Quest = Quest {
    title: "The Moneylender's Ledger",
    genre: Genre::Intrigue,
    giver: Osric,
    offer: &[
        Them(
            "A small matter. A book of mine is missing. It lists who owes what to whom. Without it, half of Aldermark is suddenly very forgetful.",
        ),
        You("Who has it?"),
        Them(
            "If I knew, I would not be paying you. My clerk Wenna left on the same day. Start there.",
        ),
    ],
    accept: "I will look for the book.",
    stages: &[
        stage(
            "Osric's ledger is gone, and so is his clerk Wenna. Hedda in the tavern hears everything.",
            &[Talk(
                Hedda,
                &[
                    You("I am looking for a clerk called Wenna."),
                    Them(
                        "For Osric? Then you are looking in the wrong place, and for the wrong master. But you have an honest face. She drinks nothing, tips well and sleeps at Oakhill Farm, in the barn.",
                    ),
                ],
            )],
        ),
        stage(
            "Wenna is hiding in the barn of Oakhill Farm.",
            &[Decide(
                Wenna,
                &[
                    You("You have something that belongs to Osric."),
                    Them(
                        "I have something that belongs to forty families. Read a page. Any page. He changed the numbers after they signed. I wrote them myself, until I could not anymore.",
                    ),
                    You("What are you going to do with it?"),
                    Them("Burn it. Or I was, until I heard you climb the ladder."),
                ],
                &[
                    reply(
                        "Burn it. I will tell him it is lost.",
                        "Do you mean that? Then hold the lantern. I want to see every page curl.",
                        To::Stage(3),
                    ),
                    reply(
                        "It is his. Give it to me.",
                        "Then take it, and read it on the way. I hope he pays you well. He pays everybody well, at first.",
                        To::Stage(2),
                    ),
                ],
            )],
        ),
        stage_to(
            "Bring the ledger back to Osric.",
            &[Talk(
                Osric,
                &[
                    You("Your ledger."),
                    Them(
                        "Complete? Every page? Wonderful. You would be surprised how many people bring me back half of it. Here. Count it if you like. I always do.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The ledger is ashes. Osric will not like it.",
            &[Talk(
                Osric,
                &[
                    You("The book is gone. Burnt."),
                    Them(
                        "Burnt. I see. And you came all the way back to tell me so, with soot on your sleeves. Keep the advance. I suggest that you never need a loan.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "By the end of the month, eleven families had lost their homes. All of it was perfectly legal.",
            220,
            140,
        ),
        ending(
            "For the first time in years, people in Aldermark greet you before you greet them.",
            40,
            220,
        ),
    ],
    ..SIMPLE
};

pub const THE_SLEEPLESS_TOWER: Quest = Quest {
    title: "The Sleepless Tower",
    genre: Genre::Rescue,
    giver: Ilvane,
    level: 2,
    offer: &[
        Them(
            "You have steady hands. Good. My apprentice Corin has none, and now he has vanished as well.",
        ),
        You("Since when?"),
        Them(
            "Five nights. He had trouble sleeping. He said that something under the ground was counting, and that it was almost done.",
        ),
    ],
    accept: "I will find Corin.",
    stages: &[
        stage(
            "Ilvane's apprentice Corin has vanished after nights without sleep. His desk is in the tower.",
            &[find(
                "Search Corin's desk",
                Clue::Papers,
                Room(Aldermark, Tower, 0, (-2, 4)),
                "Pages and pages of numbers, each one smaller than the one before. Only the last sheet has words on it.",
                CorinNotes,
            )],
        ),
        stage(
            "Corin followed the counting to a cave where stone weeps, north of the city.",
            &[
                look(
                    "Follow the trail into the Weeping Cave",
                    Clue::Papers,
                    Cave(WeepingCave, 1),
                    "A torn page: 'Eleven. I can hear it breathing between the numbers.' The ink is still wet.",
                ),
                Fight(
                    "Defeat what guards the deep chamber",
                    Cave(WeepingCave, 5),
                    &[Wight, Wight, Wight],
                ),
                Talk(
                    Corin,
                    &[
                        You("Corin? Ilvane sent me."),
                        Them(
                            "Three, it said. Two, it said. Then you came, and it stopped. Do you hear how quiet it is?",
                        ),
                        You("What was it counting?"),
                        Them(
                            "The nails in a coffin, I think. From the inside. Somebody was down here, trying to get out. Please, may I go home and sleep?",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Corin is on his way home. Tell Ilvane what happened.",
            &[Talk(
                Ilvane,
                &[
                    You("He is alive. Something in the Weeping Cave was calling him."),
                    Them(
                        "The dead there were buried in a hurry, in the plague year. Some of them too early. He has the ear for it, poor boy. I shall teach him how to close it. Thank you.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(140, 210)],
    ..SIMPLE
};

pub const AN_HONEST_BLADE: Quest = Quest {
    title: "An Honest Blade",
    genre: Genre::Treasure,
    giver: Dagmar,
    level: 3,
    offer: &[
        Them("Look at this. Swords for the guard, out of iron that I would not use for a gate. That is what the council pays for."),
        You("And what would you use?"),
        Them("Moon silver. There was a vein in the old mine near Millbrook, until they closed it in a hurry. Bring me a lump of it, and I will show you what this city has forgotten."),
    ],
    accept: "I will get you that ore.",
    stages: &[
        stage("Dagmar needs moon silver from the Old Silver Mine near Millbrook. Greta in Millbrook may know why the mine was closed.", &[
            Talk(Greta, &[
                You("Why was the silver mine closed?"),
                Them("My father was the last foreman. He said that they had dug into a wall, with bricks. Down there, where nobody had ever been. Do not touch the wall, he said, and then he never spoke about it again."),
            ]),
            find("Find moon silver in the mine", Clue::Glint, Cave(OldSilverMine, 5), "Behind a broken brick wall, the rock shines like a frozen lake. A single blow breaks a lump loose. Somewhere in the dark, something shifts.", MoonSilver),
        ]),
        stage("Something followed you out from behind the wall.", &[
            Fight("Survive the guardians of the vein", Cave(OldSilverMine, 4), &[Wight, Wight, Wight]),
        ]),
        stage("Bring the moon silver to Dagmar.", &[
            Hand(Dagmar, &[
                You("Your silver. Its owners were not pleased."),
                Them("Look how it drinks the light. Wait here. No, sit. This takes a night, and I have been waiting for it for twenty years."),
                Them("There. No crest, no council stamp. Just an honest blade. Take it. If I keep it, somebody will put it in a cabinet."),
            ], MoonSilver),
        ]),
    ],
    endings: &[ending("In the smithy of Aldermark there is an empty hook on the wall. Dagmar points at it when customers ask for her best work.", 60, 240).with(WeaponId::SteelSword)],
    ..SIMPLE
};

pub const PIPS_TREASURE: Quest = Quest {
    title: "Pip's Treasure",
    genre: Genre::Treasure,
    giver: Pip,
    requires: &[QuestId::BloodOnTheCobbles],
    offer: &[
        Them(
            "Psst. Since you did not cheat me over that Joss business, I have an offer. I found a map.",
        ),
        You("Found?"),
        Them(
            "It was in a pocket. I also found the pocket. Anyway, there is a cross on it and I am not allowed outside the walls. Half for you, half for me.",
        ),
    ],
    accept: "Half and half. Show me the map.",
    stages: &[
        stage(
            "Pip has found a treasure map and is ready to share it.",
            &[Receive(
                Pip,
                &[Them(
                    "Here. It smells of fish, but the cross is very clear. And do not run off. I know where you sleep.",
                )],
                PipsMap,
            )],
        ),
        stage(
            "The map shows a cave south-east of Goldenfield Farm with roots hanging over its mouth.",
            &[find(
                "Dig at the cross in Hollowroot Cave",
                Clue::Box,
                Cave(HollowrootCave, 5),
                "No gold. A small box, and in it a wooden horse, a child's shoe and a letter. The box is addressed to Aldermark, to 'my little magpie'.",
                MagpieLetter,
            )],
        ),
        stage(
            "The box was never a treasure. It was meant for a child in Aldermark, and Pip should see it.",
            &[Talk(
                Pip,
                &[
                    You("There was no gold, Pip. There was this."),
                    Them(
                        "That is a stupid horse. Why would anybody bury a. Wait. Magpie. My mother called me that. Nobody knows that. Nobody.",
                    ),
                    You("She wanted to come back for you."),
                    Them(
                        "She did not just leave, then. All this time I thought... Here, take the coins. All of them. I do not want half. I have the horse.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending("Pip still steals. But never from mothers.", 45, 170)],
    ..SIMPLE
};

pub const SPIDERS_IN_THE_WAREHOUSE: Quest = Quest {
    title: "Spiders in the Warehouse",
    genre: Genre::Hunt,
    giver: Matthis,
    offer: &[Them(
        "No bread today. My flour is in the warehouse down in the south-east, and so are the spiders. Big as dogs. The guard says it is not a crime to be a spider.",
    )],
    accept: "I will clear them out.",
    stages: &[
        stage(
            "Spiders have taken over the warehouse in the south-east of Aldermark.",
            &[Fight(
                "Clear the warehouse",
                Room(Aldermark, Warehouse, 0, (0, 4)),
                &[Spider, Spider, Spider],
            )],
        ),
        stage(
            "The warehouse is quiet. Tell Matthis.",
            &[Talk(
                Matthis,
                &[
                    You("Your flour is safe. A little sticky, perhaps."),
                    Them(
                        "I shall sell it as a speciality. Here, this is honest money, and the first loaf is yours.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(55, 70)],
    ..SIMPLE
};

pub const ROSES_FOR_THE_DEAD: Quest = Quest {
    title: "Roses for the Dead",
    genre: Genre::Delivery,
    giver: Elsbeth,
    offer: &[Them(
        "You are going out there again, are you not? Then take this wreath along. My brother fell on the old battlefield in the north-east, and my legs do not carry me that far anymore.",
    )],
    accept: "I will take it to him.",
    stages: &[
        stage(
            "Elsbeth wants a wreath laid on the Old Battlefield north-east of Aldermark.",
            &[look(
                "Lay down the wreath",
                Clue::Plant,
                At(OldBattlefield, (-2, 0)),
                "You lay the wreath between rusted helmets. Somebody has been here before you. There are older wreaths, dozens, all tied with the same knot.",
            )],
        ),
        stage(
            "The wreath lies where it belongs. Tell Elsbeth.",
            &[Talk(
                Elsbeth,
                &[
                    You("It lies with the others. There were many."),
                    Them(
                        "One for every year. So the travellers really did bring them. You never know, when you ask a stranger. Thank you, dear.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(35, 70)],
    ..SIMPLE
};

pub const WANTED_HIGHWAYMEN: Quest = Quest {
    title: "Wanted: Highwaymen",
    genre: Genre::Hunt,
    giver: Runa,
    requires: &[QuestId::BloodOnTheCobbles],
    offer: &[Them(
        "You again. Good. Three carts this week, and the highwaymen now leave receipts. Receipts! I want fewer of them. Highwaymen, I mean. Five would be a start.",
    )],
    accept: "Five fewer. Understood.",
    stages: &[
        stage(
            "Runa wants five bandits off the roads. They camp east of Oakhill Farm.",
            &[Kill(Bandit, 5)],
        ),
        stage(
            "The roads are safer. Collect the reward from Runa.",
            &[Talk(
                Runa,
                &[
                    You("Five fewer."),
                    Them(
                        "The carters are already singing again. Badly. Here is your bounty, and no, you do not get a receipt.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(95, 110)],
    ..SIMPLE
};
