//! Tales for experienced heroes. Six of them tell what came of slaying the wyrm, and why the warlord
//! of the orcs would like to have it.

use super::prelude::*;

// The wyrm had a purpose

pub const WHAT_THE_WYRM_WAS_FOR: Quest = Quest {
    title: "What the Wyrm Was For",
    genre: Genre::Mystery,
    giver: Liora,
    requires: &[QuestId::TheBlackWyrm],
    level: 12,
    offer: &[
        Them("I have to tell you something, and I would like you to sit down first."),
        You("I prefer to stand."),
        Them(
            "The stones are humming again. All three. They should be silent, now that the wyrm is dead. I have gone over my translation eleven times. There is a word in it, 'keeper'. I thought that it was us.",
        ),
        You("And who is it?"),
        Them(
            "I think it was the wyrm, before the orcs put a collar on it. I think that we have killed somebody who was working.",
        ),
    ],
    accept: "Then let us find out what the work was.",
    stages: &[
        stage(
            "The standing stones hum, although the wyrm is dead. Liora wants to know what is different. Look at the South Stone, south of Hearthvale, and at the East Stone, north of Saltmere.",
            &[
                look(
                    "Examine the South Stone",
                    Clue::Ashes,
                    At(SouthStone, (2, -2)),
                    "The ash of centuries lies at its foot, and it is still warm in the middle. Wyrm fire. It came here, again and again, with the collar on its neck and without, and burnt something. Among the ashes lie buckles, rings and teeth.",
                ),
                look(
                    "Examine the East Stone",
                    Clue::Tracks,
                    At(EastStone, (2, -2)),
                    "Bare feet in the mud. Dozens of them, old and young, side by side and all in step. They come up out of the ground, and they go north.",
                ),
            ],
        ),
        stage(
            "The wyrm burnt something at the stones, and now something walks. The tracks began at a grave. Look into the King's Barrow, north of Pinehollow.",
            &[
                Fight(
                    "Get past those who have risen",
                    At(KingsBarrow, (-3, -3)),
                    &[Wight, Wight, Wight],
                ),
                find(
                    "Read the back of the king's slab",
                    Clue::Bones,
                    At(KingsBarrow, (4, -3)),
                    "Nobody ever turned it over. The king lay on it. The letters are small and hasty, as if somebody had been ashamed of them.",
                    SlabRubbing,
                ),
            ],
        ),
        stage(
            "The slab of the barrow king has writing on its back. Read the rubbing, then take it to Liora in Pinehollow.",
            &[Hand(
                Liora,
                &[
                    You("It was written by the people who raised the stones."),
                    Them(
                        "'We have called them, and they come, and we cannot tell them to go home.' Oh. Oh no. They called their dead. And when it could not be undone, they set a fire to watch over it.",
                    ),
                    You("The wyrm."),
                    Them(
                        "It burnt whoever got up. Every night, for a thousand years. It took a sheep now and then, and we wrote songs about how wicked it was. Then somebody put iron round its neck, and by day it had to burn villages, and at night it still came here. I asked you to do it. I want you to remember that it was I who asked.",
                    ),
                ],
                SlabRubbing,
            )],
        ),
        stage(
            "The dead are rising, and nobody burns them any more. People in Hearthvale have to be warned. Speak to Maren.",
            &[Decide(
                Maren,
                &[
                    Them(
                        "There is the hero! They want to put up a statue of you, by the well. What is that face for?",
                    ),
                    You("The wyrm kept the dead in their graves, Maren."),
                    Them(
                        "My husband lies behind the chapel. I bring him flowers on Sundays. What do I tell the people here? They have only just begun to sleep.",
                    ),
                ],
                &[
                    reply(
                        "The truth. They should bar their doors.",
                        "Then I will ring the bell tonight. They will not want the statue any more. I am sorry.",
                        To::Stage(4),
                    ),
                    reply(
                        "Nothing yet. Let them sleep while I deal with it.",
                        "I will take a chair and sit down by the chapel, then. Somebody should be there when he wakes. Hurry, will you?",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Hearthvale has barred its doors. The first of the dead are coming over the field at Goldenfield Farm, north-east of the village. Stop them.",
            &[Fight(
                "Stop the dead",
                At(GoldenfieldFarm, (-7, 7)),
                &[Wight, Wight, Wight, Wight],
            )],
            To::End(0),
        ),
        stage_to(
            "Maren keeps watch alone, and nobody in Hearthvale knows why. The first of the dead are coming over the field at Goldenfield Farm, north-east of the village. Stop them before anybody sees them.",
            &[Fight(
                "Stop the dead",
                At(GoldenfieldFarm, (-7, 7)),
                &[Wight, Wight, Wight, Wight, Wight],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "There is no statue by the well. But there is a light in every window of Hearthvale, and somebody is awake behind each of them.",
            300,
            700,
        ),
        ending(
            "The statue looks very much like you. Maren walks past it every evening, with her chair under her arm.",
            400,
            700,
        ),
    ],
    road: &[meet(
        2,
        Attack(
            "Something gets up by the side of the road, and then something else.",
            &[Wight, Wight],
        ),
    )],
    ..SIMPLE
};

pub const THE_DEAD_GO_NORTH: Quest = Quest {
    title: "The Dead Go North",
    genre: Genre::Exploration,
    giver: Torhild,
    requires: &[QuestId::WhatTheWyrmWasFor],
    level: 16,
    offer: &[
        Them("You. Come here where it is light. My husband went past last night."),
        You("I am sorry, I thought that he..."),
        Them(
            "Fifty-one years ago. I washed him myself. He went past at the second hour, in his good coat, with a stone on his shoulder. I said, 'Jorgen'. He used to turn round when I said that.",
        ),
        You("There were others with him?"),
        Them(
            "A whole road full. They do nobody any harm, if nobody gets in their way. I am ninety-four, I cannot run after him any more. You have legs.",
        ),
    ],
    accept: "I will find him.",
    stages: &[
        stage(
            "Torhild of the Last Lantern has seen her dead husband walk by with a stone on his shoulder. He was buried in the Monks' Ossuary, in the far east. Look at his grave.",
            &[
                Fight(
                    "Calm what is left in the ossuary",
                    At(MonksOssuary, (-3, -4)),
                    &[Wight, Wight, Wight],
                ),
                look(
                    "Find Jorgen's grave",
                    Clue::Bones,
                    At(MonksOssuary, (4, -3)),
                    "JORGEN, LAMPLIGHTER. The lid was pushed up from below, and then put back in its place. Carefully. The flowers are lying on top again.",
                ),
            ],
        ),
        stage(
            "The dead leave their graves tidy and carry stones away. A trail leads north-west, to the Howling Den, and on from there to the Frozen Falls.",
            &[
                Fight(
                    "Drive off what hunts the procession",
                    At(HowlingDen, (-3, -4)),
                    &[Wolf, Wolf, Wolf, Bear],
                ),
                find(
                    "Look at what one of them has dropped",
                    Clue::Glint,
                    At(HowlingDen, (4, -3)),
                    "A dead woman is lying in the snow, torn apart by the wolves. Her hand is still holding on to a stone. It has been hewn, and there is a number on it: two thousand and eleven.",
                    NumberedStone,
                ),
            ],
        ),
        stage(
            "The stones that the dead carry are numbered. They are building something. Torhild's husband has halted at the Frozen Falls, far in the north-east.",
            &[Talk(
                Jorgen,
                &[
                    You("Jorgen? Torhild has sent me."),
                    Them("Two thousand and twelve."),
                    You("She called you, and you did not turn round."),
                    Them(
                        "There is a voice. It says, come, it is nearly done. I know that there was something before the voice. It had warm hands. Could you hold the stone for a moment? I want to remember, and it is so heavy.",
                    ),
                ],
            )],
        ),
        stage(
            "Jorgen has put down his stone and does not know for how long he can stay. Decide what becomes of him.",
            &[Decide(
                Jorgen,
                &[
                    Them(
                        "Torhild. She burnt the porridge. Every morning, for thirty years. I never told her that I like it that way.",
                    ),
                    You("You could tell her."),
                    Them(
                        "And then? The voice will come again, and I will get up from her table and go. She has buried me once. She did it very well.",
                    ),
                ],
                &[
                    reply(
                        "Come. One evening. I will stay by the door.",
                        "One evening. Yes. Do I look very bad? She always did my collar.",
                        To::Stage(4),
                    ),
                    reply(
                        "Then lie down. I will see to it that you stay down.",
                        "That is kind. Tell her about the porridge. And be quick, please, it is calling.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Jorgen has spent an evening at the Last Lantern. Torhild is waiting for you.",
            &[Talk(
                Torhild,
                &[
                    Them("He ate two plates. I do not know where he puts it. I did his collar."),
                    You("Where is he now?"),
                    Them(
                        "He asked me to do it. At dawn, before it could call him. I am ninety-four, and I have burnt my husband behind the house. Do not look at me like that. It was the best evening I have had in fifty-one years. Find whoever it is that calls them.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "You have burnt Jorgen at the falls, and others have noticed. They do not want anybody to be missing.",
            &[Fight(
                "Hold off the procession",
                At(FrozenFalls, (-3, -4)),
                &[Wight, Wight, Wight, Wight],
            )],
        ),
        stage_to(
            "Jorgen is at rest. Tell Torhild at the Last Lantern.",
            &[Talk(
                Torhild,
                &[
                    You("He remembered you. He liked the porridge burnt."),
                    Them(
                        "Thirty years! Thirty years I have scraped that pot and apologised! Oh, that man.",
                    ),
                    You("He is not going anywhere any more."),
                    Them(
                        "Good. Then I know again where he is. Find whoever it is that calls them, will you? Other people have husbands, too.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "There are two plates on Torhild's shelf again. She says that she cannot reach up to put the second one away.",
            380,
            950,
        ),
        ending(
            "Torhild burns her porridge every morning. On purpose, now.",
            420,
            950,
        ),
    ],
    ..SIMPLE
};

pub const THE_BELL_UNDER_THE_ICE: Quest = Quest {
    title: "The Bell under the Ice",
    genre: Genre::Treasure,
    giver: Ossur,
    requires: &[QuestId::TheDeadGoNorth],
    level: 18,
    offer: &[
        Them("Sit. Eat. And then tell me if you can hear it, too."),
        You("A bell?"),
        Them(
            "Under the ice. Since the autumn. My whole crew went down with the fleet, nineteen years ago, and now somebody rings, and the ice cracks from below. Last night there was a hand.",
        ),
        You("Whose hand?"),
        Them(
            "Sigge's. He had a hook tattooed on his thumb. I stood on it. God forgive me, I stood on his hand until it let go. I do not want to do that again. Make it stop.",
        ),
    ],
    accept: "I will silence the bell.",
    stages: &[
        stage(
            "A bell rings under the ice and calls the drowned. Ossur's crew lies with the Frozen Fleet, north-east of the Whaler's Hut. Look for the place from which the sound comes.",
            &[
                Fight(
                    "Fight those who have climbed out",
                    At(FrozenFleet, (-3, -4)),
                    &[Drowned, Drowned, Drowned, Drowned],
                ),
                find(
                    "Open the captain's locker",
                    Clue::Box,
                    At(FrozenFleet, (4, -3)),
                    "The captain wrote on, even after the ice had closed. The last lines are very calm.",
                    FleetLog,
                ),
            ],
        ),
        stage(
            "The captain's log tells of a bell in the caves of the Blue Depths, east of the fleet. Read it, and go down there.",
            &[
                Fight(
                    "Break through to the lower caves",
                    Cave(BlueDepths, 2),
                    &[Wight, Wight, Drowned, Drowned],
                ),
                look(
                    "Listen at the wall",
                    Clue::Tracks,
                    Cave(BlueDepths, 3),
                    "The sound does not come from above. The cave itself has been hewn in the shape of a bell, and the dead hang on the rope in turns. Their palms are worn down to the bone. None of them lets go before the next one has taken hold.",
                ),
            ],
        ),
        stage(
            "The ringers are the crew of the fleet. They will not let go of the rope while the bell has a voice.",
            &[
                Fight(
                    "Get the ringers away from the rope",
                    Cave(BlueDepths, 4),
                    &[Drowned, Drowned, Wight, Wight, Wight],
                ),
                find(
                    "Take the clapper out of the bell",
                    Clue::Glint,
                    Cave(BlueDepths, 5),
                    "It is not made of iron. It is a bone, as long as an arm, polished by a thousand years of ringing. A name is carved into it. Somebody loved whoever this was.",
                    BellClapper,
                ),
            ],
        ),
        stage(
            "The clapper is a bone with a name on it: SANNA. Ossur is waiting in his hut in the west.",
            &[Decide(
                Ossur,
                &[
                    Them(
                        "It has stopped. I dropped my spoon. Do you know how loud it is when something like that stops?",
                    ),
                    You("This was inside. It is a bone. A child's name is on it."),
                    Them(
                        "Burn it. Or sink it. Or... wait. They were my crew. If you ring it just once more, they would come up. I could say goodbye, properly, and not with my boot.",
                    ),
                ],
                &[
                    reply(
                        "No. The bell stays silent, Ossur.",
                        "Yes. Yes, you are right. I only wanted to have said it aloud.",
                        To::End(0),
                    ),
                    reply(
                        "Once. And I will stand next to you.",
                        "Then come outside. I have nineteen bowls. I have always had nineteen bowls.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage(
            "You have rung once. Nineteen came up through the ice, and something else came with them.",
            &[Fight(
                "Keep them away from Ossur",
                At(WhalersHut, (5, -5)),
                &[Drowned, Drowned, Drowned, Drowned, Drowned],
            )],
        ),
        stage_to(
            "The crew lies still, in a row, in front of the hut. Speak to Ossur.",
            &[Talk(
                Ossur,
                &[
                    Them(
                        "Sigge did not fight. Did you see it? He sat down in the snow and held out his bowl.",
                    ),
                    You("Are you all right?"),
                    Them(
                        "I said sorry about the hand. He shrugged. That was Sigge all over. Take the thing away from here. Somebody down there made a bell out of a child, and I want you to ask them why.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The ice has healed. Ossur still cooks for twenty, but he has started to eat some of it himself.",
            450,
            1200,
        ),
        ending(
            "Nineteen mounds lie behind the Whaler's Hut, with a bowl on each. They are always clean.",
            400,
            1350,
        ),
    ],
    ..SIMPLE
};

pub const THE_NAME_THEY_STRUCK_OUT: Quest = Quest {
    title: "The Name They Struck Out",
    genre: Genre::Mystery,
    giver: Shirin,
    requires: &[QuestId::TheBellUnderTheIce],
    level: 21,
    offer: &[
        Them(
            "You carry a bone with a name on it. Do not ask how I know. People in this city talk about nothing else.",
        ),
        You("Sanna. Do you know the name?"),
        Them(
            "I have read it. On a wall, in the desert, a thousand years old. Next to it was another one. Somebody has struck it out, with so much force that the chisel broke. I have the tip here. I have kept it for two years, because I cannot bear it.",
        ),
        You("You want to know who it was."),
        Them("One does not hate like that, unless one has loved first. Yes. I want to know."),
    ],
    accept: "Show me the walls.",
    stages: &[
        stage(
            "The name Sanna stands on walls in the desert, next to a name that was struck out. Shirin knows of two places: the Temple of the Buried Sun, far in the east, and the Singing Caves, halfway there.",
            &[
                Fight(
                    "Clear the temple",
                    At(TempleOfTheBuriedSun, (-3, -4)),
                    &[Wight, EmberFiend, EmberFiend, Wight],
                ),
                look(
                    "Read the wall in the temple",
                    Clue::Papers,
                    At(TempleOfTheBuriedSun, (4, -3)),
                    "A picture in three parts. A man carries a child. A man sits by a bed. A man stands in front of a grave, and behind him, in an endless row, stand people who hold out their hands to help him dig. Nobody digs downwards.",
                ),
                look(
                    "Listen in the Singing Caves",
                    Clue::Bones,
                    Cave(SingingCaves, 4),
                    "The wind sings in here, and if you stand in the right place, it has words. A lullaby. It breaks off, always at the same spot. Somebody never got any further.",
                ),
            ],
        ),
        stage(
            "He was a father. His people struck his name from the walls, but they will have buried a copy with their scribe. Search the Tombs of the Nine, in the far east of the desert.",
            &[
                Fight(
                    "Defeat the guardians of the tombs",
                    At(TombsOfTheNine, (-3, -4)),
                    &[Wight, Wight, Scorpion, Scorpion, Wight],
                ),
                find(
                    "Open the scribe's coffin",
                    Clue::Box,
                    At(TombsOfTheNine, (4, -3)),
                    "The scribe lies on her side, as if to shield something. There are eleven thin tablets beneath her. She has written down everything that she was told to forget.",
                    ScribesTablets,
                ),
            ],
        ),
        stage(
            "The scribe has saved the story of the man whose name was struck out. Read the tablets and bring them to Shirin in Qaresh.",
            &[Hand(
                Shirin,
                &[
                    Them("Give it here. Slowly. I-th-mar. Ithmar. So that is who you are."),
                    You("He called his daughter back."),
                    Them(
                        "He called, and everybody came but her. Every one who had ever died in this land. He sent them away, and they did not know where to go. So he told them to build. Stairs, down to where she is. And he has been sitting there ever since, a thousand years, and calls.",
                    ),
                    You("And where is there?"),
                    Them(
                        "The Graves of the First. But somebody was here yesterday and asked for the very same thing. A friendly woman, in mourning. She knew the name already. I have shown her everything. Was that wrong?",
                    ),
                ],
                ScribesTablets,
            )],
        ),
        stage(
            "A woman in mourning has asked Shirin about Ithmar. Laleh, the guide, sees everybody who leaves Qaresh. Ask her.",
            &[Talk(
                Laleh,
                &[
                    You("A woman in mourning, friendly. Which way did she go?"),
                    Them(
                        "West, and she was not alone. Thirty people, all in black, and they were singing. I have never seen such happy mourners. One of them gave me a flower.",
                    ),
                    You("Did she say what they want?"),
                    Them(
                        "'We are going to fetch them home.' I thought that she meant goats. There are men at the Bones of the Giant who turn back anybody who follows.",
                    ),
                ],
            )],
        ),
        stage_to(
            "The mourners have left guards at the Bones of the Giant, west of Qaresh. Get past them and find out where they have gone.",
            &[
                Fight(
                    "Defeat the guards",
                    At(BonesOfTheGiant, (-3, -4)),
                    &[Bandit, Bandit, BanditArcher, BanditArcher, Bandit],
                ),
                find(
                    "Search their camp",
                    Clue::Papers,
                    At(BonesOfTheGiant, (4, -3)),
                    "Black ribbons, a soup that is still warm, and a stack of leaflets. They have been written by hand, one by one, in beautiful letters.",
                    MournersLeaflet,
                ),
            ],
            To::End(0),
        ),
    ],
    endings: &[ending(
        "Shirin has carved a name into her wall, in the gap next to Sanna's. She says that one may be angry with somebody and still spell them correctly.",
        520,
        1500,
    )],
    ..SIMPLE
};

pub const THOSE_WHO_FETCH_THEM_HOME: Quest = Quest {
    title: "Those Who Fetch Them Home",
    genre: Genre::Intrigue,
    giver: Mabyn,
    requires: &[QuestId::TheNameTheyStruckOut],
    level: 25,
    offer: &[
        Them(
            "You are the one who knows about the dead. Come closer. My neighbour has her boy back.",
        ),
        You("Back from where?"),
        Them(
            "From the churchyard, dear. He sits at the table and has combed hair. A woman brought him, Vesna is her name, and she takes nothing for it. Half of Hollowmere has gone to her at Reedham. I have a daughter there, in the churchyard. I have put my shoes on three times today and taken them off again.",
        ),
        You("What stops you?"),
        Them("The boy. He smiles at whoever spoke last."),
    ],
    accept: "Keep your shoes off. I will look at it.",
    stages: &[
        stage(
            "A woman named Vesna gives people their dead back. She is in Reedham, far to the east of Hollowmere. Speak to her.",
            &[Talk(
                Vesna,
                &[
                    Them(
                        "Welcome. You look as if you were missing somebody, too. Everybody does, if one looks long enough.",
                    ),
                    You("You bring back the dead."),
                    Them(
                        "I only ask them. It was Ithmar who taught us how. They come because they are loved. My Lukan has been with me since the spring. Go and talk to him! And look at the houses, please. I have no secrets. That is the beautiful thing about it.",
                    ),
                ],
            )],
        ),
        stage(
            "Vesna has invited you to look around. Her son is in Reedham, and the families who were given their dead back live around the fen.",
            &[
                Talk(
                    Lukan,
                    &[
                        You("You are Vesna's son. How are you?"),
                        Them("I am well. Mother is well. It is a fine day."),
                        You("It is raining."),
                        Them(
                            "It is raining. It is a fine day. Would you do something for me? When she sleeps, I count. I am at four thousand. I do not know what I am counting, and I cannot stop. Do not tell her. She is so happy.",
                        ),
                    ],
                ),
                look(
                    "Look through a window at Saltreed Farm",
                    Clue::Tracks,
                    At(SaltreedFarm, (-6, -5)),
                    "A family at supper. Father, mother, grandmother. The grandmother's plate is full, yesterday's is standing next to it, and the one from the day before. They laugh at something that she has not said. All three living ones are grey with tiredness, and very thin.",
                ),
                look(
                    "Look at the churchyard of Hollowmere",
                    Clue::Bones,
                    At(Hollowmere, (-5, -5)),
                    "Eleven open graves. Two new ones next to them, filled in, with fresh names. The neighbour's boy is back. The neighbour's husband died on Tuesday. Of weakness, it says.",
                ),
            ],
        ),
        stage(
            "Where the dead come home, the living grow weak. Brother Odilo, the infirmarian of Highspire, or Hedra, the leech gatherer of Greywater, may know why. Hedra is nearer.",
            &[Talk(
                Hedra,
                &[
                    You("People who have their dead at home are wasting away."),
                    Them(
                        "Of course they are. What does a dead man live on? Somebody has to do the breathing for him. I have had nine of them here. I put a leech on one, and it let go again by itself. There was nothing in there.",
                    ),
                    You("How long do they have?"),
                    Them(
                        "As long as they love. The more, the quicker. That Vesna must be made of iron. Or she has somebody else pay for hers.",
                    ),
                ],
            )],
        ),
        stage(
            "Somebody else pays for Vesna's son. Her followers meet at the Leaning Stones, west of Reedham. Find out what they do there.",
            &[
                Fight(
                    "Get past her guards",
                    At(LeaningStones, (-3, -4)),
                    &[Bandit, Bandit, BanditArcher, Bandit],
                ),
                find(
                    "Read the book on the altar",
                    Clue::Papers,
                    At(LeaningStones, (4, -3)),
                    "A neat list in beautiful letters. On the left are the names of the dead, on the right 'carried by'. Next to Lukan stand sixteen names. Fifteen have been crossed out. The sixteenth is Mabyn's neighbour, and below it, in pencil, is yours.",
                    CarriersBook,
                ),
            ],
        ),
        stage(
            "Fifteen people have died so that Lukan can sit at his mother's table, and you are next in her book. Vesna is in Reedham. Decide what you say to her.",
            &[Decide(
                Vesna,
                &[
                    Them(
                        "You have been to the stones. I can see it. You have the same face that I had, when I did the sum for the first time.",
                    ),
                    You("Fifteen people, Vesna."),
                    Them(
                        "They wanted to give something. I told them that it was heavy. I did not tell them how heavy. He is twenty-two. He was going to be a carpenter. What would you have done?",
                    ),
                ],
                &[
                    reply(
                        "Ask him. Ask Lukan what he wants.",
                        "He is happy. He says so every day. Lukan? Lukan, tell them that you are...",
                        To::Stage(5),
                    ),
                    reply(
                        "I would have let him go. And you will do it now.",
                        "No. I have buried him once. Do you have any idea what you are asking? Take their weapon away, somebody!",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage_to(
            "Lukan has been asked for the first time. Hear what he has to say.",
            &[Talk(
                Lukan,
                &[
                    Them("Four thousand and ninety-one. Mother. It is not a fine day."),
                    You("She is listening, Lukan."),
                    Them(
                        "There are people in here who are not me. Fifteen. They are very polite. They ask when they may go home. I would like to go, too. I know that you will be sad. You did it so well, the first time. You had put in my plane.",
                    ),
                ],
            )],
            To::Stage(6),
        ),
        stage_to(
            "Vesna has sat down in the grass next to her son. She has something to say to you.",
            &[Talk(
                Vesna,
                &[
                    Them(
                        "He fell asleep in the middle of a sentence. It was about a chair that he wanted to make. I have let go. It was like opening a fist that has been closed for a year.",
                    ),
                    You("The others have to let go as well."),
                    Them(
                        "I will go from house to house. It has to be me, they believe me. And then you may do with me whatever one does. But Ithmar will not listen to anybody. I have heard him. He has been saying the same sentence for a thousand years. He needs somebody to ask him, too.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Vesna will not let her son go. She has turned on you.",
            &[Betrayal(Vesna, TurnedMage, &[Bandit, Bandit], Death)],
        ),
        stage_to(
            "Vesna is dead, and her son is still standing there. Speak to Lukan.",
            &[Talk(
                Lukan,
                &[
                    Them("She has stopped. It is quiet. I think that I will stop now, too."),
                    You("I am sorry."),
                    Them("It is a fine day. No, really. Look, it has cleared up."),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Vesna knocks at every door in the fen. She stays until it is over, and then she digs. Nobody has thanked her, and nobody has sent her away.",
            600,
            2000,
        ),
        ending(
            "The dead of the fen have lain down where they stood. Many blame you for it. Mabyn has put her shoes back in the cupboard.",
            700,
            1900,
        ),
    ],
    ..SIMPLE
};

pub const THE_FIRST_MOURNER: Quest = Quest {
    title: "The First Mourner",
    genre: Genre::Hunt,
    giver: Liora,
    requires: &[QuestId::ThoseWhoFetchThemHome, QuestId::TheHandsInThePits],
    level: 28,
    offer: &[
        Them("The stones have stopped humming. I had hoped that it would be a good sign."),
        You("What is it, then?"),
        Them(
            "Somebody takes a breath before they shout. He has nearly finished his stairs. When they reach the bottom, he will call one more time, and this time everybody will hear it. Everybody, do you understand? The living as well.",
        ),
        You("Ghorrak is looking for rowers who do not eat."),
        Them(
            "Then I know what the orcs wanted who came past here with a sledge. It was full of oars. Whole ones. I thought, how nice, somebody is going fishing.",
        ),
        You("Then it is time that I visited him."),
        Them(
            "I am coming with you. I have begun this with a bad translation. And somebody has to be able to talk to him.",
        ),
    ],
    accept: "Pack warm things.",
    stages: &[
        stage(
            "Ithmar is about to finish his stairs at the Graves of the First, far in the northern waste. Liora is coming with you. The White Maw, in the north, lies before it, and the dead guard it. Orcs with a sledge full of oars have gone the same way.",
            &[
                Fight(
                    "Break through at the White Maw",
                    At(WhiteMaw, (-3, -4)),
                    &[Wight, Wight, Bear, Bear, Wight],
                ),
                look(
                    "Look at the road that they have built",
                    Clue::Tracks,
                    At(WhiteMaw, (4, -3)),
                    "Hewn stones, as far as you can see, each with a number. They fit so closely that no knife goes between them. Thousands have worked here, without a single quarrel, without a single song.",
                ),
                find(
                    "Search the sledge of the orcs",
                    Clue::Sack,
                    At(WhiteMaw, (-4, 4)),
                    "More oars than one can count in a hurry, all of them new, and every one is whole. No names have been cut into the handles. On top lies a strip of bark, addressed to 'the one who calls'.",
                    BarkToTheCaller,
                ),
            ],
        ),
        stage(
            "The road of the dead leads east, to the Graves of the First. Ghorrak wants the dead to row for him, and his envoys have got there before you. Find the head of the stairs.",
            &[
                Fight(
                    "Defeat the builders and the envoys",
                    At(GravesOfTheFirst, (-4, -4)),
                    &[Wight, Wight, Wight, OrcShaman, OrcBerserker],
                ),
                look(
                    "Look down the stairs",
                    Clue::Bones,
                    At(GravesOfTheFirst, (4, -3)),
                    "They go down and down. At the bottom there is no gate, and no light, and no other world. There is rock. They have been hewing at rock for a thousand years. Nobody had the heart to tell him.",
                ),
            ],
        ),
        stage(
            "The stairs lead nowhere. Ithmar is sitting beside them, where he has always been sitting. Speak to him.",
            &[Talk(
                Ithmar,
                &[
                    Them("Be quiet, please. She sleeps so lightly."),
                    You("Ithmar. The stairs do not lead to her."),
                    Them(
                        "They are not finished. You must not disturb the people at their work. Sanna is afraid in the dark, and I have said that I will be right there. I have said, count to a hundred. How far do you think she has got?",
                    ),
                    You("What did the orcs want from you?"),
                    Them(
                        "Polite people. Their master has ships and nobody to row them. He would like to have mine, when they have finished here. For that he takes me over the water. It may be that she is on the other side, and nobody has fetched her. I had not thought of that.",
                    ),
                    You("He will not give them back to you."),
                    Them(
                        "By then I will not need them any more. I only have to call once, and everybody gets up and goes down to the beach. Be quiet now, please.",
                    ),
                ],
            )],
        ),
        stage(
            "He has been on his way to his daughter for a thousand years. One thing in this world still belongs to her: the grave at which he first called. It lies in the King's Barrow, north of Pinehollow. Liora has found the place in her rubbing.",
            &[
                Fight(
                    "Defeat the last of the king's guard",
                    At(KingsBarrow, (-4, 3)),
                    &[Wight, Wight, Wight, Wight],
                ),
                find(
                    "Open the small grave",
                    Clue::Plant,
                    At(KingsBarrow, (4, 2)),
                    "It is hardly longer than your arm. Flowers were put in, and they have left their colour on the stone. There is a doll made of straw, and it has been mended many times.",
                    StrawDoll,
                ),
            ],
        ),
        stage(
            "You have Sanna's doll, and in your bag is the bone that rang his bell. Ithmar is waiting at the Graves of the First. Decide what you tell him.",
            &[Decide(
                Ithmar,
                &[
                    Them(
                        "You have been away. Or have I? Is that... where did you get that? I sewed on that arm. She had pulled it off, because it was supposed to be a pirate.",
                    ),
                    You("It was with her. In her grave, Ithmar."),
                    Them(
                        "She is waiting for me. I said a hundred. Everybody came. Everybody but her. Why did she not come, when I called?",
                    ),
                ],
                &[
                    reply(
                        "Because she was not afraid. She was asleep, and you had done everything right.",
                        "Asleep. Before the hundred? She never made it to the hundred. She always fell asleep at... at forty. Oh.",
                        To::Stage(5),
                    ),
                    reply(
                        "Because you have made a bell out of her. It has to end.",
                        "No. No, no. You are lying. They all lie. Everybody! Put down the stones! Somebody here wants to take her away from me!",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Nobody is going to row for Ghorrak. Ithmar has stopped calling, and would like to ask you for something.",
            &[Talk(
                Ithmar,
                &[
                    Them(
                        "The man with the ships. Somebody has to tell him that nobody is coming. Do it gently, please. I think that he has somebody, too, whom he could not keep.",
                    ),
                    You("I will tell him."),
                    Them(
                        "And there is a song. I have never got past the third verse, because she was asleep by then. I do not know how it ends.",
                    ),
                    You("Liora?"),
                    Them(
                        "She knows it? She is humming it. It is on the stones, all of it? Somebody wrote it down. Somebody was listening. Then I would like to hear the end, please. And would you tell the people that they can go home? I have kept them so long. They were all so kind.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Ithmar has called the dead to arms. Put an end to it.",
            &[Betrayal(
                Ithmar,
                TurnedMage,
                &[Wight, Wight, Wight, Wight],
                Death,
            )],
        ),
        stage_to(
            "Ithmar is dead. All over the country, the dead have put down their stones, and nobody is going to row for Ghorrak. Return to Liora in Pinehollow.",
            &[Talk(
                Liora,
                &[
                    Them(
                        "It is quiet. I have put my ear to the stone. There is nothing but stone in there.",
                    ),
                    You("He did not understand it. Not even at the end."),
                    Them(
                        "I have buried the doll next to him. I know, he has done terrible things. But I have translated him for so long. One gets used to a voice.",
                    ),
                    You("Ghorrak is still waiting for his rowers."),
                    Them(
                        "Let him wait. No, do not let him wait. He will have another idea. Go over there and end it. And then come back and tell me about something in which nobody is dead.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The dead went home that night, all of them, quietly, and shut the lids behind them. Two hundred ships lie on the beaches, and the sand is getting into them. Where the stairs were, somebody has planted flowers. In Pinehollow, Liora teaches the children a very old song. It has four verses.",
            1500,
            3200,
        ),
        ending(
            "The dead lie where the silence found them, some of them already on the beach, and the living have much to dig. It will take years. The stairs are still there. Sometimes somebody sits at the top of them and counts.",
            1800,
            3000,
        ),
    ],
    company: &[
        fellow(
            Liora,
            0,
            1,
            &[
                "I have never been this far north. Please do not tell anybody that I am frightened.",
                "They do not hate us, you know. They are only busy.",
                "Whole oars. He must be very sure that nobody will want to go home.",
                "The third stone has a song on it. I always took it for a prayer.",
            ],
        ),
        fellow(
            Liora,
            4,
            5,
            &[
                "I have brought the rubbing. I do not know why. One wants to have something in one's hand.",
                "Let him speak first. Nobody has, for so long.",
            ],
        ),
    ],
    road: &[meet(
        3,
        Attack(
            "The dead by the roadside turn their heads, all at the same time.",
            &[Wight, Wight, Wight],
        ),
    )],
    ..SIMPLE
};

// Tales that stand alone

pub const FORTY_PALMS: Quest = Quest {
    title: "Forty Palms",
    genre: Genre::Bounty,
    giver: Parvin,
    level: 13,
    offer: &[
        Them(
            "Do you see the stumps? My grandmother planted those. A palm needs eight years until it carries. They needed one night.",
        ),
        You("Who did it?"),
        Them(
            "Raiders, they say. Raiders steal dates. They do not cut down what gives dates. Somebody has paid them, and I want to know who. I have put aside money for a new well. I will give it to you instead.",
        ),
        You("And then?"),
        Them(
            "Then I will know whom to hate. At the moment I hate everybody, and it is very tiring.",
        ),
    ],
    accept: "I will get you a name.",
    stages: &[
        stage(
            "Somebody had Parvin's forty date palms cut down, at the farm east of Qaresh. Look at the stumps, and ask Jalil, the keeper of the dry well. He sees who comes through the desert at night.",
            &[
                look(
                    "Look at the stumps",
                    Clue::Tracks,
                    At(DatepalmFarm, (-7, -5)),
                    "Clean cuts, made by people who know how to use an axe. One palm has been spared, right at the back. Somebody has carved two names into its bark, long ago, with a child's knife: PARVIN. DARIUSH.",
                ),
                Talk(
                    Jalil,
                    &[
                        You("Did you see men with axes, some nights ago?"),
                        Them(
                            "Twelve. They asked me for water. I said that the well is dry, and one of them laughed and said, not for long. 'Soon there will be water everywhere here, old man.' I have thought about that a lot.",
                        ),
                        You("Where did they go?"),
                        Them(
                            "To the dunes, west, where the raiders live. They were carrying the axes like people who had been given them.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Twelve men with new axes went to the Dune Raiders' Camp, west of Qaresh.",
            &[
                Fight(
                    "Defeat the axemen",
                    At(DuneRaidersCamp, (0, -4)),
                    &[Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Search the chest with the axes",
                    Clue::Box,
                    At(DuneRaidersCamp, (4, 3)),
                    "Twelve axes, one receipt. Whoever pays for a crime and asks for a receipt is a merchant, or has never done it before.",
                    AxeReceipt,
                ),
            ],
        ),
        stage(
            "The receipt is made out to one Dariush, at the Oasis of Salim. Ask Ruqaya there about him.",
            &[Talk(
                Ruqaya,
                &[
                    You("Who is Dariush?"),
                    Them(
                        "Drink first. So. Parvin's brother. He went away at sixteen, and came back with fine shoes. He has bought the land around her farm, piece by piece. There is water below it. A whole river, he says.",
                    ),
                    You("And her farm is in the middle."),
                    Them(
                        "She would never have sold. Because of the palms. I have given him water, too. That is the law here. But I did not ask him to sit down.",
                    ),
                ],
            )],
        ),
        stage(
            "Parvin's own brother had the palms cut down, to get at the water below. Dariush is at the Oasis of Salim. Hear him, and decide.",
            &[Decide(
                Dariush,
                &[
                    Them(
                        "I know what you think. Do you know how many people died of thirst on this road last summer? Two hundred and eleven. I have counted them. There is a river down there, and my sister is sitting on it, because of Grandmother.",
                    ),
                    You("You could have asked her."),
                    Them(
                        "Three times. She showed me the tree with our names. I had that one left standing. Will you tell her? She has not got anybody but me. She does not know yet that she has not got me, either.",
                    ),
                ],
                &[
                    reply(
                        "You will tell her yourself. Today. I am going with you.",
                        "She will kill me. All right. All right. May I change my shoes first? She hates these shoes.",
                        To::Stage(4),
                    ),
                    reply(
                        "She asked for a name, and she will get it.",
                        "Then take this map with you, at least. That is where one would have to dig. Even if she does it without me.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Dariush has gone to his sister. Visit Parvin at Datepalm Farm.",
            &[Talk(
                Parvin,
                &[
                    Them("He was here. He was barefoot. I have broken his nose."),
                    You("And then?"),
                    Them(
                        "Then we dug. We cried and dug, and he bled into the sand, and twelve feet down it got damp. He says that the road will have water by the summer. I have told him that he will plant forty palms, with his own hands. He says that it takes eight years. I said, yes. It does.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Bring Parvin the name.",
            &[Talk(
                Parvin,
                &[
                    You("It was Dariush."),
                    Them(
                        "No. He is in the city, he sells... No. He has left the one with our names.",
                    ),
                    You("Yes."),
                    Them(
                        "I had hoped so much for a stranger. Take the money. I will cut down the last one myself. And then I will dig, where he says, and nobody on this road will ever hear from me whose idea it was.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "There is water on the road through the desert. Next to the well stand forty sticks in the sand, and a man with a crooked nose waters them, morning and evening.",
            360,
            800,
        ),
        ending(
            "There is water on the road through the desert. Whoever asks Parvin whether she has any family gets a cup of it, and no answer.",
            420,
            760,
        ),
    ],
    road: &[meet(
        2,
        Attack(
            "Somebody has noticed that a receipt is missing.",
            &[Bandit, Bandit, BanditArcher],
        ),
    )],
    ..SIMPLE
};

pub const A_HORSE_FOR_THE_KHAN: Quest = Quest {
    title: "A Horse for the Khan",
    genre: Genre::Gathering,
    giver: Oyun,
    level: 16,
    offer: &[
        Them("Sit by the fire. Have you heard them, in the night? Hooves without horses."),
        You("I thought it was the wind."),
        Them(
            "It is the Khan. We buried him four hundred years ago, with his mare, so that he could ride on. Somebody has robbed the mound. They left the gold and took the mare. Now he walks. He goes from tent to tent and looks at our horses, and in the morning one is dead.",
        ),
        You("What does he want?"),
        Them("To ride, child. What else would anybody want?"),
    ],
    accept: "I will get him his mare back.",
    stages: &[
        stage(
            "The Khan rises at night, because somebody has stolen the bones of his mare. Look at Khan's Mound, in the far north-east of the plain.",
            &[
                Fight(
                    "Get past his riders",
                    At(KhansMound, (-3, -4)),
                    &[Wight, Wight, Wight, Wight],
                ),
                look(
                    "Look into the empty stall",
                    Clue::Bones,
                    At(KhansMound, (4, -3)),
                    "The gold is lying there, untouched. The stall next to the Khan is empty, apart from a hoof print in the clay and a broken spade. 'Property of the Ironmoor Bone Mill' is burnt into the handle.",
                ),
            ],
        ),
        stage(
            "The Ironmoor Bone Mill grinds bones into glue and fertiliser. Egidius in Ironmoor knows everybody who digs.",
            &[Talk(
                Egidius,
                &[
                    You("Who digs up bones for the mill?"),
                    Them(
                        "Everybody who cannot get into the mine any more. Four pence a sack. Horses give the best glue, they say. Old ones especially. Do not look at me like that, I have done it, too. One winter.",
                    ),
                    You("Where are the sacks kept?"),
                    Them(
                        "There was a strike, and they took the whole load with them. The skull went to the bears in Grizzly Hollow, one of them wanted to scare somebody with it. The rest is with the deserters in the north. They burn it, to keep warm. I would hurry.",
                    ),
                ],
            )],
        ),
        stage(
            "The bones of the mare have been scattered. The skull is in Grizzly Hollow, in the south of the plain, and the rest in the Deserters' Camp, in the north.",
            &[
                Fight(
                    "Defeat the bears",
                    At(GrizzlyHollow, (-3, -4)),
                    &[Bear, Bear, Bear],
                ),
                find(
                    "Pick up the skull",
                    Clue::Bones,
                    At(GrizzlyHollow, (4, -3)),
                    "A narrow, beautiful head. Silver has been let into the forehead, in the shape of a star. The bears have put it down in a dry place and have not chewed it. Even they.",
                    MaresSkull,
                ),
                Fight(
                    "Defeat the deserters",
                    At(DesertersCamp, (-3, -4)),
                    &[Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Save the sack from the fire",
                    Clue::Sack,
                    At(DesertersCamp, (4, -3)),
                    "Half of it has already been burnt. What is left would not carry a child, let alone a Khan.",
                    HalfAMare,
                ),
            ],
        ),
        stage(
            "Half of the mare has been burnt. Ask Oyun in Windhollow if that is enough.",
            &[Decide(
                Oyun,
                &[
                    Them(
                        "Put her down here. By the fire. Hello, beautiful. No. No, he cannot ride that. He would be ashamed for her.",
                    ),
                    You("What can we do?"),
                    Them(
                        "There are two ways. We can give him a living one. Naran has a mare, grey, the fastest on the plain. She would go with him of her own free will, if Naran asks her to. Or one tells him the truth. Nobody has told a Khan the truth in four hundred years. I do not know how he takes it.",
                    ),
                ],
                &[
                    reply(
                        "I will tell him the truth.",
                        "Then tell him loudly. He was already hard of hearing when he was alive.",
                        To::Stage(4),
                    ),
                    reply(
                        "Ask Naran for the mare.",
                        "I will ask her. You stand next to me when I do it. One should see what one has asked for.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "The Khan comes to his mound at dusk. His riders will not let you speak until you have shown them that you are worth it.",
            &[Fight(
                "Earn the right to speak",
                At(KhansMound, (-4, 3)),
                &[Wight, Wight, Wight, Wight, Wight],
            )],
        ),
        stage_to(
            "You have told the Khan what became of his mare. He listened. Return to Oyun in Windhollow.",
            &[Talk(
                Oyun,
                &[
                    Them(
                        "He was here. He stood in front of my tent, and I did not get up, I am too old. He asked what glue is.",
                    ),
                    You("What did you say?"),
                    Them(
                        "I said that it holds things together. He thought about that for a long time. Then he laughed. I did not know that they can do that. He said that she always did that, and went. On foot. He was walking like a man who has got time.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Naran's grey mare has gone into the mound. Speak to Naran in Windhollow.",
            &[Talk(
                Naran,
                &[
                    Them("She did not even look back. I taught her that. You do not look back."),
                    You("I am sorry."),
                    Them(
                        "I heard them last night. Him and her. Do you know how fast she was? I have never let her run like that, I was afraid for her legs. He is not afraid. Go away now, please. I want to listen.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The horses of Windhollow sleep standing up again. On some evenings, an old man walks along the horizon, with his hands behind his back, and looks at the grass.",
            400,
            1050,
        ),
        ending(
            "Hooves can be heard at night in Windhollow, faster than any horse. Naran has not got a new one yet. She says that she is in no hurry.",
            400,
            1000,
        ),
    ],
    ..SIMPLE
};

pub const THE_SEAM_THAT_ANSWERS: Quest = Quest {
    title: "The Seam That Answers",
    genre: Genre::Rescue,
    giver: Egidius,
    level: 19,
    offer: &[
        Them("Shut the door. Knock on the table, three times. Now wait."),
        You("What am I waiting for?"),
        Them(
            "In the Deep Seam, something knocks back. Three, pause, two. That is our signal. 'We are alive.' Nobody uses it any more. There were six of us who knew it, and five of them have been lying behind the wall since the fire, thirty-eight years ago.",
        ),
        You("And the sixth?"),
        Them("The sixth has just asked you to shut the door."),
    ],
    accept: "I will go and knock.",
    stages: &[
        stage(
            "Somebody in the Deep Seam, east of Ironmoor, knocks the old miners' signal. Egidius lost five comrades there in a fire, thirty-eight years ago. Go to the walled-up gallery.",
            &[
                Fight(
                    "Clear the upper gallery",
                    Cave(DeepSeam, 2),
                    &[Spider, Spider, Bear, Spider],
                ),
                look(
                    "Look at the wall",
                    Clue::Ashes,
                    Cave(DeepSeam, 3),
                    "A wall of good brick, across the whole gallery. Soot on this side. You scratch at the mortar, and then you look again. The soot is beneath the mortar. Somebody has built this wall while it was still burning.",
                ),
            ],
        ),
        stage(
            "The wall was built during the fire. Somebody knew that there were men behind it. The mine keeps its old shift books in Ironmoor. Ask Ruland, the chain maker, who was there.",
            &[Receive(
                Ruland,
                &[
                    You("Who built the wall in the Deep Seam?"),
                    Them(
                        "Why do you ask? That was a long time ago. They were dead already. Everybody said so.",
                    ),
                    You("Did you see it?"),
                    Them(
                        "I was fourteen and carried the bricks. I heard knocking. I said so, and the man who was laying them said, that is the heat, boy. He was crying so much that his lines went crooked. Here. I stole the page from the shift book. I have wanted to get rid of it for thirty-eight years.",
                    ),
                ],
                ShiftBookPage,
            )],
        ),
        stage(
            "Ruland has kept the page from the shift book. Read it. Then break through the wall in the Deep Seam, and find out who is knocking.",
            &[
                Fight(
                    "Fight your way through the old gallery",
                    Cave(DeepSeam, 4),
                    &[Wight, Wight, Wight, Wight, Spider],
                ),
                Talk(
                    Lenz,
                    &[
                        Them(
                            "Stop. That is my good pickaxe you are stepping on. You are not Egidius.",
                        ),
                        You("You are alive?"),
                        Them(
                            "There was a crack, at the back. We squeezed through, four of us. Hannes was too fat, he made jokes about it until the end. We came out on the other side of the mountain and thought, now we will go home. And then we sat down and did the sum. The wall, and how long a wall takes.",
                        ),
                        You("And you never came back."),
                        Them(
                            "Would you have? I have had a good life, over there. Sheep. The other three are dead now, and I am the last one. So I come here, once a year, and knock. I want him to hear it. I do not know myself if it is a greeting or a curse.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Lenz has survived, and he knows who walled him in. Egidius laid the bricks. Decide what you tell Egidius in Ironmoor.",
            &[Decide(
                Egidius,
                &[
                    Them("You were gone for a long time. Did it... is somebody there?"),
                    You("You have built the wall, Egidius."),
                    Them(
                        "The fire was coming up the gallery. There were two hundred men on the upper level. The foreman said, now, or all of them. I was the only one who could lay a straight wall. And then it did not even get straight. I have knocked on this table every evening, for thirty-eight years. Who is it?",
                    ),
                ],
                &[
                    reply(
                        "Lenz. He is alive. He is waiting behind the wall.",
                        "Lenz. Lenz has a cleft chin. He owes me two pence. I have to... where are my boots? I have to go down there.",
                        To::Stage(4),
                    ),
                    reply(
                        "Nobody. It was water, dripping.",
                        "Water. Three, pause, two. Yes. Water does that. Thank you. You lie very kindly.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "Egidius wants to go down into the Deep Seam, at seventy-nine, with his cough. Take him to Lenz. Something has come through the hole in the wall.",
            &[Fight(
                "Keep the gallery clear",
                Cave(DeepSeam, 3),
                &[Spider, Spider, Spider, Wight, Wight],
            )],
        ),
        stage_to(
            "The way is clear. Lenz is waiting in the old gallery.",
            &[Talk(
                Lenz,
                &[
                    Them(
                        "He has got old. I had been angry with a man of forty all this time, and then this comes round the corner, coughing.",
                    ),
                    You("What did he say?"),
                    Them(
                        "Nothing. He put two pence down on the stone. No, that is wrong. I owed him. I put down two pence, and he gave them back to me. And then he said, 'The wall got crooked, Lenz.' And I said, 'I know. I have been looking at it.' That was all. We will meet again next year. By daylight.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Egidius does not believe you. Lenz ought to know that nobody will come. He is still waiting in the Deep Seam.",
            &[Talk(
                Lenz,
                &[
                    You("I told him that it was water."),
                    Them("Ha. Water. And what did he do?"),
                    You("He thanked me."),
                    Them(
                        "Then he knows. That is good. That is enough, I believe. I would not have known what to say to him, anyway. I will not come back next year. My knees. But knock for me once, will you, as you go out? So that it does not just stop.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Two old men sit in front of a house in Ironmoor, one evening each year, and say almost nothing. Whoever walks by can hear them knock on the bench.",
            480,
            1300,
        ),
        ending(
            "It is quiet in the Deep Seam. Egidius still knocks on his table in the evening. Three, pause, two. Then he goes to bed.",
            480,
            1250,
        ),
    ],
    company: &[fellow(
        Egidius,
        4,
        4,
        &[
            "Slowly. I have not got a lung to spare.",
            "We had a song, for the way down. I will not sing it. I would cough, and then you would all laugh.",
        ],
    )],
    ..SIMPLE
};

pub const THE_FORT_WITH_THE_OPEN_DOOR: Quest = Quest {
    title: "The Fort with the Open Door",
    genre: Genre::Intrigue,
    giver: Swantje,
    level: 22,
    offer: &[
        Them(
            "You are armed, and you do not wear any colours. That is rare. I have been selling barley to the deserters in the Broken Fort.",
        ),
        You("That is forbidden."),
        Them(
            "So is hunger, apparently. Now a colonel has set up camp at Kestrel Ford, with a warrant. He is going to burn down the fort, with everybody in it. Murderers, he says. I have weighed out barley for them for two years, and I know what one orders for murderers. They order milk.",
        ),
        You("Milk?"),
        Them("Thirty jugs a week. Now you tell me what that is supposed to mean."),
    ],
    accept: "I will look at both sides.",
    stages: &[
        stage(
            "A colonel wants to burn down the Broken Fort and all the deserters in it. The farmer Swantje has her doubts. Colonel Brandt is camped at Kestrel Ford, west of Ironmoor.",
            &[Talk(
                Brandt,
                &[
                    Them(
                        "A volunteer! Excellent. They are deserters, and there is a law about deserters. They have also abducted thirty children from a camp of the crown. I want to have those children back.",
                    ),
                    You("What kind of a camp?"),
                    Them(
                        "An orphanage. I built it myself. They had bread there, and discipline, and a future. Go to the fort. Tell me how many there are, and where the gate is weak. You will get a medal. People like medals.",
                    ),
                ],
            )],
        ),
        stage(
            "Colonel Brandt says that the deserters have abducted thirty children. Before you go to the Broken Fort, look at the camp from which they are said to come. It lies at Grizzly Hollow, in the south of the plain.",
            &[
                Fight(
                    "Drive the beasts out of the abandoned camp",
                    At(GrizzlyHollow, (-3, -4)),
                    &[Bear, Wolf, Wolf, Bear],
                ),
                look(
                    "Look at the beds of the orphanage",
                    Clue::Box,
                    At(GrizzlyHollow, (4, -3)),
                    "Rows of bunks, very short ones. Under each of them lies a wooden sword, worn smooth by use. There is a board on the wall with names and marks. The best ones have been underlined, and next to them it says: 'ready for the front'. The oldest is eleven.",
                ),
                find(
                    "Search the office",
                    Clue::Papers,
                    At(GrizzlyHollow, (4, 2)),
                    "Most of it has been burnt. The colonel's signature burns badly, there is too much ink in it.",
                    BrandtOrders,
                ),
            ],
        ),
        stage(
            "The orphanage trained children for the front. Go to the Broken Fort, in the far south-east of the plain, and hear the other side.",
            &[Talk(
                Ilva,
                &[
                    Them(
                        "The gate is open. It is always open. If we closed it, they would think that they are locked up again. Mind your head, somebody is building a tower up there.",
                    ),
                    You("You are the captain of the deserters."),
                    Them(
                        "I was the captain of the second company. They sent me reinforcements, and the reinforcements had milk teeth. I said, about turn. Forty men came along. It was the best order that I have ever given, and they will hang me for it. Is Brandt coming?",
                    ),
                    You("With fire."),
                    Them(
                        "Then we need until tomorrow night to get them over the pass. I have eleven men who can still stand.",
                    ),
                ],
            )],
        ),
        stage(
            "Captain Ilva has led the children away from the war. Brandt's scouts are already at the fort.",
            &[Fight(
                "Stop the scouts",
                At(BrokenFort, (-4, -5)),
                &[Bandit, Bandit, BanditArcher, BanditArcher, Bandit],
            )],
        ),
        stage(
            "The scouts will not report anything. Colonel Brandt is waiting for your answer at Kestrel Ford.",
            &[Decide(
                Brandt,
                &[
                    Them(
                        "There you are. My scouts are late. How many are there, and where is the gate weak?",
                    ),
                    You("I have been to the orphanage, Colonel."),
                    Them(
                        "Then you have seen how well they were doing. Do you know what becomes of orphans otherwise? Beggars. Thieves. I gave them a purpose. Now: the gate.",
                    ),
                ],
                &[
                    reply(
                        "The gate is open. But you will not get that far.",
                        "I see. Another one with a soft heart. I have a cure for that. To arms!",
                        To::Stage(5),
                    ),
                    reply(
                        "They went south, across the river. If you hurry, you will catch them.",
                        "South! Of course, the coward! Strike the tents! You will get your medal. Two medals!",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Colonel Brandt has drawn his sword. If he falls, nobody will look for the children any more.",
            &[Betrayal(
                Brandt,
                TurnedBlade,
                &[Bandit, Bandit, BanditArcher],
                Death,
            )],
            To::Stage(7),
        ),
        stage(
            "Brandt is marching in the wrong direction, but he has left a rearguard at the Deserters' Camp, in the north, and they know the way to the pass. Stop them before they can report.",
            &[Fight(
                "Stop the rearguard",
                At(DesertersCamp, (-3, -4)),
                &[Bandit, Bandit, BanditArcher, BanditArcher, Bandit],
            )],
        ),
        stage(
            "The way to the pass is clear. Tell Captain Ilva at the Broken Fort.",
            &[Decide(
                Ilva,
                &[
                    Them(
                        "They are packing. That means that they are fighting over who may carry the cat. Is it over?",
                    ),
                    You("You can go."),
                    Them(
                        "They can. I am thinking about staying. Somebody has to stand before the judges and say aloud what was done there. If I go over the pass, I am a deserter. If I stay, I am a witness. They will probably hang me all the same.",
                    ),
                ],
                &[
                    reply(
                        "Go with them. They need somebody who leaves the gate open.",
                        "That is unfair. That is the only sentence that works. Fine. But I am not carrying the cat.",
                        To::End(0),
                    ),
                    reply(
                        "Then testify. I will give you the orders with his signature.",
                        "He always did use too much ink. Good. Would you do something for me? Tell them that I have just gone to fetch milk.",
                        To::Stage(8),
                    ),
                ],
            )],
        ),
        stage_to(
            "Captain Ilva is going to testify. She needs Brandt's orders.",
            &[Hand(
                Ilva,
                &[
                    You("Here. It is all in there."),
                    Them(
                        "'Ready for the front.' I will read it out to them very slowly. Every name. I know all of them by heart, you know. I had to, in the evenings. They will not sleep otherwise.",
                    ),
                ],
                BrandtOrders,
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Somewhere behind the mountains there is a house with a gate that is never closed. Thirty children live there, and a cat, and a woman who shouts at them as if they were a company. Nobody obeys her.",
            560,
            1600,
        ),
        ending(
            "The trial lasted for nineteen days. They did not hang Ilva. They asked her to leave the hall, because everybody stood up when she came in. The orphanages of the crown have been closed.",
            560,
            1700,
        ),
    ],
    ..SIMPLE
};

pub const A_STAR_IN_THE_WRONG_PLACE: Quest = Quest {
    title: "A Star in the Wrong Place",
    genre: Genre::Exploration,
    giver: Melchior,
    level: 24,
    offer: &[
        Them(
            "Put out the torch and look up. There. Between the Ladle and the Widow. What do you see?",
        ),
        You("A star. A red one."),
        Them(
            "It was not there on Monday. I have reported it, and they have written back that I have been dismissed and that there is no star. In eleven nights it has become twice as large. I have done the calculation. I am good at calculations, that is why they dismissed me.",
        ),
        You("What did you get?"),
        Them("That it is not a star. That it is coming. And that it is going to hit Cloudrest."),
    ],
    accept: "What do you need?",
    stages: &[
        stage(
            "Melchior has calculated that a red star is going to hit Cloudrest. To be certain, he needs the old star tables from the Old Observatory, in the far north-east.",
            &[
                Fight(
                    "Clear the observatory",
                    At(OldObservatory, (-3, -4)),
                    &[Wight, EmberFiend, EmberFiend, Wight, EmberFiend],
                ),
                find(
                    "Look for the star tables",
                    Clue::Papers,
                    At(OldObservatory, (4, -3)),
                    "They are lying open. Somebody has been reading them, and not long ago. The same red star has been entered, four times, every three hundred and ten years. And next to it, four times, the name of a village that you have never heard of.",
                    StarTables,
                ),
            ],
        ),
        stage(
            "The red star has come before, and each time a village vanished. Somebody else has been reading the tables. A light is burning in the observatory.",
            &[Talk(
                Hesper,
                &[
                    Them(
                        "Please do not hit me. I am only an assistant. I am the one who wrote to Master Melchior that there is no star.",
                    ),
                    You("You have known about it."),
                    Them(
                        "They have all known. For two years. The masters had a meeting. They said, if one tells the people of Cloudrest, they will flee to Highspire, and there is not enough bread in Highspire. So it was decided that there is no star. I took the minutes. I have beautiful handwriting.",
                    ),
                    You("Can it be stopped?"),
                    Them(
                        "It is not falling. It is being called. There is an iron thing in the Echo Caverns, the old ones built it to fetch iron from heaven. It wakes up every three hundred and ten years, and nobody ever switched it off, because nobody ever survived who had heard it.",
                    ),
                ],
            )],
        ),
        stage(
            "An old machine in the Echo Caverns, east of Highspire, calls down the star. Hesper has come along. Find it.",
            &[
                Fight(
                    "Fight your way to the machine",
                    Cave(EchoCaverns, 3),
                    &[Wight, Wight, Spider, Spider, Wight],
                ),
                look(
                    "Examine the machine",
                    Clue::Glint,
                    Cave(EchoCaverns, 5),
                    "An iron flower, as tall as a house. It hums so deeply that your teeth ache. It has two levers. One of them is labelled 'silence', in the old script, and the other 'elsewhere'. The first one is broken off.",
                ),
            ],
        ),
        stage(
            "The star cannot be silenced any more, only sent elsewhere. Hesper has read the dial. Ask Hesper where elsewhere is.",
            &[Decide(
                HesperInCave,
                &[
                    Them(
                        "It has two positions. I have calculated it three times. One of them is the ice, out in the north, where nobody is. But the lever jams. Somebody has to stay here and hold it until it has come down, and I do not know what the thing does to somebody who stands next to it.",
                    ),
                    You("And the other one?"),
                    Them(
                        "It clicks into place by itself. That is Highspire. The tower with the masters, quite precisely. They have voted, after all, that it does not exist.",
                    ),
                ],
                &[
                    reply(
                        "The ice. I will hold the lever.",
                        "No, you hold off whatever is coming up behind us. I will hold it. I have taken the minutes for long enough.",
                        To::Stage(4),
                    ),
                    reply(
                        "Highspire. But we warn them first. An hour should do.",
                        "An hour. That is an hour more than they gave to Cloudrest. They will run in their nightshirts. I would like to take the minutes of that.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "Hesper is holding the lever, and the humming attracts everything that lives in the caverns. Hold out until the star has fallen.",
            &[Fight(
                "Protect Hesper",
                Cave(EchoCaverns, 4),
                &[Wight, Wight, Wight, Spider, Spider],
            )],
        ),
        stage_to(
            "The star has fallen into the ice. Tell Melchior in his hut, north-west of Highspire.",
            &[Talk(
                Melchior,
                &[
                    Them(
                        "I have seen it! It went over me as red as an oven, and then the whole north was white! I was only off by a day! And who was holding the lever? You?",
                    ),
                    You(
                        "Hesper. The one who wrote you the letter. Hesper's hair has turned white, but otherwise...",
                    ),
                    Them(
                        "The one with the beautiful handwriting! Send them here. I need somebody who writes legibly. And who can hold on to something.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "You have an hour. Ignace, the master of examinations in Highspire, can have the tower cleared.",
            &[Talk(
                Ignace,
                &[
                    You("The star that does not exist will hit this tower in an hour."),
                    Them("That is absurd. There was a vote."),
                    You("I know. I have read the minutes."),
                    Them(
                        "You have... there were minutes? Good heavens. Ring the bell! Everybody out! Leave the books! No, not that one, give me that one! I voted against it, you know. Not loudly.",
                    ),
                ],
            )],
        ),
        stage_to(
            "The star has hit the observatory tower of Highspire, and nobody was inside. Tell Melchior in his hut.",
            &[Talk(
                Melchior,
                &[
                    Them(
                        "They were standing in the snow, in their nightshirts, and looked up. All of them. For the first time in years, I believe. I had walked over on purpose.",
                    ),
                    You("What did they say?"),
                    Them(
                        "The chairman said, 'What is that?' And I said, 'Nothing, sir. You have voted on it.' I have waited eleven years for a sentence like that.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Two people live in the Astronomer's Hut now, and they quarrel about commas. In Cloudrest, nobody knows that anything happened at all. Melchior thinks that this is how it ought to be.",
            620,
            1850,
        ),
        ending(
            "Highspire has got a hole where its pride used to be. The masters have resolved, unanimously, that there are stars.",
            700,
            1750,
        ),
    ],
    company: &[fellow(
        Hesper,
        2,
        2,
        &[
            "I have never been outside after nine o'clock.",
            "If we die, would you please say that I was brave? It does not have to be true.",
            "Four villages. I looked up their names. Nobody else ever did.",
        ],
    )],
    ..SIMPLE
};

pub const THE_ONE_I_GOT_WRONG: Quest = Quest {
    title: "The One I Got Wrong",
    genre: Genre::Mystery,
    giver: Hallgrim,
    level: 28,
    offer: &[
        Them(
            "A hundred and twelve. I have never made a mistake with the axe. I have made one with a man.",
        ),
        You("How do you know?"),
        Them(
            "They all say that they are innocent. You do not listen after the tenth. But he said, 'I forgive you. You cannot know.' And then he tidied his collar away, so that it would be easier for me. Ansgar. He was a teacher. He was supposed to have killed a girl.",
        ),
        You("That was a long time ago."),
        Them(
            "Twenty-six years. I am ill, and I do not want any medicine. I want to know it. If it was wrong, I want to have it in writing.",
        ),
    ],
    accept: "I will find out.",
    stages: &[
        stage(
            "Hallgrim, the retired headsman of Frosthold, wants to know if he once executed an innocent man: the teacher Ansgar, twenty-six years ago, for the murder of a girl. The girl was found at the Weeping Cave, north of Aldermark. Begin there.",
            &[
                Fight(
                    "Clear the cave",
                    Cave(WeepingCave, 2),
                    &[Wight, Wight, Spider, Spider, Wight],
                ),
                look(
                    "Look at the place where she was found",
                    Clue::Bones,
                    Cave(WeepingCave, 4),
                    "Somebody has put up a little cross, and it has been painted again every year. The newest coat of paint is from this spring. Behind it, a passage has collapsed. One can still see that there were stairs, and that they have been filled in with a shovel.",
                ),
            ],
        ),
        stage(
            "Somebody still tends the place. Alfdis, the widow of Crow's Rest, lives nearest to the cave and has seen who comes.",
            &[Talk(
                Alfdis,
                &[
                    You("Who paints the cross at the Weeping Cave?"),
                    Them(
                        "A woman. She comes every spring, from the east, from the Last Lantern. Signild. I make her tea. She has never said whom she is mourning, and I have never asked.",
                    ),
                    You("The girl's mother?"),
                    Them(
                        "Oh no. She is far too young for that. She would have been a child herself at that time.",
                    ),
                ],
            )],
        ),
        stage(
            "A woman named Signild paints the cross every spring. She lives at the Last Lantern, in the east.",
            &[Talk(
                Signild,
                &[
                    Them(
                        "I have known for twenty-six years that somebody would ask. I always thought that it would be somebody with a hat.",
                    ),
                    You("Did you know the girl who died?"),
                    Them("Nobody died. I am the girl."),
                    You("They have beheaded a man for your murder."),
                    Them(
                        "My father was a judge. I had seen what he did, in the cellar, to people who would not confess. I told my teacher. Ansgar brought me away, that same night, through the cave, and went back, so that nobody would look for me. He thought that they would lock him up for a week. I was nine. I found out when I was fifteen.",
                    ),
                ],
            )],
        ),
        stage(
            "Ansgar was innocent, and the girl is alive. He was sentenced by her own father, Judge Arnulf, who knew that there was no body. Signild needs proof. The records of the court were taken to Raven Keep, north-east of Aldermark.",
            &[
                Fight(
                    "Defeat whoever guards the records",
                    At(RavenKeep, (-3, -4)),
                    &[Wight, Wight, BanditArcher, BanditArcher, Wight],
                ),
                find(
                    "Look for the file on Ansgar",
                    Clue::Papers,
                    At(RavenKeep, (4, -3)),
                    "The file is thin. The judge has written the verdict himself. The date on it is one day older than the trial.",
                    AnsgarFile,
                ),
            ],
        ),
        stage(
            "The verdict had been written before the trial began. Judge Arnulf is spending his old age in Cloudrest, up in the mountains. Hear him.",
            &[Talk(
                Arnulf,
                &[
                    Them(
                        "Ansgar? Yes. An ugly matter. I lost my daughter, you know. I have never got over it.",
                    ),
                    You("Your daughter is alive. She paints the cross every spring."),
                    Them("I know. I pay for the paint."),
                    You("You knew it. Even then."),
                    Them(
                        "There was a war. People needed a court that they were afraid of. If a teacher can walk into my house and take away my child, because of what I do, then what is the court? I have sentenced the act, not the man. Will you have some cheese? Mirte makes it, it is excellent.",
                    ),
                ],
            )],
        ),
        stage(
            "The judge has confessed, without regretting anything. Hallgrim is waiting in Frosthold for what you have found out. He is ill. Decide what he gets to hear.",
            &[Decide(
                Hallgrim,
                &[
                    Them("You have got something in your hand. Is it good or bad?"),
                    You("You were right to ask."),
                    Them(
                        "Then read it to me. Or do not. I can see that you are thinking about it. I have seen that a hundred and twelve times, somebody who is thinking about what one can say to a person who has not got much time left.",
                    ),
                ],
                &[
                    reply(
                        "He was innocent. Nobody had died. And the judge knew it.",
                        "Nobody had died. Nobody. Then there was no murder, until I came. Give me my coat.",
                        To::Stage(6),
                    ),
                    reply(
                        "He was guilty, Hallgrim. You can sleep.",
                        "Guilty. Good. That is good. You have a kind voice. He had one, too.",
                        To::Stage(8),
                    ),
                ],
            )],
        ),
        stage(
            "Hallgrim is going to Cloudrest, although he can hardly walk, and he has taken the axe with him. Go with him. Arnulf has hired men at the Toll Takers' Camp, south of the village.",
            &[Fight(
                "Clear the way for Hallgrim",
                At(TollTakersCamp, (-3, -4)),
                &[Bandit, Bandit, BanditArcher, BanditArcher, Bandit],
            )],
        ),
        stage(
            "Hallgrim has put the axe down on the judge's table, between the bread and the cheese. Judge Arnulf would like to speak to you.",
            &[Decide(
                Arnulf,
                &[
                    Them(
                        "He just sits there! He has been sitting there for an hour and looks at me! Tell him to go away. Tell him to do it, or to go away!",
                    ),
                    You("What did he say to you?"),
                    Them(
                        "That he forgives me. That I could not... no. He said that I could. 'You could have known. I could not. That is the whole difference.' And then he tidied away my collar. What does he want?",
                    ),
                ],
                &[
                    reply(
                        "A signature. Write down what you have done.",
                        "And that will make him go? Give me the pen. Give me the pen!",
                        To::End(0),
                    ),
                    reply(
                        "Nothing. I believe that he just wants you to sit here with it.",
                        "For how long? For how long?",
                        To::End(1),
                    ),
                ],
            )],
        ),
        stage_to(
            "Hallgrim believes that Ansgar was guilty. Signild, at the Last Lantern, ought to know what you have told him.",
            &[Talk(
                Signild,
                &[
                    You("He is dying. I told him that it was right."),
                    Them(
                        "The man who... I have hated him for eleven years. And then I saw him, once, on the market in Frosthold. He was buying a toy horse, and had nobody to give it to.",
                    ),
                    You("I can go back and tell him."),
                    Them(
                        "No. Ansgar would have done the same. He lied for me, too. It is a pity that it is always the kind people who have to do it. Give me the file. I will wait until the old man is asleep. And then I will read it out on the market place, and I will begin with my own name.",
                    ),
                ],
            )],
            To::End(2),
        ),
    ],
    endings: &[
        ending(
            "The judge's confession hangs at the gate of the court of Frosthold. Hallgrim has had a name carved into the handle of his axe and hung it over the stove. He has started to take his medicine.",
            800,
            2500,
        ),
        ending(
            "Hallgrim came home after three days. He says that they have talked about cheese. In Cloudrest, an old man with an open collar sits at his table and does not dare to get up.",
            800,
            2400,
        ),
        ending(
            "Hallgrim died in his sleep, on a Sunday. On Monday, a woman of thirty-five stood on the market place of Frosthold and said, 'I am the girl.' One could have heard a collar button drop.",
            800,
            2600,
        ),
    ],
    company: &[fellow(
        Hallgrim,
        6,
        7,
        &[
            "Do not hold my arm. I am carrying it myself.",
            "I have a toy horse in my pocket. I do not know why I have brought it along.",
        ],
    )],
    ..SIMPLE
};
