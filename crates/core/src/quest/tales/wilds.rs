//! Quests about what hides far from the roads.

use super::prelude::*;

pub const THE_ROOT_THAT_SPEAKS: Quest = Quest {
    title: "The Root That Speaks",
    genre: Genre::Mystery,
    giver: Eirik,
    requires: &[QuestId::SilkAndVenom],
    level: 4,
    offer: &[Them(
        "Since the spiders are gone, I can hear something else in the Gloomwood. Singing. Human voices, always at the new moon. And in the villages, people are going missing who nobody misses. Beggars. Widows.",
    )],
    accept: "I will find out who is singing.",
    stages: &[
        stage(
            "People are vanishing, and there is singing in the Gloomwood at night. Aldous the hermit lives in the middle of it.",
            &[
                Talk(
                    Aldous,
                    &[
                        You("Who sings in the forest at night?"),
                        Them(
                            "The neighbours. They wear masks of bark and always greet me politely. They asked me whether I wanted to join them. I said that I do not sing. Since then, they have left me alone. One of them lost this.",
                        ),
                    ],
                ),
                look(
                    "Examine the hollow",
                    Clue::Ashes,
                    At(GnarledHollow, (-3, -3)),
                    "A circle of ash and bowls that are not for food. Somebody has scratched a word into every tree around here: DEEPER.",
                ),
            ],
        ),
        stage(
            "The masked ones meet in Blackroot Burrow. Somewhere there must be proof of what they want.",
            &[find(
                "Search the burrow",
                Clue::Papers,
                Cave(BlackrootBurrow, 3),
                "A mask made of bark hangs on a root. Under it lies a little book in which somebody has written down with great joy how he lost himself.",
                CultBook,
            )],
        ),
        stage(
            "The cult feeds people to a root under the forest. Their speaker calls herself the Gardener. She waits in the deepest chamber.",
            &[Decide(
                Gardener,
                &[
                    Them(
                        "No mask. How rude. But you have come all the way down here. That is half of the prayer.",
                    ),
                    You("Where are the missing people?"),
                    Them(
                        "They were lonely, and now they are not. The root remembers each of them. Do you want to hear? It says your name as well. It has been saying it ever since you came into the forest.",
                    ),
                ],
                &[
                    reply(
                        "Then it will also remember how this ends.",
                        "What a pity. You would have been such a beautiful branch.",
                        To::Stage(3),
                    ),
                    reply(
                        "Let me hear it.",
                        "Put your hand on it. Yes. There. Everybody cries the first time.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "The Gardener has called her flock. End it, and the root with it.",
            &[Fight(
                "Defeat the cult of the root",
                Cave(BlackrootBurrow, 5),
                &[Bandit, Bandit, Wight, Wight, FenWitch],
            )],
            To::Stage(5),
        ),
        stage(
            "The root showed you something: voices, hundreds of them, and among them one that whispers 'burn it'. The cut in the bark is deep enough for a torch.",
            &[look(
                "Push the torch into the root",
                Clue::Glint,
                Cave(BlackrootBurrow, 5),
                "It does not scream. It sighs, in hundreds of voices. One after another they say a name, their own, and then fall silent. The Gardener stands in the smoke and cries like a child that has woken up.",
            )],
        ),
        stage(
            "The singing has stopped. Tell Eirik.",
            &[Talk(
                Eirik,
                &[
                    You("It was a cult. And something beneath the forest. Both are gone."),
                    Them(
                        "I heard it. Three nights ago, the birds came back. I had forgotten what they sound like. Here. And if you still hear it at night: that is normal. It goes away. Mostly.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "In the Gloomwood, the trees now grow apart from one another, as if they had let go of each other's hands.",
        260,
        420,
    )],
    ..SIMPLE
};

pub const FALSE_COINS: Quest = Quest {
    title: "False Coins",
    genre: Genre::Intrigue,
    giver: Bram,
    level: 3,
    offer: &[Them(
        "Bite on this. Go on. Soft as cheese, right? One coin in ten is false, and I notice it only when it is too late. Whoever makes them is good. Too good to be stopped by the guard, if you know what I mean.",
    )],
    accept: "I will follow the money.",
    stages: &[
        stage(
            "False coins are going around in Aldermark. Find out where they come from.",
            &[
                Receive(
                    Bram,
                    &[Them(
                        "Take this one with you. And do not buy anything with it.",
                    )],
                    FalseCoin,
                ),
                Talk(
                    Dagmar,
                    &[
                        You("Can you tell me something about this coin?"),
                        Them(
                            "Lead, with a skin of silver. And it is good work. You would need a press for that, and a lot of heat. And look at the edge: there is ash in it. Grey and fine. We do not have ash like that here.",
                        ),
                    ],
                ),
                Talk(
                    Hollis,
                    &[
                        You("Do you get many of these?"),
                        Them(
                            "More than real ones, lately. The man with the burnt hands gives them to me. Very generous. He comes with the carts from Ashen Watch.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The coins come from the Ashlands. Varro in Ashen Watch sees every cart.",
            &[Talk(
                Varro,
                &[
                    You("A man with burnt hands. Do you know him?"),
                    Them(
                        "Sable. He used to work in the mint of Aldermark, until they let him go. He rented the tunnels beneath the ember pit from nobody. Nobody else wants them. He always says hello. Please do not hurt him too much.",
                    ),
                ],
            )],
        ),
        stage(
            "Sable, a former master of the mint, has his workshop near the Ember Pit.",
            &[
                Fight(
                    "Get past the workshop's guardians",
                    At(EmberPit, (-3, -3)),
                    &[EmberFiend, EmberFiend, EmberFiend],
                ),
                find(
                    "Search the workshop",
                    Clue::Box,
                    At(EmberPit, (3, -4)),
                    "A press, crates full of blanks and a book of orders. Most of them are small. One of them is enormous, and it carries the seal of Aldermark's council.",
                    OrderBook,
                ),
            ],
        ),
        stage(
            "The largest customer for false coins is the council of Aldermark itself. Sable is waiting at his press.",
            &[Decide(
                Sable,
                &[
                    You("The council orders false money from you?"),
                    Them(
                        "They dismissed me because I refused. And then they came back, with a purse. There is no silver left in the treasury, friend. None. If that gets out, nobody will accept a coin anymore, and then they will starve behind those pretty walls.",
                    ),
                    You("So you lie to everybody."),
                    Them(
                        "A coin is a promise. I make promises. Good ones, by the way, look at the edges.",
                    ),
                ],
                &[
                    reply(
                        "Then it has to come out. The city has a right to know.",
                        "Then you had better tell Odric first, and have a horse ready. I shall be packing.",
                        To::Stage(4),
                    ),
                    reply(
                        "Make them better. So good that nobody notices.",
                        "Ha! You are the first one who understands my trade. More silver in the skin, then. Three more strokes. Go and tell Bram that it has been dealt with.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Tell Castellan Odric that his treasury is empty.",
            &[Talk(
                Odric,
                &[
                    You("Your council pays with lead."),
                    Them(
                        "I. Sit down. No, I had better sit down. I signed it. I thought that it was an order for buttons. I shall sell the hall's silver. All of it. And then I shall stand in the market and explain it. Will you stand next to me?",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Tell Bram that the matter has been dealt with.",
            &[Talk(
                Bram,
                &[
                    You("There will be no more bad coins."),
                    Them(
                        "Splendid! Look, this one came in this morning, perfect! I could hardly tell it from. Why are you looking at me like that?",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "For three weeks, people in Aldermark traded in eggs and nails. Then the new coins came, small, thin and real.",
            230,
            380,
        ),
        ending(
            "Aldermark flourishes. Nobody knows that it is built on a promise, apart from you and a man with burnt hands.",
            340,
            340,
        ),
    ],
    ..SIMPLE
};

pub const THE_KINGS_SHADOW: Quest = Quest {
    title: "The King's Shadow",
    genre: Genre::Mystery,
    giver: Liora,
    requires: &[QuestId::TheBlackWyrm],
    level: 9,
    offer: &[
        Them(
            "You have slain the wyrm, and I should be happy. But the crown is still humming. Louder than before.",
        ),
        You("It was supposed to bind the wyrm."),
        Them(
            "That is what I thought. I have read it again. We translated it wrongly. It does not say 'the crown that binds the beast'. It says 'the beast that binds the crown'.",
        ),
    ],
    accept: "Then what have I set free?",
    stages: &[
        stage(
            "The wyrm was the guardian, until the orcs took it from its post. Liora needs to know what it was guarding.",
            &[
                find(
                    "Search Wyrm's Peak",
                    Clue::Papers,
                    At(WyrmsPeak, (-4, -3)),
                    "Behind the wyrm's bed of gold there is a stone tablet, polished by centuries of scales. It was lying on it, like a hen on an egg.",
                    StoneTablet,
                ),
                look(
                    "Examine the barrow king's throne",
                    Clue::Ashes,
                    At(KingsBarrow, (1, 1)),
                    "The throne is empty, and the ash on it is fresh. On the backrest, there is a shadow without anybody to cast it. As you approach, it turns its head.",
                ),
            ],
        ),
        stage(
            "The tablet speaks of a king who gave away his body and kept his shadow. Halvar knows the old songs.",
            &[Talk(
                Halvar,
                &[
                    You("Do you know a song about a king without a body?"),
                    Them(
                        "My grandmother sang it to keep us in bed. 'Three lights he cannot bear: that of the dead, that of the deep, that of the one who forgives.' I never knew what it meant. I stayed in bed.",
                    ),
                ],
            )],
        ),
        stage(
            "Three lights: that of the dead, that of the deep, and that of the one who forgives.",
            &[
                find(
                    "Light of the dead: the Sunken Graves",
                    Clue::Glint,
                    At(SunkenGraves, (2, -3)),
                    "Between the graves, a small flame floats above the water. It comes to you as if it had been waiting to be fetched.",
                    DeadLight,
                ),
                find(
                    "Light of the deep: the Frostvein Cavern",
                    Clue::Glint,
                    Cave(FrostveinCavern, 5),
                    "Right at the bottom, where there has never been any light, the ice itself is glowing. A splinter of it does not melt in your hand.",
                    DeepLight,
                ),
                Talk(
                    Varro,
                    &[
                        You("I need the light of somebody who forgives."),
                        Them(
                            "From me? They banished me, they laughed at me, and then they apologised with a ham. Hm. Yes. You know what, I have forgiven them. Just now. It feels strange. Is it that what you need? Look, my lantern has gone on by itself.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "With three lights, the shadow can be faced. It has gone back to the Barrow of Kings.",
            &[Fight(
                "Face the King's Shadow",
                At(KingsBarrow, (0, -3)),
                &[BarrowKing, Wight, Wight, Wight],
            )],
        ),
        stage(
            "The shadow lies on the ground, as shadows should. Liora is holding the crown.",
            &[Decide(
                Liora,
                &[
                    You("It is over. What about the crown?"),
                    Them(
                        "It has stopped humming. But if you put your ear to it, it is still breathing. What should we do with it?",
                    ),
                ],
                &[
                    reply(
                        "Melt it down. Nobody should ever wear it again.",
                        "Twelve hundred years of history, in a smelting pot. Yes. Yes, that is where it belongs. I shall write down everything first. And then I shall burn what I have written.",
                        To::End(0),
                    ),
                    reply(
                        "Hide it, and watch over it. Somebody has to know.",
                        "Like the wyrm, you mean. A strange inheritance. Well, I hardly ever leave the house anyway. I shall lie down on it, so to speak.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Torvald melted it down. The gold would not take any shape but that of a ring of light. It now hangs above the door of a school.",
            600,
            900,
        ),
        ending(
            "Liora's house has a new cellar, and she has a new habit: she sleeps very lightly, and always in the same spot.",
            600,
            900,
        ),
    ],
    ..SIMPLE
};

pub const DEAD_MENS_NAMES: Quest = Quest {
    title: "Dead Men's Names",
    genre: Genre::Exploration,
    giver: Corvin,
    requires: &[QuestId::BloodOnTheCobbles],
    offer: &[Them(
        "You know now what kind of man I am. Let me do one thing properly. On the old battlefield lie people whose families have never heard from them. They wore name tags. Bring me the ones you can find.",
    )],
    accept: "I will bring them home.",
    stages: &[
        stage(
            "Corvin is looking for the name tags of the fallen on the Old Battlefield.",
            &[
                look(
                    "First tag",
                    Clue::Bones,
                    At(OldBattlefield, (-4, 1)),
                    "'Runolf, baker.' He had a rolling pin with him instead of a mace.",
                ),
                look(
                    "Second tag",
                    Clue::Bones,
                    At(OldBattlefield, (3, -2)),
                    "'Signy, sister of Hedda.' The tag has been polished until the letters almost vanished.",
                ),
                find(
                    "Third tag",
                    Clue::Bones,
                    At(OldBattlefield, (1, 4)),
                    "'Anders.' Nothing else. On the back somebody has scratched with a nail: 'Tell her that I was not afraid.'",
                    NameTags,
                ),
            ],
        ),
        stage(
            "One of the fallen was a sister of Hedda, the innkeeper.",
            &[Talk(
                Hedda,
                &[
                    You("This belonged to your sister."),
                    Them(
                        "Signy. She was always polishing everything. Spoons, buttons. I have kept a place free for her at the counter, for nine years. I think I can let somebody sit there now. Who did Anders belong to?",
                    ),
                    You("I do not know. It says: tell her that I was not afraid."),
                    Them(
                        "Then I shall hang it up here. Sooner or later, everybody comes through this door.",
                    ),
                ],
            )],
        ),
        stage(
            "Report to Corvin.",
            &[Talk(
                Corvin,
                &[
                    You("Runolf, Signy and Anders."),
                    Them(
                        "Runolf, Signy and Anders. I am writing it down. I am writing all of them down now, the bridge too. It is a long list. But it is a better one than the last.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "A year later, a woman asked for a glass of water in the tavern of Aldermark. She saw the tag on the wall and stayed until closing time.",
        80,
        220,
    )],
    ..SIMPLE
};

pub const THE_BRICKED_UP_FOREMAN: Quest = Quest {
    title: "The Foreman's Wall",
    genre: Genre::Mystery,
    giver: Greta,
    requires: &[QuestId::AnHonestBlade],
    offer: &[Them(
        "You were behind my father's wall. I have to know now. Why did he wall it up? He came home that evening, washed his hands for an hour and never spoke again.",
    )],
    accept: "I will look again, for you.",
    stages: &[
        stage(
            "Greta's father once walled up a gallery in the Old Silver Mine. Find out why.",
            &[find(
                "Search the walled-up gallery",
                Clue::Papers,
                Cave(OldSilverMine, 5),
                "Tools, laid out neatly. And a shift book in which the last page is written in a different hand on every line.",
                ShiftBook,
            )],
        ),
        stage(
            "The miners had asked the foreman to wall them in, because they had fallen ill and did not want to bring it home. Tell Greta.",
            &[Talk(
                Greta,
                &[
                    You(
                        "They had the black cough. All fourteen of them. They asked him to do it, so that the village would live.",
                    ),
                    Them(
                        "He could not tell us. Of course. Otherwise somebody would have opened it. He bore that all alone, and we thought that he did not love us anymore.",
                    ),
                    You("Each of them thanked him. It says so here."),
                    Them(
                        "May I keep the book? I would like to read it to him. He is buried just over there. I think he would like to hear it.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "In Millbrook there are now fifteen stones instead of one. The fifteenth is the largest, and always has flowers.",
        70,
        210,
    )],
    ..SIMPLE
};

pub const THE_PRISONER_OF_RAVEN_KEEP: Quest = Quest {
    title: "The Prisoner of Raven Keep",
    genre: Genre::Rescue,
    giver: Halvar,
    level: 3,
    offer: &[Them(
        "The crows bring me things. Buttons, spoons. Yesterday it was a note. I thought it was a joke, until I saw that it was written in blood. Well. In beetroot, I think. But still.",
    )],
    accept: "Show me the note.",
    stages: &[
        stage(
            "A crow brought Halvar a call for help.",
            &[Receive(
                Halvar,
                &[Them(
                    "Here. Whoever it is, they have got good handwriting for somebody in mortal danger.",
                )],
                BeetNote,
            )],
        ),
        stage(
            "Somebody is being held captive at Raven Keep.",
            &[Fight(
                "Defeat the jailers",
                At(RavenKeep, (3, -3)),
                &[Bandit, Bandit, BanditArcher],
            )],
        ),
        stage(
            "The jailers are gone. Somebody is calling from between the pillars, rather impatiently.",
            &[Decide(
                Ottilie,
                &[
                    Them(
                        "Finally! Do you know how hard it is to train a crow? I am Ottilie, daughter of a house that you do not need to know. They want a ransom for me.",
                    ),
                    You("You are free. I can take you home."),
                    Them(
                        "Home. To the fiance, with the wet hands. You know, apart from the beetroot, it was rather nice here. Nobody asked me to embroider.",
                    ),
                ],
                &[
                    reply(
                        "Then do not go home. The road is open.",
                        "Can one just do that? One can just do that! I am taking the crow with me. If anybody asks: I was eaten.",
                        To::End(0),
                    ),
                    reply(
                        "Your family is worried about you.",
                        "My family is worried about the dowry. But my grandmother, yes. Her. All right. You carry the crow.",
                        To::Stage(3),
                    ),
                ],
            )],
        ),
        stage_to(
            "Ottilie is on her way home. Tell Halvar.",
            &[Talk(
                Halvar,
                &[
                    You("It was a noble lady with a talent for crows."),
                    Them(
                        "That explains the spelling. A rider has already been here, with this purse, and a letter from a grandmother. She writes that the engagement is off. She sounds very pleased about it.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "There are tales of a wandering lady with a crow on her shoulder, who cheats at cards and never embroiders.",
            60,
            260,
        ),
        ending(
            "Ottilie's grandmother had the fiance with the wet hands thrown out personally.",
            210,
            220,
        ),
    ],
    ..SIMPLE
};

pub const THE_LIGHT_IN_THE_HOLLOW_TOWER: Quest = Quest {
    title: "The Light in the Hollow Tower",
    genre: Genre::Exploration,
    giver: Nerys,
    level: 4,
    offer: &[Them(
        "You can see it from the harbour at night. A light in the Hollow Tower, far in the north. Three ships steered by it, and all three ran aground. There is no keeper there. There has not been one for eighty years.",
    )],
    accept: "I will put out that light.",
    stages: &[
        stage(
            "A light in the Hollow Tower north of Saltmere is leading ships astray.",
            &[
                Fight(
                    "Fight your way into the tower",
                    At(HollowTower, (-3, -3)),
                    &[Wight, Wight, Wight],
                ),
                find(
                    "Examine the lantern",
                    Clue::Papers,
                    At(HollowTower, (2, 2)),
                    "It burns without oil. Next to it lies a keeper's journal. The entries do not stop eighty years ago. The last one is from yesterday.",
                    KeepersJournal,
                ),
            ],
        ),
        stage(
            "The dead keeper still does his duty. He does not know that the coast has moved and that the light now leads to the rocks.",
            &[look(
                "Write him an entry",
                Clue::Papers,
                At(HollowTower, (-2, 3)),
                "You write: 'The harbour has a new light. You are relieved. Thank you for your service.' For a while nothing happens. Then the pen moves, all by itself: 'Received. Good night.' And the light goes out.",
            )],
        ),
        stage(
            "The coast is dark. Tell Nerys.",
            &[Talk(
                Nerys,
                &[
                    You("He has been relieved."),
                    Them(
                        "He? You mean that for eighty years, somebody. Oh. And we cursed him. We shall light our own lamp tonight, at the end of the pier. And we shall give it his name. Do you know it?",
                    ),
                    You("It says 'Keeper' on every page."),
                    Them("Then that is what we will call it."),
                ],
            )],
        ),
    ],
    endings: &[reward(180, 300)],
    ..SIMPLE
};

pub const THE_HUNGRY_CAVE: Quest = Quest {
    title: "The Hungry Cave",
    genre: Genre::Hunt,
    giver: Ingmar,
    requires: &[QuestId::TheBitterWell],
    offer: &[Them(
        "I want to bring Ingrid home. But I cannot get in there, the dead are standing in the way. Make a path for me. Please.",
    )],
    accept: "I will clear the way for you.",
    stages: &[
        stage(
            "Ingmar wants to fetch Ingrid out of the Weeping Cave. Clear the way.",
            &[
                Fight(
                    "Clear the western passage",
                    Cave(WeepingCave, 2),
                    &[Wight, Wight],
                ),
                Fight(
                    "Clear the lower chamber",
                    Cave(WeepingCave, 4),
                    &[Wight, Wight, Spider],
                ),
            ],
        ),
        stage(
            "The way is clear. Tell Ingmar.",
            &[Talk(
                Ingmar,
                &[
                    You("You can go now."),
                    Them(
                        "I have got the cart ready, and a blanket. It is stupid, a blanket. She always had cold feet. Thank you. I want to do the rest alone.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(70, 180)],
    ..SIMPLE
};

pub const A_NEST_IN_THE_GLOOM: Quest = Quest {
    title: "A Nest in the Gloom",
    genre: Genre::Hunt,
    giver: Aldous,
    requires: &[QuestId::TheHermitsRiddles],
    offer: &[Them(
        "I like spiders. I really do. But now they are beginning to answer my riddles, and that is going too far. Eight of them, please. The clever ones, if you can tell.",
    )],
    accept: "I will ask them a riddle first.",
    stages: &[
        stage(
            "Aldous wants eight spiders gone. They live in the Gloomwood and in Spider Hollow.",
            &[Kill(Spider, 8)],
        ),
        stage(
            "Tell Aldous.",
            &[Talk(
                Aldous,
                &[
                    You("Eight. None of them knew the answer."),
                    Them(
                        "Thank goodness. What was the riddle? No, do not tell me. I want to have something to think about tonight. Here, and some soup.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(85, 140)],
    ..SIMPLE
};

pub const GRAVE_GOODS: Quest = Quest {
    title: "Grave Goods",
    genre: Genre::Delivery,
    giver: Ysolde,
    offer: &[Them(
        "A patient paid me with this brooch. Since then, my kettle boils over whenever I turn my back, and somebody keeps pulling off my blanket. It was stolen from a grave. Take it back before she gets angry.",
    )],
    accept: "I will return it, politely.",
    stages: &[
        stage(
            "A stolen brooch has to be returned to the Sunken Graves, south of the Fen Hut.",
            &[Receive(
                Ysolde,
                &[Them(
                    "Here. Do not put it on. I put it on. For three days I could only speak in rhyme.",
                )],
                GraveBrooch,
            )],
        ),
        stage(
            "Put the brooch back where it belongs.",
            &[look(
                "Return the brooch",
                Clue::Bones,
                At(SunkenGraves, (-3, -3)),
                "An open grave, and in it a skeleton with folded arms, looking rather offended. You pin the brooch back on. The arms relax. You could swear that it nods.",
            )],
        ),
        stage(
            "Tell Ysolde that she can sleep in peace.",
            &[Talk(
                Ysolde,
                &[
                    You("She has it back. I think she has forgiven you."),
                    Them(
                        "I know. This morning my blanket was tucked in. That is almost worse. Here, for you. From now on, I only take eggs.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(55, 110)],
    ..SIMPLE
};

pub const ASHES_FOR_THE_SCHOLAR: Quest = Quest {
    title: "Ashes for the Scholar",
    genre: Genre::Gathering,
    giver: Ilvane,
    requires: &[QuestId::TheSleeplessTower],
    level: 3,
    offer: &[Them(
        "Corin sleeps like a stone, and I can work again. I need ash from the Ember Pit, from the very centre, still warm. Use the iron box. The wooden one was a mistake. I miss those eyebrows.",
    )],
    accept: "I will keep my eyebrows out of it.",
    stages: &[
        stage(
            "Ilvane needs warm ash from the centre of the Ember Pit in the Ashlands.",
            &[find(
                "Collect ash",
                Clue::Ashes,
                At(EmberPit, (0, 0)),
                "The box becomes hot, but it holds. In the ash, you see pictures for a moment: a tower, a fire, a laughing child. Then it is just ash.",
                WarmAsh,
            )],
        ),
        stage(
            "Bring the ash to Ilvane.",
            &[Hand(
                Ilvane,
                &[
                    You("Still warm. And I saw something in it."),
                    Them(
                        "A child? That would be me. The ash remembers what was burnt. I have been looking for that day for a long time. Leave the box here, please. And take the whole purse. Yes, the whole one.",
                    ),
                ],
                WarmAsh,
            )],
        ),
    ],
    endings: &[reward(170, 200)],
    ..SIMPLE
};
