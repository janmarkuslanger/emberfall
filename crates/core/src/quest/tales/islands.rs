//! Tales that lead to the islands, over the water and under the ground.

use super::prelude::*;

// Heron Isle.

pub const FORTY_ONE_HERONS: Quest = Quest {
    title: "Forty-One Herons",
    genre: Genre::Mystery,
    giver: Aldith,
    hails: true,
    level: 3,
    offer: &[
        Them(
            "Sit down, you are making them nervous. Thirty-eight, thirty-nine, forty. There. Forty.",
        ),
        You("Is that bad?"),
        Them(
            "There are forty-one. There have been forty-one for as long as I have been here. Since the new moon there are forty, and in the mornings one of them is always bald on one side.",
        ),
        You("Bald?"),
        Them(
            "Do not laugh. He heard you. They sleep in the old tree in the north-east. Look there for me. I cannot run any more, and I do not want to find out alone.",
        ),
    ],
    accept: "I will look for the forty-first.",
    stages: &[
        stage(
            "One of Aldith's forty-one herons is missing, and the others are losing feathers. Look under the Heron Tree, in the north-east of the island, and see whether anybody has landed on the beach below the houses.",
            &[
                look(
                    "Look under the Heron Tree",
                    Clue::Tracks,
                    At(HeronTree, (-3, -3)),
                    "The feathers have not been torn out. Somebody has cut them off, just above the skin, as a good barber would do it.\n\nForty-one small fish lie in the grass, in a neat row. One for each of them. Whoever steals here pays for it.",
                ),
                look(
                    "Search the beach",
                    Clue::Box,
                    At(HeronIsle, (-4, -5)),
                    "What is left of a rowing boat. The rocks have bitten a hole in it that a child could climb through.\n\nOn the stern it says, in golden letters: 'L. QUILL, FEATHERS AND FINERY, SALTMERE'.",
                ),
            ],
        ),
        stage(
            "A feather trader from Saltmere has been shipwrecked on Heron Isle. He is not in the houses, and he is not in the tree. That leaves the Listening Cave, in the south-east of the island.",
            &[
                Fight(
                    "Clear the way into the cave",
                    Cave(ListeningCave, 1),
                    &[Spider, Drowned, Spider],
                ),
                look(
                    "Look at what he has hidden",
                    Clue::Sack,
                    Cave(ListeningCave, 2),
                    "Bundles of grey feathers, sorted by length, each with a price on a little card. On the back of every card, he has written 'sorry'.\n\nBehind them stands a basket. In it, on somebody's good coat, sits a heron with a splinted wing. It looks at you as if you had come in without knocking.",
                ),
            ],
        ),
        stage(
            "The forty-first heron is alive, and somebody has put its wing in a splint. He must be deeper in the Listening Cave.",
            &[Talk(
                Lubin,
                &[
                    Them(
                        "Do not step on the eggs! They are not theirs, they are gulls'. I am not a monster.",
                    ),
                    You("You cut off their feathers."),
                    Them(
                        "Only the ones they can spare! Every hat in Saltmere has to have a heron on it this year. I wanted to fill one sack, one single sack, and be home for supper. Then came the rocks.",
                    ),
                    You("And the one in the basket?"),
                    Them(
                        "She stood in front of my boat when it broke. I have not slept since. She snores. Does the lady up there know? She counts them out loud, every evening. I hear it down here. Every evening she stops at forty.",
                    ),
                ],
            )],
        ),
        stage(
            "Lubin Quill is sorry, hungry and afraid of Aldith. Tell her what you have found, and decide with her what is to become of him.",
            &[Decide(
                Aldith,
                &[
                    You(
                        "She is alive. She has a broken wing, and a very bad conscience is looking after her.",
                    ),
                    Them("He puts out fish for them? One for each?"),
                    You("Forty-one. Every night."),
                    Them(
                        "Then he can count. Most people cannot, they stop when it gets boring. What do I do with him?",
                    ),
                ],
                &[
                    reply(
                        "Keep him. You need somebody who can climb.",
                        "I have not had to share a fire for sixty years. He will talk, will he not? They always talk. Tell him that there is soup. Tell him that it has fish in it.",
                        To::Stage(4),
                    ),
                    reply(
                        "I will take him back to where he came from.",
                        "Good. Forty-one and one is forty-two, and that is not a number that I know. But let him say goodbye to her.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Aldith will put up with Lubin Quill. Tell him, in the Listening Cave.",
            &[Talk(
                Lubin,
                &[
                    You("There is soup. You are to come up, and to bring her along."),
                    Them("To the lady who counts? And what do I have to do?"),
                    You("Climb. And count, when her eyes get tired."),
                    Them(
                        "I have counted hats all my life. Nobody has ever looked forward to a hat in the evening. Wait, I have to put the basket under my arm. Yes, yes. I am being careful.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "There is room for one more in your boat. Tell Lubin Quill, in the Listening Cave.",
            &[Talk(
                Lubin,
                &[
                    You("You are going home. She stays here."),
                    Them(
                        "Of course. Of course she does. She has to do two more weeks with the splint. Will somebody tell the lady?",
                    ),
                    You("You can tell her yourself."),
                    Them(
                        "I would rather swim. No. You are right. Leave the sack where it is. I shall sell hats with ribbons. Ribbons do not look at anybody.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Two people now sit by the fire on Heron Isle in the evenings, and they count out loud. They always get to forty-one. Once he said forty-two, as a joke. She did not speak to him for three days.",
            90,
            190,
        ),
        ending(
            "Hats with ribbons are worn in Saltmere this year. Nobody knows who started it. And on Heron Isle there is a bird that limps down to the beach whenever a boat goes by.",
            120,
            170,
        ),
    ],
    ..SIMPLE
};

pub const SOMEBODY_ROWS_THEM_HOME: Quest = Quest {
    title: "Somebody Rows Them Home",
    genre: Genre::Mystery,
    giver: Enno,
    level: 6,
    offer: &[
        Them(
            "The boat? It lies at the pier. It always lies at the pier. That is what I want to talk to you about.",
        ),
        You("You row it back when somebody has left it out there. That is what you tell people."),
        Them(
            "One has to tell them something. I have not sat in a boat for fifty-one years. I cannot even look at the oars.",
        ),
        You("Then who brings it back?"),
        Them(
            "I do not know. In the morning it is there. It is tied up, and the bench is wet. I used to be glad and ask no questions. Now I am old, and I should like to know whom I have to thank.",
        ),
    ],
    accept: "I will find out who it is.",
    stages: &[
        stage(
            "Somebody brings Enno's boat back by night, and it is not Enno. Look at the pier of Saltmere Quay, and ask Marisol, the harbourmaster at the gate of Saltmere, what is in her book about it.",
            &[
                look(
                    "Look at the pier",
                    Clue::Tracks,
                    At(SaltmereQuay, (7, 1)),
                    "Wet footprints on the planks. They are bare, and small. They come up out of the water, go to the mooring post, and go back into the water. None of them lead to the land.\n\nThe rope has been tied with far too many loops and pulled very tight. That is how a child ties something that must not come loose.",
                ),
                Talk(
                    Marisol,
                    &[
                        You("Has Enno ever lost a boat?"),
                        Them(
                            "Never. He comes to me every spring and asks whether they are all in. I have always wondered why. Wait, that is before my time. It is in the old book.",
                        ),
                        Them(
                            "'Fifty-one years ago, in the evening. Lost in the Sound: Pelle, nine years old, brother of Enno. Swam after a boat that had come loose.'",
                        ),
                        You("Has he never told you?"),
                        Them(
                            "No. And the boat is not in the list of losses. It was back the next morning. Tied up.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Enno's little brother drowned fifty-one years ago, when he swam after a boat. Somebody on the water must have seen who rows at night. Take the boat at Saltmere Quay and ask Aldith on Heron Isle, in the south-east of the Sound.",
            &[Talk(
                Aldith,
                &[
                    You("Do you ever see a boat go by at night?"),
                    Them(
                        "Often. It goes very straight. The herons turn their heads, all at once, and I look, and there is nobody in it.",
                    ),
                    You("Nobody at all?"),
                    Them(
                        "Nobody that I can see. But an hour later somebody walks past my house with wet feet, and down into the cave. I put out a piece of bread. In the morning it is gone. That may be the herons, of course.",
                    ),
                ],
            )],
        ),
        stage(
            "At night, somebody with wet feet goes down into the Listening Cave, in the south-east of Heron Isle. Follow the footprints.",
            &[
                Fight(
                    "Get past the drowned",
                    Cave(ListeningCave, 3),
                    &[Drowned, Drowned, Drowned],
                ),
                look(
                    "Look at what hangs on the wall",
                    Clue::Sack,
                    Cave(ListeningCave, 4),
                    "Ropes. Hundreds of them, coiled up side by side, and every one has a wooden tag. MARTHA. LITTLE WHALE. THE OTHER MARTHA. They go back a very long time.\n\nThe last tag has no name on it, only a drawing of Enno's boat and a great many strokes. Under it lies a crust of bread. Somebody is saving it.",
                ),
            ],
        ),
        stage(
            "Somebody keeps a rope for every boat that has ever come loose in the Sound. The footprints go on into the deepest chamber of the Listening Cave.",
            &[Talk(
                Pelle,
                &[
                    Them(
                        "Was that you? You just left it on the beach. You did not even tie it up! Do you know how far that is?",
                    ),
                    You("You bring the boats back."),
                    Them(
                        "Somebody has to. It came loose, and Enno said: fetch it, and do not come home without it. So I fetched it. But then it was dark, and when I had tied it up, there was another one.",
                    ),
                    You("How long have you been doing this?"),
                    Them("Since supper. There is always another one. Is he still cross?"),
                ],
            )],
        ),
        stage(
            "Pelle has been fetching boats since supper, and that was fifty-one years ago. He wants to know whether his brother is still cross. Enno is waiting at Saltmere Quay.",
            &[Decide(
                Enno,
                &[
                    Them("You have been down there. I can see it. Say it."),
                    You("It is Pelle. He brings them back because you told him to."),
                    Them(
                        "I told him not to come home without it. I was twelve. It was my knot that had come loose, not his. Since then I check every knot three times.",
                    ),
                    You("He asks whether you are still cross."),
                ],
                &[
                    reply(
                        "Get into the boat, Enno. Tell him yourself.",
                        "In that one? Out there? Give me your arm. No, the other one, I need this one to hold on to something. If I scream, just keep rowing.",
                        To::Stage(5),
                    ),
                    reply(
                        "Let him be. But put out a lamp for him.",
                        "A lamp. Yes. He never liked the dark, he only said that he did. And something to eat. He went without supper, you know. I had told him that there would be some left.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Enno is sitting in the boat and has his eyes closed. Row him to Heron Isle, to the deepest chamber of the Listening Cave.",
            &[Talk(
                Pelle,
                &[
                    Them("Who is the old man?"),
                    You("He has come because of the boat."),
                    Them(
                        "It is tied up! I did it with seven loops. He can go and look. Why is he crying? He holds his hat like Enno does.",
                    ),
                    You("He says that they are all in now. Every one of them. He has counted."),
                    Them("All of them? Really? Then I can go home. Oh, good. I am so hungry."),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Enno has given you a lamp, and a plate with a cloth over it. Put them at the end of the pier of Saltmere Quay, where the footprints begin.",
            &[look(
                "Put down the lamp and the plate",
                Clue::Glint,
                At(SaltmereQuay, (11, 1)),
                "You light the lamp. Enno stands at the other end of the pier, where there is still land under him, and he looks at the water for the first time in fifty-one years.\n\n'I am not cross!' he shouts. He has to clear his throat and try again. 'PELLE! I AM NOT CROSS!'\n\nFar out, something splashes. It sounds like somebody who starts to swim faster.",
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Enno rowed back himself that night, and he only screamed twice. Since then, he fetches the boats. He ties them up with seven loops, and it takes you forever to get them open.",
            160,
            400,
        ),
        ending(
            "A lamp burns on the pier of Saltmere Quay every night, and beside it stands a plate. In the morning, the boat is there and the plate is empty. It has even been washed.",
            190,
            360,
        ),
    ],
    company: &[fellow(
        Enno,
        5,
        5,
        &[
            "Is that normal? That it moves like that?",
            "I taught him how to swim. I was so proud of it.",
            "What does one say? After such a long time? One cannot say 'sorry', that is for spilled milk.",
        ],
    )],
    ..SIMPLE
};

// The Drowned Light.

pub const WHO_PUT_OUT_THE_LIGHT: Quest = Quest {
    title: "Who Put Out the Light",
    genre: Genre::Mystery,
    giver: Jory,
    level: 10,
    offer: &[
        Them("You want to go out to the rock? Then I have a question for it."),
        You("What is there to ask?"),
        Them(
            "My father kept the light out there. In the worst night of a winter it went out, thirty-one years ago. The Constance ran aground with sixty people on board. Nobody has ever found him either.",
        ),
        Them(
            "In Greywater they say that he was drunk. They say it kindly. I have been hearing it since I was six years old.",
        ),
        You("And what do you say?"),
        Them(
            "That he did not drink. But I was six. Go and look. And if he did, I want to hear that, too.",
        ),
    ],
    accept: "I will ask the rock.",
    stages: &[
        stage(
            "The light on the island went out thirty-one years ago, and Jory's father is blamed for it. Take the boat at Gull's Landing and sail south-west. Look at what is left of the lamp room in the ruin, and search the Keeper's Cottage, in the east of the island.",
            &[
                look(
                    "Look at the lamp room",
                    Clue::Glint,
                    At(DrownedLight, (4, -4)),
                    "The top of the tower lies in the grass. The glass is broken, and the brass ring that held the lamp is still there. The lamp is not.\n\nIt was not torn off. Four bolts have been undone and put side by side on the ledge, so that none of them would get lost. Nobody does that when he is drunk.",
                ),
                find(
                    "Search the Keeper's Cottage",
                    Clue::Papers,
                    Room(KeepersCottage, House, 0, (1, 0)),
                    "The bed has been made. There is one cup on the table and one small pair of wet boots by the stove, which have been waiting to dry for thirty-one years.\n\nThe log of the light lies open at the last page.",
                    KeepersLog,
                ),
            ],
        ),
        stage(
            "In the night of the wreck, the keeper heard people knocking, far below him. He unscrewed the lamp and carried it down. A cave called the Undertow goes under the island, in the north.",
            &[
                Fight(
                    "Fight your way through the Undertow",
                    Cave(Undertow, 2),
                    &[Drowned, Drowned, Drowned, Drowned],
                ),
                look(
                    "Look at the marks on the wall",
                    Clue::Ashes,
                    Cave(Undertow, 3),
                    "Nineteen strokes, one for each day. Next to them are eleven names, in eleven different hands. The last one is written in large letters, and the S is the wrong way round.\n\nOn the ceiling above is a round black spot. A large lamp has stood here for a long time.",
                ),
            ],
        ),
        stage(
            "Eleven people from the Constance were alive in the cave for nineteen days, and somebody had brought them a light. Go down into the deepest chamber of the Undertow.",
            &[find(
                "Look at the light",
                Clue::Glint,
                Cave(Undertow, 5),
                "The great lamp stands on a stone in the middle of the chamber, and it is burning. That cannot be. There has been no oil in it for thirty-one years.\n\nEleven people sit around it, close together, as one sits around a fire. A man in a keeper's coat sits with his back to the passage, between them and the water. He has a letter in his hand.",
                PerransLetter,
            )],
        ),
        stage(
            "Perran did not let the light go out. He brought it to those who needed it most, and nobody came to fetch them, because everybody thought that he was drunk. Jory is waiting at Gull's Landing. Decide with her what is to become of the lamp.",
            &[Decide(
                Jory,
                &[
                    You("He was not drunk. Read this."),
                    Them(
                        "'There are eleven of them, and it is so dark down there.' That is how he talked. That is exactly how he talked.",
                    ),
                    Them(
                        "Forty-nine people saw it go out. Eleven saw it come. And I have said for thirty-one years that he did not drink, and I was not sure of it.",
                    ),
                    You("It is still burning, Jory."),
                ],
                &[
                    reply(
                        "It belongs in the tower. I will light it again.",
                        "Yes. Let them see it in Greywater, every single night, right into their bedrooms. But be careful. My father always said that a light calls everybody. Not only the ships.",
                        To::Stage(4),
                    ),
                    reply(
                        "Leave it to them. They are still sitting around it.",
                        "You are right. He carried it down all those stairs. I am not going to have it carried up again. Will you take something to him from me? I drew it when I was six. He never got to see it.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage(
            "The lamp is to shine from the island again. Fetch it from the deepest chamber of the Undertow.",
            &[find(
                "Take the lamp",
                Clue::Glint,
                Cave(Undertow, 5),
                "It is heavy, and it is not hot. When you lift it up, the shadows of the twelve move along the wall, and for a moment it looks as if they were getting up to make room for you.\n\nIt does not go out. Not even for a moment.",
                GreatLamp,
            )],
        ),
        stage_to(
            "You have got the great lamp of the island. Take it up to the ruin of the Drowned Light and put it where it can be seen. A light calls everybody, and not only the ships.",
            &[
                Fight(
                    "Hold the ruin against the drowned",
                    At(DrownedLight, (-5, 3)),
                    &[Drowned, Drowned, Drowned, Drowned, Wight],
                ),
                look(
                    "Screw on the lamp",
                    Clue::Glint,
                    At(DrownedLight, (0, -7)),
                    "Four bolts. They still fit.\n\nThe light goes out over the water, further than you can see, and it comes back from somewhere: a window in Greywater, and then another one. They are getting up over there. They are lighting candles.",
                ),
            ],
            To::End(0),
        ),
        stage_to(
            "Jory has given you a child's drawing for her father. Bring it to him, in the deepest chamber of the Undertow.",
            &[look(
                "Give the keeper his drawing",
                Clue::Papers,
                Cave(Undertow, 5),
                "A tower, a yellow sun on top of it, and a very large man with very large hands. 'PAPA MAKES THE LIGHT', it says, and the S is the wrong way round.\n\nYou put it into the hand that held the letter. The lamp flickers, just once, as if somebody had walked past it. Then it burns on.",
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "There is a light south-west of Gull's Landing. It is so bright that people in Greywater have had to buy curtains. Nobody says anything about the keeper any more, neither kindly nor otherwise.",
            300,
            800,
        ),
        ending(
            "It stays dark south-west of Gull's Landing. But a stone has been put up at the harbour: 'The Constance. Forty-nine, and eleven who were not alone.' Jory has paid for it, and no one in Greywater has asked her why.",
            340,
            760,
        ),
    ],
    ..SIMPLE
};

pub const AN_HONEST_PIRATE: Quest = Quest {
    title: "An Honest Pirate",
    genre: Genre::Treasure,
    giver: Cubert,
    find: found(
        "A wooden woman with something in her mouth",
        Clue::Glint,
        Lies(At(ShipGarden, (-3, -4))),
        "The sea has put its wrecks down here, side by side, like somebody who means to sort them later. The figurehead of the largest one is a woman with her mouth wide open. She is either singing or shouting at somebody.\n\nA roll of oilcloth is stuck between her teeth.",
        MollsWill,
    ),
    level: 12,
    accept: "Eleven ships, and she kept accounts?",
    stages: &[
        stage(
            "Captain Moll Tregarth has robbed eleven ships, and then wanted to give everything back. Her crew put her ashore. Look for her in the Ship Garden, and ask old Cubert about her, in the tavern in the east of Greywater. He sailed with her.",
            &[
                look(
                    "Look for the captain",
                    Clue::Bones,
                    At(ShipGarden, (3, -5)),
                    "She lies behind the stern with her hat over her face, as if she were having a nap. Two hundred and twelve strokes are scratched into the planks.\n\nEleven little piles of stones stand next to her, in a row, and each one has the name of a ship. She has been practising how to divide it up.",
                ),
                Talk(
                    Cubert,
                    &[
                        You("Do you remember Honest Moll?"),
                        Them(
                            "Keep your voice down. She could read and write, and she wrote down every spoon. One evening she said: 'We have been borrowing, lads. Now it goes back.' So we voted.",
                        ),
                        You(
                            "She writes that you voted against it. That you were the only one who cried.",
                        ),
                        Them(
                            "I did cry. But I put up my hand for it, like everybody else. It was dark in the hold, she did not see it. I have been sitting here for thirty years and have not told anybody.",
                        ),
                        Them(
                            "The chest is in the Sound, on the island with the birds. An elf was sitting there, counting. We carried it right past her, and she did not even look up.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Honest Moll's crew took her chest to Heron Isle, in the Sound. Only Enno's boat goes there, from Saltmere Quay, far in the north-east. Ask Aldith, who looks at nothing but birds.",
            &[Talk(
                Aldith,
                &[
                    You("Did some people with a chest come by here? Thirty years ago?"),
                    Them(
                        "Eight of them. They were loud. Nobody slept for a week, and two eggs went cold. They took it down into the cave.",
                    ),
                    You("And you never looked inside?"),
                    Them(
                        "Does it have feathers? No. Only the woman with the hat was polite. She had come along once before, to look at the place, and she asked me whether I would mind. Nobody has ever asked me that. I would have minded, but I told her no.",
                    ),
                ],
            )],
        ),
        stage(
            "The chest was carried down into the Listening Cave, in the south-east of Heron Isle. Whatever lives there now has had it for thirty years.",
            &[
                Fight(
                    "Clear the deepest chamber",
                    Cave(ListeningCave, 5),
                    &[Spider, Spider, Drowned, Drowned, Drowned],
                ),
                find(
                    "Look for the accounts",
                    Clue::Papers,
                    Cave(ListeningCave, 4),
                    "A tin box stands in a niche, with a stone on top, so that the damp does not get in. It holds a book and a pencil. The pencil has been sharpened.",
                    MollsAccounts,
                ),
            ],
        ),
        stage(
            "Everything that Honest Moll ever took is standing in the deepest chamber of the Listening Cave, and she has written down whom it belongs to. Decide what is to become of it.",
            &[choose(
                "Open the chest of Honest Moll",
                Clue::Box,
                Cave(ListeningCave, 5),
                "Eleven bags, and each one has a label. Gold, silver, a christening spoon, somebody's wedding ring with a note on it: 'Blue eyes. Was very brave. Apologise.'\n\nNobody in the world knows about this, apart from an old man who cries into his beer, and an elf who would rather look at birds.",
                &[
                    reply(
                        "It goes back. All eleven bags.",
                        "You carry them up, one after the other. Aldith does not look up. But she says 'eleven', quite softly, when you are done.",
                        To::Stage(4),
                    ),
                    reply(
                        "The dead need no gold. I do.",
                        "You take off the labels first. It is easier that way. You leave the one with the blue eyes lying on the ground, with the writing facing down.",
                        To::End(1),
                    ),
                ],
            )],
        ),
        stage_to(
            "Eleven bags are lying in your boat. Marisol, the harbourmaster at the gate of Saltmere, has a book with every ship in it. She will know whose heirs are still alive.",
            &[Talk(
                Marisol,
                &[
                    Them("What is that?"),
                    You("Eleven ships. Here is the list."),
                    Them(
                        "This is better kept than my own book. 'One christening spoon, slightly bent, was bent before.' I will be writing letters for a year.",
                    ),
                    Them(
                        "And here, at the very bottom: 'One tenth is for whoever is honest enough to bring it. I had hoped that it would be me.' Hold out your hands.",
                    ),
                ],
            )],
            To::End(0),
        ),
    ],
    endings: &[
        ending(
            "All along the coast, people get parcels from a dead pirate. One of them was for a woman with blue eyes, who is seventy now. She has written back. Cubert has had it read out to him three times, and then he told the whole tavern how he voted.",
            420,
            1050,
        ),
        ending(
            "You are rich, for a while. In Greywater, old Cubert raises his glass to you when you come in. 'I would have done the same,' he says. 'I did do the same.'",
            950,
            600,
        ),
    ],
    ..SIMPLE
};

// The Shrine of the Tides.

pub const WHAT_THE_TIDE_TOOK: Quest = Quest {
    title: "What the Tide Took",
    genre: Genre::Mystery,
    giver: Samira,
    level: 15,
    offer: &[
        Them(
            "You want to go to the island? Then listen to me first. I tell everybody that people feel better after they have slept there. It is true. That is exactly what is wrong with it.",
        ),
        You("What is wrong with feeling better?"),
        Them(
            "My brother Navid had a daughter. Mina. The sea took her in the spring. He did not eat, and he did not speak. So I rowed him over myself. He slept there for one night, and in the morning he was whistling.",
        ),
        Them(
            "Yesterday he found a pair of small shoes by the door. He asked me which of the neighbours might have lost them.",
        ),
    ],
    accept: "I will find out what he left behind there.",
    stages: &[
        stage(
            "Navid has slept on the island and cannot remember that he had a daughter. Talk to him, at Dhow Harbour. Then take the boat and sail south-east, to the Shrine of the Tides, and ask in Tidewake, in the west of the island, what happens to those who sleep there.",
            &[
                Talk(
                    Navid,
                    &[
                        Them(
                            "Good morning! Is that not a beautiful morning? I have slept so well.",
                        ),
                        You("Who is Mina?"),
                        Them(
                            "Mina. I do not know anybody of that name. It is pretty. Is that not strange? I would like to sit down now, and I am not even tired.",
                        ),
                    ],
                ),
                Talk(
                    Yalda,
                    &[
                        Them(
                            "One night? You can have the bed by the window. Put your head towards the altar. The tide does the rest.",
                        ),
                        You("What does it do?"),
                        Them(
                            "It comes in at midnight and goes out at four, and it takes along whatever is too heavy for you. People weep when they arrive here, and they leave without paying, because they have forgotten that they were here. I do not hold it against them.",
                        ),
                        You("Where does it take all that?"),
                        Them(
                            "Down. There is an old cistern in the north. In a good inn, one does not ask what the guests leave behind. One sweeps.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The tide carries off what is too heavy for the sleepers, down into the Sunken Cistern, in the north of the island. See what it does with it.",
            &[
                Fight(
                    "Clear the steps of the cistern",
                    Cave(SunkenCistern, 2),
                    &[Scorpion, Scorpion, Drowned, Drowned],
                ),
                look(
                    "Look at the walls",
                    Clue::Glint,
                    Cave(SunkenCistern, 3),
                    "Pearls. There are thousands of them, and the water has made a small hollow in the rock for every single one.\n\nYou pick one up, and you miss somebody. It hurts so much that you have to lean against the wall. A man with a gap between his teeth, who always sang in the wrong key. You have never met him.\n\nYou put him back and wipe your face.",
                ),
            ],
        ),
        stage(
            "Every pearl in the Sunken Cistern is a sorrow that somebody has left behind. Navid's must be one of the newest. Look where the tide puts them down, in the deepest chamber.",
            &[
                Fight(
                    "Get past those who came back for theirs",
                    Cave(SunkenCistern, 4),
                    &[Wight, Wight, Wight, Drowned],
                ),
                find(
                    "Look for the newest pearl",
                    Clue::Glint,
                    Cave(SunkenCistern, 5),
                    "It lies at the very edge of the water, and it is still warm.\n\nA wet street. A small hand in yours. She jumps over every single puddle, and she counts them: four, five, six.\n\nIt is the heaviest thing that you have ever held, and it is no larger than a pea.",
                    NavidsPearl,
                ),
            ],
        ),
        stage(
            "You have found what Navid has lost. Samira is waiting at Dhow Harbour. Decide with her whether he is to have it back.",
            &[Decide(
                Samira,
                &[
                    Them(
                        "That is it? May I? No. No, take it back. Oh, she counted the puddles. I had forgotten that she did that.",
                    ),
                    You("He would know everything again."),
                    Them(
                        "And he would stop whistling. I hate his whistling. But he eats, do you understand? He eats. I do not know which one of them I am doing it for.",
                    ),
                ],
                &[
                    reply(
                        "He has lost her twice. Give her back to him.",
                        "Then you do it. I rowed him over there. If I have to do this as well, he will never forgive me, and he would be right. He is over there, with the shoes.",
                        To::Stage(4),
                    ),
                    reply(
                        "He is alive. Let the sea keep it.",
                        "Then I will remember for two. I am the elder one, I have always carried more. But not here on the beach, or it will find its way home. Throw it off the end of the pier. As far as you can.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Bring Navid what he has left on the island. He is at Dhow Harbour, and he is in a very good mood.",
            &[Hand(
                Navid,
                &[
                    You("This belongs to you."),
                    Them("To me? It is pretty. It is heavy, for such a small... oh."),
                    Them(
                        "Seven. She always got to seven. After the seventh puddle comes the baker, and then she wanted to be carried.",
                    ),
                    You("I am sorry."),
                    Them(
                        "No. Do not be. Give me the shoes, would you? Thank you. I have been looking for the whole week for what it was that I had put down somewhere.",
                    ),
                ],
                NavidsPearl,
            )],
            To::End(0),
        ),
        stage_to(
            "Throw Navid's pearl into the sea, from the end of the pier of Dhow Harbour.",
            &[look(
                "Throw the pearl away",
                Clue::Glint,
                At(DhowHarbour, (12, 1)),
                "You throw as far as you can. It hardly makes a splash.\n\nBehind you, on the beach, Navid stops whistling for a moment. He looks out at the water, with his head tilted, like somebody who has been called by another name.\n\nThen he goes on, from the beginning.",
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Navid does not whistle any more. He has moved inland, to the hill where Mina lies, and tells her every evening what there was to see. Samira says that he eats. Not much. But he knows for whom he lays the second plate.",
            420,
            1350,
        ),
        ending(
            "Navid whistles. Samira has locked the shoes in a chest. Once a year, in the spring, she rows over to the island and sits by the altar until it gets light. She makes sure that she does not fall asleep.",
            480,
            1250,
        ),
    ],
    ..SIMPLE
};

pub const CAPTAIN_NOBODY: Quest = Quest {
    title: "Captain Nobody",
    genre: Genre::Treasure,
    giver: Bahram,
    level: 17,
    offer: &[
        Them(
            "Excuse me. Do we know each other? I ask everybody. Please do not take it personally.",
        ),
        You("No. Who are you?"),
        Them(
            "Bahram, I think. It is sewn into my coat. I get headaches, and then I sleep by the altar, and they are gone. So is everything else. Every time I wake up, there is a note in my boot, and it is in my handwriting.",
        ),
        You("What does it say?"),
        Them(
            "'Do not go to the reef.' Nothing else. I would never have thought of the reef. Now I think of nothing else.",
        ),
    ],
    accept: "I will go to the reef for you.",
    stages: &[
        stage(
            "Bahram of Tidewake forgets who he is every week, and warns himself about the reef. Look around the Glass Reef, in the east of the island.",
            &[find(
                "Search the Glass Reef",
                Clue::Box,
                At(GlassReef, (4, -4)),
                "Lightning has struck the sand here, again and again, and turned it to glass. Between two blades of it stands a bottle with a note inside. It is addressed to Bahram. It is also from Bahram.",
                BahramsNote,
            )],
        ),
        stage(
            "Bahram has sent himself on a false trail, so as not to find something. But he also warns himself about the people in Corsairs' Cove, in the south of the island. They know his face. They do not know yours.",
            &[
                Fight(
                    "Deal with the corsairs",
                    At(CorsairsCove, (-4, -7)),
                    &[Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Search the tents",
                    Clue::Papers,
                    At(CorsairsCove, (5, -7)),
                    "Nine hammocks, and a tenth one, with a silk cushion. Nobody has slept in it for two years, but somebody shakes out the cushion every day.\n\nA letter is pinned to it.",
                    CrewLetter,
                ),
            ],
        ),
        stage(
            "Bahram was the captain of the corsairs. He hid their loot, and then slept by the altar until he no longer knew where. What people forget on this island goes down into the Sunken Cistern, in the north.",
            &[
                Fight(
                    "Fight your way down",
                    Cave(SunkenCistern, 3),
                    &[Drowned, Drowned, Wight, Wight, Scorpion],
                ),
                find(
                    "Look for what the captain has forgotten",
                    Clue::Glint,
                    Cave(SunkenCistern, 4),
                    "A hundred and four pearls in a row, one for every week. They are all the same one.\n\nA ship is burning. Forty people are in the water, and they are calling. 'Leave them,' says a calm voice. You feel your own lips moving.\n\nUnder the shelf stands a sea chest. He hid it exactly where he would never want to look.",
                    CaptainsPearl,
                ),
            ],
        ),
        stage(
            "Every week, Bahram forgets that he let forty people drown. You have found his chest, and you have found what he did. He is waiting in Tidewake, in the west of the island. Decide what to tell him.",
            &[Decide(
                Bahram,
                &[
                    Them(
                        "Excuse me. Do we know each other? No, wait. You went to the reef for me. That was you. I have kept it in my head for the whole day!",
                    ),
                    You("I know who you are."),
                    Them(
                        "You are looking at me as if it were something bad. Is it something bad? I have been trying to be nice to people. Just in case.",
                    ),
                ],
                &[
                    reply(
                        "You are Bahram. That is all there is to it.",
                        "You are a bad liar. Thank you. There is an old woman here who brings me soup, and she has never asked me anything. I think that I will have another headache soon. Keep whatever it was.",
                        To::End(0),
                    ),
                    reply(
                        "You were the captain. This belongs to you.",
                        "A pearl? It is heavy. Who is calling there? Who... Forty. There were forty of them. I counted, you know. I have always been very thorough. Give me a moment. And then give me the next one.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "Bahram has taken all of it back. Talk to him, in Tidewake.",
            &[Talk(
                Bahram,
                &[
                    You("How are you?"),
                    Them(
                        "Terrible. I am four people who did it, one who wants to run away, and ninety-nine who have been nice to everybody. I have to take them all along.",
                    ),
                    You("Where to?"),
                    Them(
                        "To Qaresh, to the wardens. I know the names of the ships. Somebody has been waiting for a letter for two years over there, forty times. Bring the chest. And do not let me sleep on the way.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Bahram is the nicest person on the whole island. Every week he asks you whether you know each other. He has stopped asking what was at the reef. There is no note in his boot any more, and nobody knows who has taken it out.",
            900,
            1250,
        ),
        ending(
            "In Qaresh, a man sits in the barracks and dictates: ship by ship, name by name, for weeks now. They offered him a cell with a bed. He asked for one with a chair.",
            480,
            1650,
        ),
    ],
    ..SIMPLE
};

// The Barrow of the Sea Kings.

pub const THEY_ARE_STILL_ROWING: Quest = Quest {
    title: "They Are Still Rowing",
    genre: Genre::Exploration,
    giver: Hakon,
    find: found(
        "An oar that stands in the snow",
        Clue::Box,
        Lies(At(RowersRest, (4, -4))),
        "An oar stands upright in the snow, as tall as two men. A wooden tablet hangs from it on a leather strap.\n\nWhen you put your hand on it, it trembles. Not like something in the wind. Evenly. Pull, and pull, and pull.",
        RowersTablet,
    ),
    level: 20,
    accept: "Who is rowing down there?",
    stages: &[
        stage(
            "Twelve rowers went under the ground with the last of the Sea Kings, and were told to row until he gives the word. Look at his grave, in the middle of the island, and at the Stone Ships in the south-west. There may be something about that word.",
            &[
                look(
                    "Look at the king's grave",
                    Clue::Bones,
                    At(SeaKingsBarrow, (4, -7)),
                    "Somebody has been here with a crowbar, and not long ago. The king lies on his back. His hands are folded on his chest, around something that is no longer there. It was curved, and as long as an arm.\n\nHe looks as if he had just been about to say something.",
                ),
                look(
                    "Look at the Stone Ships",
                    Clue::Glint,
                    At(StoneShips, (-3, -4)),
                    "Stones stand in the snow, in the shape of ships, with the bows to the north. There is writing on the largest one.\n\n'THE KING DOES NOT SPEAK TO ROWERS. HE BLOWS THE HORN. ONE LONG CALL: SHIP YOUR OARS. TWO SHORT ONES: OUT TO SEA.'",
                ),
            ],
        ),
        stage(
            "The word that the rowers are waiting for is the call of a horn, and the horn has been stolen from the grave. Go down into the Hall of the Sea Kings, in the north of the island, and see whether anybody is still waiting.",
            &[
                Fight(
                    "Get past the guards of the hall",
                    Cave(HallOfTheSeaKings, 2),
                    &[Wight, Wight, Wight, Wight],
                ),
                Talk(
                    Torkel,
                    &[
                        Them(
                            "Pull. And. Pull. Do not. Stand there. Pull. You are in. The way. Of the oars.",
                        ),
                        You("Your king is dead. He has been dead for six hundred years."),
                        Them("I know. Pull. I can. See him. From here. Pull."),
                        You("Then why do you not stop?"),
                        Them(
                            "He has not. Blown the horn. Pull. If one stops. Eleven have to. Pull for him. Pull. Would you. Want to be. That one?",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Twelve dead men are rowing a hall of stone, and none of them wants to be the first one to stop. They need the horn. There is a camp of grave robbers in the south of the island.",
            &[
                Fight(
                    "Talk to the grave robbers, one way or another",
                    At(GraveRobbersCamp, (-4, -7)),
                    &[Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Search their papers",
                    Clue::Papers,
                    At(GraveRobbersCamp, (5, -7)),
                    "They keep accounts, in a tin that used to hold fish. Most of it is about fish.",
                    HornReceipt,
                ),
            ],
        ),
        stage(
            "The grave robbers have sold the horn of the Sea Kings for six tins of fish, to the whaler at Icebreak Landing. Hakon told you himself that he is not stupid. Ask him what he is doing with it.",
            &[Receive(
                Hakon,
                &[
                    Them(
                        "The horn? That is a funnel. I fill my lamps with it. I have sawn off the end, so that it does not drip.",
                    ),
                    You("It is the horn of the Sea Kings."),
                    Them("It is a very good funnel."),
                    You(
                        "There are twelve men under that island. They have been rowing for six hundred years because nobody blows it.",
                    ),
                    Them(
                        "Rowing. So that is what it is. I hear it every night. Pull, and pull. I thought that it was my heart. I have given up drinking because of that. Here, take it. And wait. I still have the end. It is my egg cup.",
                    ),
                ],
                KingsHorn,
            )],
        ),
        stage(
            "You have got the horn of the Sea Kings, and the egg cup fits. Take it to the deepest chamber of the Hall of the Sea Kings and give the rowers the word. One long call: ship your oars. Two short ones: out to sea.",
            &[choose(
                "Blow the horn",
                Clue::Glint,
                Cave(HallOfTheSeaKings, 5),
                "An empty high seat stands in the deepest chamber, and in front of it, twelve backs move up and down. Nobody turns round. But when you lift the horn, all of them breathe in.",
                &[
                    reply(
                        "One long call.",
                        "It smells of lamp oil, and it sounds like the end of a very long day. Twelve oars come up out of the water. They drip. Nobody moves. Nobody wants to be the first.",
                        To::Stage(5),
                    ),
                    reply(
                        "Two short ones.",
                        "For a moment there is silence. Then somebody says: 'Out to sea? Us?' Somebody laughs. And then they pull, and the rock groans, and far ahead, where there was a wall, there is a crack with stars in it. The sea comes in. It does not come alone.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "The oars are out of the water. Torkel, the first of the rowers, is still holding on to his. Talk to him, in the Hall of the Sea Kings.",
            &[Talk(
                Torkel,
                &[
                    Them("Pull... no. No. It is so quiet. Is it always so quiet?"),
                    You("You can let go now."),
                    Them(
                        "I do not know how. Look at my hands. They have been closed for so long. Help me with the little finger. Then the others will come by themselves.",
                    ),
                    You("Like this?"),
                    Them("Like this. Oh. That is good. Wake me up when we have arrived."),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The hall of stone is moving. Keep the sea off the rowers, in the Hall of the Sea Kings, until they are out.",
            &[Fight(
                "Hold the deck",
                Cave(HallOfTheSeaKings, 4),
                &[Drowned, Drowned, Drowned, Drowned, Wight, Wight],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "It is quiet under the island. Hakon says that he cannot sleep any more. In the first night, he put his hand on his chest and checked. He fills his lamps without a funnel now and spills half of it, and he will not hear a word about it.",
            600,
            2000,
        ),
        ending(
            "The whalers tell of a long ship without a sail that goes north, faster than any wind. Twelve men sit at the oars, and they sing. Hakon has asked whether they look tired. No, say the whalers. They look as if they were late for something.",
            660,
            1900,
        ),
    ],
    ..SIMPLE
};

pub const THE_SEVENTH_ROBBER: Quest = Quest {
    title: "The Seventh Robber",
    genre: Genre::Treasure,
    giver: Gisela,
    hails: true,
    level: 23,
    offer: &[
        Them(
            "Do you have a fire? I know that this one is burning. Put your hand in. Do you see? It is not the fire.",
        ),
        You("What have you done?"),
        Them(
            "There were seven of us. We opened the barrow, and everybody took one thing, that was the rule. The first one froze on the same evening. He was sitting by the fire with his boots on. Then it went on in the order in which we had reached in.",
        ),
        You("And you?"),
        Them("I was the seventh. Yesterday it was the sixth."),
        You("Then give it back."),
        Them(
            "I want to! But the new ones in the camp have taken everything from the dead. I told them what it does. They said that they have got gloves.",
        ),
    ],
    accept: "Come along. We will put it all back.",
    stages: &[
        stage(
            "Whoever robs the Sea Kings freezes to death, and Gisela is next. The things that the others took are in the Grave Robbers' Camp, in the south of the island. She is coming with you.",
            &[
                Fight(
                    "Take on the camp",
                    At(GraveRobbersCamp, (4, -7)),
                    &[Bandit, Bandit, Bandit, Bandit, BanditArcher, BanditArcher],
                ),
                find(
                    "Take the grave goods",
                    Clue::Sack,
                    At(GraveRobbersCamp, (-5, 7)),
                    "A sack, covered with frost, although it lies right beside the fire. Three pairs of gloves are frozen to it.\n\nA steersman's ring, a comb and a very small sledge made of silver are in it. The rest has already been sold, and Gisela knows to whom. She says that they will write to us soon.",
                    GraveGoodsSack,
                ),
            ],
        ),
        stage(
            "Everything has to go back to where it was. The ring belongs to the steersman, under the Stone Ships in the south-west. The comb belongs to the queen, in the Barrow of the Sea Kings. And the little sledge comes from the Hall below, in the north.",
            &[
                look(
                    "Put back the steersman's ring",
                    Clue::Bones,
                    At(StoneShips, (4, -3)),
                    "You push it back onto the finger. It fits as if it had never been gone.\n\nThe hand closes, very slowly. You could have sworn that it pressed yours first.",
                ),
                look(
                    "Put back the queen's comb",
                    Clue::Bones,
                    At(SeaKingsBarrow, (-4, -7)),
                    "Her hair has gone on growing. It fills half of the grave. You do not know how one puts in a comb like that, so Gisela does it. She takes her time.\n\n'My mother had hair like this,' she says.",
                ),
                look(
                    "Put back the silver sledge",
                    Clue::Bones,
                    Cave(HallOfTheSeaKings, 3),
                    "The smallest of the graves has no name on it, only a drawing: a hill, a sledge, and somebody with both arms in the air.\n\nYou put the sledge where it can be reached. You step back. When you look again, it is standing a little further to the left.",
                ),
            ],
        ),
        stage(
            "Everything that could be found is back in its place. Only what Gisela herself took is missing. She has gone back to Rowers' Rest, in the east of the island, to fetch it. Talk to her.",
            &[Decide(
                Gisela,
                &[
                    Them(
                        "It is getting better. I can feel my feet. Only mine is left now. Do you want to see it?",
                    ),
                    You("That is a crown."),
                    Them(
                        "I was the last one. Everybody had already taken something, and they left that to me because they thought that it was brass. One could buy a whole street in Highspire for it. I have kept it under the bed. I have not even tried it on.",
                    ),
                ],
                &[
                    reply(
                        "Then let us take it down to him. Now.",
                        "You go. He will have noticed by now that it is missing, and I do not think that he will give me time to explain. He had his seat in the deepest chamber of the hall. Just put it on his head. And say that I am sorry.",
                        To::Stage(3),
                    ),
                    reply(
                        "Give it to me. I will take it off the island.",
                        "You? You do not freeze? Then put it into your bag, quickly, before I think about it. Oh. Oh, it is warm in here! Did you hear that? Outside. No. That was not the wind.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "The crown belongs on the king's head, in the deepest chamber of the Hall of the Sea Kings. His guard knows that it is missing, and they know that you have it.",
            &[
                Fight(
                    "Get past the king's guard",
                    Cave(HallOfTheSeaKings, 4),
                    &[Wight, Wight, Wight, Wight, Wight],
                ),
                look(
                    "Put back the crown",
                    Clue::Glint,
                    Cave(HallOfTheSeaKings, 5),
                    "You put it on his head. It slips down over one eye. You push it straight.\n\n'She is sorry,' you say. It is very quiet. Then it gets warmer, a little at a time, as if somebody had decided to let it go at that.",
                ),
            ],
            To::End(0),
        ),
        stage_to(
            "You have got the crown of the Sea Kings, and they want it back. They are coming up from the beach to Rowers' Rest.",
            &[Fight(
                "Fight for the crown",
                At(RowersRest, (-4, -4)),
                &[Wight, Wight, Wight, Wight, Wight, Wight],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Gisela has opened a bakery, on the mainland. Three ovens, and she sits between them. She gives you a loaf whenever you come by, and she always asks whether your feet are warm.",
            700,
            2400,
        ),
        ending(
            "You have sold the crown to a dealer who wears gloves, even in summer. Gisela has gone south, as far as the road goes, and sits in the sun of the Sunscar. And you have noticed that you always choose the seat closest to the fire.",
            1500,
            1800,
        ),
    ],
    company: &[ally(
        Gisela,
        0,
        1,
        &[
            "Walk faster. I can only feel my knees when I walk.",
            "We were not even poor. That is the stupid thing about it. We were bored.",
            "If I sit down somewhere, kick me. I mean it. Do not ask, kick.",
        ],
    )],
    ..SIMPLE
};
