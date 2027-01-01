//! Quests of the villages and farms.

use super::prelude::*;

pub const THE_WITCH_OF_MILLBROOK: Quest = Quest {
    title: "The Witch of Millbrook",
    genre: Genre::Mystery,
    giver: Gerda,
    offer: &[
        Them("If you want to burn me, please wait until the bread is done."),
        You("Who wants to burn you?"),
        Them(
            "All of them. The cows give blood instead of milk, Wystan's mill grinds black flour, and a child saw me fly. I am seventy-four. I cannot even get up the stairs.",
        ),
    ],
    accept: "I will find out what is really going on.",
    stages: &[
        stage(
            "The people call old Gerda of Millbrook a witch. Look into the signs.",
            &[
                look(
                    "Examine the pasture",
                    Clue::Blood,
                    At(Millbrook, (6, -4)),
                    "The cows sleep here. Their udders are bitten, with small, clean punctures. Spiders do that, large ones. In the grass are grey threads, and some were cut with a knife. Somebody brought the spiders here.",
                ),
                Talk(
                    Wystan,
                    &[
                        You("What is the matter with your flour?"),
                        Them(
                            "Black as sin! Since she looked at my mill. Gerda looks at it every day. She lives across from it.",
                        ),
                        You("What does it smell of?"),
                        Them("Of. Well. Of soot, now that you ask."),
                    ],
                ),
                Talk(
                    Tilda,
                    &[
                        You("You saw Gerda fly?"),
                        Them(
                            "Yes! On a broom! At night! It was a bit more like climbing, though. Onto the roof of the mill. And she was bigger than usual. And she had a beard.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Somebody with a beard climbed onto the roof of the mill at night and threw soot down. Look for traces in Millbrook.",
            &[find(
                "Search behind the mill",
                Clue::Sack,
                At(Millbrook, (-5, 0)),
                "A sack of soot, a wig made from flax, and a spider basket with a lid. A note is pinned to the basket.",
                NoteToHob,
            )],
        ),
        stage(
            "A man called Hob was paid to make a witch of Gerda. He meets his client at the burnt farm.",
            &[Decide(
                Hob,
                &[
                    You("The wig suits you better than the beard, Hob."),
                    Them(
                        "Damn. Listen, nobody was supposed to get hurt! Only make her leave. There is something under her land, silver or whatever. Her nephew Wystan wants to sell it, and she will not.",
                    ),
                    You("Her own nephew."),
                    Them("He cried when he paid me. But he paid."),
                ],
                &[
                    reply(
                        "You are going to say that in front of the whole village.",
                        "In front of all of them? They will use me for kindling! Fine. Fine! But you stand next to me.",
                        To::Stage(3),
                    ),
                    reply(
                        "Vanish. I will talk to Wystan alone.",
                        "You do not have to tell me twice. And tell the old lady that the bread smelled really good.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "Hob confesses in front of everybody. Go back to Gerda.",
            &[Talk(
                Gerda,
                &[
                    You("They know now that you are no witch. And they know about Wystan."),
                    Them(
                        "They were all here. With cake. Yesterday with torches, today with cake. I ate the cake. I have not forgiven them, but it was good cake.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Talk to Wystan.",
            &[Talk(
                Wystan,
                &[
                    You("Hob has told me everything. Your own aunt, Wystan."),
                    Them(
                        "I have debts. The mill has been standing still every other day. I thought she would go and live with my sister. I never thought of fire. When I saw them with the torches, I was sick.",
                    ),
                    You(
                        "Go over there. Tell them that the soot came from your own chimney. And then help her with the stairs. Every day.",
                    ),
                ],
            )],
        ),
        stage_to(
            "Gerda should hear that it is over.",
            &[Talk(
                Gerda,
                &[
                    You("The soot came from the chimney. That is the whole story."),
                    Them(
                        "Is it? Wystan was here. He repaired the stairs and could not look at me. I have known him since he was this small. I know very well when he has done something. Sit down. The bread is ready.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Nobody in Millbrook buys flour from Wystan anymore, except for one old woman. She never says a word to him, and always pays the full price.",
            90,
            260,
        ),
        ending(
            "Every evening, a miller carries an old woman up the stairs. She calls him a fool, and he says yes.",
            80,
            280,
        ),
    ],
    ..SIMPLE
};

pub const THE_HERMITS_RIDDLES: Quest = Quest {
    title: "The Hermit's Riddles",
    genre: Genre::Exploration,
    giver: Aldous,
    level: 2,
    offer: &[
        Them("Ah. A visitor. Do you want gold, wisdom or soup?"),
        You("What does it cost?"),
        Them(
            "The soup is free. For the others, you have to answer three riddles. Not with your mouth. With your feet. I have hidden the answers out there, when I still had good knees.",
        ),
    ],
    accept: "Let me hear your riddles.",
    stages: &[
        stage(
            "Aldous the hermit has hidden three answers in the wilds.",
            &[Receive(
                Aldous,
                &[Them(
                    "Here, I have written it down. The first one: I dance every night and have no feet. My floor is moss, and my lamps are alive.",
                )],
                FirstRiddle,
            )],
        ),
        stage(
            "'I dance every night and have no feet. My floor is moss, and my lamps are alive.' A clearing with glowing mushrooms, perhaps?",
            &[find(
                "Search the Moonlit Ring",
                Clue::Papers,
                At(MoonlitRing, (0, 0)),
                "In the middle of the glowing mushrooms is a jar. In it is a slip of paper: 'Very good. I was wrong, they do have feet. You have just stood on them.' And a second riddle.",
                SecondRiddle,
            )],
        ),
        stage(
            "'I have carried many and bear none of their weight. They came with crimes and left with rope.' That sounds like a tree with a dark past.",
            &[find(
                "Search the Hangman's Oak",
                Clue::Papers,
                At(HangmansOak, (-2, 1)),
                "A jar hangs on a string in the branches, at just the height of a neck. Aldous has a strange sense of humour. In it is the third riddle.",
                ThirdRiddle,
            )],
        ),
        stage(
            "'I weep without eyes, and whoever comforts me goes deeper.' There is a cave by that name.",
            &[look(
                "Search the Weeping Cave",
                Clue::Papers,
                Cave(WeepingCave, 3),
                "The last jar. 'You have walked through half the world because an old man told you to. Gold: turn around, it lies behind you. Wisdom: you have had it with you all along, only now it has better calves.'",
            )],
        ),
        stage(
            "Aldous still owes you a soup.",
            &[Talk(
                Aldous,
                &[
                    You("Three jars. And my feet hurt."),
                    Them(
                        "Splendid! Nobody has ever made it to the third. Most of them take the soup. Here, your gold. I had it with me all along, otherwise somebody would have stolen it out there. Did you believe the note? Ha!",
                    ),
                    You("And the wisdom?"),
                    Them("Never trust an old man who has too much time. Salt?"),
                ],
            )],
        ),
    ],
    endings: &[reward(200, 320)],
    ..SIMPLE
};

pub const THE_SCARECROWS_EYES: Quest = Quest {
    title: "The Scarecrow's Eyes",
    genre: Genre::Mystery,
    giver: Berta,
    offer: &[
        Them(
            "Laugh if you like. My scarecrow is moving. In the evening, it looks west. In the morning, east. And yesterday it had eaten.",
        ),
        You("Eaten?"),
        Them("My pie. Off the windowsill. There was straw on the plate."),
    ],
    accept: "I will look this scarecrow in the eye.",
    stages: &[
        stage(
            "The scarecrow of Oakhill Farm is moving. Examine it.",
            &[
                look(
                    "Examine the scarecrow",
                    Clue::Sack,
                    At(OakhillFarm, (7, -5)),
                    "A coat full of straw. But the straw is flattened and still warm, and under the hat you find a bandage with fresh blood. Somebody has been wearing the scarecrow.",
                ),
                look(
                    "Look around in the barn",
                    Clue::Tracks,
                    Room(OakhillFarm, Barn, 0, (-4, 4)),
                    "Behind the hay there is a place to sleep. A uniform of Frosthold is hidden there, folded as neatly as only soldiers do it.",
                ),
            ],
        ),
        stage(
            "A deserter from Frosthold is hiding at Oakhill Farm. He is standing between the fields at this moment and trying very hard to be a scarecrow.",
            &[Decide(
                Torben,
                &[
                    You("You blinked."),
                    Them(
                        "Please. I am from the third patrol. I am the only one left. They were waiting for us. I ran, and the others did not run. In Frosthold, they hang you for that.",
                    ),
                    You("And then you became a scarecrow?"),
                    Them(
                        "It is a good job. Nobody expects anything from you, and the ravens are honest.",
                    ),
                ],
                &[
                    reply(
                        "Berta needs a farmhand. Ask her. Without the hat.",
                        "She put a second pie on the windowsill today. A larger one. Do you think she knows? She knows, does she not?",
                        To::Stage(2),
                    ),
                    reply(
                        "Sigrun must hear what happened to the third patrol. Go back.",
                        "She will. No. You are right. They had names. Somebody has to say them. I will take the coat with me, it is cold up there.",
                        To::Stage(3),
                    ),
                ],
            )],
        ),
        stage_to(
            "Talk to Berta about her new farmhand.",
            &[Talk(
                Berta,
                &[
                    You("Your scarecrow is looking for work."),
                    Them(
                        "About time! I have been baking for that boy for two weeks. I thought he would never come down from his pole. I only sent for you so that somebody would finally talk to him.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Tell Berta that her scarecrow has left.",
            &[Talk(
                Berta,
                &[
                    You("He has gone back to Frosthold. To stand up for what he did."),
                    Them(
                        "Oh. I have just put a pie on the windowsill. Well. He will have taken the coat, I hope? It is cold up there. Take the pie with you. Go on, take it.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The fields of Oakhill have never looked better. The ravens miss him.",
            60,
            180,
        ),
        ending(
            "Sigrun did not hang him. She had him read out twenty-four names, and then she gave him a horse.",
            80,
            190,
        ),
    ],
    ..SIMPLE
};

pub const THE_BITTER_WELL: Quest = Quest {
    title: "The Bitter Well",
    genre: Genre::Mystery,
    giver: Ingmar,
    offer: &[Them(
        "Do not drink from that! Everyone who drinks from my well dreams of the same woman. And in the morning they have wet hair.",
    )],
    accept: "I will take a look at the well.",
    stages: &[
        stage(
            "Whoever drinks from the well of Highcroft Farm dreams of a woman. Examine the well.",
            &[find(
                "Look into the well",
                Clue::Glint,
                At(HighcroftFarm, (-3, 1)),
                "Something glitters on the bucket, caught in the chain: a wedding ring. Inside are the words 'Ingrid and Ingmar'. Ingmar has never mentioned a wife.",
                WeddingRing,
            )],
        ),
        stage(
            "There was a ring in the well that says 'Ingrid and Ingmar'.",
            &[
                Talk(
                    Ingmar,
                    &[
                        You("Who is Ingrid?"),
                        Them(
                            "Where did you. Give me that. She left. Three years ago. She had packed her things, and then she was gone. I told everybody that she was with her mother.",
                        ),
                        You("And is she?"),
                        Them(
                            "I threw the ring into the well because I was angry. I wrote to her mother once. She never arrived there. I have not told anybody that until now.",
                        ),
                    ],
                ),
                Talk(
                    Halvar,
                    &[
                        You(
                            "Three years ago, a woman from Highcroft Farm set out. Did she come through here?",
                        ),
                        Them(
                            "In the spring, yes. She sat by my fire. She was crying, and then she laughed and said she was a fool, and that she would go back. She took the short cut through the Weeping Cave, because of the rain.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Ingrid had been on her way back to Ingmar. She never came out of the Weeping Cave.",
            &[find(
                "Look for Ingrid",
                Clue::Bones,
                Cave(WeepingCave, 4),
                "She sits in a dry corner, as if resting. A rock had blocked the way. In her lap is a letter, written in the dark, in very large letters.",
                IngridLetter,
            )],
        ),
        stage(
            "Bring Ingmar the letter.",
            &[Talk(
                Ingmar,
                &[
                    You("She was on her way back to you, Ingmar."),
                    Them(
                        "On her way. Back. Three years I have been angry. I have cursed her every single day, and all that time she was sitting in the dark, and had already forgiven me.",
                    ),
                    You("The dreams will stop now, I think."),
                    Them("I hope not."),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "The water of Highcroft tastes of nothing but water now. Ingmar has planted roses around the well.",
        70,
        240,
    )],
    ..SIMPLE
};

pub const WHAT_THE_FIRE_LEFT: Quest = Quest {
    title: "What the Fire Left",
    genre: Genre::Mystery,
    giver: Eirik,
    requires: &[QuestId::AshhandBounty],
    offer: &[Them(
        "Korga is dead, and still I cannot sleep. My brother's farm burned down, but he had a strongbox under the hearth. If it is still there, I would like to have it. I cannot go there myself.",
    )],
    accept: "I will look for it.",
    stages: &[
        stage(
            "Eirik's brother had a strongbox under the hearth of the farm that burned down east of Millbrook.",
            &[find(
                "Search the burnt farm",
                Clue::Ashes,
                At(BurntFarm, (2, 0)),
                "The box is there, and the lock has melted. Inside are neither coins nor deeds, only a bundle of letters. All of them are addressed to Korga Ashhand.",
                BrothersLetters,
            )],
        ),
        stage(
            "Eirik's brother wrote to the bandit chief. Who else knew the two of them? Greta in Millbrook was their neighbour.",
            &[Talk(
                Greta,
                &[
                    You("Eirik's brother and Korga Ashhand knew each other?"),
                    Them(
                        "Knew each other? They were engaged, once, before Korga went to the bad. He wrote every month, and asked for Korga to come home. And one night Korga did come. With torches, and drunk, and with others who were not allowed to know about it.",
                    ),
                    You("And then the farm burned."),
                    Them(
                        "I heard Korga scream that night. Everybody says it was laughter. It was not laughter.",
                    ),
                ],
            )],
        ),
        stage(
            "Eirik believes that Korga laughed. Decide what he gets to know.",
            &[Decide(
                Eirik,
                &[Them("You have the box. I can see it. What was in it?")],
                &[
                    reply(
                        "Letters. Your brother loved Korga Ashhand. And Korga did not laugh.",
                        "He. All those years, and he never said a word to me. And I had you. Gods. Leave the letters here. No, stay. Stay for a moment.",
                        To::End(0),
                    ),
                    reply(
                        "Nothing but ashes.",
                        "Ashes. I thought as much. Strange, I had hoped for something. Thank you for going. At least he had nothing to hide. That was never his way.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "There are now two names on the grave behind the burnt farm. Eirik carved both of them himself.",
            90,
            230,
        ),
        ending(
            "You still carry the letters. Some nights, they weigh more than your weapons.",
            110,
            200,
        ),
    ],
    ..SIMPLE
};

pub const JONAS_AND_THE_WOLF: Quest = Quest {
    title: "Jonas and the Wolf",
    genre: Genre::Rescue,
    giver: Jonas,
    offer: &[Them(
        "Can you keep a secret? I have a wolf. A small one. She is called Snowflake. But now she has run away, and Maren is paying people to kill wolves!",
    )],
    accept: "I will find Snowflake before anybody else does.",
    stages: &[
        stage(
            "Jonas has secretly raised a young wolf that has now run away. Find out where she went.",
            &[look(
                "Look at the hiding place",
                Clue::Tracks,
                At(Hearthvale, (-11, 1)),
                "A nest of blankets behind the last house, a bowl with a name on it, and a chewed shoe. Small paw prints lead south-east, towards the Wolf Den.",
            )],
        ),
        stage(
            "The tracks lead to the Wolf Den.",
            &[look(
                "Look for a young wolf",
                Clue::Tracks,
                At(WolfDen, (-3, -4)),
                "A half-grown she-wolf stands between you and two tiny pups. She does not growl. Around her neck is a ribbon that only a child would tie like that. She looks at you, and then very slowly she lies down.",
            )],
        ),
        stage(
            "Snowflake has pups of her own. Jonas is waiting for an answer.",
            &[Decide(
                Jonas,
                &[Them("Did you find her? Is she coming home?")],
                &[
                    reply(
                        "She has a family now, Jonas. She is home.",
                        "She has babies? Really? Then she needs the blanket more than I do. Can you teach me to howl, so that she knows I am not angry?",
                        To::End(0),
                    ),
                    reply(
                        "She is well. But she has forgotten you. Wolves do.",
                        "She has not. You are lying. But I think you are being nice. I will leave the bowl out anyway.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "When the wolves howl at night around Hearthvale, one window opens, and somebody howls back.",
            15,
            150,
        ),
        ending(
            "The bowl behind the last house is empty every morning. Jonas says nothing, and smiles.",
            15,
            140,
        ),
    ],
    ..SIMPLE
};

pub const THE_SILENT_MILL: Quest = Quest {
    title: "The Silent Mill",
    genre: Genre::Exploration,
    giver: Wystan,
    offer: &[Them(
        "The brook runs, the wheel stands still. I have checked everything. Something up at the spring is holding back the water, and it. Well. It sings.",
    )],
    accept: "I will follow the brook.",
    stages: &[
        stage(
            "Something is holding back the water of Millbrook. The spring rises in the Old Silver Mine.",
            &[
                look(
                    "Examine the spring",
                    Clue::Bones,
                    Cave(OldSilverMine, 2),
                    "Bones, dozens of them, piled up to form a dam. In between there are miner's lamps. This was no animal. The dead have built a wall to keep the water away from something.",
                ),
                look(
                    "Look behind the dam",
                    Clue::Glint,
                    Cave(OldSilverMine, 3),
                    "A lower gallery. On its wall, in chalk, are the marks of a shift: fourteen names, and fourteen times 'not yet up'. If the water came back, it would flood the gallery where they are still waiting.",
                ),
            ],
        ),
        stage(
            "The dead miners hold the water back because, for them, the shift has never ended. Ring the bell that ends it.",
            &[look(
                "Ring the shift bell",
                Clue::Glint,
                Cave(OldSilverMine, 1),
                "You pull the rope. The bell sounds through the mountain. For a long time nothing happens. Then you hear footsteps, many of them, tired and in no hurry, walking past you towards the exit. And then the water.",
            )],
        ),
        stage(
            "The brook is running again. Tell Wystan.",
            &[Talk(
                Wystan,
                &[
                    You("The wheel should be turning."),
                    Them(
                        "It is turning! And do you know what is strange? Fourteen people walked through the village last night. They nodded at me. My grandfather was one of them. He looked well.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(95, 210)],
    ..SIMPLE
};

pub const THE_MAP_WITHOUT_A_NORTH: Quest = Quest {
    title: "The Map Without a North",
    genre: Genre::Treasure,
    giver: Liora,
    level: 2,
    offer: &[Them(
        "Three pieces of one map, and none of them says where north is. The man who drew it was hiding something from his own guild. I know where the pieces are. I do not know how to get there without being eaten.",
    )],
    accept: "I am harder to eat.",
    stages: &[
        stage(
            "Liora is looking for three pieces of an old map.",
            &[
                find(
                    "Find the piece at Gnarled Hollow",
                    Clue::Papers,
                    At(GnarledHollow, (3, -3)),
                    "The first piece, woven into an old spider web like a fly.",
                    MapWest,
                ),
                find(
                    "Find the piece at the Moonlit Ring",
                    Clue::Papers,
                    At(MoonlitRing, (-2, -2)),
                    "The second piece, under a flat stone, surrounded by mushrooms that are slowly eating the paper.",
                    MapMiddle,
                ),
                find(
                    "Find the piece in Blackroot Burrow",
                    Clue::Papers,
                    Cave(BlackrootBurrow, 4),
                    "The third piece, in the hand of the man who had drawn it. He came very far, and not quite far enough.",
                    MapEast,
                ),
            ],
        ),
        stage(
            "You have all three pieces. Lay them before Liora.",
            &[Talk(
                Liora,
                &[
                    You("Three pieces. Now where is north?"),
                    Them(
                        "Look. If you hold it against the light, the holes are stars. It is not a map of the land. It is the sky above one single spot. And I know that spot. You can only see these stars like that from the Barrow of Kings.",
                    ),
                ],
            )],
        ),
        stage(
            "The map shows a place at the Barrow of Kings, beneath the stars.",
            &[look(
                "Dig where the stars point",
                Clue::Box,
                At(KingsBarrow, (-5, -3)),
                "A chest as small as a loaf. It holds gold, and a slip of paper: 'To whoever finds this: I have drawn every road there is. None of them was as beautiful as searching for one.'",
            )],
        ),
        stage(
            "Tell Liora what the map was hiding.",
            &[Talk(
                Liora,
                &[
                    You("Some gold, and a farewell."),
                    Them(
                        "Only that? No, no, you do not understand. That is the last entry of the greatest mapmaker who ever lived. It is going to hang above my desk. The gold is yours, of course.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(190, 300)],
    ..SIMPLE
};

pub const THE_QUARREL_OF_PINEHOLLOW: Quest = Quest {
    title: "The Quarrel of Pinehollow",
    genre: Genre::Intrigue,
    giver: Fenn,
    offer: &[Them(
        "You are a neutral party? Good. Aurel and I have not spoken for eleven years. Now that stubborn old goat is ill, and nobody will tell me how bad it is. Not that I care.",
    )],
    accept: "I will ask. Not that you care.",
    stages: &[
        stage(
            "Fenn wants to know how Aurel is. Not that Fenn cares.",
            &[Talk(
                Aurel,
                &[
                    You("Somebody would like to know how you are."),
                    Them(
                        "Fenn. Eleven years, and now a messenger. I have a cough, tell Fenn that. And that I still have not forgotten the thing with the boat.",
                    ),
                    You("What thing with the boat?"),
                    Them("Ask Fenn. I have forgotten it."),
                ],
            )],
        ),
        stage(
            "It is all about a boat. Ask Fenn.",
            &[Talk(
                Fenn,
                &[
                    You("What was the thing with the boat?"),
                    Them(
                        "We built one, together. To see the sea. Then Aurel said that I had drilled the hole. I said that it was Aurel. It went down with our lunch. It is still lying there, for all I know, by the Ferryman's Hut.",
                    ),
                ],
            )],
        ),
        stage(
            "The boat of Fenn and Aurel is said to be lying near the Ferryman's Hut.",
            &[look(
                "Examine the sunken boat",
                Clue::Box,
                At(FerrymansHut, (4, -4)),
                "The hole is as round as a coin, and the edges are gnawed. A beaver. It was a beaver. Eleven years. On the bench, two names are carved, and under them: 'To the sea!'",
            )],
        ),
        stage(
            "It was a beaver. Somebody has to tell the two of them.",
            &[
                Talk(
                    Fenn,
                    &[
                        You("It was a beaver."),
                        Them(
                            "A. Eleven years because of a beaver? Do not laugh! Oh, go on, laugh. I am going over there. I am taking soup with me. No! I am taking wood, nails and soup.",
                        ),
                    ],
                ),
                Talk(
                    Aurel,
                    &[
                        You("It was a beaver, Aurel."),
                        Them(
                            "A beaver. Hm. I have known that for ten years. I went and looked. But how do you tell somebody, after a whole year, that you were wrong? Is that Fenn out there? With planks?",
                        ),
                    ],
                ),
            ],
        ),
    ],
    endings: &[ending(
        "In Pinehollow, a boat is being built. It leaks. Both of them claim it was the other one.",
        60,
        200,
    )],
    ..SIMPLE
};

pub const SHEEP_AND_TEETH: Quest = Quest {
    title: "Sheep and Teeth",
    genre: Genre::Hunt,
    giver: Alric,
    offer: &[Them(
        "Eleven sheep yesterday, nine today. I can only count to twenty, but even I can see where this is going. The wolves come from the cave in the south-east.",
    )],
    accept: "I will count the wolves for you.",
    stages: &[
        stage(
            "Wolves from Hollowroot Cave are taking Alric's sheep.",
            &[Fight(
                "Drive the wolves out of the cave",
                Cave(HollowrootCave, 2),
                &[Wolf, Wolf, Wolf, Wolf],
            )],
        ),
        stage(
            "Alric's sheep can sleep again. Maybe he will too.",
            &[Talk(
                Alric,
                &[
                    You("No more wolves in the cave."),
                    Them(
                        "And nine sheep in the barn! Nine, ten. No, the tenth one is my dog. Here, for your trouble.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(65, 85)],
    ..SIMPLE
};

pub const WHAT_LIVES_IN_THE_HAY: Quest = Quest {
    title: "What Lives in the Hay",
    genre: Genre::Hunt,
    giver: Hanno,
    offer: &[Them(
        "There is something in my barn. It has eight legs, or it is four things with two legs each. I have not looked that closely.",
    )],
    accept: "I will look closely.",
    stages: &[
        stage(
            "Something is living in the barn of Saltmeadow Farm.",
            &[Fight(
                "Clear the barn",
                Room(SaltmeadowFarm, Barn, 0, (0, 4)),
                &[Spider, Spider],
            )],
        ),
        stage(
            "Tell Hanno how many legs it was.",
            &[Talk(
                Hanno,
                &[
                    You("Sixteen legs. Two spiders."),
                    Them(
                        "Sixteen! And I slept above them. My wife said it was the wind. My wife has been sleeping at her sister's since then. Here, take this.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(50, 65)],
    ..SIMPLE
};

pub const SEED_FOR_SOUTHMEAD: Quest = Quest {
    title: "Seed for Southmead",
    genre: Genre::Delivery,
    giver: Pell,
    offer: &[Them(
        "No seed, no harvest. I have paid Bram in Aldermark for a sack of it, and now he says that the road is too dangerous. For him! I would have to eat it on the way back, if I went myself. I am that hungry.",
    )],
    accept: "I will bring you your seed.",
    stages: &[
        stage(
            "Pell of Southmead Farm is waiting for a sack of seed from Bram in Aldermark.",
            &[Receive(
                Bram,
                &[
                    You("I am here for Pell's seed."),
                    Them(
                        "At last, somebody with a weapon. There it is. It is the good kind, tell Pell that. And tell Pell I threw in some carrots. I have a bad conscience and too many carrots.",
                    ),
                ],
                SeedSack,
            )],
        ),
        stage(
            "Bring the seed to Southmead Farm, south of Hearthvale.",
            &[Hand(
                Pell,
                &[
                    You("Your seed. And carrots."),
                    Them(
                        "Carrots! It has been months since somebody gave me something that I did not have to dig up first. Here, it is not much. Come back in autumn. Then it will be more.",
                    ),
                ],
                SeedSack,
            )],
        ),
    ],
    endings: &[reward(45, 90)],
    ..SIMPLE
};

pub const HERBS_BY_MOONLIGHT: Quest = Quest {
    title: "Herbs by Moonlight",
    genre: Genre::Gathering,
    giver: Sorrel,
    offer: &[Them(
        "Nightbell only grows in the Moonlit Ring, and only if you do not talk about it. I talk too much. It was already wilting when I thought about it.",
    )],
    accept: "I will keep quiet and pick it.",
    stages: &[
        stage(
            "Sorrel needs nightbell from the Moonlit Ring, north-east of Pinehollow.",
            &[find(
                "Pick the nightbell",
                Clue::Plant,
                At(MoonlitRing, (1, 1)),
                "You say nothing. The flower says nothing. It is the best conversation that you have had in days.",
                Nightbell,
            )],
        ),
        stage(
            "Bring the nightbell to Sorrel.",
            &[Hand(
                Sorrel,
                &[
                    You("..."),
                    Them(
                        "You did not say a word the whole way? You are perfect! It is still blue! Oh no, now I am talking. Quick, into the pot with it!",
                    ),
                ],
                Nightbell,
            )],
        ),
    ],
    endings: &[reward(40, 75)],
    ..SIMPLE
};

pub const TOMAS_LAST_ROUND: Quest = Quest {
    title: "Tomas' Last Round",
    genre: Genre::Delivery,
    giver: Tomas,
    requires: &[QuestId::LetterToTheNorth],
    offer: &[Them(
        "You found Frosthold, so you will find this as well. Three letters. They have been in my bag for a while. Well. For six years. I was ashamed. Please hand them over and do not say how late they are.",
    )],
    accept: "I will say that the road was long.",
    stages: &[
        stage(
            "Tomas asks you to deliver three letters that are six years late.",
            &[
                Talk(
                    Halvar,
                    &[
                        You("A letter for you. The road was long."),
                        Them(
                            "From my sister. She says she will visit me in spring. She did come, six years ago. She was furious that I had not baked anything. So that was why!",
                        ),
                    ],
                ),
                Talk(
                    Greta,
                    &[
                        You("Post. The road was long."),
                        Them(
                            "An offer of marriage? From Wystan? He has not been able to look me in the eye for six years, and I thought that it was my cooking!",
                        ),
                    ],
                ),
                Talk(
                    Hedda,
                    &[
                        You("A letter. It is a little late."),
                        Them(
                            "It says: 'Do not buy the tavern, the roof is leaking.' Hm. Well. Now I know that too.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "All the letters have been delivered. Tell Tomas.",
            &[Talk(
                Tomas,
                &[
                    You("All three. Nobody was angry. Or only a little."),
                    Them(
                        "My bag is empty. Do you know that I have not seen the bottom of it for thirty years? There is a hole in it. Thank you. I think I shall stay at home now.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(60, 130)],
    ..SIMPLE
};
