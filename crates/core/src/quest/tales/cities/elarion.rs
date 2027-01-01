//! Ten quests that begin in Elarion or close to it.

use crate::quest::tales::prelude::*;

pub const FOUR_AT_THE_POOL: Quest = Quest {
    title: "Four at the Pool",
    genre: Genre::Mystery,
    giver: Valentin,
    hails: true,
    level: 4,
    offer: &[
        Them(
            "You! You have just come through the gate, so nobody has told you yet what to see. Look at this sketch. How many people are in it?",
        ),
        You("Three. A man, a woman and a young man at the edge of a pool."),
        Them(
            "Three! Thank you. I was hired to paint a family of four, the way the Mirror Pool shows them. And every day they asked me when I would finally begin with the daughter.",
        ),
        You("Where was the daughter?"),
        Them(
            "Next to her mother, they said. They talked to her. So did the neighbours. Either I am going mad or I am being laughed at. Find out which. I will share my fee.",
        ),
    ],
    accept: "I will find out who is missing.",
    scene: &[
        (Clue::Papers, At(Elarion, (-5, -36))),
        (Clue::Box, At(Elarion, (-5, -34))),
    ],
    stages: &[
        stage(
            "The painter Valentin sees three people where a whole city sees four. Visit the family in their house north-east of the market, and look at the Mirror Pool north-west of Elarion.",
            &[
                Talk(
                    Ithiel,
                    &[
                        You("I am here about the painting. I would like to meet your daughter."),
                        Them(
                            "But she is standing beside you. Naeris, say good day to our guest. You must forgive her, she is shy with strangers.",
                        ),
                        You("How long has she been shy?"),
                        Them(
                            "For nineteen autumns. Will you have some wine? She poured it herself.",
                        ),
                    ],
                ),
                Talk(
                    Orodan,
                    &[
                        You("Your daughter, my lord. Do you see her?"),
                        Them(
                            "I see that my wife laid four plates this morning, and that she smiled while she did it. What do you suppose I see?",
                        ),
                        You("An empty chair."),
                        Them(
                            "You have come a long way to be rude. Naeris had a fever, once. Our son was with her. He serves in the barracks. Ask him, and then please leave that chair alone.",
                        ),
                    ],
                ),
                look(
                    "Look at the Mirror Pool",
                    Clue::Tracks,
                    At(MirrorPool, (0, -1)),
                    "The water shows every single branch. On the bank, three pairs of boots have stood in the same three places, day after day. In the fourth place the moss is untouched. Somebody has put down a cushion there.",
                ),
            ],
        ),
        stage(
            "Her mother says that Naeris is in the room. Her father speaks of a fever. Ask her brother Celan in the barracks, and Thalanor in the tower north-east of the market, who counts the dead.",
            &[
                Talk(
                    Celan,
                    &[
                        You("How did your sister die?"),
                        Them(
                            "Who says that she. A bear. At Bearclaw Den, in the north-east. It was quick. There was nothing left to bring home.",
                        ),
                        You("Your father says that she had a fever."),
                        Them(
                            "Then my father and I have had nineteen autumns to agree on something, and have not managed it. I am on duty.",
                        ),
                    ],
                ),
                Talk(
                    Thalanor,
                    &[
                        You("Is Naeris, daughter of Ithiel, among the dead?"),
                        Them(
                            "No leaf fell for her, and I struck no line. Her father asks me every spring. He asks the way one asks about the weather.",
                        ),
                        You("So she is alive?"),
                        Them(
                            "You asked me about the dead, and I have answered. In this city, listen for what an answer leaves out. It is usually the longer part.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Celan says that a bear took his sister at Bearclaw Den, north-east of Elarion. The Keeper of the Count knows nothing of her death. Search the den.",
            &[find(
                "Search Bearclaw Den",
                Clue::Sack,
                At(BearclawDen, (2, -2)),
                "Under a flat stone, well away from the bones, lies a cloak of elven make. No blood, no tear. Somebody has folded it edge to edge. Bears do not fold. In the pocket is a letter with an unbroken seal.",
                NaerisLetter,
            )],
        ),
        stage(
            "Naeris wrote to her mother that she was leaving for a human and a farm two hours away. The letter was never delivered. Confront Celan in the barracks.",
            &[Talk(
                Celan,
                &[
                    You("You folded her cloak. And you kept her letter."),
                    Them(
                        "I had to come home with something. A bear is a decent way to lose a sister. A farmer is not. I thought they would mourn for a year. Then Mother laid the table for four.",
                    ),
                    You("And the whole city plays along?"),
                    Them(
                        "The whole city buys its barley at Dewfall Farm. They have all seen her there. Then they come home and greet her at our door, in the empty air. We call that tact.",
                    ),
                ],
            )],
        ),
        stage(
            "Naeris lives at Dewfall Farm, north-east of Elarion, and everybody knows except for her mother. Speak to her.",
            &[Talk(
                Naeris,
                &[
                    You("Naeris? Your mother says that you are shy with strangers."),
                    Them("My mother still says my name?"),
                    You("Every day. She lays a plate for you. She never got your letter."),
                    Them(
                        "Nineteen autumns I have looked down that road and thought: so that is their answer. Hannes died in spring. I did not know whom to tell.",
                    ),
                    You("Would you go back?"),
                    Them(
                        "There is a Naeris in that house already. She is still young, she pours the wine, and she has never hurt anybody. How am I supposed to compete with her?",
                    ),
                ],
            )],
        ),
        stage(
            "Naeris is alive and believes that her family turned its back on her. Decide what her mother Ithiel gets to hear.",
            &[Decide(
                Ithiel,
                &[
                    You("I have been to Dewfall Farm, my lady."),
                    Them(
                        "Naeris, dear, go and see to the fire. So. What do you wish to say that she should not hear?",
                    ),
                ],
                &[
                    reply(
                        "She is two hours from here. Read this. She has been waiting for you.",
                        "That is her hand. Two hours? I have sat here for nineteen autumns, and it was two hours? Orodan, my shoes. No, never mind the shoes.",
                        To::Stage(6),
                    ),
                    reply(
                        "Your daughter is well, my lady. Valentin will paint her beside you.",
                        "You are very kind. In the green dress, please, she likes it so. And the other one? The one that you saw today? Is she eating properly?",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage_to(
            "Ithiel has read the letter. Tell Valentin at the gate how many people he has to paint.",
            &[Talk(
                Valentin,
                &[
                    You("You can paint four of them now. All of them will show in the water."),
                    Them(
                        "I know. They came past me, on foot, the mother without her shoes. An hour later the son ran after them. He had taken off his uniform.",
                    ),
                    You("So you are not mad."),
                    Them(
                        "No. Three hundred neighbours stood at the gate and looked at the clouds. I have sketched that as well. It is the better picture.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Ithiel knows more than she says, and wants to keep the daughter who never left. Tell Valentin at the gate what to paint.",
            &[Talk(
                Valentin,
                &[
                    You("Paint four. A woman in a green dress, next to her mother."),
                    Them("And from which model, if I may ask?"),
                    You(
                        "Go to Dewfall Farm and buy some barley. Take a good look at the widow who sells it.",
                    ),
                    Them(
                        "So I am not mad. I am only in Elarion. Good. I shall paint her nineteen autumns older, and then we will see who in that house says a word.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "The picture hangs in a farmhouse. Four people at a pool, and one of them is laughing with her mouth full of cake. In Elarion, nobody has ever noticed anything.",
            200,
            300,
        ),
        ending(
            "The lady Ithiel looked at the picture for a long time and called it a very good likeness. Since then she goes to buy the barley herself.",
            190,
            320,
        ),
    ],
    ..SIMPLE
};

pub const SILK_FOR_THE_UNCOUNTED: Quest = Quest {
    title: "Silk for the Uncounted",
    genre: Genre::Gathering,
    giver: Osgood,
    level: 4,
    offer: &[
        Them(
            "Stop. You are standing on Martha. This is where the humans lie, those who were let in and did not get out again. No stones. The council says that they would spoil the view.",
        ),
        You("Is there something you need?"),
        Them(
            "Shrouds. Nobody here sells me linen, not for us. Spider silk is better anyway, it never rots. Five spiders should do. Careful. They are still using it.",
        ),
    ],
    accept: "I will bring you the silk.",
    stages: &[
        stage(
            "Osgood buries the humans of Elarion and needs shrouds. Kill 5 spiders in the Amberwood or in Whisperroot Cave for their silk, and pay a visit to the graves beside him.",
            &[
                Kill(Spider, 5),
                look(
                    "Look at the graves",
                    Clue::Plant,
                    At(Elarion, (53, -35)),
                    "Low mounds along the wall, without a single name. But on each of them lies a golden leaf under a pebble, and a number has been scratched into every leaf with a fine needle. The newest says 213.",
                ),
            ],
        ),
        stage(
            "You have the silk. Somebody puts numbered leaves on the graves. Ask Osgood about it.",
            &[Talk(
                Osgood,
                &[
                    You("Here is your silk. Who numbers the graves?"),
                    Them(
                        "Numbers? Those leaves? I thought that was the wind. I never learned to read.",
                    ),
                    You("The wind does not get as far as two hundred and thirteen."),
                    Them(
                        "Then there is only one man. Thalanor, up in his tower. He strikes a line for every dead elf and has never missed one. And at night he kneels here in the mud, for us, with a needle.",
                    ),
                    You("Shall I speak to him?"),
                    Them(
                        "Gods, no. Caught in the act of decency? The poor fellow would never come again.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(85, 150)],
    ..SIMPLE
};

pub const THE_HUNDREDTH_VERSE: Quest = Quest {
    title: "The Hundredth Verse",
    genre: Genre::Exploration,
    giver: Caerwyn,
    requires: &[QuestId::SilkForTheUncounted],
    level: 6,
    offer: &[
        Them("You clapped after the ninety-ninth verse. Nobody from here would have done that."),
        You("Was that not the end?"),
        Them(
            "It is where we stop. 'The Crossing' tells how we came to this empty wood. It has a hundred verses, and the last one is forbidden. Two hundred autumns I have sung it, and each night my mouth stays open a breath too long.",
        ),
        You("What does the last verse say?"),
        Them(
            "Whoever knew that is in the Count by now. I would like to know before I am. And you are a stranger. Nobody has thought of forbidding you anything.",
        ),
    ],
    accept: "I will find your last verse.",
    stages: &[
        stage(
            "The last verse of 'The Crossing' is forbidden, and nobody will say why. Ask Thalanor in his tower and Mother Vaelis in the temple north-west of the market, and search Thalanor's shelves.",
            &[
                Talk(
                    Thalanor,
                    &[
                        You("Why is the last verse of 'The Crossing' forbidden?"),
                        Them(
                            "Forbidden is a large word. It was left out for reasons of taste. I believe there was something about a goat.",
                        ),
                        You(
                            "You have never left anybody out of the Count, and you leave out a goat?",
                        ),
                        Them(
                            "It sounds foolish when you say it. Somebody cut out that page long before my time. He had a key to this tower, and a very good knife. More I do not know. More I have not wanted to know.",
                        ),
                    ],
                ),
                Talk(
                    Vaelis,
                    &[
                        You("What is wrong with the hundredth verse?"),
                        Them(
                            "It is a curse. It calls up the dead of the Amber Barrow. The last one who sang it was found with her mouth full of leaves.",
                        ),
                        You("Who was that?"),
                        Them(
                            "I have it from my predecessor, and she had it from hers. You see how well attested it is.",
                        ),
                    ],
                ),
                find(
                    "Search Thalanor's shelves",
                    Clue::Papers,
                    Room(Elarion, Tower, 0, (-2, 4)),
                    "A songbook, and in the place of the last page only a clean edge. But the ink was still wet when the book was closed. A few words have come off on the opposite side.",
                    CrossingSong,
                ),
            ],
        ),
        stage(
            "The wood was not empty when the elves came. Somebody let them in. Search the Amber Barrow south of Silverbough, and ask the people of Hollowmere, the oldest human hamlet, far in the south.",
            &[
                look(
                    "Search the Amber Barrow",
                    Clue::Bones,
                    At(AmberBarrow, (-2, 0)),
                    "Under the moss are names in no elven script. Wat. Ebba. Old Jonn. More than a hundred. No weapons were buried with them, and no gold. But every single one of them is holding a door key.",
                ),
                Receive(
                    Mabyn,
                    &[
                        You("Do you know a song called 'The Crossing'?"),
                        Them(
                            "No, dear. We only have the one for the cradle. It is a sad thing, but they do fall asleep.",
                        ),
                        You("May I hear it?"),
                        Them(
                            "My voice went years ago. I shall write it down for you. What did you say they call it in the city? Forbidden? A cradle song?",
                        ),
                    ],
                    CradleSong,
                ),
            ],
        ),
        stage(
            "The cradle song of Hollowmere is the missing verse. The elves asked for shelter and kept the house. Thalanor must have known, and the small temple in the north-east of the city is said to hold old keys.",
            &[
                look(
                    "Look at the keys in the eastern temple",
                    Clue::Glint,
                    Room(Elarion, Temple, 1, (2, 8)),
                    "Old iron keys hang beside the altar, in neat rows. A small sign says: 'Found in the wood. No doors are known.' You count a hundred and twelve. The nails were driven in with a great deal of care.",
                ),
                Talk(
                    Thalanor,
                    &[
                        You(
                            "It was not about taste, and there was no goat. They let you in, and you locked the door behind them.",
                        ),
                        Them(
                            "In the snow. Yes. The first Keeper wrote it into the Count: one hundred and twelve. Then he struck it out. Then he wrote it again. The paper is quite thin in that place.",
                        ),
                        You("And you have kept that to yourself?"),
                        Them(
                            "I do what I can. At night, with a needle, where the wall is lowest. But I have started at the wrong end. It hurts less there.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "You know the hundredth verse and what it is about. Bring it to Caerwyn in the tavern.",
            &[Decide(
                Caerwyn,
                &[
                    You("I have found your verse. In Hollowmere, they sing it to children."),
                    Them(
                        "'It thawed, little one. And nobody said.' So that is what my mouth stays open for.",
                    ),
                    You("What will you do?"),
                    Them(
                        "Half of the council is sitting in this room tonight. They are already looking over here. You carried it, so you tell me.",
                    ),
                ],
                &[
                    reply(
                        "Sing it. Tonight, in front of all of them.",
                        "They will get up and leave, one after another, and close the door softly. Well. For once they will have to touch the door themselves.",
                        To::Stage(4),
                    ),
                    reply(
                        "It is not your song. Ask the people of Hollowmere first.",
                        "Ask them. A thousand autumns, and that is the first time I hear it suggested. Would you? I would not know how to begin the sentence.",
                        To::Stage(5),
                    ),
                ],
            )],
        ),
        stage_to(
            "Caerwyn has sung the hundredth verse. Ask Wilmot behind the counter how it went.",
            &[Talk(
                Wilmot,
                &[
                    You("How did they take it?"),
                    Them(
                        "You could hear the candles burn. Then a councillor asked for his coat. I brought it. He stood there with the coat on his arm, and he did not go.",
                    ),
                    You("And Caerwyn?"),
                    Them(
                        "She has been told that she will never sing in this city again. She has asked me whether she can start a little earlier tomorrow. More people are coming.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Caerwyn will not sing the verse without leave. Ask Mabyn in Hollowmere.",
            &[Talk(
                Mabyn,
                &[
                    You(
                        "The elves would like to sing your song, at the end of theirs. If you allow it.",
                    ),
                    Them("Would they? And then they will clap, I suppose."),
                    You("The singer says that she will leave it, if you say no."),
                    Them(
                        "They have asked us for something once before, those people. But nobody ever came back to ask whether we meant it. Tell her yes. Only, she is to leave out the 'hush'.",
                    ),
                ],
            )],
        ),
        stage_to(
            "Mabyn has agreed, on one condition. Tell Caerwyn.",
            &[Talk(
                Caerwyn,
                &[
                    You("She says yes. But you are to leave out the 'hush'."),
                    Them("Leave out the. Oh. Yes. There has been enough of that."),
                    You("When will you sing it?"),
                    Them(
                        "In spring, out of doors, with a hundred and twelve chairs in the front row. When it thaws.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "One morning, a hundred and twelve keys hung on the doors of Elarion, one on each house. Nobody admits to having put them there. Nobody has taken his down.",
            220,
            360,
        ),
        ending(
            "In spring, three carts came up from Hollowmere. It was noticed that the whole council stood during the last verse, and that nobody had told them to.",
            200,
            390,
        ),
    ],
    ..SIMPLE
};

pub const THE_JUDGES_OWN_CASE: Quest = Quest {
    title: "The Judge's Own Case",
    genre: Genre::Intrigue,
    giver: Iseriel,
    level: 7,
    offer: &[
        Them(
            "A law is carved above the door of this hall. Whoever sentences the wrong man shall bear his sentence. It has never been used. I take that for a bad sign.",
        ),
        You("Whom did you sentence?"),
        Them(
            "Halion, keeper of the lamps in the Fallen Sanctum. It had another name then. Eleven novices burned. I sent him over the border for it, forty autumns ago. Now a letter tells me that it was not him.",
        ),
        You("Why do you ask me?"),
        Them("No elf may judge a judge. The law does not say who may. I have read it very often."),
    ],
    accept: "Then I will look into your case.",
    stages: &[
        stage(
            "Forty autumns ago, Judge Iseriel banished Halion for a fire that killed eleven novices. Get the letter that accuses her, and question the clerk Sindarel and Mother Vaelis, who were there.",
            &[
                Receive(
                    Iseriel,
                    &[
                        Them(
                            "It lay on my chair one morning. No name. Read this first, and then go north and read the ruin.",
                        ),
                        You("Is there anything that you want to tell me?"),
                        Them("I will not help you. You ought to ask yourself why I say so."),
                    ],
                    UnsignedLetter,
                ),
                Talk(
                    Sindarel,
                    &[
                        You("You were the clerk at Halion's trial."),
                        Them(
                            "It took less than an hour. He said: 'I had the lamps.' She said: 'Then you have the guilt.' It is a handsome sentence. We use it for teaching.",
                        ),
                        You("Was there anything that you did not write down?"),
                        Them(
                            "I write down what is said. For what is not said, there is no column.",
                        ),
                    ],
                ),
                Talk(
                    Vaelis,
                    &[
                        You("The Sanctum belonged to your temple. How did the fire start?"),
                        Them("With a lamp. Halion drank."),
                        You("Did he?"),
                        Them(
                            "He must have. What other reason could there be? I light eleven candles every night. I would ask you to lower your voice in front of them.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Everybody speaks of a fallen lamp, but the letter speaks of a whole floor and a door. Search the Fallen Sanctum, north of Elarion.",
            &[
                look(
                    "Examine the door",
                    Clue::Ashes,
                    At(FallenSanctum, (2, -5)),
                    "The frame of the great door is still standing. A heavy bar lies across it, charred through the middle, in two iron hooks. The hooks are on the outside.",
                ),
                look(
                    "Examine the lamps",
                    Clue::Glint,
                    At(FallenSanctum, (-3, -3)),
                    "A niche with eleven lamps in a row, black with soot. All of them are whole, full of oil, and the wicks are white. They were never lit that night. The wall behind them burst from the heat of a kitchen chimney.",
                ),
            ],
        ),
        stage(
            "No lamp fell in the Sanctum, and the door was barred from the outside. Halion is said to live at the Hunter's Lodge in the Gloomwood, far to the east. Find him.",
            &[Talk(
                Halion,
                &[
                    You("Halion? I come from the judge."),
                    Them(
                        "So she is alive. Good. I was never sure whether I was allowed to hope so.",
                    ),
                    You("Your lamps were not even lit. Who barred the door?"),
                    Them(
                        "I did, by written order. A vigil in the dark, and nobody was to slip out. I was down at the spring when I saw the light. I ran. One never runs fast enough.",
                    ),
                    You("Why did you not say so at the trial?"),
                    Them(
                        "I gave her the order. She read it, looked at me and put it in her sleeve. I thought that she must have a reason. I have been thinking about that reason for forty autumns. It is a long time to be polite.",
                    ),
                ],
            )],
        ),
        stage(
            "Halion barred the door on a written order, and the judge has hidden it. Search her seat in the great hall of Elarion.",
            &[find(
                "Search the judge's seat",
                Clue::Papers,
                Room(Elarion, GreatHall, 0, (3, 11)),
                "Behind a loose panel lies a sheet of paper. It is not hidden well. There is no dust on it, and the panel is worn smooth by fingers.",
                VigilOrder,
            )],
        ),
        stage(
            "Vaelis gave the order to bar the door, and Iseriel has always known. Confront Vaelis in the temple. And only one man stood behind the judge that morning: Sindarel.",
            &[
                Talk(
                    Vaelis,
                    &[
                        You("'Whatever you may hear.' You signed that."),
                        Them(
                            "Two of them had stolen cheese. I was angry about cheese. They called for help, and people heard it, and nobody dared to touch the bar, because I had put it in writing so very clearly.",
                        ),
                        You("And the judge covered for you?"),
                        Them(
                            "It was three days before the first snow. She said that the city could lose its lamp keeper, but not its temple. And I thanked her. Of everything, that is the worst. I said thank you.",
                        ),
                    ],
                ),
                Talk(
                    Sindarel,
                    &[
                        You("There is no column for what is not said. So you wrote a letter."),
                        Them("With my left hand. My right one is too well known."),
                        You("After forty autumns?"),
                        Them(
                            "Every morning she asks me whether there is anything else. Every morning I say no. Last month I noticed that she waits a little before she goes on.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Iseriel knew from the first day that Halion was innocent. She wants a sentence, and you are the one who has to speak it.",
            &[Decide(
                Iseriel,
                &[
                    You("You have had the order all along. You did not need me to find it."),
                    Them(
                        "I needed somebody to find it. Every autumn I have tried to say it aloud. One gets as far as the door.",
                    ),
                    You("And now?"),
                    Them(
                        "Now there is a law, and there is you. I will stand for this. What is the sentence?",
                    ),
                ],
                &[
                    reply(
                        "His sentence. You go the road that he went, and he comes home.",
                        "Over the border, on foot, before the first snow. Those were my words. You have left out the handsome part. Thank you.",
                        To::Stage(6),
                    ),
                    reply(
                        "You stay. And every autumn you read that order aloud, all of it, in this hall.",
                        "With my own lines under it? The road would be over after a few days. This never is. You are harder than the law. So be it.",
                        To::Stage(7),
                    ),
                    reply(
                        "Burn it. The temple feeds half of the city, and Halion is old.",
                        "That is what I told myself, in almost the same words. I had hoped that they would sound better coming from somebody else.",
                        To::End(2),
                    ),
                ],
            )],
        ),
        stage_to(
            "The judge has taken Halion's sentence upon herself. Tell him at the Hunter's Lodge that he can go home.",
            &[Talk(
                Halion,
                &[
                    You("You can go home. The judge is walking your road in your place."),
                    Them("On foot? At her age? Then we shall meet on the way, she and I."),
                    You("What will you say to her?"),
                    Them(
                        "Where the spring is. The water is good there. And that the bed in this house is shorter than it looks. Somebody should have told me that, back then.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "The judge has read the order aloud before the whole city. Tell Halion at the Hunter's Lodge.",
            &[Talk(
                Halion,
                &[
                    You(
                        "She has read it aloud, before everybody. Your name is clean. You can go home.",
                    ),
                    Them("Did she also read the part about the cheese?"),
                    You("All of it."),
                    Them(
                        "Ysmay and Orla, those two were called. They were hungry. The cheese they had from me. Tell Thalanor to write that down as well, if there is room. I will come as soon as I have found my shoes.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Halion lights the lamps in the great hall again. The judge's chair stands empty. Strangers who ask about it are told that the law above the door works.",
            220,
            400,
        ),
        ending(
            "Each autumn, Judge Iseriel reads a page aloud, down to the last 'tomorrow'. An old man in the front row listens. The first time, it was he who brought her a chair.",
            200,
            430,
        ),
        ending(
            "Halion died at the Hunter's Lodge in the first cold night. Sindarel reported it. The judge asked whether there was anything else, and he said no.",
            320,
            300,
        ),
    ],
    ..SIMPLE
};

pub const THE_TREE_THAT_WOULD_NOT_LET_GO: Quest = Quest {
    title: "The Tree That Would Not Let Go",
    genre: Genre::Mystery,
    giver: Thalanor,
    level: 5,
    offer: &[
        Them(
            "In Silverbough stands the Tree of the Count. When one of us dies, a leaf falls, and I strike a line. For twenty-three days, not one leaf has fallen.",
        ),
        You("Then nobody has died. That sounds like good news."),
        Them(
            "Four people have died. But without a leaf I may not count them, and uncounted they may not be buried. Now their families visit me. They bring cake. They are very understanding. It is unbearable.",
        ),
    ],
    accept: "I will take a look at your tree.",
    stages: &[
        stage(
            "The Tree of the Count in Silverbough, south-east of Elarion, has stopped shedding its leaves. Examine it and speak to its keeper Ellowyn.",
            &[
                find(
                    "Examine the tree",
                    Clue::Plant,
                    At(Silverbough, (0, 2)),
                    "Golden, old and perfectly still, even in the wind. Only from close up do you see why. Every leaf is tied to its twig with silver string, with thousands of neat little knots. One leaf has been tied three times. You take a loose end.",
                    SilverString,
                ),
                Talk(
                    Ellowyn,
                    &[
                        You("You look after the tree. Why does it not shed its leaves?"),
                        Them("It is a mild autumn. Trees have their moods."),
                        You("Your fingers are bandaged."),
                        Them(
                            "From pruning. Was there anything else? My husband is ill, and I do not like to leave him alone at night. In the evening, I mean. At any time.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Somebody has tied up every leaf with silver string. Show it to Oressa, the bowyer in the shop east of the market of Elarion.",
            &[Hand(
                Oressa,
                &[
                    You("Do you know this string?"),
                    Them(
                        "I should hope so. It is my best bowstring. A woman from Silverbough bought ninety spans of it. I asked her how the bow was drawing. She said: 'Which bow?'",
                    ),
                    You("And what did you say?"),
                    Them(
                        "'Good shooting.' One does not pry. She had been crying, and she paid in very small coins.",
                    ),
                ],
                SilverString,
            )],
        ),
        stage(
            "Ellowyn herself bought the string. Her husband lies ill in the north-eastern house of Silverbough. Visit him and look around.",
            &[
                Talk(
                    Daerith,
                    &[
                        You("How are you?"),
                        Them(
                            "Like a guest who has said his farewells and cannot find the door. Everybody was here. It was lovely. That was three weeks ago.",
                        ),
                        You("Do you know what your wife has done?"),
                        Them(
                            "I hear the ladder every night. Three hundred autumns we have been married, and she could never leave a feast. Talk to her. I have tried. She brings me tea.",
                        ),
                    ],
                ),
                look(
                    "Look around the room",
                    Clue::Box,
                    Room(Silverbough, House, 2, (-2, 4)),
                    "A basket full of silver string, a lantern and a ladder with worn rungs. On the windowsill stand twenty-three cups of cold tea, one for every night. Nobody has dared to clear them away.",
                ),
            ],
        ),
        stage(
            "As long as his leaf hangs, Daerith cannot die, and nobody else can be buried. Ellowyn has to let go. Speak to her by the tree.",
            &[Decide(
                Ellowyn,
                &[
                    You(
                        "Four people in Elarion cannot be buried. And one in your house cannot die.",
                    ),
                    Them(
                        "I know which leaf is his. I have always known. Third branch, towards the morning. I see it move before he coughs.",
                    ),
                    You("He is tired, Ellowyn."),
                    Them("I know. I only wanted it to be somebody else's turn."),
                ],
                &[
                    reply(
                        "Cut the strings tonight. I will hold the ladder.",
                        "The others first, and his at the end. And you will not say anything while I do it. Good. Bring no lantern. I know the way up there by now.",
                        To::End(0),
                    ),
                    reply(
                        "Untie the others. Leave his until you have drunk that tea with him.",
                        "Sat down with him, you mean. I have only ever brought it and run off. Yes. One pot. A large one. And then I will fetch the scissors myself.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "In Silverbough, leaves fell for a whole night. Thalanor struck five lines. Ellowyn has given away the ladder, but not the last piece of string.",
            130,
            240,
        ),
        ending(
            "Four leaves fell, and four people were buried. The fifth still hangs by a thread. At night, two voices can be heard in the house by the tree, talking about everybody who was at the feast.",
            120,
            250,
        ),
    ],
    ..SIMPLE
};

pub const LATE_AUTUMN: Quest = Quest {
    title: "Late Autumn",
    genre: Genre::Rescue,
    giver: Aerin,
    level: 5,
    offer: &[
        Them(
            "My son has not come home for six days. Faelin. You will recognise him. He is the one with the grey hair.",
        ),
        You("An elf with grey hair?"),
        Them(
            "He has been ill since spring. The hair, the back, the knees. And he is only forty-one. He has gone to look for a cure. Please bring him home. And should he ask you something, then you do not know.",
        ),
    ],
    accept: "I will find him.",
    stages: &[
        stage(
            "Aerin's son Faelin is ill and has set out to find a cure. Search his room, in the house on the eastern side of the western pool, and ask Wilmot in the tavern what ails him.",
            &[
                Talk(
                    Wilmot,
                    &[
                        You("Aerin's son. What is the matter with him?"),
                        Them(
                            "His forty-first year is the matter with him. Look at his ears, then look at mine. She found him in the wood as a baby. Everybody knows it, except for him.",
                        ),
                        You("And nobody has told him?"),
                        Them(
                            "We talked it over in here one night, all of us humans. Nobody wanted to be the one. Sometimes he asks me how come I understand him so well.",
                        ),
                    ],
                ),
                find(
                    "Search Faelin's room",
                    Clue::Papers,
                    Room(Elarion, TownHouse, 29, (-2, 4)),
                    "The door frame is full of notches. One row is Faelin's height, year by year. The other belongs to the neighbour's son, who was born in the same week. It has just reached your hip. A diary lies on the bed.",
                    FaelinDiary,
                ),
            ],
        ),
        stage(
            "Faelin does not know that he is human. He wants to lie down in the dripping amber of Whisperroot Cave, south-west of Elarion, so that he stops ageing. Follow him.",
            &[
                look(
                    "Look for traces of Faelin",
                    Clue::Tracks,
                    Cave(WhisperrootCave, 2),
                    "Footprints, and next to them the round marks of a walking stick. Every thirty steps he has sat down. On the last resting place lies half a honey cake, wrapped up again with great care.",
                ),
                Fight(
                    "Drive off the spiders on his trail",
                    Cave(WhisperrootCave, 4),
                    &[Spider, Spider, Spider],
                ),
            ],
        ),
        stage(
            "Faelin is lying in a hollow in the amber, deep in Whisperroot Cave. Talk to him.",
            &[Decide(
                Faelin,
                &[
                    You("Your mother is worried. Come home."),
                    Them(
                        "In a moment. It is only dripping so far. I suppose that one needs patience. I never had any. I was always the quick one.",
                    ),
                    You("Faelin. That will not help you."),
                    Them(
                        "You have the same look as Wilmot. Then you say it. What is wrong with me?",
                    ),
                ],
                &[
                    reply(
                        "Nothing. You are human. You are forty-one, and you look it.",
                        "Human. Then I was never ill? I was only on time? Help me up. Quick. I have thirty years left, and I have spent six days of them in a hole.",
                        To::Stage(3),
                    ),
                    reply(
                        "A rare illness. It is slow, and it does not hurt.",
                        "That is what Mother says. With the same pause before it. Good. Then I shall go home and be ill. At least the soup is better there.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "Faelin knows that he is human. Go and see Aerin at the western pool.",
            &[Talk(
                Aerin,
                &[
                    You("He asked. I told him."),
                    Them(
                        "I saw it when he came through the door. Forty years I have been afraid that he would call me by my name. He called me Mother, and asked what I would like to do with the time.",
                    ),
                    You("And what would you like to do?"),
                    Them(
                        "See the sea. I have been meaning to for two hundred years. He says that we are leaving tomorrow. Tomorrow! I have not even begun to think about a hat.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Faelin is on his way home and knows nothing. Go and see Aerin at the western pool.",
            &[Talk(
                Aerin,
                &[
                    You("He is coming home. He still believes that he is ill."),
                    Them("Thank you. You lie well. I hope that it cost you something."),
                    You("He will find out one day."),
                    Them(
                        "I shall have to bury him, you know. I have worked it out. I shall look just as I do today. I only do not want him to do the sum as well.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "On the road to Saltmere, people saw a young woman and her grey-haired son. He was carrying the bags. She was complaining about the pace.",
            130,
            250,
        ),
        ending(
            "Every evening, Faelin takes a spoonful of medicine. It is honey and walnut. Wilmot mixes it, and no longer looks him in the eye.",
            140,
            210,
        ),
    ],
    ..SIMPLE
};

pub const AN_ANSWER_IN_DUE_TIME: Quest = Quest {
    title: "An Answer in Due Time",
    genre: Genre::Delivery,
    giver: Sindarel,
    level: 5,
    offer: &[
        Them(
            "The council has reached a decision. A human has asked to live in Elarion, and it has been granted. Would you deliver the permit? He gave the Hunter's Lodge in the Gloomwood as his address.",
        ),
        You("That sounds simple. When did he ask?"),
        Them("Sixty-eight autumns ago. There were queries."),
    ],
    accept: "Give me the permit.",
    stages: &[
        stage(
            "The council of Elarion has granted a request after sixty-eight autumns. Get the permit from the clerk Sindarel in the great hall.",
            &[Receive(
                Sindarel,
                &[
                    Them(
                        "Here. Signed by all nine. Please do not fold it, and have him present himself within seven days.",
                    ),
                    You("You do know how old humans get?"),
                    Them("There was a query about that as well. It is still open."),
                ],
                ResidencePermit,
            )],
        ),
        stage(
            "The permit is for Wendel Marsh, a stonemason at the Hunter's Lodge in the Gloomwood, far to the east. Ask the hunter Eirik about him, and look around behind the houses.",
            &[
                Talk(
                    Eirik,
                    &[
                        You("I am looking for a Wendel Marsh."),
                        Them(
                            "Then you are thirty winters late. Old Marsh. Every evening he climbed the hill. On a clear day you can see the towers from there. It is not clear often.",
                        ),
                        You("Did he never go to the city?"),
                        Them(
                            "Every spring, to ask. They were always so very polite, he said. He lies behind the houses. Facing west. He insisted on that.",
                        ),
                    ],
                ),
                find(
                    "Look for the grave",
                    Clue::Box,
                    At(HuntersLodge, (-5, -4)),
                    "A stone cut by a master, clearly by himself. 'Wendel Marsh', it says, and where the date should be: 'Pending'. At its foot, a tin box is sunk into the ground. It is full of letters.",
                    WendelLetters,
                ),
            ],
        ),
        stage(
            "Wendel Marsh died waiting. His letters are for his wife Sylvaine, an elf. She stands by the eastern pool of Elarion.",
            &[Hand(
                Sylvaine,
                &[
                    You("Are you Sylvaine? These are from Wendel Marsh."),
                    Them(
                        "Has it been decided, then? They said that it would take a little while. I have kept his side of the wardrobe free.",
                    ),
                    You("He died. Thirty winters ago."),
                    Them(
                        "Thirty? But he was so impatient. I thought, let him grumble, it is only a little while. Do you understand? To me, it really was only a little while.",
                    ),
                    You("I am sorry."),
                    Them(
                        "Give them to me. How many are there? Then I shall read one each spring. That way he will keep me waiting for once.",
                    ),
                ],
                WendelLetters,
            )],
        ),
        stage(
            "Sylvaine has her letters. Sindarel in the great hall is still waiting for a receipt.",
            &[Decide(
                Sindarel,
                &[
                    You(
                        "He is dead. He waited for thirty-eight years, and his wife is standing by the pool and still waits.",
                    ),
                    Them(
                        "I see. That is. I passed her every morning. I always told her that it was being looked into.",
                    ),
                    You("And now?"),
                    Them(
                        "Now the file has to be closed. It wants one last line. What am I to write?",
                    ),
                ],
                &[
                    reply(
                        "'Moved in.' Fetch him, and bury him inside the walls.",
                        "The permit is valid for seven days from its delivery. Then we had better hurry. I shall need a cart. I have never hurried before. How does one begin?",
                        To::End(0),
                    ),
                    reply(
                        "Nothing. Nail it to the door of this hall, with both dates.",
                        "Every councillor would have to walk past it each morning. They will be very polite about it. Would you hold the nail? I have never used a hammer.",
                        To::End(1),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Wendel Marsh lies under a golden tree by the eastern pool. They brought his own stone along. Somebody has struck out the word 'Pending', very neatly, as clerks do.",
            120,
            230,
        ),
        ending(
            "The council has decided nineteen requests in nine days. The nail is still in the door. Nobody has found a polite way of pulling it out.",
            140,
            220,
        ),
    ],
    ..SIMPLE
};

pub const THE_POACHERS_PAINT: Quest = Quest {
    title: "The Poachers' Paint",
    genre: Genre::Bounty,
    giver: Saelith,
    level: 4,
    offer: &[
        Them(
            "You carry a weapon and do not belong to the guard. Good. Nine white stags live in this wood. The city measures its luck by them. And somebody is hunting them.",
        ),
        You("Poachers?"),
        Them(
            "They have a camp far in the south, on the way to nowhere. The council has sent them a letter. I would rather send you.",
        ),
    ],
    accept: "I will bring them my own kind of letter.",
    stages: &[
        stage(
            "Poachers are after the white stags of the Amberwood. Defeat 5 bandits and search the Poachers' Camp, far to the south of Elarion.",
            &[
                Kill(Bandit, 5),
                find(
                    "Search the Poachers' Camp",
                    Clue::Box,
                    At(PoachersCamp, (-2, -3)),
                    "Ropes, hay, and not a single antler. Three stags are tied to a post, alive, well fed and brown. Or rather, one of them is brown only up to the neck. Beside it are a barrel of lime, a brush and a book.",
                    PoachersAccounts,
                ),
            ],
        ),
        stage(
            "The poachers do not kill stags. They catch brown ones and paint them white. Report to Saelith at the gate of Elarion.",
            &[Talk(
                Saelith,
                &[
                    You("They were not hunting your white stags. They were making them."),
                    Them("Making them."),
                    You(
                        "With lime. 'Does not hold in the rain', it says here. Somebody called M. pays for it.",
                    ),
                    Them(
                        "I have saluted one of those animals. Here is your bounty. Not a word in the city. But if you like, go and see Rhosyn in the Warden's Lodge, in the east. She counts the herd. She will have noticed.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(95, 160)],
    ..SIMPLE
};

pub const WHITEWASH: Quest = Quest {
    title: "Whitewash",
    genre: Genre::Intrigue,
    giver: Rhosyn,
    requires: &[QuestId::ThePoachersPaint],
    level: 6,
    offer: &[
        Them("Saelith has written to me. So somebody else has noticed at last. I am the warden of this wood. Do you know how many white stags I have counted this year? Nine. And after every rain, none."),
        You("Who is M.?"),
        Them("Somebody with sixty gold for a painted deer. I may not ask that question in the city. I live on what the city pays me. You may."),
    ],
    accept: "I will find out who is buying the lime.",
    stages: &[
        stage(
            "Somebody has the stags of the Amberwood painted. Look at the meadow by the Warden's Lodge, and at the Mirror Pool north-west of Elarion, where the real ones used to drink.",
            &[
                look(
                    "Examine the meadow",
                    Clue::Tracks,
                    At(WardensLodge, (4, -4)),
                    "Hoofprints in the wet grass, and in every one of them stands a little milk. It is lime. Beside them runs the track of a fine boot with a silver heel plate. Somebody came here at night and brought apples.",
                ),
                look(
                    "Search the bank of the Mirror Pool",
                    Clue::Bones,
                    At(MirrorPool, (-2, -3)),
                    "Under flat stones lies the skeleton of a stag, with very worn teeth. No arrow, no snare. It simply grew old. A silver wreath hangs on the antlers, of the kind that only the lords of Elarion wear.",
                ),
            ],
        ),
        stage(
            "Somebody buried a white stag with a lord's silver wreath. Sindarel, the clerk in the great hall, keeps a list of everything.",
            &[Talk(Sindarel, &[
                You("Which lord is missing his silver wreath?"),
                Them("Lord Maerion, Master of the Hunt. He reported it eleven autumns ago. He wept, here, at this table. I thought that it was about the silver."),
                You("Has he bought any lime since then?"),
                Them("Forty barrels. 'For the stables.' He does not own a horse. I have often wondered whether I should mention it. But he looked so relieved each time."),
            ])],
        ),
        stage(
            "M. is Maerion, Master of the Hunt. He stands in the great hall. Confront him.",
            &[Decide(
                Maerion,
                &[
                    You("You buried the last white stag eleven autumns ago. Since then, you have been painting brown ones."),
                    Them("When the last one falls, the city falls. Every child knows that. I found him in the frost one morning. He was only old. And from the wall I could hear them singing. Should I have gone in and told them?"),
                    You("It is lime, my lord."),
                    Them("It is eleven autumns without fear. I am a fool, but I have slept badly for it. What do you want? A confession, or a bow?"),
                ],
                &[
                    reply(
                        "The last one fell eleven autumns ago, and the city is still standing. Tell them that.",
                        "Still standing. Without any luck at all, for eleven autumns. I have never looked at it like that. Walk beside me as far as the market. I might turn back otherwise.",
                        To::Stage(3),
                    ),
                    reply(
                        "The bow. And from now on, no more ropes. Treat the animals well.",
                        "Apples. They get apples, always. Take it. It was made for the hunt on the white stag. You see why I have no more use for it.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage_to(
            "Maerion has told the city the truth. Bring the news to Rhosyn in the Warden's Lodge.",
            &[Talk(Rhosyn, &[
                You("He has told them. All of it."),
                Them("I was there. They stood in the rain and watched a stag turn brown. Nobody said a word. And then somebody laughed."),
                You("And then?"),
                Them("Then everybody did. I have served this city for ninety autumns. I did not know that it could."),
            ])],
            To::End(0),
        ),
        stage_to(
            "Maerion will go on painting. Rhosyn in the Warden's Lodge wants to know how many stags she has to count.",
            &[Talk(Rhosyn, &[
                You("There will be nine white stags next spring as well."),
                Them("I see. Then I shall count nine. And what do I say when it rains?"),
                You("That they do not like the rain."),
                Them("You would make a good elf. That was not meant as praise."),
            ])],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Brown stags graze in front of the gate of Elarion now. Children feed them apples. Nobody counts them, and the city is still standing.",
            150,
            260,
        ),
        ending(
            "Nine white stags were counted in spring. When it rains, the people of Elarion stay at home and draw the curtains. If you ask them why, they praise the curtains.",
            90,
            200,
        )
        .with(WeaponId::FrostwoodBow),
    ],
    ..SIMPLE
};

pub const PLUM_BUTTON_AND_MAGISTRATE: Quest = Quest {
    title: "Plum, Button and Magistrate",
    genre: Genre::Hunt,
    giver: Tibbald,
    level: 4,
    offer: &[
        Them(
            "There is no honey. The bears have had it. And the hives. And last week, two fingers of the man who was guarding the hives.",
        ),
        You("I can take care of bears."),
        Them(
            "I know. That is why I am asking you, and not the guard. They would make a feast of it. I raised those three with a bottle. Plum, Button and Magistrate. They go up to people because I taught them that people are nice.",
        ),
    ],
    accept: "I will be quick about it.",
    stages: &[
        stage(
            "Three bears that Tibbald raised by hand have become dangerous. Kill 3 bears and look around their den, Bearclaw Den, north-east of Elarion.",
            &[
                Kill(Bear, 3),
                look(
                    "Look around Bearclaw Den",
                    Clue::Sack,
                    At(BearclawDen, (-2, -1)),
                    "Between the bones lies a child's blanket, chewed soft, with 'Button' stitched into one corner. The empty honey pots stand side by side along the rock. Not one of them is broken.",
                ),
            ],
        ),
        stage(
            "The bears are dead. Tell Tibbald at the market of Elarion.",
            &[Talk(
                Tibbald,
                &[
                    You("It is done. It was quick."),
                    Them(
                        "Who came first? No, do not tell me. Magistrate. He always had to be the first.",
                    ),
                    You("They had put the pots in a row."),
                    Them(
                        "I taught them that too. Here, take the money. It is for the last good honey, from the year when they were small. I do not want to buy bread with it.",
                    ),
                ],
            )],
        ),
    ],
    endings: &[reward(100, 160)],
    ..SIMPLE
};
