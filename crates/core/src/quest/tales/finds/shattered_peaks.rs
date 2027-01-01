//! Finds in the Shattered Peaks.

use super::super::prelude::*;

pub const OTTO_WAS_FIRST: Quest = Quest {
    title: "Otto Was First",
    genre: Genre::Exploration,
    giver: Otto,
    find: found(
        "A man in the ice",
        Clue::Body,
        Lies(At(FrozenFalls, (4, -5))),
        "A man sits in the ice of the frozen fall, as clear as behind glass, in the coat of a scholar. One arm is stretched out. The ice has let go of his hand, after all this time, and there is a flat tin in it.",
        TinFromTheIce,
    ),
    level: 14,
    accept: "Somebody should be told.",
    stages: &[
        stage(
            "Forty years ago, two men climbed the highest peak of the north, and only one of them came back. Find Otto in Highspire, near the great hall, and look at the statue there.",
            &[
                Talk(
                    Otto,
                    &[
                        Them(
                            "Hjalmar's tin. Where... no. I know where. I have never been back to the falls.",
                        ),
                        You("'Otto was first.' That is what he wrote."),
                        Them("He had to write it down, of course. He was always so exact."),
                        You("The statue says otherwise."),
                        Them(
                            "The statue says what they told me to say. I was a porter. Did you know that? People have forgotten it. I have tried to forget it myself. Did you see the rope?",
                        ),
                    ],
                ),
                look(
                    "Look at the statue by the great hall",
                    Clue::Glint,
                    At(Highspire, (-4, 11)),
                    "HJALMAR, DOCTOR OF THIS UNIVERSITY. THE FIRST MAN ON THE ROOF OF THE WORLD.\n\nThe stone is white, and he points upwards. Lower down, where one only sees it when one is tying a bootlace, it says: 'With porter.'",
                ),
            ],
        ),
        stage(
            "Otto wants to know about the rope, and he does not say why. Go back to the man in the ice, at the Frozen Falls in the far north.",
            &[
                Fight(
                    "Drive off what the smell has attracted",
                    At(FrozenFalls, (-3, -5)),
                    &[Wolf, Wolf, Wolf, Bear],
                ),
                find(
                    "Examine the rope",
                    Clue::Glint,
                    At(FrozenFalls, (5, -2)),
                    "The rope around his waist has been cut. A single clean cut, far up, by a good knife in a steady hand.\n\nBut there is a second one. It is further down, right above his belt, ragged and half-way through. And under the ice, in his other hand, he is holding a little knife of his own.",
                    HjalmarsKnife,
                ),
            ],
        ),
        stage(
            "The rope was cut twice, once from above and once from below. Bring the little knife to Otto, in Highspire.",
            &[Hand(
                Otto,
                &[
                    Them(
                        "I cut it. You have seen it. He was hanging there, and I was sliding, and I cut it.",
                    ),
                    You("There was a second cut. From below. He had got half-way through."),
                    Them("With what?"),
                    You("With this."),
                    Them(
                        "That is for cheese. He used it for the cheese. He... forty years. For forty years I have been lying awake, and I have heard him call 'Otto, do not'. He called something. I thought that it was 'do not'.",
                    ),
                    You("What else could it have been?"),
                    Them("'Do it.' It could have been 'do it'."),
                ],
                HjalmarsKnife,
            )],
        ),
        stage(
            "Otto was the first on the peak, and he cut the rope, and Highspire has written down neither. Look for the minutes in the tower on the eastern side of the great hall. And ask Siv, Hjalmar's daughter, in Cloudrest, what she knows.",
            &[
                find(
                    "Search the shelves of the tower",
                    Clue::Papers,
                    Room(Highspire, Tower, 1, (-3, 4)),
                    "The minutes of the faculties, forty years of them. They have been kept very carefully, because nobody has ever thought that somebody would read them.",
                    FacultyMinutes,
                ),
                Talk(
                    Siv,
                    &[
                        Them(
                            "My father? I was two. I know his statue better than him. We used to go there on his birthday, and my mother cleaned his nose.",
                        ),
                        You("He was not the first. He wrote it down himself."),
                        Them(
                            "Was he not? The university has paid us for forty years. For the first man on the roof of the world. Not for the second. Mother bought this house with it.",
                        ),
                        You("Otto cut the rope. But your father was cutting it, too."),
                        Them(
                            "He was cutting... from below? So that the other one... Oh. That was never on the statue. I would have liked to know that, when I was ten.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Highspire decided by seven votes to six that a scholar had to be first. Otto got a chair, so that he kept quiet. He is waiting by the great hall of Highspire. Ask him what he wants.",
            &[Decide(
                Otto,
                &[
                    Them(
                        "Seven to six! I have always thought that they agreed on it. Six people were against it. Nobody has ever told me that.",
                    ),
                    You("What should it say on that statue?"),
                    Them(
                        "I am seventy-one. I have a chair, a pension and a warm room, for keeping my mouth shut. I have been keeping it shut for so long that I do not know whether it still opens.",
                    ),
                ],
                &[
                    reply(
                        "All of it. That you were first, and the rope, and both knives.",
                        "Both knives. Yes. If they are both on it, then it is right. Jorunda should be the one who does it. Her people will have to carry the stone, after all.",
                        To::Stage(5),
                    ),
                    reply(
                        "Leave it. It is a good statue, and he has paid for it.",
                        "He has. Yes. I only wanted somebody to know it. Now there are two of us. Could you go up there once more with me, in August? I do not manage the last bit any more.",
                        To::End(1),
                    ),
                ],
            )],
        ),
        stage_to(
            "Jorunda, the speaker of the porters, stands by the gate of Highspire. Tell her whose statue that ought to be.",
            &[Talk(
                Jorunda,
                &[
                    Them("'With porter.' I have walked past that every day for twenty years."),
                    You("He was the first."),
                    Them(
                        "A porter. On the roof of the world. Naturally! Who else gets up there first? The one who carries the bags! Do you know how many of us there are? Four hundred. Do you know what we can do with a statue in one night?",
                    ),
                    You("He does not want it taken down. He wants the other one next to him."),
                    Them("At the same height?"),
                    You("With a rope."),
                ],
            )],
            To::End(0),
        ),
    ],
    endings: &[
        ending(
            "There are two men by the great hall of Highspire now, with a rope between them, and both of them hold a knife. Scholars find it in poor taste. Siv comes every year and cleans two noses.",
            400,
            1200,
        ),
        ending(
            "Every August an old man walks up to the falls and stays until it gets dark. He has started to sleep through the night. The statue points upwards, and he always nods to it in passing.",
            460,
            1050,
        ),
    ],
    ..SIMPLE
};

pub const STITCHES: Quest = Quest {
    title: "Stitches",
    genre: Genre::Rescue,
    giver: Leontine,
    find: found(
        "A seam in the flank of a wolf",
        Clue::Glint,
        Carried(Wolf, HowlingDen),
        "The wolf has a scar on its flank. Somebody has sewn it up with silk, in tiny, perfect stitches.\n\nSomething hard sits under the skin. It is a little silver capsule, and there is a paper in it.",
        CapsuleNote,
    ),
    level: 17,
    accept: "Nobody sews up a wolf without a reason.",
    stages: &[
        stage(
            "Somebody is being held underground and sends out letters in wolves. She mentions Brother Odilo, who looks after the sick in the western temple of Highspire. Ask him, and look at what she has left behind there.",
            &[
                Talk(
                    Odilo,
                    &[
                        Them(
                            "That is Leontine's seam. Nobody else wastes so much thread on a wolf. Where did you get it? She died in February, in the avalanche.",
                        ),
                        You("She is alive. She can hear her own voice come back to her."),
                        Them(
                            "I have buried a glove. I said very beautiful things about that glove. If she is alive, she must never hear of it.",
                        ),
                    ],
                ),
                look(
                    "Look at Leontine's desk",
                    Clue::Papers,
                    Room(Highspire, Temple, 0, (4, 6)),
                    "A calendar, and it stops in February. 'T. was here again, because of the girl. I have told him no. There is a hole in her heart, and nobody can sew that.'\n\nAnd one day later: 'T. asks how much practice one would need.'",
                ),
            ],
        ),
        stage(
            "Where does one hear one's own voice? In the Echo Caverns, north-east of Highspire. Look for Leontine there.",
            &[
                Fight(
                    "Calm her patients",
                    Cave(EchoCaverns, 3),
                    &[Wolf, Wolf, Wolf, Wolf],
                ),
                find(
                    "Examine the table in the chamber",
                    Clue::Box,
                    Cave(EchoCaverns, 4),
                    "A table with straps, a great many candles and silk of the best kind. She is not here any more. Her record of the patients is lying under the table, where only somebody would look who has to scrub the floor.",
                    PatientRecord,
                ),
            ],
        ),
        stage(
            "Leontine has been taken to Cloudrest, south-west of Highspire, because of a girl who is nine years old. A girl of that age is playing by herself at the eastern edge of the village. Talk to her.",
            &[Talk(
                Annika,
                &[
                    Them(
                        "Are you a doctor, too? We have one. She lives in our house, at the back. Papa says that she is shy.",
                    ),
                    You("Is she?"),
                    Them(
                        "No. She says words that I am not allowed to say. I can only run as far as the fence, and then I go blue. Do you want to see it?",
                    ),
                    You("Better not. Where do you live?"),
                    Them(
                        "Up there, the house at the top in the middle. You have to knock. He always has to unlock it first, and that takes a while.",
                    ),
                ],
            )],
        ),
        stage(
            "Leontine is in the northern house of Cloudrest. Get her out of there.",
            &[Talk(
                Leontine,
                &[
                    Them(
                        "You have had one of my letters! Which wolf was it? The fourth? Oh, he was a dear.",
                    ),
                    You("I have come to get you out."),
                    Them(
                        "Yes. Thank heaven. At once. No. Wait. That girl out there has a hole in her heart, as big as a lentil. In the spring, she will be dead. In February I said that it cannot be done. Since then I have had eleven wolves. Now I can do it.",
                    ),
                    You("Then why does he lock you up?"),
                    Them(
                        "Because he has never asked. He only ever locked the door. If he had asked me, I would have shouted at him, and then I would have stayed. One ought to tell people that.",
                    ),
                ],
            )],
        ),
        stage(
            "The man who keeps Leontine prisoner is called Theobald, and he is the girl's father. He is standing in the same room with a key in his hand.",
            &[Decide(
                Theobald,
                &[
                    Them(
                        "I used to teach law. I know what it is called, what I have done. I know how many years one gets for it. I have worked it out. She would be nineteen.",
                    ),
                    You("You could have asked."),
                    Them(
                        "I did ask, and the answer was no. I have thought about it for a long time, and the only thing that I could think of was a key.",
                    ),
                ],
                &[
                    reply(
                        "Unlock the door. And then ask her again.",
                        "And if she goes? ... Yes. I see. That is how asking works. There. It is open. Doctor? Would you...",
                        To::Stage(5),
                    ),
                    reply(
                        "She is coming with me. Now.",
                        "Then take her past the front door, please, and not past the window. Annika is out there. She thinks that it is a visit.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage(
            "Leontine has shouted at Theobald for an hour, and she is staying. To make the girl sleep deeply enough she needs frost blooms, which grow in the snow all over the north. Pick six of them.",
            &[Gather(6)],
        ),
        stage_to(
            "You have the blooms. Bring them to Leontine, in the northern house of Cloudrest. And then wait.",
            &[Talk(
                Leontine,
                &[
                    Them(
                        "Good. Hold the lamp. Higher. If you faint, do it that way, and not on to me.",
                    ),
                    You("..."),
                    Them(
                        "Seven stitches. Eight. That is the thread from Highspire, it holds. Nine.",
                    ),
                    You("Is she...?"),
                    Them(
                        "Be quiet. Listen. Do you hear that? There is no echo. In every one of those wolves there was an echo. That is a heart that is tight.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Bring Leontine back to Highspire. Theobald has hired people who do not know how to ask, either.",
            &[Fight(
                "Get past Theobald's men",
                At(Cloudrest, (1, -11)),
                &[Bandit, Bandit, Bandit, BanditArcher],
            )],
        ),
        stage_to(
            "Leontine is free. She is waiting for you in the western temple of Highspire.",
            &[Talk(
                LeontineInTemple,
                &[
                    Them(
                        "There was a stone, for my glove. 'Her hands were a prayer.' Odilo cannot look me in the eye.",
                    ),
                    You("You are free now."),
                    Them(
                        "Yes. I have slept for two days. The door was open the whole time, I checked it. Do you know how many frost blooms one needs for a child of nine?",
                    ),
                    You("No."),
                    Them("Six. I only wanted to mention it. It is twenty days until spring."),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Annika runs as far as the fence and back again, and is out of breath, which is something quite different. Theobald has gone to the guard by himself. Leontine has written to the court. It is a very rude letter, and it asks for mercy.",
            480,
            1550,
        ),
        ending(
            "Twenty days later, Leontine packed her bag and went up to Cloudrest on her own two feet. She was back after a week. She has not told anybody whether she was in time. But she has asked Odilo to teach her how to make soup.",
            560,
            1350,
        ),
    ],
    company: &[fellow(
        Leontine,
        7,
        7,
        &[
            "Sky. There it is. I had begun to think that I had made it up.",
            "She wanted to show me how blue she can go. She was proud of it.",
            "Walk a little more slowly. I am not used to there being a direction.",
        ],
    )],
    ..SIMPLE
};

pub const I_AM_NOT_BROTHER_EGMONT: Quest = Quest {
    title: "I Am Not Brother Egmont",
    genre: Genre::Mystery,
    giver: Walda,
    find: found(
        "A skull with fresh paint",
        Clue::Bones,
        Lies(At(MonksOssuary, (6, -6))),
        "The monks paint the names of their dead on their skulls, with flowers around them. There are hundreds of them, in long rows, and the paint is faded.\n\nOn one of them it is fresh. There are no flowers on it.",
        PaintedSkull,
    ),
    level: 24,
    accept: "Then where is he?",
    stages: &[
        stage(
            "A skull in the Monks' Ossuary says that it is not Brother Egmont. Gils, who lives among the graves there, must have seen who painted it. And look at the shelf on which it stood.",
            &[
                Talk(
                    Gils,
                    &[
                        Them(
                            "The lady with the brushes did it, three nights ago. She cried. I was hiding behind Brother Kuno. He is on the second shelf.",
                        ),
                        You("Do you know her?"),
                        Them(
                            "Everybody here does. I mean, everybody who is lying here. She has painted them all. She lives at Terrace Farm now, up north. She left me a cheese and said that I had not seen anything.",
                        ),
                    ],
                ),
                look(
                    "Look at the place on the shelf",
                    Clue::Tracks,
                    At(MonksOssuary, (3, -7)),
                    "BROTHER EGMONT, CELLARER. HE FELL. Thirty years ago. The dust around it is thick, but there is a clean path through it, from the door to this one skull and back. Somebody has been here often. He has stood here for a long time, every time, and the stone is worn from his knees.",
                ),
            ],
        ),
        stage(
            "The skulls were painted by a woman called Walda. She lives at Terrace Farm, south-east of Highspire.",
            &[Talk(
                Walda,
                &[
                    Them(
                        "You have read it. Good. I did not want to die first, and then have nobody notice.",
                    ),
                    You("How do you know that it is not him?"),
                    Them(
                        "I have painted four hundred of them. One gets to know a skull. Egmont fell from a ladder when he was young, and he had a dent over his left ear. I put the bandage on it myself. I was nineteen. The one that they gave me had no dent.",
                    ),
                    You("And you said nothing for thirty years."),
                    Them(
                        "I asked. I was told to paint. And the one who told me had a bandage around his head, and he kept his hood up, and he did not look at me.",
                    ),
                    You("Who was that?"),
                    Them(
                        "The new prior. Father Ambros. He had only arrived that night. He runs the hospice in Cloudrest now. They say that he is a saint. I believe that they are right, and that makes it so difficult.",
                    ),
                ],
            )],
        ),
        stage(
            "Father Ambros arrived on the night when Brother Egmont fell. He runs the hospice in Cloudrest, south-west of Highspire. Talk to him. And ask Benedikta in the great hall of Highspire whether the Registry knows what he looked like.",
            &[
                Talk(
                    Ambros,
                    &[
                        Them(
                            "Come in, come in, take off those boots. Soup is over there. Have you come across the pass?",
                        ),
                        You("From the ossuary."),
                        Them(
                            "Ah. Yes. I go there often. One ought to visit them. People come to us half frozen, you know, and we put them back together. Four thousand and eleven, in thirty years. I count them. It is a weakness of mine.",
                        ),
                        You("Why do you count?"),
                        Them("So that it is enough, one day. Do take some bread with that."),
                    ],
                ),
                Receive(
                    Benedikta,
                    &[
                        You("I am looking for the papers of Father Ambros."),
                        Them(
                            "Name, place of birth, description. Everybody who crosses the pass is written down here. Ambros, Ambros... here. Thirty years ago, in November. He showed a letter from his bishop, and we made a copy. We make a copy of everything.",
                        ),
                        Them("How tall is your Father Ambros?"),
                        You("He comes up to my chin."),
                        Them("Then somebody has grown smaller in the service of the Lord."),
                    ],
                    BishopsLetter,
                ),
            ],
        ),
        stage(
            "The real Father Ambros was tall, had red hair and came to check the accounts. Whoever lies under the name of Egmont may have been killed in the ossuary. Look at the old cellar there.",
            &[
                Fight(
                    "Calm those who watch over the cellar",
                    At(MonksOssuary, (-4, -6)),
                    &[Wight, Wight, Wight, Wight],
                ),
                find(
                    "Search the cellar steps",
                    Clue::Blood,
                    At(MonksOssuary, (-7, -2)),
                    "Nineteen steps. The last one is darker than the others, and no amount of scrubbing has helped. Behind a loose stone is a sheet of paper, folded very small. It has been taken out and put back so often that it is as soft as cloth.",
                    EgmontsConfession,
                ),
            ],
        ),
        stage(
            "Father Ambros is Brother Egmont. He has lived under the name of the man he pushed down the stairs, and he has saved four thousand people. He is in the hospice in Cloudrest.",
            &[Decide(
                Ambros,
                &[
                    Them(
                        "You have been in the cellar. You have the dust of it on your sleeves. I know that dust.",
                    ),
                    You("You took the money, and he found out."),
                    Them(
                        "Forty people were sitting on the pass that winter, and the abbey was saving up for a bell. I bought blankets. He was a just man. He would have closed the house the next day. I only wanted to hold him back for a moment, on the stairs.",
                    ),
                    Them(
                        "And then I thought, if nobody has come, then nobody will close it. I only needed a hood. I thought that it would be for one winter.",
                    ),
                ],
                &[
                    reply(
                        "Say it yourself. In front of all of them, tonight.",
                        "While they are eating? No. Afterwards. They should eat first. Would you stand by the door? Not because I would run. I would only like to see somebody who knows it already.",
                        To::Stage(5),
                    ),
                    reply(
                        "Your guests are waiting, Father Ambros.",
                        "You... no. You cannot just give me that. Somebody has to... Then at least do one thing for me. Give him back his name. I have never dared to do it.",
                        To::Stage(6),
                    ),
                    reply(
                        "You are coming with me to the captain of the guard.",
                        "Yes. I have had my bag packed for thirty years. It is behind the door. Let me just show somebody where we keep the blankets.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage_to(
            "Father Ambros told them after the soup. Nobody has said a word since then. Walda of Terrace Farm has come all the way to hear it. Talk to her.",
            &[Talk(
                WaldaInCloudrest,
                &[
                    Them(
                        "He had his hood down. The dent is still there. I have put my hand on it.",
                    ),
                    You("What did the others say?"),
                    Them(
                        "For a long time, nothing. Then somebody from the back, a carter, said: 'I was number nine hundred and six.' And then the next one said his number. They went round the whole room. It took until midnight.",
                    ),
                    You("And he?"),
                    Them(
                        "He said: 'And one.' Every time. 'And one.' He says that it does not add up. I do not think that it has to.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The real Father Ambros has been lying under a wrong name for thirty years. Take Walda's brush and go to the Monks' Ossuary.",
            &[look(
                "Paint the right name on the skull",
                Clue::Bones,
                At(MonksOssuary, (3, -7)),
                "You are no painter. AMBROS, you write, and underneath: PRIOR. HE WAS JUST. It gets a little crooked. You try to paint a flower, and it turns out to look more like a fried egg.\n\nWhen you look round, there is a candle by the door that was not there before, and a man in a hood, on his knees, and he does not come any closer.",
            )],
            To::End(1),
        ),
        stage_to(
            "Brother Egmont has come along without a word. Bring him to Ermengard, in the barracks of Highspire.",
            &[Talk(
                Ermengard,
                &[
                    Them(
                        "Father Ambros? I had my toes sewn back on in his house. What is he supposed to have done?",
                    ),
                    You("He is not Father Ambros."),
                    Them(
                        "I see. Thirty years ago. And the law does not have a line for the four thousand. I have looked. It only has one for the one.",
                    ),
                    You("Who will look after the hospice?"),
                    Them("That is what I wanted to ask you. It has started to snow."),
                ],
            )],
            To::End(2),
        ),
    ],
    endings: &[
        ending(
            "They have taken his title away and left him the keys. He is called Egmont again, and it took him a week to turn round when somebody calls it. He has started to count again, from one.",
            700,
            2300,
        ),
        ending(
            "On the fourth shelf of the ossuary, a fried egg blooms next to a good man's name. Father Ambros is at number four thousand and fifty. He says that he can sleep now, and that it frightens him.",
            760,
            2200,
        ),
        ending(
            "The court gave him eleven years, for one man. The hospice in Cloudrest was closed for the winter. It was a hard winter. Somebody has counted, but nobody wanted to write it down.",
            900,
            2050,
        ),
    ],
    company: &[fellow(
        Ambros,
        7,
        7,
        &[
            "There are blankets in the chest under the window. I forgot to tell them. They will find them, will they not?",
            "I came up this path with him, that night. He told me about his garden.",
            "If we meet somebody in the snow, we have to stop. You understand that.",
        ],
    )],
    road: &[meet(
        7,
        Attack(
            "People are lying in the snow by the side of the road. They are not hurt. They have only been waiting for somebody who stops.",
            &[Bandit, Bandit, BanditArcher],
        ),
    )],
    ..SIMPLE
};
