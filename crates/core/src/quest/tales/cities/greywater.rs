//! Ten quests that begin in Greywater or close to it.

use crate::quest::tales::prelude::*;

pub const THE_KNOT_THAT_HELD: Quest = Quest {
    title: "The Knot That Held",
    genre: Genre::Hunt,
    giver: Massen,
    level: 4,
    offer: &[
        Them(
            "Eleven traps I set in Leech Hollow. Nine came back in pieces. The Drowned, by the smell. They never used to come up this far.",
        ),
        You("And the other two?"),
        Them("Better than I had left them. That is the part I do not like."),
    ],
    accept: "I will clear your hollow.",
    stages: &[
        stage(
            "The Drowned tear up Massen's eel traps in Leech Hollow, east of the Eeler's Hut. Drive them out and look at the traps.",
            &[
                Fight(
                    "Clear the Drowned from the traps",
                    At(LeechHollow, (1, -1)),
                    &[Drowned, Drowned, Drowned, Drowned],
                ),
                find(
                    "Examine the traps",
                    Clue::Sack,
                    At(LeechHollow, (-2, -5)),
                    "Willow and reed, torn open and put back together. The knots are small and neat, and they run left over right. The cord is still dripping. Whoever tied them did it today, and under water.",
                    MendedTrap,
                ),
            ],
        ),
        stage(
            "Somebody in the hollow was mending the traps. Show one of them to Massen at the Eeler's Hut.",
            &[Hand(
                Massen,
                &[
                    You("The Drowned are dead. Again. But one of them was mending your traps."),
                    Them(
                        "Show me. Left over right. I tie right over left. My father thrashed me for it, and I never learned.",
                    ),
                    You("Where is your father?"),
                    Them(
                        "In the hollow. Eleven winters now. So the others tore them up, and he went round after them and put it right. Every night.",
                    ),
                    You("Massen. I killed all of them."),
                    Them(
                        "I know. I asked you to. Here is your money. Take it before I think about it.",
                    ),
                ],
                MendedTrap,
            )],
        ),
    ],
    endings: &[ending(
        "Massen still leaves one broken trap in the hollow every week. So far, it has always stayed broken.",
        80,
        140,
    )],
    ..SIMPLE
};

pub const A_ROPE_THAT_BREAKS: Quest = Quest {
    title: "A Rope That Breaks",
    genre: Genre::Gathering,
    giver: Lowen,
    level: 4,
    offer: &[
        Them(
            "You have a blade, and you do not look as if you worked for anybody. I need spider silk. A sackful, from the Leaning Stones, north of the city.",
        ),
        You("For rope?"),
        Them(
            "I make all the rope in Greywater. For boats, for buckets and for the gallows. The silk is for one of the three.",
        ),
    ],
    accept: "You will have your silk.",
    stages: &[
        stage(
            "Lowen the rope maker needs silk from the spiders that nest at the Leaning Stones, north of Greywater.",
            &[
                Fight(
                    "Clear the nest",
                    At(LeaningStones, (1, -1)),
                    &[Spider, Spider, Spider, Spider, Spider],
                ),
                find(
                    "Cut the silk",
                    Clue::Sack,
                    At(LeaningStones, (-2, 4)),
                    "Grey strands as thick as a thumb hang between the stones. They carry your whole weight. But where the dew has settled on them, they come apart like wet bread.",
                    WetSilk,
                ),
            ],
        ),
        stage(
            "The silk is as strong as iron until it gets wet. Bring it to Lowen in Greywater.",
            &[Hand(
                Lowen,
                &[
                    You("It holds anything. Until it gets wet."),
                    Them(
                        "You noticed. It is an old law on this coast: if the rope lets a man go, then so must the town. And it rains here nine days out of ten.",
                    ),
                    You("And on the tenth day?"),
                    Them("On the tenth day I spit on it."),
                    You("Why do you do it?"),
                    Them(
                        "My mother made good rope. Forty-one of them in one week, when I was small. Nobody came down from those. She never made another, and I have been making it up since.",
                    ),
                ],
                WetSilk,
            )],
        ),
    ],
    endings: &[ending(
        "Greywater has the worst gallows on the coast. Nobody has ever complained, least of all those who have stood on them.",
        85,
        150,
    )],
    ..SIMPLE
};

pub const FORTY_LEECHES: Quest = Quest {
    title: "Forty Leeches, Living",
    genre: Genre::Delivery,
    giver: Hedra,
    level: 4,
    offer: &[
        Them(
            "Forty leeches in one jar, all in good health. They go to Ysolde at the Fen Hut. That is a long walk to the north-east, and they have to be alive when they arrive.",
        ),
        You("What does a healer want with forty?"),
        Them("They bite what is alive. You would be surprised how often somebody needs to know."),
    ],
    accept: "I will carry them.",
    stages: &[
        stage(
            "Hedra has forty leeches for the healer Ysolde. Take the jar from her.",
            &[Receive(
                Hedra,
                &[
                    You("I am ready. Where are they?"),
                    Them(
                        "Here. Do not shake them. Do not stand them in the sun. And do not give them names. I did that once, and now I have one that I cannot sell.",
                    ),
                ],
                JarOfLeeches,
            )],
        ),
        stage(
            "Bring the jar to Ysolde at the Fen Hut, in the Black Fen far to the north-east of Greywater.",
            &[Hand(
                Ysolde,
                &[
                    You("Forty leeches from Greywater. I have counted thirty-eight."),
                    Them(
                        "Then roll up your sleeve. There. And there. They find the road dull, and you are warm.",
                    ),
                    You("Oh."),
                    Them(
                        "People walk home in this fen who were buried a week ago. So every patient gets a leech first. If it bites, I fetch the bandages. If it lets go, I fetch the axe.",
                    ),
                    You("And how often is it the axe?"),
                    Them("Often enough to order forty."),
                ],
                JarOfLeeches,
            )],
        ),
    ],
    endings: &[ending(
        "Hedra's book has a new line in it: 'Forty to the fen. Two of them by arm.'",
        95,
        160,
    )],
    ..SIMPLE
};

pub const FALSE_LIGHTS: Quest = Quest {
    title: "False Lights",
    genre: Genre::Hunt,
    giver: Merryn,
    hails: true,
    level: 5,
    offer: &[
        Them(
            "You there! You came by the shore road. Did you see a light last night? High up and slow, like the lamp of a ship?",
        ),
        You("No. Who are these people?"),
        Them(
            "The crew of the Patience. Nineteen hands, and so far the tide has given back two of them and a cook. They steered for a light. There has been no light on this coast for thirty years.",
        ),
        You("Then somebody hung one up."),
        Them(
            "Somebody does it every autumn. I am Merryn. I keep the gate, and lately I keep a list.",
        ),
    ],
    accept: "I will find your light.",
    scene: &[
        (Clue::Body, At(Greywater, (4, -36))),
        (Clue::Body, At(Greywater, (5, -34))),
        (Clue::Sack, At(Greywater, (3, -34))),
    ],
    stages: &[
        stage(
            "The Patience ran onto the rocks because of a false light. Look at the dead by the gate of Greywater and talk to Gryff, the ship's cook.",
            &[
                look(
                    "Look at the dead",
                    Clue::Body,
                    At(Greywater, (4, -36)),
                    "Salt in the hair, and a wound above the ear. The sea does not hit people with a club. All the rings are gone, and with one of them the finger. These two reached the beach alive.",
                ),
                Talk(
                    Gryff,
                    &[
                        You("You were on the Patience?"),
                        Them(
                            "Ship's cook. I was emptying a bucket over the stern. That is the whole of my heroism.",
                        ),
                        You("What did you see?"),
                        Them(
                            "A lamp on the land side, going up and down as they do in a swell. The captain was so glad of it. But it was not a swell. It was a limp.",
                        ),
                        You("A limp?"),
                        Them(
                            "Up, down, down. Up, down, down. I have served under three lame captains. I know a limp when I see one.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The light limped: somebody led a lame animal along the heights. Search the Leaning Stones north of the city and ask at Saltreed Farm, where they keep a horse.",
            &[
                look(
                    "Search the Leaning Stones",
                    Clue::Tracks,
                    At(LeaningStones, (-2, -4)),
                    "Hoof prints, back and forth, always the same thirty paces. The left hind leg drags. Between them lie drops of tallow and a ring of soot in the grass, where a large lantern was put down.",
                ),
                Talk(
                    Talek,
                    &[
                        You("You have a lame horse."),
                        Them("Bess. Left hind leg. She is nineteen."),
                        You("Where does she go at night?"),
                        Them(
                            "Out. Men come for her, and in the morning there is money in the trough. I never asked. I took good care never to ask.",
                        ),
                        You("Those are burns on her neck. From a lantern."),
                        Them(
                            "I have eyes. I also have a roof, since this spring. Harl is the name. He camps by the rocks in the south-west. He laughs a lot.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "A man named Harl hangs a lantern on Talek's lame horse. He and his men are at the Wreckers' Camp, south-west of Greywater.",
            &[
                Fight(
                    "Defeat Harl and his wreckers",
                    At(WreckersCamp, (0, -4)),
                    &[Bandit, Bandit, BanditArcher],
                ),
                find(
                    "Search Harl's tent",
                    Clue::Papers,
                    At(WreckersCamp, (4, 2)),
                    "Nineteen pairs of boots, sorted by size. On top of them lies a small book of accounts, kept with more care than most shops keep theirs.",
                    WreckersTally,
                ),
            ],
        ),
        stage(
            "Harl is dead, and his tally speaks of a farmer who took two coins a night and knew what for. Merryn is waiting at the gate of Greywater.",
            &[Decide(
                Merryn,
                &[
                    You("Harl is dead. This is what he kept count of."),
                    Them("Thirty-six hands in one autumn. In such a pretty hand. And who is M.Y.?"),
                    You("I do not know."),
                    Them(
                        "I hope that I do not know either. But there is a farmer in here, and there are four farms along that shore. Whose horse was it?",
                    ),
                ],
                &[
                    reply(
                        "Talek's, at Saltreed. He took their money, and he knew.",
                        "He sold me oats last week, and asked after the crew. I shall fetch him myself. Somebody will have to feed the horse.",
                        To::End(0),
                    ),
                    reply(
                        "It does not say. And the horse will not go out at night again.",
                        "No. It does not say. Then there will be one empty line on my list, and you and I will both know how it reads. I shall buy my oats elsewhere.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Talek got seven years on the dredging boats. Merryn feeds the horse. On foggy nights it stands at the gate and wants to go out.",
            150,
            230,
        ),
        ending(
            "Every month, a purse without a name reaches the widows of the Patience. It smells of oats.",
            130,
            230,
        ),
    ],
    ..SIMPLE
};

pub const THE_BOOK_OF_OTHER_NAMES: Quest = Quest {
    title: "The Book of Other Names",
    genre: Genre::Intrigue,
    giver: Ysella,
    level: 5,
    offer: &[
        Them(
            "Whoever comes to Greywater to be somebody else gets a new name from me. I write the old one into a book, so that one of us knows whom we are burying.",
        ),
        You("And the book is gone."),
        Them(
            "Since the new moon. Six hundred people sleep soundly in this town because they think that it lies under my altar. I have told nobody. I have not slept either.",
        ),
    ],
    accept: "I will bring it back, and I will not read it.",
    stages: &[
        stage(
            "The book with the old names of six hundred people was stolen from the temple of Greywater. Look at the altar. Kerensa at the inn and Isott the goldsmith have looked pale lately.",
            &[
                look(
                    "Examine the altar",
                    Clue::Tracks,
                    Room(Greywater, Temple, 0, (2, 9)),
                    "The slab behind the altar was lifted with a crowbar and put back with care. There is tar on the edge, as on a boatman's hands. The offering box next to it is full. The thief did not touch it.",
                ),
                Talk(
                    Kerensa,
                    &[
                        You("You have had a letter."),
                        Them(
                            "So I am not the only one. 'I know what you were called. Ten silver a month, behind the third barrel.' If you must know, I was married in Saltmere, and then I was a widow. It was the soup.",
                        ),
                        You("Did you see who fetched the silver?"),
                        Them(
                            "Nobody did. It is still there. Who writes such a letter and then does not come for the money?",
                        ),
                    ],
                ),
                Talk(
                    Isott,
                    &[
                        You("Somebody wants silver from you as well."),
                        Them(
                            "Twelve a month. I ran away from a guild, with the tools. It is not the sum that frightens me. I know the hand. That S looks like a fish hook.",
                        ),
                        You("Whose is it?"),
                        Them(
                            "Cador's, the boatman. He has signed for my crates for ten years. He brings the new ones in from the ships at night. He is good to them. He gives them his own blanket.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The letters are in the hand of Cador, a boatman. Search his house, just north of the southern canal.",
            &[find(
                "Search Cador's house",
                Clue::Papers,
                Room(Greywater, House, 9, (0, 3)),
                "One bed, one cup, one blanket too few. On the floor lie a dozen letters that he began and never sent, and between them a sheet on which he wrote to nobody.",
                CadorDrafts,
            )],
        ),
        stage(
            "Cador was looking for his own name in the book. He went to read it again 'in the cave'. That must be the Smugglers' Hole, in the west.",
            &[
                Fight(
                    "Get past Cador and his crew",
                    Cave(SmugglersHole, 4),
                    &[Bandit, Bandit, BanditArcher],
                ),
                find(
                    "Recover the book",
                    Clue::Box,
                    Cave(SmugglersHole, 5),
                    "It lies open on a crate beside a burnt-out candle. 'Boy, about two years old. Washed ashore in a fish box. Nobody has asked for him. I have called him Cador.' The line is almost worn away by a thumb.",
                    BookOfOtherNames,
                ),
            ],
        ),
        stage(
            "You have the book. Mother Ysella is waiting in the temple of Greywater.",
            &[Decide(
                Ysella,
                &[
                    You("Cador had it. He was looking for himself."),
                    Them(
                        "And there was nothing to find. I should have made something up. A fisherman and his wife, lost in a storm. One lies to children about less.",
                    ),
                    You("With this book, one could sell the whole town."),
                    Them(
                        "Yes. I have kept it for forty years, and I have thought about that on every single night. What would you do with it?",
                    ),
                ],
                &[
                    reply(
                        "Put it back, and find a heavier stone.",
                        "Then I shall go on knowing. That is most of what a priestess does. Thank you for not asking what is on the first page. It is me.",
                        To::End(0),
                    ),
                    reply(
                        "Burn it. Here and now, in front of the altar.",
                        "Then nobody will know whom we bury. Perhaps that is what they came here for. Hold the candle for me, will you? My hands are no use today.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "The book lies under a heavier stone. On Cador's page there is a new entry: a fisherman and his wife, lost in a storm. They had a blue boat.",
            140,
            240,
        ),
        ending(
            "It burned for an hour. For days afterwards, people stood about in the streets of Greywater as if they had put something down and could not think where.",
            120,
            240,
        ),
    ],
    ..SIMPLE
};

pub const THE_BELL_BELOW: Quest = Quest {
    title: "The Bell Below",
    genre: Genre::Exploration,
    giver: Jago,
    level: 6,
    offer: &[
        Them(
            "No need to shout. I have been deaf for twenty years, I read lips. I hear one thing, and only one. A bell. At low tide, from the west, where there is nothing but water and the old abbey.",
        ),
        You("Does anybody else hear it?"),
        Them("No. They have ears. It spoils them for it."),
        You("And what do you want from me?"),
        Them(
            "He rings as if he was waiting for something. I should like to know what. I am old, and I do not like to leave while somebody is still talking.",
        ),
    ],
    accept: "I will go and see who is ringing.",
    stages: &[
        stage(
            "Deaf old Jago hears a bell from the Sunken Abbey, far to the west of Greywater. Find out who rings it.",
            &[
                Fight(
                    "Get past the drowned brothers",
                    At(SunkenAbbey, (0, -2)),
                    &[Drowned, Drowned, Drowned],
                ),
                look(
                    "Look into the flooded tower",
                    Clue::Glint,
                    At(SunkenAbbey, (4, -2)),
                    "Where the tower stood, the water goes straight down. A bell hangs there in the green dark. You hear nothing at all, but when you lay your hand on the stone, it trembles. Around the rim is written: I CALL. MY SISTER ANSWERS.",
                ),
                find(
                    "Search the cloister",
                    Clue::Papers,
                    At(SunkenAbbey, (-4, -1)),
                    "A chest lined with lead, and in it a book. The brothers left their silver behind in the water, but they wanted to keep this dry. Then they forgot it all the same.",
                    AbbeyHours,
                ),
            ],
        ),
        stage(
            "Brother Edern has been waiting for three hundred years to hear that all the boats are home. The sister of his bell hangs in the Drowned Chapel, in the Black Fen far to the north-east.",
            &[look(
                "Ring the sister bell",
                Clue::Glint,
                At(DrownedChapel, (3, -3)),
                "The rope crumbles in your hand, so you take a stone. One stroke, deep and ugly, and the crows rise. Then there is only rain for a while. And then, from very far away, two strokes. It sounds like somebody putting something down.",
            )],
        ),
        stage(
            "Something answered the bell. Tell Jago in Greywater.",
            &[Talk(
                Jago,
                &[
                    Them(
                        "It has stopped. Two strokes, and then nothing. I sat on my bed like a fool and wept.",
                    ),
                    You(
                        "It was a monk. He was as deaf as you are. He rang the boats home through the fog, and nobody told him when to stop.",
                    ),
                    Them("And you told him that all of them were in."),
                    You("Yes."),
                    Them("Were they?"),
                    You("After three hundred years? One way or another."),
                    Them(
                        "Hm. It is very quiet now. I suppose that I shall have to get used to being deaf.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "On foggy evenings, old Jago goes down to the quay and counts the boats. When the last one is in, he knocks twice on the wood.",
        135,
        240,
    )],
    ..SIMPLE
};

pub const THE_LATE_TOBIN_CRAKE: Quest = Quest {
    title: "The Late Tobin Crake",
    genre: Genre::Bounty,
    giver: Hedrek,
    // Hedrek has not slept since the book was stolen.
    requires: &[QuestId::TheBookOfOtherNames],
    level: 6,
    offer: &[
        Them("Tobin Crake. Smuggler. Burned down the customs house of Saltmere with eleven years of tax rolls in it, and a watchman. A hundred and sixty in gold, dead. Nobody has seen him for twenty years."),
        You("Then he is probably dead."),
        Them("Probably does not pay. I need something that I can put in a drawer. Ask old Cubert in the tavern across the eastern canal. They sailed together."),
    ],
    accept: "I will find what is left of him.",
    stages: &[
        stage(
            "Hedrek, the clerk of warrants, wants proof that the smuggler Tobin Crake is dead. Look at the warrant in the barracks and ask Cubert in the eastern tavern of Greywater.",
            &[
                look(
                    "Look at the warrant",
                    Clue::Papers,
                    Room(Greywater, Barracks, 0, (-4, 5)),
                    "The warrant is new. Under it hangs last year's, and under that the one before. Twenty of them, all in the same tidy hand. The face looks less like anybody with every year. Only the nose keeps growing.",
                ),
                Talk(
                    Cubert,
                    &[
                        You("I am looking for Tobin Crake."),
                        Them("Dead. Sadly. I buried him myself, at the Bog Graves. Coat, cutlass, everything. I spoke a few words."),
                        You("And Tobin?"),
                        Them("What about him?"),
                        You("You said coat and cutlass. Was he in the coat?"),
                        Them("He sent his apologies. He had to work."),
                    ],
                ),
            ],
        ),
        stage(
            "Cubert buried Tobin Crake's belongings at the Bog Graves, north-west of Greywater, but not Tobin Crake. Dig them up.",
            &[find(
                "Open the grave",
                Clue::Box,
                At(BogGraves, (0, 3)),
                "A sea chest, two feet down. A coat that is mostly moths, a good cutlass in oiled cloth, and a letter to Cubert. You have seen this tidy hand before. Twenty times, one above the other.",
                CrakeLetter,
            )],
        ),
        stage(
            "The man who writes the warrants for Tobin Crake is Tobin Crake. Talk to Hedrek in the barracks.",
            &[Decide(
                Hedrek,
                &[
                    You("You write a beautiful hand, Tobin."),
                    Them("Twenty years. One gets careless with the g."),
                    You("Why would you send me after yourself?"),
                    Them("Because that book was stolen, and I lay awake for a month. I am sixty-three. I should like to be dead on paper while I can still enjoy it."),
                    You("And the watchman?"),
                    Them("Aldo Brand. Forty-four, two daughters. I thought that the house was empty. I could have left him off the warrant. Nobody else remembered him."),
                ],
                &[
                    reply(
                        "Here is the coat. Tobin Crake lies in the Bog Graves. Write it down.",
                        "Cause of death? Drowned. Nobody ever checks drowned. Sign here. And keep the cutlass, he has no more use for it.",
                        To::End(0),
                    ),
                    reply(
                        "Two daughters. Go to Senara and tell her, before I do.",
                        "Yes. I think that I have been writing that letter for twenty years, and kept sending it to the wrong people. Would you hand me my hat?",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Tobin Crake was struck off the list. Hedrek went to the burial of the coat and found the speeches a little short.",
            150,
            250,
        )
        .with(WeaponId::SteelSword),
        ending(
            "Senara read all twenty warrants, and then asked who would write them if he hanged. Hedrek serves his sentence at the same desk. Half his pay goes to two sisters in Saltmere.",
            160,
            260,
        ),
    ],
    ..SIMPLE
};

pub const YESTERDAYS_RING: Quest = Quest {
    title: "Yesterday's Ring",
    genre: Genre::Rescue,
    giver: Tegen,
    level: 6,
    offer: &[
        Them(
            "They are going to hang my brother because of a woman who has been dead for a thousand years.",
        ),
        You("Say that again."),
        Them(
            "Colan cuts peat. At the Bog Graves he cut out a hand, brown as a boot, and there was a ring on it. So he reported it, as one should. And the ring was made in this town, nine days ago.",
        ),
        You("For whom?"),
        Them("Loveday. Gerren's daughter. Nobody has seen her for eight."),
    ],
    accept: "Nobody will hang for a woman from the bog.",
    stages: &[
        stage(
            "Colan the peat cutter found a fresh ring on an ancient body, and now he is to hang for the murder of Loveday. Talk to him in the barracks, to Isott who made the ring, and to Gerren, the father.",
            &[
                Talk(
                    Colan,
                    &[
                        You("Tell me about the woman."),
                        Them("She was asleep. That is what I thought. You can see her eyelashes."),
                        You("And Loveday?"),
                        Them(
                            "She used to sit with me at the cutting. She asked about them, the old ones. How long they keep. Whether anybody ever comes back for them.",
                        ),
                        You("Did you tell the guards that?"),
                        Them("Yes. I can see now that it did not help."),
                    ],
                ),
                Talk(
                    Isott,
                    &[
                        You("You made the ring."),
                        Them(
                            "White gold and a river pearl. Gerren ordered it, for her betrothal to Ruan, the ship owner. She came in alone to have it fitted. She wanted it wider.",
                        ),
                        You("Wider than her finger?"),
                        Them("I told her that it would slip off. She said: 'Yes.'"),
                    ],
                ),
                Talk(
                    Gerren,
                    &[
                        You("I am sorry about your daughter."),
                        Them(
                            "Then let them hang him, and be sorry afterwards. Three people saw her with that mud digger.",
                        ),
                        You("Was she glad about the wedding?"),
                        Them(
                            "She was quiet about it. Ruan pays my debts, and she gets a house with dry floors. I married for less. She was happy. She was happy, and he took her from me.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Loveday wanted a ring that slips off. Look at the woman in the peat at the Bog Graves, north-west of Greywater.",
            &[
                look(
                    "Look at the woman in the peat",
                    Clue::Body,
                    At(BogGraves, (-1, -2)),
                    "She lies in the cut as if in bed, brown as leather, with a braided rope around her neck. Her finger is thin as a twig. Somebody wound blue thread around it so that the ring would hold, and tied it with a bow.",
                ),
                find(
                    "Search the cutting",
                    Clue::Bones,
                    At(BogGraves, (3, -4)),
                    "At her feet lies a flat stone with writing on it. Around it are rings. Dozens of them, bronze, iron, bone, one of plaited straw. None of them fell there by accident.",
                    PromiseStone,
                ),
            ],
        ),
        stage(
            "Loveday gave her ring to the bog so as not to marry. She is probably alive. The blue thread could be from Lowen the rope maker, and Ruan, the bridegroom, has said nothing so far. His warehouse is south-east of the market.",
            &[
                Talk(
                    Lowen,
                    &[
                        You("Blue thread. Is it yours?"),
                        Them(
                            "Mine, yes. Loveday bought a yard of it, and then she stood about. She asked which of my customers never come to Greywater.",
                        ),
                        You("What did you tell her?"),
                        Them(
                            "The candle makers in Candlewick, far out east. I send them wick twice a year, and they send me wax. They would not know a harbour if they fell into one.",
                        ),
                    ],
                ),
                Talk(
                    Ruan,
                    &[
                        You("They say that your bride is dead."),
                        Them(
                            "She is not. I saw her the morning after, on the road to the east, with a bundle. She saw me too. I lifted my hat.",
                        ),
                        You("And you let a man sit in a cell for it?"),
                        Them(
                            "If I say it aloud, Gerren sends riders after her. I am sixty-one. I wanted somebody to talk to in the evenings, not a prisoner. I thought that the court would laugh.",
                        ),
                        You("Nobody is laughing."),
                        Them(
                            "No. I talked to him about it too loudly, I fear. Hurry. His men left this morning.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Loveday went to Candlewick, a hamlet far to the east, and Gerren's men are on their way there. Get there and find her.",
            &[
                Fight(
                    "Stop Gerren's hired men",
                    At(Candlewick, (4, -4)),
                    &[Bandit, Bandit],
                ),
                Receive(
                    Loveday,
                    &[
                        You("Loveday. Colan is going to hang for you."),
                        Them(
                            "Colan? I gave her the ring so that they would find it and understand. There is a stone. It says so. Why does nobody read the stone?",
                        ),
                        You("Come back and show yourself."),
                        Them(
                            "If my father sees me, I shall be married by evening. He will cry, and I shall say yes. I know both of us. But the harbour mistress knows my hand. Here. Take this to her.",
                        ),
                    ],
                    LovedayLetter,
                ),
            ],
        ),
        stage(
            "Loveday lives, and her letter can save Colan. Bring it to Senara in the Great Hall of Greywater.",
            &[Hand(
                Senara,
                &[
                    You("Loveday is alive. This is from her."),
                    Them(
                        "That is her hand. She wrote to Aldermark for me, twice, and was politer than I had been. Colan goes home tonight.",
                    ),
                    You("And her father?"),
                    Them(
                        "He sits in front of this hall every day. I shall tell him that she lives, because that is the law. The rest was told to you and not to me. So you can choose what he hears.",
                    ),
                ],
                LovedayLetter,
            )],
        ),
        stage(
            "Colan is free. Gerren, near the market, knows that his daughter is alive, and he will ask you where.",
            &[Decide(
                Gerren,
                &[
                    Them("She is alive. Senara told me. Where?"),
                    You("Your men found her first. They were not gentle."),
                    Them(
                        "I told them to be quick. I did not tell them. No. I did not ask, either. Where is she?",
                    ),
                ],
                &[
                    reply(
                        "In Candlewick. Go alone, and do not go there to fetch her.",
                        "Not to fetch her. Then what does one say? No, do not tell me. It is a long road. I shall think of something.",
                        To::End(0),
                    ),
                    reply(
                        "She has given the ring back. That is all that I will tell you.",
                        "So she lives, and I am not to know where. That is the harder of the two, and you know it. Yes. I can see that you know it.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Gerren came back alone after nine days and sold four boats to pay his debts. On the shelf by his door stands a very crooked candle. Colan has cut the old woman a new bed, deeper down.",
            200,
            330,
        ),
        ending(
            "Gerren puts a lamp in the window every evening. In Candlewick, a woman named Ann has learned to make candles that stand up straight. Colan gave the old woman her rings back, all of them.",
            200,
            330,
        ),
    ],
    ..SIMPLE
};

pub const THE_MAN_THE_TIDE_RETURNED: Quest = Quest {
    title: "The Man the Tide Returned",
    genre: Genre::Mystery,
    giver: Petrok,
    // The leeches have to be known first.
    requires: &[QuestId::FortyLeeches],
    level: 7,
    offer: &[
        Them(
            "My brother Branok drowned seven years ago. This spring he came home to Reedham, hung up his hat and asked what there was for supper.",
        ),
        You("That is good news."),
        Them(
            "He is kind to me. Branok was never kind to me in his life. Either the sea has sent back something that wears him, or I am going mad. You know about the leeches. Find out which it is.",
        ),
    ],
    accept: "I will find out who came home.",
    stages: &[
        stage(
            "Petrok's brother Branok came back to Reedham, in the north-east, seven years after he drowned. Talk to him and to his wife Demelza, and to Cubert in the eastern tavern of Greywater, who was on the same ship.",
            &[
                Talk(
                    Demelza,
                    &[
                        You("Your husband came back from the sea."),
                        Them("People do."),
                        You("After seven years?"),
                        Them("He was late. I told him so."),
                        You("Has he changed?"),
                        Them(
                            "He washes his cup. If that is the work of the dead, then they may send me another one.",
                        ),
                    ],
                ),
                Talk(
                    Branok,
                    &[
                        You("Your brother says that you do not know him."),
                        Them(
                            "The sea takes things out of a man. I know this house. I know that the third step creaks. The rest I make up as I go, like everybody.",
                        ),
                        You("How did you survive?"),
                        Them("I am not sure that all of me did."),
                    ],
                ),
                Talk(
                    Cubert,
                    &[
                        You("You were on the Merganser with Branok."),
                        Them(
                            "I saw him go under, off the western rocks. One hand up, as if he had a question.",
                        ),
                        You("So he is dead."),
                        Them(
                            "Dead as a plank. And at midsummer he bought me a beer. I have thought about it a good deal. It was a good beer.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "One says that Branok drowned, one bought beer from him, and his wife does not wonder at all. Get a leech from Hedra, by the western canal of Greywater, and set it on the man in Reedham.",
            &[
                Receive(
                    Hedra,
                    &[
                        You("I need one leech. A hungry one."),
                        Them(
                            "Then take Agnes. Yes, I know what I said about names. She will not touch anything dead. She is very particular.",
                        ),
                    ],
                    HungryLeech,
                ),
                Hand(
                    Branok,
                    &[
                        You("Give me your arm."),
                        Them("Is this Petrok's idea? Go on, then. Ow."),
                        You("She bites."),
                        Them("She certainly does. You look disappointed."),
                        You("A dead man would have been simpler."),
                        Them("Yes. I have often thought so myself."),
                    ],
                    HungryLeech,
                ),
            ],
        ),
        stage(
            "The man in Reedham is alive. Then where was he for seven years? Search his house, and ask Senara who was on board the Merganser.",
            &[
                look(
                    "Search the house in Reedham",
                    Clue::Box,
                    Room(Reedham, House, 1, (1, 3)),
                    "A belt with forty-one notches on the inside, cut by a hand that shook more each day. Beside them somebody has scratched a cave mouth with three rocks before it. Every smuggler knows that shape.",
                ),
                Talk(
                    Senara,
                    &[
                        You("Who was on board the Merganser?"),
                        Them(
                            "Eight men, all of them in my book. Seven have a cross and a family. The eighth is Wella, a deckhand, hired that same morning.",
                        ),
                        You("What became of him?"),
                        Them(
                            "Nobody ever asked. In seven years, not one person came to me and said that name. You are the first.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The belt shows the Smugglers' Hole in the west, and forty-one days. Search the cave for what happened to the Merganser's crew.",
            &[
                look(
                    "Examine the bones",
                    Clue::Bones,
                    Cave(SmugglersHole, 2),
                    "A man lies on a ledge above the tide line, covered with a coat. His leg was broken, and somebody put it in a splint. Somebody also laid a folded shirt under the skull, as one does for a person who is asleep.",
                ),
                find(
                    "Search the ledge",
                    Clue::Papers,
                    Cave(SmugglersHole, 3),
                    "Forty-one mussel shells in a row. Behind them, in a crack where no wave reaches, is a letter in a good, clear hand. It was hidden by somebody who could not bring himself to deliver it.",
                    BranokLetter,
                ),
            ],
        ),
        stage(
            "Branok died in the cave. The man in Reedham is Wella, who was with him to the end. Talk to both of them, to him and to Demelza.",
            &[
                Talk(
                    Branok,
                    &[
                        You("Wella."),
                        Them("Say that again. Nobody has said it for so long."),
                        You("Why did you come here?"),
                        Them(
                            "To bring her the silver. They caught me with it, and I did seven years in a salt galley, and every day I practised what I would say. Then she opened the door and said: 'You are late.'",
                        ),
                        You("And you did not tell her."),
                        Them("I was going to. After the soup."),
                    ],
                ),
                Talk(
                    Demelza,
                    &[
                        You("Demelza, that man is not Branok."),
                        Them(
                            "Lower your voice, he is mending the net. Do you think that I do not know my own husband's hands?",
                        ),
                        You("Since when?"),
                        Them(
                            "Since he said thank you for the soup. He is waiting for the right day to tell me. He is so careful about it. Leave him that, if you can.",
                        ),
                        You("And Petrok?"),
                        Them(
                            "Petrok is not missing a brother. If Branok is dead, then the boat is his. Ask him about the boat.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Demelza knows, and Wella does not know that she knows. Petrok is waiting in Greywater. If his brother is dead, the boat belongs to him.",
            &[Decide(
                Petrok,
                &[
                    Them("Well? Is he dead, or is he not?"),
                    You("You did not mention the boat."),
                    Them(
                        "No. I have four children, and I mend other people's nets. If Branok is dead, then that boat is mine by law. I am not proud of having counted it. Now say it. Who is the man?",
                    ),
                ],
                &[
                    reply(
                        "He is your brother. The leech bit him.",
                        "The leech. I ask for the truth, and you bring me a leech. He mended my roof in May, did I tell you? Branok would have sold me the ladder. Well. A brother, then.",
                        To::End(0),
                    ),
                    reply(
                        "Branok died in the Smugglers' Hole. This is his letter.",
                        "He was going to leave her. And this I have to read out before the whole town, to get a boat. Yes. I will. Do not look at me like that. Come and eat with us once, and then look at me.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Petrok was offered a third of every catch, without having asked. He says 'my brother' now, with only a very short pause before it.",
            190,
            360,
        ),
        ending(
            "Petrok got the boat. Wella packed his hat, and Demelza packed hers. They were last seen on the road to the north, arguing about who should carry the blue jug.",
            240,
            340,
        ),
    ],
    ..SIMPLE
};

pub const WHITE_STONE_BLACK_STONE: Quest = Quest {
    title: "White Stone, Black Stone",
    genre: Genre::Intrigue,
    giver: Senara,
    // Somebody took a tenth from the wreckers, and somebody knows all the old names.
    requires: &[QuestId::FalseLights, QuestId::TheBookOfOtherNames],
    level: 9,
    offer: &[
        Them(
            "In three days, Greywater votes. A white stone for a lighthouse, a black one for the dark. After the Patience, I thought that I would be counting nothing but white.",
        ),
        You("And now?"),
        Them(
            "Now people who wept at that gate look at their shoes when I greet them. Somebody is buying black stones. I want a name, and I want it before the vote.",
        ),
    ],
    accept: "I will find out who is paying.",
    stages: &[
        stage(
            "Somebody is buying votes against the lighthouse of Greywater. Ask Kerensa at the inn, Gryff near the gate and old Jago by the eastern canal what they have seen.",
            &[
                Receive(
                    Kerensa,
                    &[
                        You("Has anybody paid you for your stone?"),
                        Them(
                            "Five silver, under the door, in a twist of paper. Here, keep the paper. What annoys me is that I would have voted black for nothing.",
                        ),
                        You("Nineteen men went onto the rocks."),
                        Them(
                            "And I lit a candle for each of them. But with a light come ships, and with the ships come gentlemen with lists. Half my guests would be gone by morning. The other half would be hanging.",
                        ),
                    ],
                    HymnTwist,
                ),
                Talk(
                    Gryff,
                    &[
                        You("Somebody goes from door to door at night. Have you seen them?"),
                        Them(
                            "I do not sleep much. He is tall, he has a good coat, and he drags one foot. He coughs. He gave me money, too, and I may not even vote.",
                        ),
                        You("Money for the dark?"),
                        Them("He did not say. He said: 'You of all people.' And then he coughed."),
                    ],
                ),
                Talk(
                    Jago,
                    &[
                        You("Who goes from door to door at night?"),
                        Them(
                            "A small one, in a hood. Bent, and barefoot, with the shoes in her hand. So as not to make a noise, I suppose. That was wasted on me.",
                        ),
                        You("Gryff saw a tall man with a limp."),
                        Them(
                            "Then Gryff saw somebody else. She laid a finger on her lips when she noticed me. To me! I nearly laughed.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Two different people go from door to door. The tall one with the limp and the cough sounds like Ruan, the ship owner. His warehouse is south-east of the market.",
            &[Talk(
                Ruan,
                &[
                    You("You are buying votes."),
                    Them(
                        "White ones! Eight silver apiece. I have four ships out there, and sons of other people on them. I thought that it was a good cause, until I heard myself say the price.",
                    ),
                    You("And who buys the black ones?"),
                    Them(
                        "Somebody who pays less and gets more. That hurts, as a merchant. Look at this, I had it from a neighbour. Salt in every crack. This silver has been lying in the sea.",
                    ),
                    You("It was taken from a wreck."),
                    Them(
                        "From one of mine, perhaps. I did not think that I could be any sadder about those five silver.",
                    ),
                ],
            )],
        ),
        stage(
            "The black stones are paid for with silver from the wrecks, wrapped in the page of a hymn book. Harl's tally mentions a tenth for a certain 'M.Y.'. Search the temple of Greywater.",
            &[look(
                "Search behind the candles",
                Clue::Glint,
                Room(Greywater, Temple, 0, (-5, 1)),
                "A bowl of water with silver in it, and the water tastes of salt. Somebody has been trying to wash it. Beside it lie coins in little heaps of five, a hymn book with half its pages torn out, and a pair of wet shoes, very small.",
            )],
        ),
        stage(
            "Mother Ysella took a tenth from the wreckers, and she buys the dark with it. Talk to her in the temple.",
            &[Talk(
                Ysella,
                &[
                    You("M.Y. She weeps, and she takes it."),
                    Them(
                        "Harl wrote that? He was always exact. Yes. I thought that they would drown in any case, whether I took it or not, and that the roof leaked. One can live on a thought like that for years.",
                    ),
                    You("And now you pay people to keep the coast dark."),
                    Them(
                        "I was here when we had a light. Go to the Bog Graves. South of the tombs is a long mound without a stone. I buried something with them, so that it would not be my word alone.",
                    ),
                    You("And then?"),
                    Them(
                        "Then go to Senara and tell her whatever you like. I shall not run away. I am old, and it is wet out.",
                    ),
                ],
            )],
        ),
        stage(
            "Ysella says that the answer lies under a long mound at the Bog Graves, south of the tombs. Dig there.",
            &[find(
                "Dig at the long mound",
                Clue::Bones,
                At(BogGraves, (0, -6)),
                "You do not have to dig deep. They lie side by side, in the clothes that they were wearing, and every one of them has a rope. On the breast of the first lies a tube of lead with a parchment in it.",
                HangingOrder,
            )],
        ),
        stage(
            "Forty-one people were hanged because a light showed the ships of the castellan the way in. Thirty-five drowned this autumn because there was none. Senara is waiting in the Great Hall of Greywater.",
            &[Decide(
                Senara,
                &[
                    You("It is Ysella. She pays with the silver of the wreckers. And this is why."),
                    Them(
                        "I do not need to read it. My father is the ninth from the left. I was seven, and I had another name.",
                    ),
                    You("You knew what the last light did?"),
                    Them(
                        "Everybody here over forty knows, and nobody says it. She hid me under the altar for three days. She sang, so that they would not hear me cough. And now I have to go out there and say something. What?",
                    ),
                ],
                &[
                    reply(
                        "Say her name. A vote that was bought is no vote.",
                        "No. It is not. She taught me to read, did you know that? Well. Then I shall read it out clearly.",
                        To::End(0),
                    ),
                    reply(
                        "Say nothing. Let the stones fall as they fall.",
                        "Then it will stay dark. And I shall write down the next crew myself, every name, so that I know what it cost. You may leave by the side door.",
                        To::End(1),
                    ),
                    reply(
                        "Read out both lists. The forty-one, and the crews of this autumn.",
                        "Both. Aloud, and with her standing next to me. Then all of them will hate me, from both sides at once. I suppose that is how one knows that it was fair.",
                        To::End(2),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "White won. Ysella left the temple, barefoot, with her shoes in her hand. The lighthouse was built in a year, and since then Kerensa's inn has been half empty.",
            300,
            420,
        ),
        ending(
            "Black won by nine stones. In the last storm of the winter, the Good Hope went onto the rocks. Twelve hands. Senara wrote down every name, and the roof of the temple no longer leaks.",
            320,
            400,
        ),
        ending(
            "They argued until midnight, and white won by four. The light of Greywater has a shutter. Ysella sits beside it with a spyglass, and when she sees the flag of a castellan, she lets it fall.",
            280,
            450,
        ),
    ],
    ..SIMPLE
};
