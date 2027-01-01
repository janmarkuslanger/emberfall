//! Ten quests that begin in Saltmere or close to it.

use crate::quest::tales::prelude::*;

pub const EYES_FOR_THE_LADY: Quest = Quest {
    title: "Eyes for the Lady",
    genre: Genre::Gathering,
    giver: Hinrik,
    level: 2,
    offer: &[
        Them(
            "She is finished, except for the eyes. Oak, seven feet, the finest I ever made. They tell me so. I have been blind since the spring.",
        ),
        You("Then how do you carve?"),
        Them(
            "The wood was never in my eyes. But no crew sails behind a blind lady. I need two pieces of glass that the sea has had in its mouth. I cannot pick them myself. I would bring you pebbles.",
        ),
    ],
    accept: "I will find her a pair of eyes.",
    stages: &[
        stage(
            "Hinrik, the blind carver, needs two eyes for his last figurehead. Sea glass washes up on the beach in the south-west of the city. Another piece may be at the Wreck of the Gull, east of Saltmere.",
            &[
                find(
                    "Look for sea glass on the beach",
                    Clue::Glint,
                    At(Saltmere, (-47, -35)),
                    "Bottle ends, crab shells, a comb. Then a lump of green glass, clouded and smooth, and as large as an eye. Held against the sun, it looks back.",
                    GreenGlass,
                ),
                find(
                    "Look at the figurehead of the Gull",
                    Clue::Glint,
                    At(WreckOfTheGull, (4, -3)),
                    "The wooden gull lies with its beak in the sand. One eye is gone. The other is a bead of amber glass and comes loose at the first touch, as if it had been waiting for somebody to ask.",
                    GullsEye,
                ),
            ],
        ),
        stage(
            "You have a green eye and an amber one. Bring them to Hinrik in his shop north-east of the market.",
            &[Hand(
                Hinrik,
                &[
                    You("One is green, from the beach. The other belonged to the Gull."),
                    Them(
                        "From a dead ship? Every carver in the Sound would throw that at your head.",
                    ),
                    You("Do you want me to take it back?"),
                    Them(
                        "No. One eye that is curious, and one that knows how it ends. She will look out for them better than any lady I ever made. Now hold still. I want to know who brought them.",
                    ),
                ],
                GullsEye,
            )],
        ),
    ],
    endings: &[ending(
        "The lady left Saltmere on the bow of a herring boat. Those who have met you say that she has your chin.",
        70,
        130,
    )],
    ..SIMPLE
};

pub const THE_LANTERN_THAT_WALKED: Quest = Quest {
    title: "The Lantern That Walked",
    genre: Genre::Bounty,
    giver: Ansgar,
    level: 3,
    offer: &[
        Them(
            "Two boats on the rocks this month. Both crews say the same: they followed the stern light of another ship. It bobbed like a ship, they say. There was no other ship.",
        ),
        You("So what bobbed?"),
        Them(
            "That is what I pay for. Jelle Crook is behind it, he has lived off wrecks since he could walk. He works the shore near the Gull. I want the lantern out, and him with it.",
        ),
    ],
    accept: "I will put out Crook's lantern.",
    stages: &[
        stage(
            "Jelle Crook and his wreckers lure boats onto the rocks with a false light. They work the shore at the Wreck of the Gull, east of Saltmere.",
            &[
                Fight(
                    "Defeat Jelle Crook and his wreckers",
                    At(WreckOfTheGull, (-2, -4)),
                    &[Bandit, Bandit, BanditArcher],
                ),
                look(
                    "Find the false light",
                    Clue::Tracks,
                    At(WreckOfTheGull, (-5, 1)),
                    "Small hooves, up and down the shore, a hundred times over. At the end of them stands a donkey with a ship's lantern around its neck and a limp in the left foreleg. That is what bobbed. It sniffs your sleeve. It does not seem to know that it has drowned anybody.",
                ),
            ],
        ),
        stage(
            "The false light hung around the neck of a lame donkey. It has followed you to the gate. Report to Captain Thole in the barracks by the market.",
            &[Talk(
                Ansgar,
                &[
                    You("Crook is done for. The light was tied to his donkey."),
                    Them(
                        "A donkey. I have two widows asking me for a name. What did you do with it?",
                    ),
                    You("It is standing outside. It would not stop following me."),
                    Them(
                        "Hm. The law says that whoever carries the light is an accomplice. The law has never owned a donkey. Take your money. And shut the door, it is trying to come in.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "The harbour watch has a donkey now. It carries water, limps on the left, and is never let out after dark.",
        105,
        150,
    )],
    ..SIMPLE
};

pub const WOLVES_ON_THE_SALT_ROAD: Quest = Quest {
    title: "Wolves on the Salt Road",
    genre: Genre::Hunt,
    giver: Hilke,
    level: 2,
    offer: &[
        Them(
            "You have a blade, and I have wolves. They walk beside my cart, all the way from Saltmeadow Farm. Every trip, for two weeks now.",
        ),
        You("Do they attack?"),
        Them(
            "Never. They walk. They look at the cart and then at me, and at the gate they sit down and howl. The other carters have no such company. I would rather be bitten. Then I would know where I stand.",
        ),
    ],
    accept: "I will find out what they want.",
    stages: &[
        stage(
            "A wolf pack follows Hilke's salt cart, and only hers. Look at the cart near the gate, talk to her boy, and examine the road at Saltmeadow Farm.",
            &[
                look(
                    "Examine the salt cart",
                    Clue::Box,
                    At(Saltmere, (-8, -36)),
                    "Salt, turnips, a blanket. Under the seat, a crate with holes bored into the lid. Inside are straw, a licked-out bowl and grey fluff. Something in the blanket sneezes.",
                ),
                look(
                    "Examine the road at the farm",
                    Clue::Tracks,
                    At(SaltmeadowFarm, (0, -6)),
                    "Paw prints, always a little to the side of the wheel ruts. One pair walks ahead of the others. She has milk. In the hedge is an empty den, and beside it the prints of a child's shoes.",
                ),
                Talk(
                    Wim,
                    &[
                        You("What is under the seat, Wim?"),
                        Them(
                            "Nothing. It is called Button. It was all alone! Its mother was away.",
                        ),
                        You("She was hunting. She has been looking for it ever since."),
                        Them("I thought she came along because she liked us."),
                    ],
                ),
            ],
        ),
        stage(
            "Wim has taken a wolf cub from its den, and the pack wants it back. Tell Hilke.",
            &[Decide(
                Hilke,
                &[
                    You("Your boy has a wolf cub under the seat. That is its mother out there."),
                    Them(
                        "Under the. I have been sitting on it for two weeks. He lost his father in the autumn, you know. He has not laughed since. This week he did, and I did not ask why.",
                    ),
                ],
                &[
                    reply(
                        "Let Wim carry it back to the den himself. She will let him.",
                        "Will she? You had better walk beside him. I shall hold the horse, and not look. Gods, I shall look the whole time.",
                        To::End(0),
                    ),
                    reply(
                        "Let him keep it. I will deal with the pack.",
                        "He will ask me where they went. I shall say that they gave up. Here, take the money now. I do not want to hear how it was.",
                        To::Stage(2),
                    ),
                ],
            )],
        ),
        stage_to(
            "Wim keeps the cub. Kill five wolves, so that the road is quiet again.",
            &[Kill(Wolf, 5)],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The she-wolf took the cub from the boy's hands. Since then, other carters have met wolves on the salt road. Hilke never has.",
            60,
            160,
        ),
        ending(
            "Button grew up large and quiet. At night it sits at the city gate and waits for an answer.",
            95,
            120,
        ),
    ],
    ..SIMPLE
};

pub const PRESUMED_DROWNED: Quest = Quest {
    title: "Presumed Drowned",
    genre: Genre::Mystery,
    giver: Wolfert,
    level: 2,
    offer: &[
        Them("I need somebody to find out who I am. Quietly."),
        You("Do you not know?"),
        Them(
            "I am Wolfert Pruys. I drowned with the Swan six years ago. It is in the register. My wife gets a widow's bread for it, and I eat half of it behind closed shutters.",
        ),
        You("And where is the trouble?"),
        Them(
            "There is a man in my grave. The chapel wants to move the old graves, and then they will look at him. I would like to know who he is before they do.",
        ),
    ],
    accept: "I will find out who was buried in your place.",
    stages: &[
        stage(
            "Wolfert Pruys is alive, but a drowned man was buried under his name. Look at the grave beside the Seamen's Chapel in the north-west of the city, and ask his wife Anneke, who stands nearby.",
            &[
                look(
                    "Examine the grave",
                    Clue::Bones,
                    At(Saltmere, (-52, 24)),
                    "'Wolfert Pruys. The sea gave him back.' The stone is cheap and well kept. Somebody brings flowers here. Somebody else has scratched a small word under the name, a long time ago: 'Sorry'.",
                ),
                Talk(
                    Anneke,
                    &[
                        You("You buried somebody, Anneke. Who was it?"),
                        Them(
                            "They laid him on the quay in Wolfert's coat. I had sewn the name into the collar myself. The sea had been at his face. I wept for three weeks.",
                        ),
                        You("And then?"),
                        Them(
                            "Then Wolfert climbed in through the window. I hit him with the kettle. We have two children and no boat. What should I have told the chapel? I still bring flowers. It seemed rude to stop.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The dead man wore Wolfert's coat. The Seamen's Chapel keeps what is found on the drowned. Search its chest.",
            &[find(
                "Search the chest of the drowned",
                Clue::Box,
                Room(Saltmere, Temple, 1, (-4, 2)),
                "Rings, knives, a child's tooth in a locket. A card says 'Pruys, W.' and under it lies a tobacco tin, soldered shut by rust. Wolfert does not smoke. There is a letter inside, and it is dry.",
                TobaccoLetter,
            )],
        ),
        stage(
            "The dead man was called Tiede. He wrote to his mother at Saltmeadow Farm, and the letter was never sent. She lives in the farmhouse.",
            &[Talk(
                Geerte,
                &[
                    You("Are you Tiede's mother?"),
                    Them(
                        "Has he sent you? He is at sea. Six years now. He was never one for writing. I do not see much anymore, but I know his step, and the door is on the latch.",
                    ),
                    You("And if he were late?"),
                    Them(
                        "He is always late. Was there something you wanted to tell me? You are breathing like somebody who wants to tell me something.",
                    ),
                    You("Another time."),
                    Them("That is what the farmer says, too."),
                ],
            )],
        ),
        stage(
            "Tiede's mother still waits for him. Wolfert owes you the rest of the story.",
            &[Decide(
                Wolfert,
                &[
                    You("He was called Tiede. He had your berth and your coat."),
                    Them(
                        "I hoped that it was anybody else. I wanted one more night ashore. I gave him the coat because he was cold, and he was so pleased. The Swan went down before it was light.",
                    ),
                    You("His mother leaves the door on the latch."),
                    Them("I scratched something on the stone. It did not help. What do I do?"),
                ],
                &[
                    reply(
                        "Go to her and tell her. Then tell the chapel. Give him his name back.",
                        "Then I am alive again, and I owe the chapel six years of bread. All right. All right. She shall hear it from me, and not from a stone.",
                        To::End(0),
                    ),
                    reply(
                        "You are dead already. She cannot see. Learn how he walked.",
                        "You want me to. Oh. He dragged the left foot a little, when he was tired. I remember that. I remember everything about him.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "The stone now says 'Tiede'. Wolfert Pruys works off six years of bread on the quay. On Sundays his wife takes an old woman to the grave.",
            90,
            220,
        ),
        ending(
            "On some evenings a man with a tired left foot comes through the door at Saltmeadow Farm. 'You are late,' says Geerte, and puts out a plate. She has never asked why he weeps.",
            110,
            200,
        ),
    ],
    ..SIMPLE
};

pub const THE_TENANT_OF_THE_BACK_ROOM: Quest = Quest {
    title: "The Tenant of the Back Room",
    genre: Genre::Treasure,
    giver: Gudula,
    level: 3,
    offer: &[
        Them(
            "Old Barnaby Wick has died in my back room. Nineteen years he lived there, and for eighteen of them he did not pay. Do you know what he left me? A wooden leg.",
        ),
        You("Only one?"),
        Them(
            "The other one was real. He also left a will, and it says that I shall get what he owes me. I cannot leave the taps. Find it, and a part of it is yours.",
        ),
    ],
    accept: "Show me this will.",
    stages: &[
        stage(
            "Barnaby Wick, lodger at the Three Herrings, died without paying his rent. Read his will, and examine the wooden leg that he left behind.",
            &[
                Receive(
                    Gudula,
                    &[
                        Them(
                            "Here. Written on one of my own bills, the miser. He was the worst lodger I ever had.",
                        ),
                        You("You have put his chair by the fire."),
                        Them("It is in the way everywhere else."),
                    ],
                    WicksWill,
                ),
                look(
                    "Look into the wooden leg",
                    Clue::Box,
                    Room(Saltmere, Tavern, 2, (6, 9)),
                    "The foot can be unscrewed. Inside sit a small key and a strip of paper: 'Under the stove, third slab. Mind the stairs. There are none.'",
                ),
            ],
        ),
        stage(
            "What Wick owed is in the Hollow Tower, far north of Saltmere. His nephew Lambert, who mourns in the street near the tavern, may know more.",
            &[
                find(
                    "Search the old stove in the Hollow Tower",
                    Clue::Box,
                    At(HollowTower, (4, -1)),
                    "The third slab lifts. Below it is a tin box, and the key fits. No gold. Only a single sheet with the seal of the city. You read it twice.",
                    TavernDeed,
                ),
                Talk(
                    Lambert,
                    &[
                        You("You are Barnaby's nephew?"),
                        Them(
                            "His only blood. He once had nine hundred in silver, from a privateer. Nobody ever saw him spend a coin of it. And he lived in a cupboard behind a tavern!",
                        ),
                        You("When did you last visit him?"),
                        Them(
                            "I meant to. But the law does not ask about visits. What he had goes to his kin. Bring it to me, and you will not regret it. Two hundred.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The Three Herrings belonged to Wick. Gudula's husband had lost it at cards, and the lodger had bought it so that nobody would turn her out. By law, his nephew inherits it. Gudula is waiting for an answer.",
            &[Decide(
                Gudula,
                &[
                    Them(
                        "You have that look. So there was no money. I knew it. Nineteen years I told him I would throw him out.",
                    ),
                    You("You could not have."),
                    Them("What is that supposed to mean?"),
                ],
                &[
                    reply(
                        "It was his house. He bought it so that you could keep it. Here is the deed.",
                        "No. No, he. I counted his potatoes. I made him pay for candles. Why did he never say anything, the old fool? Go and stand over there for a moment. I have something in my eye.",
                        To::End(0),
                    ),
                    reply(
                        "There is something, but the law gives it to his nephew.",
                        "To that one? He sent a bill for his travelling coat. Well. The law is the law. At least it cannot be worth much.",
                        To::Stage(3),
                    ),
                ],
            )],
        ),
        stage_to(
            "By law, the deed belongs to Lambert Wick. He mourns in the street near the Three Herrings.",
            &[Hand(
                Lambert,
                &[
                    You("Your inheritance. She does not know yet."),
                    Them(
                        "A tavern! A whole. And she has paid no rent for nineteen years? Dear me. That adds up. Here are your two hundred. I think I am done with mourning.",
                    ),
                ],
                TavernDeed,
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "A wooden leg hangs over the bar of the Three Herrings. Whoever laughs at it is thrown out, and the back room is never let.",
            110,
            240,
        ),
        ending(
            "Gudula pours the ale in her old house for wages now. Lambert had the chair by the fire burnt. It was in the way.",
            200,
            150,
        ),
    ],
    ..SIMPLE
};

pub const THE_LOWER_LAMP: Quest = Quest {
    title: "The Lower Lamp",
    genre: Genre::Delivery,
    giver: Sunniva,
    level: 5,
    offer: &[
        Them(
            "The lamp up there is for the ships. The one down here, in the window, is for my husband. He left twelve years ago. We had shouted. About bread, I think.",
        ),
        You("And the lamp?"),
        Them(
            "I called after him: if I ever want to see you again, there will be a light in the lower window. I lit it the very next night, and every night since. He never came. I want to know if he is dead. The oil is expensive.",
        ),
    ],
    accept: "I will find out what became of him.",
    stages: &[
        stage(
            "Sunniva, keeper of the harbour light, has lit a second lamp for her husband Matis for twelve years. He never came back. Look at the lamp, and ask Brannoc at the Ferryman's Hut, west of the city, who carries everybody.",
            &[
                look(
                    "Look at the lower lamp",
                    Clue::Glint,
                    Room(Saltmere, Tower, 0, (-3, 4)),
                    "The glass is spotless. The sill is black from twelve years of smoke. It stands exactly below the great light, and on a clear night it must be visible from the other side of the water.",
                ),
                Talk(
                    Brannoc,
                    &[
                        You("Did you ever carry a pilot called Matis?"),
                        Them(
                            "Every autumn. He gets off here, walks to the bank and looks at her tower. He sees the two lights. Then he buys a token for the way back. He does not say a word, and he cannot look at me.",
                        ),
                        You("She lights the lamp so that he will come."),
                        Them(
                            "Does she? He was a pilot, friend. Ask the pilots what he sees there. Their old house is in Saltmere, near the north quay. He breaks horses now, at Kestrel Ford, far to the south-east.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Matis comes every autumn, sees the two lights and turns back. The pilots of Saltmere had their own rules for lights. Search their old house, the town house north of the market nearest to the lighthouse.",
            &[find(
                "Search the pilots' house",
                Clue::Papers,
                Room(Saltmere, TownHouse, 3, (-1, 3)),
                "Dust, ropes, a row of empty hooks with names above them. Beside the door hangs a card that every pilot had to know by heart. The last line is the one that matters.",
                PilotsCard,
            )],
        ),
        stage(
            "To a pilot, two lights one below the other mean: turn around, nobody lands. Find Matis at Kestrel Ford, far to the south-east.",
            &[Receive(
                Matis,
                &[
                    You("Sunniva has a lamp in the lower window. Every night."),
                    Them(
                        "I know. One above, one below. Keep off. I taught her that card myself, the first winter. Twelve times I went to see, and twelve times she told me to turn around.",
                    ),
                    You(
                        "She is a baker's daughter. She has forgotten your card. She thinks it means: come in.",
                    ),
                    Them(
                        "She. Every night? Twelve years? Take these to her. One for every autumn. Ask her to blow it out. Ask her. I have to see it dark.",
                    ),
                ],
                TwelveTokens,
            )],
        ),
        stage(
            "Matis will only come if the lower lamp goes out. Bring the twelve ferry tokens to Sunniva in the lighthouse.",
            &[Hand(
                Sunniva,
                &[
                    You(
                        "He was there every autumn. On the other bank. These are his tickets home.",
                    ),
                    Them("Twelve. But the lamp was lit! It was lit every single night!"),
                    You("One light below the other. Think of the pilots' card."),
                    Them(
                        "Keep off. Oh, gods. I have sent him away. Every night, for twelve years, in his own language. Move. Let me get to that window.",
                    ),
                ],
                TwelveTokens,
            )],
        ),
    ],
    endings: &[ending(
        "The lower window of the lighthouse is dark. Somebody in there is singing badly, and somebody else is shouting about the bread.",
        160,
        260,
    )],
    ..SIMPLE
};

pub const THE_DOOR_IN_THE_NET: Quest = Quest {
    title: "The Door in the Net",
    genre: Genre::Mystery,
    giver: Wilmet,
    level: 3,
    offer: &[
        Them(
            "Careful, do not step on it. I pulled it up this morning. Forty fathoms of net, no herring, and a door.",
        ),
        You("Ships have doors."),
        Them(
            "Not with a house number. And look where the bolts are. On the outside. I have a family of six, and we do not bolt anybody in. I cannot sell this, and I cannot throw it back. I want to know whose it was.",
        ),
    ],
    accept: "I will find the house that it belongs to.",
    scene: &[(Clue::Box, At(Saltmere, (22, 11)))],
    stages: &[
        stage(
            "Wilmet has pulled a door out of the Sound. It was bolted from the outside. Examine it, and ask Marisol at the gate. She writes down what the sea takes.",
            &[
                look(
                    "Examine the door",
                    Clue::Box,
                    At(Saltmere, (22, 11)),
                    "Oak, a brass four, two heavy bolts on the outside. Both are shut. On the inside, the wood is scratched up to the height of a shoulder, and in one place much lower. This door was closed when the water came.",
                ),
                Talk(
                    Marisol,
                    &[
                        You("Has the sea ever taken a house?"),
                        Them(
                            "Once. Twenty-two years ago, before my time. There was a fever house on the Spit, a sandbank outside the harbour. A storm tide took both. My book says: no loss of life. Doctor Pask swore that it was empty.",
                        ),
                        You("Could he have known that the storm was coming?"),
                        Them("The warning flag was up for two days. Everybody knew."),
                    ],
                ),
            ],
        ),
        stage(
            "The door belonged to the fever house on the Spit. Ask Doctor Pask, who lives north of the market, and old Coll in the northern tavern, who rowed the boat. The Seamen's Chapel in the north-west keeps its old accounts.",
            &[
                Talk(
                    Pask,
                    &[
                        You("Was the fever house empty when the sea took it?"),
                        Them(
                            "Certainly. I had the last patients fetched two days earlier. All of them recovered. It was a happy chance.",
                        ),
                        You("Who fetched them?"),
                        Them(
                            "The oarsman, I suppose. He drank. I would not build anything on his memory. Is that all? There are people waiting, and they have only me.",
                        ),
                    ],
                ),
                Talk(
                    Coll,
                    &[
                        You("You rowed the sick to the Spit. How many?"),
                        Them("Twelve out. One after the other, in a blanket."),
                        You("And how many back?"),
                        Them(
                            "The doctor says that I fetched them. He told me so himself, and he gave me this pension. I was drunk that week. I must have fetched them. But I remember every weight that I ever rowed, and I do not remember theirs.",
                        ),
                    ],
                ),
                find(
                    "Search the accounts of the chapel",
                    Clue::Papers,
                    Room(Saltmere, Temple, 1, (4, 2)),
                    "Shelves of thin books, one for every year. The one you need is not hidden. Nobody has ever asked for it.",
                    ChapelBook,
                ),
            ],
        ),
        stage(
            "Coll rowed twelve people out, but Pask ordered eleven coffins while they were still alive. One is missing. Brannoc at the Ferryman's Hut, west of the city, was already on the water back then.",
            &[Talk(
                Brannoc,
                &[
                    You(
                        "Twenty-two years ago, before the great storm. Did you carry anybody away from the Spit?",
                    ),
                    Them(
                        "One girl. A nurse, no older than eighteen, rowing like somebody who has never rowed. I took her aboard. She paid for one. I said nothing, although her cloak was coughing.",
                    ),
                    You("Where did she go?"),
                    Them(
                        "To Saltmeadow Farm, and back the same night without the cough. She wanted me to row out with her again the next evening, for the others. By the next evening there was no evening. Only water.",
                    ),
                ],
            )],
        ),
        stage(
            "A nurse smuggled a sick child from the Spit to Saltmeadow Farm. That child would be grown by now. Ask there.",
            &[Receive(
                Ebbo,
                &[
                    You("Were you born here, Ebbo?"),
                    Them(
                        "Found here. In the hay, with a fever and a key around my neck. I was five or six. I remember a room with many beds, and a woman who sang, and a hand over my mouth.",
                    ),
                    You("And the key?"),
                    Them(
                        "It fits nothing. I have tried every lock between here and Aldermark. There is a four on it. Every spring somebody leaves a shirt at the gate, always in my size. Take the key, if you think that you know the door.",
                    ),
                ],
                FeverHouseKey,
            )],
        ),
        stage(
            "Every year somebody leaves Ebbo a shirt. The nurse must still be alive. The midwife Joveta lives in the south-west of Saltmere, and she is the right age. Show her the key.",
            &[Hand(
                Joveta,
                &[
                    You("This was around a child's neck, in the hay."),
                    Them("He kept it. Is he tall? I only ever see him from the road."),
                    You("Why were the bolts shut?"),
                    Them(
                        "Because I shut them. I could carry one. I took the smallest and bolted the door behind me, so that nobody would notice that one was missing. I meant to come back. They heard me do it. They thought that I had been ordered to.",
                    ),
                ],
                FeverHouseKey,
            )],
        ),
        stage(
            "Joveta saved one child and bolted the door on eleven people. Pask knew of the storm, sent no boat and had already paid for the coffins. Decide with her what becomes of it.",
            &[Decide(
                Joveta,
                &[
                    Them(
                        "I told Pask that night. I begged him for a boat. He said that they would die within the week anyway, and that no oarsman was worth it. In the morning he said that the house had been empty.",
                    ),
                    You("And you were silent."),
                    Them(
                        "I bolted it. He could have said so at any time. Since then I have brought nine hundred children into this city. I have counted them. It does not add up to eleven.",
                    ),
                ],
                &[
                    reply(
                        "Say it aloud in the chapel. Both names, his and yours.",
                        "With the mothers sitting there whose hands I have held. Yes. Let them look at my hands once more, and properly this time.",
                        To::Stage(6),
                    ),
                    reply(
                        "Put up a stone with the eleven names. Leave yours and his off it.",
                        "And he goes on healing, and I go on catching children? I do not know if that is mercy. I know the names. I can say them without a list.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage_to(
            "Joveta will speak in the chapel. Give Doctor Pask the chance to come on his own feet, and tell Wilmet whose door she has found.",
            &[
                Talk(
                    Pask,
                    &[
                        You(
                            "Eleven coffins, paid on the eleventh. The sexton wrote down what you said: not yet.",
                        ),
                        Them(
                            "I had four hundred sick in the city and one boat. I did the sum. Afterwards I treated the poor for nothing, for twenty-two years. Does nobody do that sum?",
                        ),
                        You(
                            "Joveta will say it tonight. You can sit in the front row or be fetched.",
                        ),
                        Them("Then hand me my coat. No. The plain one."),
                    ],
                ),
                Talk(
                    Wilmet,
                    &[
                        You("It is the door of the fever house. Eleven people stood behind it."),
                        Them(
                            "And I cursed it because it was not herring. My man will carry it up to the chapel. Here, take this. We put it aside for a new net. The net can wait.",
                        ),
                    ],
                ),
            ],
            To::End(0),
        ),
        stage_to(
            "There will be a stone with eleven names, and no culprits. Tell Wilmet as much as she needs to know.",
            &[Talk(
                Wilmet,
                &[
                    You(
                        "It is the door of the fever house. Eleven people were still inside. It was an accident of the storm.",
                    ),
                    Them("An accident. With two bolts."),
                    You("There will be a stone."),
                    Them(
                        "A stone is good. I have mended nets for thirty years, and I know when somebody has tied a knot over a hole. Take your money. The doctor has sent something as well. He did not say what for.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Pask died in the gaol before the trial, and the poor of Saltmere have no doctor. Joveta may no longer call herself a midwife. When it is time, they still knock at her door, at night, and she still opens.",
            170,
            360,
        ),
        ending(
            "Eleven names stand on the beach of Saltmere. The doctor has never been seen there. Each spring a shirt lies on the stone, far too small for anybody living.",
            250,
            300,
        ),
    ],
    ..SIMPLE
};

pub const UNDER_THE_YELLOW_FLAG: Quest = Quest {
    title: "Under the Yellow Flag",
    genre: Genre::Intrigue,
    giver: Joveta,
    requires: &[QuestId::TheDoorInTheNet],
    level: 4,
    offer: &[
        Them(
            "There is a yellow flag in the harbour again. The Patience, off the south pier. Grey fever, says her captain. Eleven sick. Of all the numbers.",
        ),
        You("And what do you want to do?"),
        Them(
            "What I did not do the last time. Ask. Twelve days, and no doctor was let aboard. I send over bread every morning. He thanks me and stays at a distance. Go and look where I did not look.",
        ),
    ],
    accept: "I will find out what is going on aboard that ship.",
    stages: &[
        stage(
            "The Patience has been lying off the south pier under the yellow flag for twelve days. Look at the basket in which food is sent across, and talk to Captain Haas on the quay.",
            &[
                look(
                    "Examine the food basket",
                    Clue::Sack,
                    At(Saltmere, (39, -36)),
                    "It has just come back on its line. Chicken bones, gnawed clean. Three empty jugs. A playing card, the knave of cups, with a bite taken out of it. People with the grey fever cannot keep down water.",
                ),
                Talk(
                    Haas,
                    &[
                        You("How are your sick, Captain?"),
                        Them("Terrible. Eleven men, grey as ash. They neither eat nor drink."),
                        You("Then who empties the jugs?"),
                        Them(
                            "The. They wash in it. Against the fever. Do not come any closer, friend. I may have it too. And it would be a shame if it got about in the city that you had been so close.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The sick of the Patience have a good appetite. Ask Nerys at the market what the ship is carrying, and search the southernmost warehouse on the quay, which Captain Haas has rented.",
            &[
                Talk(
                    Nerys,
                    &[
                        You("What does the Patience have in her hold?"),
                        Them(
                            "Wheat. The last before winter, and it lies there under a flag where nobody may touch it. Bread has doubled since. In four weeks, people will pay with their wedding rings. Some merchants would call that bad luck.",
                        ),
                        You("And you?"),
                        Them("I call it very good arithmetic."),
                    ],
                ),
                find(
                    "Search the rented warehouse",
                    Clue::Papers,
                    Room(Saltmere, Warehouse, 3, (-4, 3)),
                    "It has been swept and is empty, with room for nine hundred sacks. Somebody has chalked prices on the wall, one for each week, each one higher. In an empty sack there is a folded paper.",
                    GrainContract,
                ),
            ],
        ),
        stage(
            "There is no fever. The flag is meant to drive up the price of wheat. Search the basket once more. Somebody aboard may be willing to talk.",
            &[find(
                "Search the basket again",
                Clue::Papers,
                At(Saltmere, (39, -34)),
                "This time the food has not been touched. Somebody has pushed a note under the cloth, in large letters, written in a hurry.",
                BasketNote,
            )],
        ),
        stage(
            "Now there is a real case aboard: Gillis, the old cook. As long as the flag flies, no doctor may go to him, and if it falls, the fraud is discovered. Confront Captain Haas.",
            &[Decide(
                Haas,
                &[
                    You("Forty days, fifteen silver the sack. And now your cook is dying."),
                    Them(
                        "He has a cold. He. No. I heard him last night. He was talking to his mother. I have sailed with Gillis for twenty years. I did not want. It was only supposed to be a flag.",
                    ),
                    You("It is still hanging there."),
                    Them("If I take it down, they will hang me in its place."),
                ],
                &[
                    reply(
                        "Joveta goes aboard tonight. You sell at the old price, and nobody hears of this.",
                        "At the old. Yes. Yes! Fetch her. I will row her over myself. Molenaar will want my head. He can stand in line.",
                        To::Stage(4),
                    ),
                    reply(
                        "The harbourmaster gets your contract. She can decide about the flag.",
                        "She will have to ask the council, and the council will have to sit. Do you know how long they sit? Tell Gillis. No, I suppose that nobody can tell him anything.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Haas will take the midwife across in secret. Tell Joveta to pack her bag.",
            &[Talk(
                Joveta,
                &[
                    You(
                        "There is one man with the fever aboard, and ten who were paid to have it. Haas will row you over.",
                    ),
                    Them("One I can do. Is the door locked?"),
                    You("There is no lock."),
                    Them(
                        "Then I will be back in the morning. Or I will not. But nobody will shut a bolt tonight. Eat something, you look awful.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Bring what you know about Haas and Molenaar to Marisol at the gate.",
            &[Talk(
                Marisol,
                &[
                    You(
                        "There was no fever on the Patience. There was a contract. And now there is one sick man.",
                    ),
                    Them(
                        "Wheat. While people are boiling straw. I shall have both of them in irons within the hour, and the sacks go to the bakers. But the flag is under the law of the city. Only the full council can lift it.",
                    ),
                    You("And the cook?"),
                    Them(
                        "I will call them together. I will drag them out of their beds. I cannot do more than that.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The wheat was sold at four silver the sack. Haas left port with a thin old cook at the rail, who threw the yellow flag into the stove. Molenaar is looking for another captain.",
            120,
            270,
        ),
        ending(
            "Haas and Molenaar sit in irons, and there is bread again. The council lifted the flag on the third day. Gillis the cook had died on the second.",
            180,
            220,
        ),
    ],
    ..SIMPLE
};

pub const NOTHING_TO_DECLARE: Quest = Quest {
    title: "Nothing to Declare",
    genre: Genre::Intrigue,
    giver: Crispin,
    hails: true,
    level: 3,
    offer: &[
        Them(
            "Halt. Open the bag. Bread, steel, nothing stamped, nothing hidden. You are the first honest person today, and I need one.",
        ),
        You("You are the customs officer?"),
        Them(
            "Until Friday. They have found a purse in my desk, sixty silver, and my ledgers in the gutter. In eleven years I have not taken so much as an apple. That is why nobody will speak for me.",
        ),
        You("Nobody at all?"),
        Them("I fined the priest."),
    ],
    accept: "I will find out who put that purse there.",
    scene: &[(Clue::Papers, At(Saltmere, (-5, -40)))],
    stages: &[
        stage(
            "Sixty silver were found in the desk of Crispin Vane, an honest customs officer whom everybody hates. Look at his ledgers by the gate. Ask the merchant Dorn in the northern warehouse, the widow Trijn on the quay and Fenna, who lights the lamps.",
            &[
                look(
                    "Read the scattered ledgers",
                    Clue::Papers,
                    At(Saltmere, (-5, -40)),
                    "Eleven years, and every column adds up. Once he fined himself, for a late entry. The last line says: 'Dorn, 14 barrels of vinegar. Held back. They do not smell like vinegar. Will be opened on Friday.'",
                ),
                Talk(
                    Dorn,
                    &[
                        You("You do business with Crispin Vane?"),
                        Them(
                            "I pay him. Every week, like everybody else. It pains me to say so. Such a strict man, and such an open hand.",
                        ),
                        You("Sixty silver?"),
                        Them(
                            "Sixty? That. Yes, very possibly. I do not keep a list of my shame. Do you have a list of yours?",
                        ),
                    ],
                ),
                Talk(
                    Trijn,
                    &[
                        You("You must be glad that Vane is going."),
                        Them(
                            "He took my boat. For three coppers of duty, the week after we buried my Douwe. I spit whenever I see him.",
                        ),
                        You("Then he takes bribes as well?"),
                        Them(
                            "Him? I offered him my ring. I went down on my knees. He helped me up, gave me the ring back and wrote down three coppers. I wish he could be bought. I would still be fishing.",
                        ),
                    ],
                ),
                Talk(
                    Fenna,
                    &[
                        You("Was anybody in the customs shed at night?"),
                        Them(
                            "Tuesday. Somebody in Vane's coat went in, with a key. But Vane walks like a ruler. That one was smaller, and cried.",
                        ),
                        You("And Dorn?"),
                        Them(
                            "His cart goes out on Thursdays, up the coast to the sunward stone. Vinegar for the old kings, I suppose.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Dorn lies, but he seemed surprised by the sixty silver. Somebody in Vane's coat had a key. Examine the customs shed, the warehouse north-east of the market, and see what Dorn's men are doing at the Sunward Stone.",
            &[
                look(
                    "Examine Vane's desk",
                    Clue::Box,
                    Room(Saltmere, Warehouse, 0, (4, 2)),
                    "The lock is not scratched. The purse is still there, as evidence. It is a flour bag, sewn very neatly, and it smells of soap. The coins are small ones, worn and sorted by size. Nobody bribes like this. This is how people save.",
                ),
                Fight(
                    "Defeat Dorn's men at the stone",
                    At(EastStone, (3, -2)),
                    &[Bandit, Bandit, BanditArcher],
                ),
                find(
                    "Search their camp",
                    Clue::Papers,
                    At(EastStone, (-3, 2)),
                    "Barrels of untaxed brandy under a sail. In the coat of the oldest man is an order. It is about Friday, about stones in pockets, and it explains almost everything.",
                    DornsOrder,
                ),
            ],
        ),
        stage(
            "Dorn wanted Vane dead if he was still in office on Friday. Somebody knew of it and had him disgraced in time, with saved money in a bag that smells of soap. His wife Liese washes for half the city, Dorn included. Her house is in the south-west, a few streets inside the gate.",
            &[Talk(
                Liese,
                &[
                    You("Sixty silver, in small coins. How long did that take?"),
                    Them(
                        "Eleven years. It was for a little house somewhere. I do Dorn's linen. There was a letter in a shirt. 'Stones in his pockets.' I can read. Nobody ever thinks of that.",
                    ),
                    You("Why did you not warn him?"),
                    Them(
                        "I did! He said that the law protects him, and went on sharpening his pen. So I thought: a thief is allowed to leave. Hate me, all of you, but he would be alive. Are you going to tell him?",
                    ),
                ],
            )],
        ),
        stage(
            "Liese put her own savings into her husband's desk to save his life. Crispin is waiting at the gate. He will do whatever the law demands with the truth.",
            &[Decide(
                Crispin,
                &[
                    You("I know how the purse got there."),
                    Them("Good. I have left a line free for the name. Spell it slowly, please."),
                ],
                &[
                    reply(
                        "Liese. Dorn wanted you dead, and she wanted you dismissed. Read this.",
                        "False evidence against an officer. That is. That is two years' banishment. I know the paragraph by heart. Give me a moment. I have to write it down. I have to write all of it down.",
                        To::Stage(4),
                    ),
                    reply(
                        "I have found nothing. Take the dismissal, and leave the city.",
                        "Nothing. Then it will say 'unresolved'. Eleven years, and then 'unresolved'. My wife has a cousin in Aldermark. She has been talking about him a great deal this week.",
                        To::Stage(5),
                    ),
                    reply(
                        "It was Dorn. Here is his order. He wanted you gone, one way or the other.",
                        "Strange. First ruin me, and then drown me? That is not orderly. But it is his hand. You would not lie to me. Nobody has ever bothered to.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Crispin Vane has written down the whole truth, including his wife's name. He is bringing it to Marisol. Hear what she says.",
            &[Talk(
                Marisol,
                &[
                    You("Has he been here?"),
                    Them(
                        "He put two charges on my table. One against Dorn, for plotting murder, and one against his own wife. I offered to lose the second one. He asked me to lose it in writing.",
                    ),
                    You("And Liese?"),
                    Them(
                        "Two years outside the walls. He carried her trunk to the gate himself and checked it for dutiable goods. Then he could not find the stamp. He stood there for an hour and could not find it.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Crispin is giving up his post. Tell Liese that he knows nothing.",
            &[Talk(
                Liese,
                &[
                    You("He is resigning. He does not know."),
                    Them(
                        "He came home and sharpened his pens, all of them, and put them in a box. He asked me whether I thought he was a thief. What do you answer to that?",
                    ),
                    You("What did you answer?"),
                    Them(
                        "That I have packed. Take this. It was left over from the sixty. The council has kept the rest, as evidence. That is almost funny.",
                    ),
                ],
            )],
            To::End(1),
        ),
        stage_to(
            "Crispin believes that Dorn planted the purse as well. Give Marisol the same story.",
            &[Talk(
                Marisol,
                &[
                    You(
                        "Dorn. The brandy, the purse and the plan for the pier. You have his order.",
                    ),
                    Them(
                        "The order, yes. He will hang for that. He admits the brandy and the murder, and swears by all the gods that the purse was not his. Curious. Why would he balk at that, of all things?",
                    ),
                    You("Pride."),
                    Them(
                        "In a flour bag that smells of soap. I am a harbourmaster. I know what is flotsam and what was thrown in. Go, before I write something down.",
                    ),
                ],
            )],
            To::End(2),
        ),
    ],
    endings: &[
        ending(
            "Dorn was sentenced for all of it. Crispin Vane is still at his gate, still honest. Every evening he walks a mile beyond the walls, with supper for two in a basket. He declares it on the way out.",
            170,
            380,
        ),
        ending(
            "In a side street of Aldermark, a man counts other people's eggs and never gets it wrong. In Saltmere, a great deal of vinegar is being drunk.",
            240,
            290,
        ),
        ending(
            "Crispin Vane was given a medal and his sixty silver, as compensation. He bought his wife a little house with it. She cried for so long that he began to wonder.",
            200,
            330,
        ),
    ],
    ..SIMPLE
};

pub const SEVEN_STROKES: Quest = Quest {
    title: "Seven Strokes",
    genre: Genre::Rescue,
    giver: Ivo,
    level: 4,
    offer: &[
        Them(
            "You have been about. Do you speak anything besides the usual? I have a woman here from the hold of the Heron. A stowaway. She talks all day, and nobody in this harbour knows a word of it.",
        ),
        You("What does she want?"),
        Them(
            "That is just it. She scratches strokes into my wall. Yesterday evening she wiped one out and screamed until morning. I have had murderers in here who slept better. Me too. Find out what she is counting.",
        ),
    ],
    accept: "I will find somebody who understands her.",
    stages: &[
        stage(
            "A stowaway in the western barracks of Saltmere speaks a language that nobody knows, and she is counting something. Talk to her, look at the wall, and ask Corneel, mate of the Heron, in the northern tavern.",
            &[
                Talk(
                    Stowaway,
                    &[
                        Them("Seth. Seth! Seth hava undir sten. Hava kem."),
                        You("I do not understand you."),
                        Them(
                            "(She holds up seven fingers, then six. She lays your palm flat on the floor and slowly lifts it. To the knee. To the hip. To the throat.) Hava. Hava.",
                        ),
                    ],
                ),
                look(
                    "Look at the scratched wall",
                    Clue::Glint,
                    Room(Saltmere, Barracks, 1, (7, 5)),
                    "Seven strokes, one of them rubbed out with a wet thumb. Above them is an arch with teeth, below them three steps and a wavy line at the third. All around stand signs made of hooks. It is not a tally. It is a picture.",
                ),
                Talk(
                    Corneel,
                    &[
                        You("You found the woman on the Heron?"),
                        Them(
                            "In the hold, behind the rope. Alone. Nobody else with her, nobody came with her. She is mad, the poor thing. She probably counts her dead children or some such.",
                        ),
                        You("I did not ask whether there were others."),
                        Them("Well, now you know it anyway."),
                    ],
                ),
            ],
        ),
        stage(
            "Corneel was very quick to say that the woman was alone. Ask Pepijn, the cook of the Heron, on the quay. And Captain Joran in the market tavern knows the songs of every coast.",
            &[
                Talk(
                    Pepijn,
                    &[
                        You("How many did you cook for on the last voyage?"),
                        Them(
                            "Nine men. That is the crew. And eight bowls more, every other day, without meat. The mate fetched them himself. For the dogs, he said.",
                        ),
                        You("Does the Heron have dogs?"),
                        Them(
                            "I asked that, too. Since then I peel turnips with my back to the wall.",
                        ),
                    ],
                ),
                Talk(
                    Joran,
                    &[
                        You("Seth hava undir sten. Does that mean anything to you?"),
                        Them(
                            "Say that again. My grandmother counted stitches like that. Ain, tvo, thrir. Seth is seven. It is the old coast tongue. They say that it died out three hundred years ago, or sailed away.",
                        ),
                        You("Who can still read it?"),
                        Them(
                            "Nobody here. But the sunward stone up the coast is covered with it. And there is an elf in the Lantern Tower at Aldermark who collects dead languages. Take her the signs from the stone. She likes to compare.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The stowaway speaks the old coast tongue. Seven more people were on the ship. Make a rubbing of the signs on the Sunward Stone, north of Saltmere.",
            &[find(
                "Make a rubbing of the stone",
                Clue::Glint,
                At(EastStone, (1, 0)),
                "The same hooks and strokes as on the cell wall. You rub coal over sailcloth until they stand out. One line you find in both places, word for word: an arch, a step, a wave.",
                StoneRubbing,
            )],
        ),
        stage(
            "Archmage Ilvane in the Lantern Tower at Aldermark can read the old coast tongue. Show her the rubbing, and describe the picture on the wall.",
            &[Hand(
                Ilvane,
                &[
                    You(
                        "The stone says this. And a woman in Saltmere scratches the same line into a wall.",
                    ),
                    Them(
                        "She writes it? Alive? I thought that I was the last one to know it, and I only know it from graves. This is a warning to fishermen. 'The stone mouth by the sunrise drinks to the third step.' A cave with a tide.",
                    ),
                    You("And hava?"),
                    Them(
                        "Water. Or: it is coming. They only had one word for both. What does she count, friend? And why are you still standing here?",
                    ),
                ],
                StoneRubbing,
            )],
        ),
        stage(
            "Seven people are being kept in a cave that fills with water: the Tidewater Grotto, north-east of Saltmere. There were seven. Hurry.",
            &[
                Fight(
                    "Defeat the guards in the grotto",
                    Cave(TidewaterGrotto, 2),
                    &[Bandit, Bandit, BanditArcher],
                ),
                find(
                    "Search the guards' things",
                    Clue::Papers,
                    Cave(TidewaterGrotto, 4),
                    "Dice, dry boots, a bag of bread that was meant for others. And a bill, wrapped in oilcloth, so that at least the paper would stay dry.",
                    SaltBill,
                ),
                Talk(
                    Maelis,
                    &[
                        Them("Seth?"),
                        You("Hava. I know. Come. All of you."),
                        Them(
                            "(She counts them past you. Six. Then she shows you the mark of last night's tide on the rock, and below it, with her palm, how tall one old man was. The woman in the cell had worked it out.)",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Six of the seven are alive. Corneel had sold them to the salt pans. In Saltmere, whoever arrives without papers belongs to the harbour until the passage is worked off. Ivo has the key to the cell.",
            &[Decide(
                Ivo,
                &[
                    You(
                        "Seven people in a flooded cave. That is what she was counting. Six are standing outside your door.",
                    ),
                    Them(
                        "And I brought her soup and told her to be quiet. Gods. What now? If I write them down, Corneel hangs. But the harbour will want its passage money from them. Three years of work each. That is the law.",
                    ),
                    You("And if you do not write them down?"),
                    Them("Then there is no crime, and no Corneel. Then I had a bad lock."),
                ],
                &[
                    reply(
                        "Write them down. All eight names, the dead one too. He must not do it again.",
                        "Names. I shall need help with the spelling. Sit down with her, and go slowly. I want them to be right.",
                        To::Stage(6),
                    ),
                    reply(
                        "You had a bad lock. I know a farm that needs hands and asks no questions.",
                        "It is a terrible lock. I have been saying so for years. Take the blanket along as well. It is cold, and nobody has counted it.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage_to(
            "The names are in the book. Bring the bill to Marisol at the gate, so that Corneel does not leave port.",
            &[Talk(
                Marisol,
                &[
                    You("Corneel sold eight people. Here is his bill. He subtracted one."),
                    Them(
                        "Subtracted. I let that ship in myself. I wrote: 'Heron, wind fair, nothing of note.' He will not see the next tide.",
                    ),
                    You("And the three years?"),
                    Them(
                        "I cannot change the law. I can choose the work. They will mend sails, in my house, with a stove. And I want to learn the word for 'nothing of note'. I suppose that they have a better one.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The cell is empty, and seven people are walking west in the dark. Ask Hanno at Saltmeadow Farm to take them in.",
            &[Talk(
                Hanno,
                &[
                    You(
                        "You need hands for the harvest. I have fourteen. They do not speak a word that you know.",
                    ),
                    Them(
                        "Neither does my brother-in-law. Can they dig? Good. The barn is dry. Who is after them?",
                    ),
                    You("A mate by the name of Corneel."),
                    Them(
                        "He buys turnips from me. He will find them bitter this year. Go on, tell them to come in. What is the word for soup?",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Corneel hanged, and the salt pans lost their supplier. Seven people mend sails for a passage that they never asked for. On the cell wall in Saltmere stand seven strokes. Nobody is allowed to whitewash them.",
            250,
            380,
        ),
        ending(
            "The Heron sailed on the next tide, with Corneel and an empty hold. At Saltmeadow Farm they sing in the fields now, in a language that was dead. It is mostly about water.",
            180,
            420,
        ),
    ],
    ..SIMPLE
};
