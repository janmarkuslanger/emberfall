//! The mages of Aldermark, and the flame in their hall.

use super::prelude::*;

pub const A_CANDLE_THAT_STAYS_LIT: Quest = Quest {
    title: "A Candle That Stays Lit",
    genre: Genre::Exploration,
    giver: Theodrun,
    level: 2,
    offer: &[
        Them("Well? Learning, or rain?"),
        You("I want to join the guild."),
        Them(
            "Then take a candle, carry it to the Hangman's Oak, light it there, and come back to tell me how it burnt.",
        ),
        You("That is all?"),
        Them("That is what everybody says. Jutta has the candles. Do not let her sweep near you."),
    ],
    accept: "One candle. I think that I can manage.",
    stages: &[
        stage(
            "The Mages' Guild of Aldermark may take you in. Get a candle from Jutta, the apprentice, in the guild hall.",
            &[Receive(
                Jutta,
                &[
                    You("Theodrun says that you have a candle for me."),
                    Them("Oh. You are number twelve this year. Here. Hold it upright."),
                    You("What happened to the other eleven?"),
                    Them(
                        "They told her how it burnt. I am not allowed to say any more. I am not even allowed to look at you like this.",
                    ),
                ],
                GuildCandle,
            )],
        ),
        stage(
            "Light the candle at the Hangman's Oak, west of Aldermark.",
            &[
                look(
                    "Light the candle",
                    Clue::Ashes,
                    At(HangmansOak, (-2, -3)),
                    "It catches, flickers and goes out. There is no wind. You light it again, and it goes out again. After the sixth time, you sit in the dark with a cold candle and the feeling that the oak is looking the other way, out of politeness.",
                ),
                Fight(
                    "Drive off what came for the light",
                    At(HangmansOak, (3, -4)),
                    &[Wolf, Wolf],
                ),
            ],
        ),
        stage(
            "The candle went out every single time. Theodrun wants to know how it burnt.",
            &[Decide(
                Theodrun,
                &[
                    Them("There you are, and with most of your fingers. Now. How did it burn?"),
                    You("The candle?"),
                    Them("The candle. Was it a bright flame? Did it last all night?"),
                ],
                &[
                    reply(
                        "It did not burn at all. It went out every time.",
                        "Of course it did. There is no wick in it. Eleven people have sat in that chair this year and told me how beautifully it burnt. I can teach anybody to make a fire. I cannot teach them to tell me when it has gone out.",
                        To::End(0),
                    ),
                    reply(
                        "Beautifully. All night long.",
                        "All night. How nice. Take it to Bertolf, would you? He collects candles that burn without a wick. He has eleven of them.",
                        To::Stage(3),
                    ),
                ],
            )],
        ),
        stage_to(
            "There is no wick in the candle, and Theodrun knows it. Speak to Bertolf, the librarian, in the guild hall.",
            &[Talk(
                Bertolf,
                &[
                    Them("Number twelve. Put it over there, with the others."),
                    You("It went out. I did not want to say so."),
                    Them(
                        "There. Did that hurt? None of the other eleven ever came as far as my desk. They heard 'no wick' and went home, very upright.",
                    ),
                    Them(
                        "I shall tell her that you did. Sooner or later something in here goes out that matters, and then we need to hear it at once. Write your name there. In ink.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Your name stands in the book of the guild. The candle stands on Theodrun's desk, unlit. She says that it is the best one she has.",
            90,
            160,
        ),
        ending(
            "Your name stands in the book of the guild, a little lower than it might have been. Jutta has dusted the chair.",
            60,
            160,
        ),
    ],
    ..SIMPLE
};

pub const WORDS_THAT_BITE: Quest = Quest {
    title: "Words That Bite",
    genre: Genre::Mystery,
    giver: Theodrun,
    requires: &[QuestId::ACandleThatStaysLit],
    level: 4,
    offer: &[
        Them(
            "We lend books. It is a mistake, but a traditional one. Volume nine is four days late.",
        ),
        You("You want me to collect a fine?"),
        Them(
            "I want you to collect the book. It is not the delay that worries me. Since the day before yesterday, somebody has been reading it aloud.",
        ),
        You("How do you know?"),
        Them("The old battlefield has got up."),
    ],
    accept: "I will bring it back. Closed.",
    stages: &[
        stage(
            "Volume nine is missing from the library of the mages. Ask Bertolf, in the guild hall, who has borrowed it.",
            &[Talk(
                Bertolf,
                &[
                    You("Who has volume nine?"),
                    Them(
                        "The slip says 'J. Smith'. There is no J. Smith. There never is. I should have noticed, but the handwriting was so nice.",
                    ),
                    You("What is in the book?"),
                    Them(
                        "'On Waking'. I tell people that it is about breakfast. That puts most of them off. Look for it at the Old Battlefield, north-east of the city, and do not read along. Your lips move when you read, I have seen it.",
                    ),
                ],
            )],
        ),
        stage(
            "Somebody is reading volume nine aloud at the Old Battlefield, north-east of Aldermark. Get it back.",
            &[
                Fight(
                    "Lay those to rest who have got up",
                    At(OldBattlefield, (-4, -4)),
                    &[Wight, Wight],
                ),
                find(
                    "Find the book",
                    Clue::Papers,
                    At(OldBattlefield, (4, -3)),
                    "It lies open under a thorn bush, in the third row of the graves. Small footprints lead away from it, in a great hurry, and next to them lies the head of a broom.",
                    VolumeNine,
                ),
            ],
        ),
        stage(
            "There was the head of a broom beside the book. Speak to Jutta in the guild hall.",
            &[Decide(
                Jutta,
                &[
                    Them("You have it. Oh, thank goodness. I mean: what is that? A book?"),
                    You("Third row, by the thorn bush."),
                    Them(
                        "He was a pikeman. I was four. I only wanted to ask him if it is true that he sang. And then they all got up, all of them, and not one of them was him. Or one was, and he looked at me like the others did.",
                    ),
                    Them("She will throw me out. What are you going to tell her?"),
                ],
                &[
                    reply(
                        "That I found it in the grass. Nobody was there.",
                        "In the grass. Yes. I will sweep that field myself, every spring. I will do it by hand.",
                        To::Stage(3),
                    ),
                    reply(
                        "Nothing. You are going to tell her yourself.",
                        "Me? I... yes. All right. Will you stand next to me? You need not say anything. Only stand there, like somebody who has laid down two dead people for me.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "You have promised Jutta to say nothing. Return volume nine to Theodrun.",
            &[Hand(
                Theodrun,
                &[
                    Them("Volume nine. And the reader?"),
                    You("It lay in the grass. Nobody was there."),
                    Them(
                        "In the grass. I see. Then I shall not ask the grass why it smells of floor wax. You are a bad liar and a good friend. The guild can use one of the two.",
                    ),
                ],
                VolumeNine,
            )],
            To::End(0),
        ),
        stage_to(
            "Jutta wants to confess. Stand next to her, and return volume nine to Theodrun.",
            &[Hand(
                Theodrun,
                &[
                    Them("Both of you. That is never good. Jutta, stop twisting your apron."),
                    You("She has something to say. I am only standing here."),
                    Them(
                        "I know. I have known since the slip. Nobody called Smith draws such a beautiful J. I wanted to see who would tell me first, she or you.",
                    ),
                    Them(
                        "You will learn the book by heart, girl. Then you will know why we do not read it. And he did sing. Dreadfully. One could hear him from the wall.",
                    ),
                ],
                VolumeNine,
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Volume nine is chained to its shelf. Every spring, somebody sweeps the Old Battlefield by hand.",
            120,
            230,
        ),
        ending(
            "Jutta is learning volume nine by heart. She hums while she does it, off key. It runs in the family.",
            120,
            250,
        ),
    ],
    ..SIMPLE
};

pub const THE_PUPIL_WHO_WAS_TOO_GOOD: Quest = Quest {
    title: "The Pupil Who Was Too Good",
    genre: Genre::Rescue,
    giver: Theodrun,
    requires: &[QuestId::WordsThatBite],
    level: 7,
    offer: &[
        Them(
            "I have a pupil who can do everything. That is a much bigger problem than one who can do nothing.",
        ),
        You("What has he done?"),
        Them(
            "Wido? He asked me how long one can hold a thing still. I said: until one gets tired. He looked at me as if I had said something interesting. That was nine days ago.",
        ),
        Them("He left his supper on the table. It is still warm. I do not like that at all."),
    ],
    accept: "I will look for him.",
    stages: &[
        stage(
            "Wido, a gifted pupil, has been missing for nine days. Look at his corner of the guild hall in Aldermark.",
            &[look(
                "Look at Wido's desk",
                Clue::Papers,
                Room(Aldermark, GuildHall, 0, (-6, 3)),
                "Steam stands above the soup, and does not move. A fly hangs next to it, in the middle of a turn. On the paper it says: 'A drop is easy. A room is not hard. Try something big. North. The cave that weeps.'",
            )],
        ),
        stage(
            "Wido wanted to hold something big still, and went to the Weeping Cave, north of Aldermark. Follow him.",
            &[
                Fight(
                    "Clear the way",
                    Cave(WeepingCave, 2),
                    &[Spider, Spider, Wight],
                ),
                look(
                    "Look at the drops",
                    Clue::Glint,
                    Cave(WeepingCave, 3),
                    "The cave has stopped weeping. Thousands of drops hang in the air like beads on a curtain. Above them runs a crack through the ceiling, from wall to wall, and out of the crack comes dust that does not fall.",
                ),
            ],
        ),
        stage(
            "Wido is standing deep in the Weeping Cave, and the ceiling above him ought to have come down long ago.",
            &[Decide(
                Wido,
                &[
                    Them("Do not touch the drops. Hello. Is it still Tuesday?"),
                    You("It has been nine days."),
                    Them(
                        "Oh. I held the water, and then I noticed that I was also holding the mountain. If I let go, it comes down. I have thought about it a good deal. I have had the time.",
                    ),
                    Them("My nose itches. You cannot imagine."),
                ],
                &[
                    reply(
                        "Let go. I will catch you, and then we run.",
                        "You will catch me. That is not magic at all. That is just... nice. On three? I have always wanted to say: on three.",
                        To::Stage(3),
                    ),
                    reply(
                        "Hold on a little longer. I will prop it up.",
                        "With wood? Like a miner? I never thought of wood. Nine days, and I never once thought of wood.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "Half of the cave has come down behind you, and it has opened a grave. Fight your way out of the Weeping Cave.",
            &[Fight(
                "Fight your way out",
                Cave(WeepingCave, 1),
                &[Wight, Wight, Wight],
            )],
            To::Stage(5),
        ),
        stage(
            "The ceiling of the Weeping Cave needs a prop. An old pit frame lies further in, in the last chamber.",
            &[look(
                "Fetch the pit frame",
                Clue::Box,
                Cave(WeepingCave, 5),
                "Four beams and a crossbar, left behind by people who never trusted a mountain. You wedge them under the crack. Wido lowers his arms, very slowly. All at once it rains, for as long as it takes nine days to fall down.",
            )],
        ),
        stage(
            "Wido is asleep in the guild hall, and has been for a day and a half. Report to Theodrun.",
            &[Talk(
                Theodrun,
                &[
                    Them(
                        "He snores. I had no idea. In two years he never slept where others could hear him.",
                    ),
                    You("He held up a mountain."),
                    Them(
                        "Yes. And he did not think of calling anybody. That is what I have failed to teach him. He starts again tomorrow, with the first lesson: how to ask for help. You will give it.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "Wido's soup went cold that evening. He ate it anyway. He said that it was the best thing that had ever happened to a soup.",
        220,
        420,
    )],
    ..SIMPLE
};

pub const THE_SEVENTH_CHAIR: Quest = Quest {
    title: "The Seventh Chair",
    genre: Genre::Mystery,
    giver: Theodrun,
    requires: &[QuestId::ThePupilWhoWasTooGood],
    level: 11,
    offer: &[
        Them("How many of us are on the council?"),
        You("Six."),
        Them(
            "And how many chairs are there? Exactly. I have sat in that room for thirty years, and last week I wanted to put my coat down, and thought: whose is that?",
        ),
        You("And whose is it?"),
        Them(
            "I do not know. Nobody does. Somebody has cut it out of the books, and, I think, out of me. I want it back. Even if I am going to be ashamed of it.",
        ),
    ],
    accept: "I will find out who sat there.",
    stages: &[
        stage(
            "There are seven chairs for the six councillors of the Mages' Guild. Look at the seventh in the hall in Aldermark, and ask Bertolf about the books.",
            &[
                look(
                    "Look at the seventh chair",
                    Clue::Glint,
                    Room(Aldermark, GuildHall, 0, (5, 8)),
                    "A name has been planed off the back. Somebody did it properly, with the grain. But he forgot the underside of the seat. There, in a child's letters, it says: 'for grandfather, so that he sits softly'. And a bee.",
                ),
                Talk(
                    Bertolf,
                    &[
                        You("Is there a page missing from the minutes?"),
                        Them(
                            "One. Cut out with a scalpel. I have known it for nineteen years. I made a note of it, and then I could never find the note.",
                        ),
                        Them(
                            "The council used to send what it did not want to burn to the Hollow Tower, in the far north-east. I cannot burn paper either. I understand them, in that respect.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "The council put away what it did not want to burn in the Hollow Tower, far to the north-east. Look for the missing page.",
            &[
                Fight(
                    "Silence the guards of the tower",
                    At(HollowTower, (-4, -4)),
                    &[Wight, Wight, Wight],
                ),
                find(
                    "Search the dead archive",
                    Clue::Papers,
                    At(HollowTower, (4, -4)),
                    "Between receipts for lamp oil lies a single page, folded very small, as if somebody had hoped that it would disappear on its own.",
                    MinutesOfTheSeven,
                ),
            ],
        ),
        stage(
            "The seventh was called Hadewin. He voted against keeping the flame. A beekeeper of that name lives in Pinehollow, in the west.",
            &[Talk(
                Hadewin,
                &[
                    You("There is a chair in Aldermark with a bee on it."),
                    Them(
                        "Is it still there? My granddaughter carved that. She is fifty now. She is rather cross if one mentions it.",
                    ),
                    You("They took your name."),
                    Them(
                        "They took it from themselves. I have it here, it is a perfectly good name, I use it for the bees. But they forgot why I left. And what it is that burns in their hall. That is worse.",
                    ),
                    Them(
                        "Ask Theodrun to blow out the candles one evening. All of them. And then listen.",
                    ),
                ],
            )],
        ),
        stage(
            "Hadewin is alive. He says that the flame of the guild is not a lamp. Decide what you tell Theodrun.",
            &[Decide(
                Theodrun,
                &[
                    You("His name is Hadewin. He voted against you."),
                    Them(
                        "Against me. I was there? Yes. I was. I was the youngest. I raised my hand because all the others had raised theirs. Oh, I remember the hand.",
                    ),
                    Them("What does one do with such a chair?"),
                ],
                &[
                    reply(
                        "Put his name back, and write to him.",
                        "I will carve it myself. I am bad at it. That is only right, one should be able to see that it was hard.",
                        To::End(0),
                    ),
                    reply(
                        "Leave it empty, so that everybody asks.",
                        "And everybody who asks gets told. By me. For as long as I sit here. Yes. That is worse. Let us do that.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "There is a crooked name on the seventh chair, and a jar of honey in front of it. Nobody has written back yet, but the jar was not there yesterday.",
            320,
            620,
        ),
        ending(
            "The seventh chair stays empty. Every new apprentice asks about it. Theodrun tells them, and each time it takes her a little longer.",
            320,
            620,
        ),
    ],
    ..SIMPLE
};

pub const WHAT_THE_FLAME_WANTS: Quest = Quest {
    title: "What the Flame Wants",
    genre: Genre::Intrigue,
    giver: Theodrun,
    requires: &[QuestId::TheSeventhChair],
    level: 15,
    offer: &[
        Them("I have blown out the candles."),
        You("And?"),
        Them(
            "It cries. Very quietly. Six hundred years, and we have warmed our hands on it. I have had chestnuts roasted in it.",
        ),
        Them(
            "It is growing weaker. If it goes out in here, it dies, and the hall comes down with it, because whoever built this used it as a keystone. I do not know what is right. Hadewin might.",
        ),
    ],
    accept: "I will ask him.",
    stages: &[
        stage(
            "The flame of the Mages' Guild is a captive spirit, and it is dying. Ask Hadewin in Pinehollow, in the west, how one talks to it.",
            &[Talk(
                Hadewin,
                &[
                    You("She blew out the candles."),
                    Them(
                        "Good. Then I need not be angry any more. I was getting tired of it. It is a lot of work, at my age.",
                    ),
                    Them(
                        "It only understands fire from home. They fetched it from the Ember Pit, in the south-east. Bring a coal from there, hold it out, and it will speak. And then be careful what you promise. Nobody has ever kept a promise to it.",
                    ),
                ],
            )],
        ),
        stage(
            "The flame only speaks to those who bring it fire from home. Fetch a coal from the Ember Pit, south-east of Aldermark.",
            &[
                Fight(
                    "Hold off its kin",
                    At(EmberPit, (-3, -4)),
                    &[EmberFiend, EmberFiend, EmberFiend],
                ),
                find(
                    "Take a coal",
                    Clue::Ashes,
                    At(EmberPit, (4, -3)),
                    "You reach into the glow, and it does not burn you. Every coal in the pit turns a little, towards the north-west. Towards Aldermark. They have been lying like that for six hundred years.",
                    HomeCoal,
                ),
            ],
        ),
        stage(
            "You have fire from its home. Hold out the coal to the flame in the guild hall in Aldermark.",
            &[choose(
                "Speak to the flame",
                Clue::Ashes,
                Room(Aldermark, GuildHall, 0, (-5, 9)),
                "It leans over to the coal like somebody who smells bread. Then it says, very hoarsely, in a language that you have never learned: 'Is it evening yet? They said, until the evening.' The beams of the hall creak. Everybody holds their breath.",
                &[
                    reply(
                        "\"Yes. It is evening. You may go home.\"",
                        "It laughs. It is a sound like a whole hearth falling in. Then it is in the coal, and the coal is light, and the hall is dark for the first time in six hundred years. The keystone groans. And out of the cellar comes what never dared to come up while there was a light.",
                        To::Stage(3),
                    ),
                    reply(
                        "\"Not yet. Could you stay a little longer, if we ask you?\"",
                        "It is quiet for a long time. 'Nobody has asked,' it says. 'They always said: stay. Nobody ever said: could you.' It grows a little. 'I want a window,' it says. 'And the one who smelled of honey.'",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "The flame has gone home, and the hall is dark. Hold it against what comes up out of the cellar while the others prop the keystone.",
            &[
                Fight(
                    "Hold the hall",
                    Room(Aldermark, GuildHall, 0, (0, 5)),
                    &[Wight, Wight, Wight, Wight],
                ),
                Talk(
                    Theodrun,
                    &[
                        Them(
                            "It is so dark in here. Wido is holding up the roof. He asked three people to help him. I could have kissed him.",
                        ),
                        You("What will you do without a flame?"),
                        Them(
                            "Buy candles, like everybody else. With wicks. And you keep the matches. That makes you our Keeper of the Flame, and for the first time there is nothing to be ashamed of in that.",
                        ),
                    ],
                ),
            ],
            To::End(0),
        ),
        stage_to(
            "The flame stays, because somebody has asked it. It wants a window, and it wants Hadewin. Tell Theodrun.",
            &[Talk(
                Theodrun,
                &[
                    You("It would like a window."),
                    Them("A window. We have bound it with eleven seals, and it wants a window."),
                    You("And Hadewin. It says that he smelled of honey."),
                    Them(
                        "Then I shall fetch him myself. I will break the seals tonight. All eleven. If it wants to go tomorrow, it goes. You will stand by the door and see to it that nobody is clever. That is the whole task of a Keeper of the Flame. It always should have been.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "On clear nights, one can see a light in the south-east, over the Ember Pit, that was not there before. In the guild hall, somebody has written above the door: 'Ask first.'",
            480,
            1200,
        ),
        ending(
            "There is a window in the south wall now. The flame stands in it in the evenings, and next to it an old man with a jar of honey. Nobody knows what they talk about. They laugh a good deal.",
            480,
            1200,
        ),
    ],
    ..SIMPLE
};
