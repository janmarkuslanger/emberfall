//! Around Aldermark, Frosthold, Elarion and the wetlands in the south-west.

use crate::quest::tales::prelude::*;

pub const SIX_BADGES: Quest = Quest {
    title: "Six Badges",
    genre: Genre::Exploration,
    giver: Voss,
    level: 3,
    offer: &[
        Them(
            "You look like somebody who still walks on purpose. I was in the Seventh Watch. Seven of us rode out with the soldiers' pay last autumn. One came back. I drink his share, too.",
        ),
        You("What happened?"),
        Them(
            "The dead happened. Out on the Old Battlefield. My knee is no good any more, and there are six badges lying in the mud with names on them. Six families got a letter. I want them to get something they can hold.",
        ),
        You("You want me to bring the badges home."),
        Them(
            "I want us to. I am slow, but I make a decent soup. You dig, I cook, and nobody has to be alone out there.",
        ),
    ],
    accept: "Then let us bring them home.",
    stages: &[
        stage(
            "Voss, the last man of the Seventh Watch, wants to bring home the badges of his six comrades. Search the Old Battlefield, north-east of Aldermark.",
            &[
                find(
                    "Look for the badges",
                    Clue::Glint,
                    At(OldBattlefield, (-3, -2)),
                    "Three badges in the mud, close together. The straps have not rotted and have not torn. Somebody has cut them, each with a single stroke.",
                    SeventhBadges,
                ),
                look(
                    "Look at the bones",
                    Clue::Bones,
                    At(OldBattlefield, (3, 2)),
                    "Three men, side by side. They were sitting when they died. The wounds are in the back. One of them still has a spoon in his hand.",
                ),
            ],
        ),
        stage(
            "Three of the six are found. Voss has caught up with you and lit a fire on the battlefield. Talk to him.",
            &[Talk(
                VossAtField,
                &[
                    Them(
                        "Sit. Barley and bacon. Ulli used to say that my soup was the only reason not to desert.",
                    ),
                    You("They were sitting when they died. And the straps were cut."),
                    Them(
                        "The dead come quietly. And I cut those straps myself, that night. I wanted to take them with me. Then I heard something and ran. I am not proud of it.",
                    ),
                    You("Where are the other three?"),
                    Them(
                        "They ran for the Weeping Cave, north of here, with the chest. But go and see Hesse first, at Highcroft Farm. Ulli's widow. I cannot look her in the face. Eat up. You have to keep your strength.",
                    ),
                ],
            )],
        ),
        stage(
            "Voss cannot bring himself to face Hesse, the widow of his friend Ulli. She lives at Highcroft Farm, north-west of Aldermark.",
            &[Receive(
                Hesse,
                &[
                    You("This was your husband's. I am travelling with Voss, from his company."),
                    Them(
                        "Voss? With the knee? He sent me money all winter. Without a word, just the coins in a cloth. Ulli always said that he was the kindest of them.",
                    ),
                    You("He says that he cannot face you."),
                    Them(
                        "Then tell him that I would like to thank him. And show him this. It is Ulli's last letter. I cannot make sense of the end, but perhaps Voss can.",
                    ),
                ],
                UlliLetter,
            )],
        ),
        stage(
            "The other three of the Seventh fled into the Weeping Cave, north of the Old Battlefield, with the pay chest. Find them.",
            &[
                Fight(
                    "Get past the dead in the cave",
                    Cave(WeepingCave, 3),
                    &[Wight, Wight],
                ),
                look(
                    "Examine the pay chest",
                    Clue::Box,
                    Cave(WeepingCave, 4),
                    "Empty. The lock has not been broken. It was opened with the key, and the key is still in it. Three men lie in front of it. Two have cuts on their hands. They saw it coming.",
                ),
                find(
                    "Search the sergeant",
                    Clue::Body,
                    Cave(WeepingCave, 5),
                    "The sergeant crawled in here to write. The roll book of the Seventh lies under him, with the last three badges. The last page is written in the dark, across the lines.",
                    SeventhRollBook,
                ),
            ],
        ),
        stage(
            "You have all six badges, and a roll book with a last page. Read it before you go outside: Voss is waiting at the entrance of the cave, with soup.",
            &[Decide(
                VossInCave,
                &[
                    Them(
                        "There you are. I was getting worried. I did not like the sound of it in there. Here, it is still hot. Did you find all of them?",
                    ),
                    You("All six."),
                    Them(
                        "And was there anything else? Something written, maybe? The sergeant was always scribbling. You have gone quite pale. Sit down. Eat.",
                    ),
                ],
                &[
                    reply(
                        "They were eating, too. I have read the book, Voss.",
                        "Ah. I hoped so much that it would be somebody who cannot read. I really did like you. That was not a lie. I liked them as well.",
                        To::Stage(5),
                    ),
                    reply(
                        "Nothing but badges. Let us go home, I will eat on the way.",
                        "Nothing written. Well, well. Then he died quicker than I thought. I will go ahead and tell the city that we have them all. You are a good friend.",
                        To::Stage(7),
                    ),
                    reply(
                        "The dead are behind me, and I am frozen. Give me a bowl.",
                        "That is right. Sit with your back to the wind. There. They all said that it tasted a little different that night, and every one of them finished the bowl.",
                        To::Stage(10),
                    ),
                ],
            )],
        ),
        stage_to(
            "Voss has put down the ladle and drawn his sword. He stands between you and the way out.",
            &[Betrayal(VossInCave, TurnedBlade, &[], Surrender)],
            To::Stage(11),
        ),
        stage_to(
            "It is over with Voss. Hesse at Highcroft Farm still believes that he was the kindest of them.",
            &[Talk(
                Hesse,
                &[
                    You(
                        "The money in the cloth was the pay of the Seventh. Voss killed them for it. Ulli, too.",
                    ),
                    Them(
                        "I bought seed with it. And shoes for the little one. He asked in the last cloth if the shoes fit.",
                    ),
                    You("It is over."),
                    Them(
                        "He was sorry, then. All winter long. I did not know that somebody can be sorry and do nothing about it. Leave me the badge. And take the money, I cannot have it in the house.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Voss believes that you know nothing. Warn Hesse at Highcroft Farm and show her the roll book before you meet him in Aldermark.",
            &[Hand(
                Hesse,
                &[
                    You("Read the last page. I am sorry."),
                    Them(
                        "He asked if the shoes fit. Last week, in the cloth. He wrote: do the shoes fit.",
                    ),
                    You("He is in Aldermark and feels safe. I am going to him now."),
                    Them(
                        "Then I will read this page aloud at the gate. To every one of the watch. He shall hear it coming towards him. He shall have time to put down his spoon.",
                    ),
                ],
                SeventhRollBook,
            )],
        ),
        stage(
            "The watch of Aldermark knows the last page of the roll book by now. Voss is waiting for you where you first met him, and he has heard the voices as well.",
            &[Betrayal(Voss, TurnedBlade, &[], Death)],
        ),
        stage_to(
            "Voss died in front of the whole watch. Hesse has come as far as Highcroft's fence to hear it.",
            &[Talk(
                Hesse,
                &[
                    You("He drew on me when he heard them read."),
                    Them(
                        "The captain was here. They will put up a stone with six names. They asked me if it should say how. I said yes. In large letters.",
                    ),
                ],
            )],
            To::End(1),
        ),
        stage_to(
            "The soup was not only soup. Your hands are heavy, Voss has drawn his sword, and something that smelled the food has come up from below.",
            &[Betrayal(
                VossInCave,
                TurnedBlade,
                &[Wight, Wight],
                Surrender,
            )],
            To::Stage(11),
        ),
        stage(
            "Voss is on his knees and has thrown his sword away. Decide what happens to him.",
            &[Decide(
                VossInCave,
                &[
                    Them("Enough. Enough. My knee. It really is bad, that was never a lie."),
                    You("They gave you their bowls, and you counted them."),
                    Them(
                        "I have counted them every night since. Six. Listen, half of it is still there. Nobody has to know. You could be a kind person as well, all winter long.",
                    ),
                ],
                &[
                    reply(
                        "You will read the last page aloud, at the gate, yourself.",
                        "Aloud. With the names. Yes. I know them by heart, I shall not even need the book.",
                        To::Stage(6),
                    ),
                    reply(
                        "Ulli had no time to ask for anything, either.",
                        "No. He only asked if there was any bacon left. Make it quick, then. I made it quick.",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Six badges hang in six kitchens. Hesse gave the last of the coins to the temple. The shoes still fit.",
            180,
            260,
        ),
        ending(
            "The stone of the Seventh stands at the gate of Aldermark. Soldiers touch it when they ride out, and they bring their own soup.",
            210,
            290,
        ),
    ],
    ..SIMPLE
};

pub const THE_MAN_WITH_THE_WHITE_DOG: Quest = Quest {
    title: "The Man with the White Dog",
    genre: Genre::Bounty,
    giver: Isgrim,
    level: 4,
    offer: &[
        Them(
            "You read tracks? Good. I read people, and it gets me nowhere up here. I am looking for a man with a white dog. Runolf. He burnt down a house with a family in it. Four people. The little one was hiding under the bed.",
        ),
        You("And nobody else is looking for him?"),
        Them(
            "Everybody did, for a month. Then the snow came. I do not stop for snow. I have walked after him for two winters. Look at my boots.",
        ),
        You("What is he to you?"),
        Them(
            "The last thing I have to do. Find him for me. Do not touch him, he is quick with his tongue. Just find out where he sleeps, and I will do the rest.",
        ),
    ],
    accept: "I will find him.",
    stages: &[
        stage(
            "Isgrim has been hunting Runolf, a man with a white dog, for two winters. Ask Ashild at Crow's Rest, south-west of Frosthold, who sold him bread, and show her the warrant.",
            &[
                Receive(
                    Isgrim,
                    &[
                        You("Do you have anything that I can show people?"),
                        Them(
                            "The warrant. Signed and sealed. Take it, I know it by heart. And be kind to them. People talk when one is kind.",
                        ),
                    ],
                    RunolfWarrant,
                ),
                Talk(
                    Ashild,
                    &[
                        You("I am looking for a man with a white dog."),
                        Them(
                            "He comes every new moon. He pays too much and looks at the door. The dog lies down in front of my children as if somebody had told it to.",
                        ),
                        You("He has killed children."),
                        Them(
                            "Has he? Mine have put a wreath on his dog, and he wept. He went towards Frostfang Den, north of here. I hope that I have not just done something wrong.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Runolf went towards Frostfang Den, north of Crow's Rest. Follow his trail.",
            &[
                Fight(
                    "Drive off the wolves on the trail",
                    At(FrostfangDen, (-2, -4)),
                    &[Wolf, Wolf],
                ),
                look(
                    "Examine the camp",
                    Clue::Ashes,
                    At(FrostfangDen, (3, -3)),
                    "A fire, three days old. He slept sitting up, with his back to the rock and his face to the path. Somebody who hunts sleeps differently. In the ash lies a toy, carved halfway and then burnt.",
                ),
                find(
                    "Look at what hangs in the thorns",
                    Clue::Glint,
                    At(FrostfangDen, (-3, 2)),
                    "A dog's collar. A name is stitched into it in clumsy letters, by a child: SNOW. On the inside somebody has added a place: 'Frostvein. If I am lost, bring me there.'",
                    SnowCollar,
                ),
            ],
        ),
        stage(
            "The collar names the Frostvein Cavern, north-east of Frosthold. Somebody is living there.",
            &[Talk(
                Runolf,
                &[
                    You("Runolf."),
                    Them(
                        "You have the collar. So she is dead, or she has found a better master. Sit down. Or stand, if that is how he wants it. How much does he pay?",
                    ),
                    You("You burnt down a house with four people in it."),
                    Them(
                        "It was my house. They were my four. I came back from the traps and saw a man standing in front of the fire, warming his hands. He saw me as well. Since then, he has been looking for me.",
                    ),
                    You("The warrant names you."),
                    Them(
                        "He wrote it himself. Look at the day on it. He had it with him when he came. He always has one with him. That is how he gets his work.",
                    ),
                ],
            )],
        ),
        stage(
            "Runolf and Isgrim tell the same story, each about the other. You still have the warrant. Read it again and decide what to do with Runolf.",
            &[Decide(
                Runolf,
                &[Them(
                    "Well? I am tired. I have carved the same horse eleven times, and each time I get to the legs and cannot go on. Do whatever you came to do.",
                )],
                &[
                    reply(
                        "Stay here. I will tell him that the cave was empty.",
                        "You did not hide your tracks. Nobody does when they are on the right side. Listen. That is not your horse out there.",
                        To::Stage(4),
                    ),
                    reply(
                        "You can tell that to a judge. Come with me.",
                        "A judge. Yes. I would like that, somebody writing it down. You go first. I would like to see the sky before I see him.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage(
            "Somebody has followed your tracks. Isgrim is standing in the first chamber of the cavern.",
            &[Talk(
                IsgrimInCave,
                &[
                    Them(
                        "I knew you were the right one. Two winters, and you need three days. People talk to you. To me, they only ever say what I already know.",
                    ),
                    You("The warrant is older than the fire, Isgrim."),
                    Them(
                        "Is it? I am careless with dates. It was a small matter. Somebody wanted the land, and somebody has to light the fire. I have a good name, you know. I have never left anybody over. And now there are two of you.",
                    ),
                ],
            )],
        ),
        stage_to(
            "Isgrim never meant to leave a witness, and that includes you.",
            &[Betrayal(IsgrimInCave, TurnedArcher, &[], Flight)],
            To::Stage(10),
        ),
        stage_to(
            "Isgrim is dead, and Runolf is alive. He is standing between the houses of Crow's Rest, in daylight. Talk to him.",
            &[Talk(
                RunolfAtCrowsRest,
                &[
                    You("He will not look for you any more."),
                    Them(
                        "No. It is so quiet. I have listened for his step for so long that I do not know what else one listens for.",
                    ),
                    You("What will you do?"),
                    Them(
                        "There are two children at Crow's Rest who have made a wreath for my dog. I think I will carve a horse. With legs.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Runolf has come along without a word. Isgrim is already waiting in the first chamber. He has followed your tracks.",
            &[Talk(
                IsgrimInCave,
                &[
                    Them(
                        "There he is. Look at me, Runolf. I had forgotten your face, can you imagine? All this time I have been chasing a dog.",
                    ),
                    You("He is going before a judge."),
                    Them(
                        "He is not. There. It is quicker like this, he did not even lift his hands. Do not look at me like that. You brought him to me. You even walked in front of him.",
                    ),
                    You("You did not need to do that."),
                    Them(
                        "I did. He saw me. And now you have seen me, too. I am sorry. You find people so well.",
                    ),
                ],
            )],
        ),
        stage(
            "Runolf lies dead between you and Isgrim, and Isgrim has put the next arrow on the string.",
            &[Betrayal(IsgrimInCave, TurnedArcher, &[], Death)],
        ),
        stage_to(
            "You led the murderer to his last witness. Tell Ashild at Crow's Rest. Her children will ask.",
            &[Talk(
                Ashild,
                &[
                    You(
                        "The man with the white dog is dead. He was innocent. I led the other one to him.",
                    ),
                    Them(
                        "I told you which way he went. So we both did. The dog came back last night. It is lying in front of the door.",
                    ),
                    You("Her name is Snow."),
                    Them(
                        "I know. He told the children. I shall tell them that he sent her on ahead.",
                    ),
                ],
            )],
            To::End(1),
        ),
        stage(
            "Isgrim has run, and he is bleeding. The tracks lead to Crow's Rest, where Ashild told you about the man with the dog. Runolf is coming with you.",
            &[Decide(
                IsgrimAtCrowsRest,
                &[
                    Them(
                        "Not one step closer. The baker and I are just having a talk. She has a knife at her throat, so she mostly listens. Is that you, Runolf? You have grown old.",
                    ),
                    You("Let her go. She has never seen you before."),
                    Them(
                        "She has now. Do you see how it goes? It never ends, one always leaves somebody over. A horse and one night. Then she can go on baking.",
                    ),
                ],
                &[
                    reply(
                        "Take the horse. Let her go.",
                        "You are a reasonable person. I will remember your face. I remember all of them.",
                        To::End(2),
                    ),
                    reply(
                        "Look at me, Isgrim. Only at me. Nobody is standing behind you.",
                        "What a cheap old... Runolf! Get your hands off me! Where is the knife?",
                        To::Stage(11),
                    ),
                ],
            )],
        ),
        stage_to(
            "Runolf has torn the knife from Isgrim's hand, and Ashild is free. Isgrim still has his bow.",
            &[Betrayal(IsgrimAtCrowsRest, TurnedArcher, &[], Death)],
            To::Stage(6),
        ),
    ],
    endings: &[
        ending(
            "On new moon, a man comes to Crow's Rest and pays too much for his bread. He does not look at the door any more.",
            170,
            320,
        ),
        ending(
            "In the saddlebag of Isgrim, there were nineteen warrants. All sealed, and none of them dated yet.",
            220,
            300,
        ),
        ending(
            "Ashild bakes with the door bolted now. Runolf has moved on again, in the night. Somewhere there is a manhunter with a good horse, and he remembers two faces.",
            120,
            220,
        ),
    ],
    company: &[ally(
        Runolf,
        10,
        11,
        &[
            "He is bleeding on the left. He will want to rest where it is warm.",
            "Ashild leaves her door open when she bakes. I told her not to.",
            "If he looks at you, keep him talking. He likes to be listened to.",
        ],
    )],
    ..SIMPLE
};

pub const THE_SEAL_AND_THE_CANDLE: Quest = Quest {
    title: "The Seal and the Candle",
    genre: Genre::Intrigue,
    giver: Erhard,
    level: 5,
    offer: &[
        Them(
            "Do not turn around at once. Somebody on the council is selling our patrol routes to the highwaymen. Nineteen dead since spring. I have known each of them by name, that is what my office is for.",
        ),
        You("Why are you telling me?"),
        Them(
            "Because you belong to nobody. In this city that is the highest praise. I have a suspicion, and I hate it. Mathilda, my clerk. I taught her to write when she was seven.",
        ),
        You("And if it is her?"),
        Them(
            "Then I want to hear it from somebody who has no reason to lie to me. Be fair to her. Promise me that.",
        ),
    ],
    accept: "I will be fair to her.",
    stages: &[
        stage(
            "Councillor Erhard fears that his own clerk Mathilda sells the patrol routes to the highwaymen. Talk to her in Aldermark, and look at the place where she leaves her letters, in the wall by the gate.",
            &[
                Talk(
                    Mathilda,
                    &[
                        You("You work for Councillor Erhard?"),
                        Them(
                            "For eleven years. He is the only one who says good morning to the clerks. He paid for my mother's funeral. If you need something from him, ask after his roses.",
                        ),
                        You("Who gets to see the patrol routes?"),
                        Them(
                            "He writes them, I copy them, the captain gets them. Three people. I have done that sum as well, you know. I do it every night, and I never like what comes out.",
                        ),
                    ],
                ),
                look(
                    "Look into the gap in the wall",
                    Clue::Papers,
                    At(Aldermark, (-9, -35)),
                    "A gap behind a loose stone, clean and dry. There are no letters in it, but a drop of wax. Green. Next to it, somebody has carved an arrow and a tree, so that even a stranger could not miss it.",
                ),
            ],
        ),
        stage(
            "An arrow and a tree at the secret letterbox point to the Woodcutter's Cabin, west of Aldermark. Search it.",
            &[find(
                "Search the area around the cabin",
                Clue::Box,
                At(WoodcuttersCabin, (3, -3)),
                "A tin under the chopping block. In it are four letters to the highwaymen with the routes of the patrols. It is Mathilda's handwriting, and the council's own green wax. It was not hard to find at all.",
                GreenWaxLetters,
            )],
        ),
        stage(
            "Four letters in Mathilda's hand, sealed with the council's green wax. Bring them to Erhard.",
            &[Hand(
                Erhard,
                &[
                    You("I am sorry. It is her handwriting."),
                    Them(
                        "Give me a moment. She used to dot her letters with little stars. I had to forbid it. So. Thank you. The guard is already on its way.",
                    ),
                    You("Already?"),
                    Them(
                        "One hopes for the best, and prepares. Here, for your trouble. And come and eat with me when this is over. I have very few people left whom I can trust.",
                    ),
                ],
                GreenWaxLetters,
            )],
        ),
        stage(
            "Mathilda has been arrested and is to hang in three days. She asks to speak to you, in the barracks of Aldermark.",
            &[Talk(
                MathildaInCell,
                &[
                    Them(
                        "You were kind to me. I thought that I would ask the kind one. What day was on the letters?",
                    ),
                    You("The first of them was from the day of the spring market."),
                    Them(
                        "And the wax was green? All four? We sealed in red until midsummer. I ordered the green myself, because the red had run out. In spring, there was not a crumb of green wax in this city.",
                    ),
                    You("So they were written later. By somebody who did not think of it."),
                    Them(
                        "By somebody who does not have to buy the wax. He taught me to write. Of course he can write like me. There is a man at Oakhill Farm, Nickel. He carries letters for the councillor, and he drinks.",
                    ),
                ],
            )],
        ),
        stage(
            "Mathilda says that there was no green wax in the city in spring, and yet the letters are sealed with it. Find Nickel, a messenger who drinks, at Oakhill Farm south-east of Aldermark.",
            &[Talk(
                Nickel,
                &[
                    You("You carry letters for Councillor Erhard. To whom?"),
                    Them(
                        "To a tree. I put them under a tree and go away. I have got a wife who wants me back alive, so I do not look who comes.",
                    ),
                    You("A woman is going to hang for it."),
                    Them(
                        "The clerk? She gives me gingerbread. Oh, hell. He said that it was about roses. He said, 'Nickel, tell them nineteen is enough, we need somebody to blame now.' And that he had found somebody honest to bring it to light.",
                    ),
                    You("When do you meet him next?"),
                    Them(
                        "I do not. You do. He told me to send you to Hangman's Oak, west of the city, for a supper among friends. There were two men with him. They did not look hungry.",
                    ),
                ],
            )],
        ),
        stage(
            "You have heard what Nickel had to say. Erhard is expecting you for a supper at Hangman's Oak, west of Aldermark. He does not know whom you have talked to.",
            &[Decide(
                ErhardAtOak,
                &[
                    Them(
                        "You came! I feared that you might have second thoughts. Roast pheasant. I asked these gentlemen to keep the wolves away from us. Sit, sit. How is our poor Mathilda?",
                    ),
                    You("She has asked me about the colour of the wax."),
                    Them(
                        "The wax. Eleven years of training, and in the end I am undone by my own good pupil. I am proud of her, truly. Well. You found the letters. Everybody saw you do it. So we hang on the same rope, you and I. What does your silence cost?",
                    ),
                ],
                &[
                    reply(
                        "Nineteen dead, and you knew each of them by name.",
                        "Of course I did. How else would I have known which of them nobody would miss? Gentlemen. It was the wolves, as agreed.",
                        To::Stage(6),
                    ),
                    reply(
                        "Four hundred. And I never want to see you again.",
                        "There it is. I was beginning to be afraid of you. Count it, please. You will see that honest people are always the cheapest.",
                        To::End(1),
                    ),
                ],
            )],
        ),
        stage_to(
            "Erhard has raised his glass, and his two gentlemen have got up from the table.",
            &[Betrayal(
                ErhardAtOak,
                TurnedBlade,
                &[Bandit, BanditArcher],
                Surrender,
            )],
            To::Stage(8),
        ),
        stage_to(
            "Erhard will not sell anybody any more, and his own wax proves the rest. Bring the news to Mathilda in the barracks of Aldermark.",
            &[Talk(
                MathildaInCell,
                &[
                    You("You are free. He would have let you hang, and me along with you."),
                    Them(
                        "He paid for my mother's funeral. I have been sitting here and doing that sum as well. It was two weeks after the first patrol.",
                    ),
                    You("I am sorry that I believed the letters."),
                    Them(
                        "They were very good letters. And you came back to ask. Most people are only fair once. They want me to take over his office. First of all, I am going to dot every single letter with a star.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Erhard is sitting on the ground next to his overturned table, an old man with wine on his collar. Decide what happens to him.",
            &[Decide(
                ErhardAtOak,
                &[
                    Them(
                        "Stop. Please. I am sixty-eight. I have never in my life been hit by anybody, can you imagine? One does not know what to do with one's hands.",
                    ),
                    You("There is a pen on your table."),
                    Them(
                        "You want it in writing. Of course. Or you go and say that it was the wolves. You would be a councillor within the year, I would see to it. Consider it. I am so very good at funerals.",
                    ),
                ],
                &[
                    reply(
                        "Write. All nineteen names. And in your own handwriting, this time.",
                        "My own. I am not sure that I still have one. Give me the ink. The red, please. Let it at least be correct.",
                        To::Stage(7),
                    ),
                    reply(
                        "It was the wolves, as agreed.",
                        "Ah. You have learned that from me, too. I really am a good teacher.",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "The council of Aldermark seals in red again. Under every decree, there is a name with little stars above it.",
            260,
            380,
        ),
        ending(
            "Mathilda was hanged on a Thursday. Councillor Erhard wept and was comforted by everybody. The patrols are safer now. He has no reason to sell them any more.",
            400,
            120,
        ),
    ],
    road: &[meet(
        4,
        Attack(
            "Two men have been behind you ever since the city gate",
            &[Bandit, BanditArcher],
        ),
    )],
    ..SIMPLE
};

pub const THE_LAST_PUPIL: Quest = Quest {
    title: "The Last Pupil",
    genre: Genre::Exploration,
    giver: Ilmarin,
    level: 6,
    offer: &[
        Them(
            "You carry your weapon as if it belonged to somebody else. Forgive me. I was a master of arms, and it is like a cramp. I see shoulders and want to straighten them.",
        ),
        You("Can you teach me something?"),
        Them(
            "I have sworn to take no more pupils. But I am old, even for an elf, and there is one lesson that I have never managed to teach to the end. It takes patience. And somebody who comes back.",
        ),
        You("What does it cost?"),
        Them("You will have to trust me. That is the whole price. Most people find it too high."),
    ],
    accept: "Teach me, master.",
    stages: &[
        stage(
            "Ilmarin of Silverbough, once a master of arms, will teach you. The first lesson: quick things. Kill 4 spiders, for example in Whisperroot Cave.",
            &[Kill(Spider, 4)],
        ),
        stage(
            "You have learned the first lesson. Return to Ilmarin in Silverbough.",
            &[Talk(
                Ilmarin,
                &[
                    Them(
                        "You let the last one come to you. Good. The one before you always ran after them.",
                    ),
                    You("The one before me?"),
                    Them(
                        "Seven before you. I was very fond of them. You hold your left hand like Aelar. Eat something. You have lost weight since you came to me, and I do not like that.",
                    ),
                    You("What is the second lesson?"),
                    Them(
                        "Stillness. Go to the Mirror Pool, north-west of here, and look at yourself until you no longer want to win. Then fetch my old practice blade from the Amber Barrow in the south. It is time that you held it.",
                    ),
                ],
            )],
        ),
        stage(
            "The second lesson is stillness. Look into the Mirror Pool, north-west of Elarion, and fetch the practice blade from the Amber Barrow, south of Silverbough.",
            &[
                look(
                    "Look into the Mirror Pool",
                    Clue::Glint,
                    At(MirrorPool, (2, -2)),
                    "You stand still until the water does. For a moment you see yourself holding your sword exactly the way he does. Then a leaf falls, and behind your reflection there is nobody.",
                ),
                find(
                    "Look for the practice blade",
                    Clue::Glint,
                    At(AmberBarrow, (3, -6)),
                    "A wooden sword, dark with sweat and polished by many hands. Seven names have been burnt into the blade. The last one is Aelar. Below it the wood is freshly planed, with room for one more.",
                    PracticeBlade,
                ),
            ],
        ),
        stage(
            "Seven names are burnt into the practice blade. One of them is Aelar. Aelar's mother Sirael lives in Hollowmere, far to the south of Silverbough.",
            &[Talk(
                Sirael,
                &[
                    You("Did Aelar learn from Ilmarin?"),
                    Them(
                        "Twenty years ago. My child wrote to me every week. How good the master was. That he sat at the bed when there was a fever. Then the letters stopped, and he came himself. On foot. He had carried him all the way.",
                    ),
                    You("How did Aelar die?"),
                    Them(
                        "In practice. He said so, and he wept so much that I comforted him. He comes every autumn. He brings me firewood. I have never asked why the wound was in front, and so deep.",
                    ),
                    You("Where is he buried?"),
                    Them(
                        "In the Fallen Sanctum, north of Elarion, where all of them lie. He wanted it so. He said, 'they should not be alone among strangers'.",
                    ),
                ],
            )],
        ),
        stage(
            "Ilmarin's seven pupils lie in the Fallen Sanctum, north of Elarion. Have a look at their graves.",
            &[
                look(
                    "Look at the graves",
                    Clue::Bones,
                    At(FallenSanctum, (-3, -5)),
                    "Seven swords in seven mounds, twenty years between each and the next. They are well cared for. At the end of the row, an eighth grave has been dug. It is your length.",
                ),
                find(
                    "Read the stone in the middle",
                    Clue::Papers,
                    At(FallenSanctum, (4, -3)),
                    "There is a page pressed beneath the stone, in a fine old hand, copied again and again over the centuries. The last copy is not yet dry.",
                    OathOfTheBlade,
                ),
            ],
        ),
        stage(
            "Seven graves, an eighth that is still empty, and an oath. Read it. Ilmarin has come to the sanctum for the third lesson.",
            &[Decide(
                IlmarinAtSanctum,
                &[
                    Them(
                        "So you have read it. Aelar did not. I told him in the last moment, and I have been ashamed ever since. You I wanted to find out. You are the best that I have ever had.",
                    ),
                    You("You sat at his bed when he had a fever."),
                    Them(
                        "And I would sit at yours. I do not pretend. It only works if I love them, do you understand? That is what the oath is made of. Every time, I hope to lose. But I am very good.",
                    ),
                ],
                &[
                    reply(
                        "Then show me the last lesson.",
                        "Shoulders down. Left hand higher. Yes. Exactly like that. Do not hold back, please, I would notice.",
                        To::Stage(6),
                    ),
                    reply(
                        "No. I am putting my weapon down. Aelar's mother should hear this.",
                        "Pick it up. Please, pick it up. It has to be a fight, or it is only... She is here? You have brought her here?",
                        To::Stage(7),
                    ),
                ],
            )],
        ),
        stage_to(
            "Ilmarin has saluted you and drawn his blade. This time, he does not stop before the blow lands.",
            &[Betrayal(IlmarinAtSanctum, TurnedBlade, &[], Surrender)],
            To::Stage(9),
        ),
        stage_to(
            "Sirael has followed you to the sanctum. She has been standing among the graves the whole time.",
            &[Talk(
                SiraelAtSanctum,
                &[
                    Them(
                        "Twenty winters of firewood. I always thought, how lonely this man must be. Look at me, Ilmarin. No, not at the ground. You have taught them all to look.",
                    ),
                    You("He has dropped his sword."),
                    Them(
                        "He says that it is getting cold. That it is going very quickly now, without the eighth. He has asked me if he may sit down next to Aelar. I have said yes. I do not know why. Would you stay with us until it is over?",
                    ),
                ],
            )],
            To::End(1),
        ),
        stage_to(
            "Ilmarin is dead. He smiled at the end. Bring the news to Sirael in Hollowmere.",
            &[Talk(
                Sirael,
                &[
                    You(
                        "He killed them. Aelar, and all the others. He would have killed me as well.",
                    ),
                    Them(
                        "And he comes every autumn. He has such cold hands, I have even knitted him gloves.",
                    ),
                    You("He said that he always hoped to lose."),
                    Them(
                        "Then he could have let himself lose. Once. It would have been enough for me, once. Did you bury him?",
                    ),
                    You("In the eighth grave."),
                    Them("That is right. They should not be alone among strangers."),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Ilmarin has let go of his sword, for the first time in a hundred and forty years. He is kneeling among the graves. Decide how the lesson ends.",
            &[Decide(
                IlmarinAtSanctum,
                &[
                    Them(
                        "There. There it was, the opening. Did you see it? I have waited for somebody to see it for a hundred and forty years. And now you stop.",
                    ),
                    You("You have lost, master."),
                    Them(
                        "Not yet. The oath does not know mercy, it only knows swords. Finish it, please. Shoulders down. It is the only thing that I still have to teach you.",
                    ),
                ],
                &[
                    reply(
                        "Shoulders down. Left hand higher.",
                        "Yes. Exactly like that. You are the best that I have ever...",
                        To::Stage(8),
                    ),
                    reply(
                        "No. You have until morning, and it is a long way to Hollowmere. Go and tell her.",
                        "Without a fight? That was never... I will be so old when I get there. She will not recognise me. Yes. Perhaps it is better if she does not have to recognise me.",
                        To::End(2),
                    ),
                ],
            )],
        ),
    ],
    endings: &[
        ending(
            "Eight mounds, eight swords. Yours is the only name on the practice blade that is not on a grave.",
            200,
            460,
        ),
        ending(
            "In the morning, there was only a very old man's coat next to Aelar's grave, and a pair of knitted gloves. Sirael took the gloves back home with her.",
            200,
            480,
        ),
        ending(
            "He did get there. Sirael opened the door to a man of a hundred years, and then of two hundred, and he told her all seven names before he sat down. There was firewood enough for the whole winter.",
            200,
            500,
        ),
    ],
    road: &[meet(
        4,
        Runner(
            Sirael,
            &[
                Them(
                    "Wait! Wait, please. I am not used to running. You asked me how he died. In twenty years, nobody has asked me that, and now I cannot stop.",
                ),
                You("Go home. I will come and tell you."),
                Them(
                    "People have always come and told me. I am going to follow you. You do not have to wait for me, I know the way. I have only never walked it to the end.",
                ),
            ],
        ),
    )],
    ..SIMPLE
};

pub const THE_HANDS_OF_SISTER_CLEMENCE: Quest = Quest {
    title: "The Hands of Sister Clemence",
    genre: Genre::Mystery,
    giver: Clemence,
    level: 5,
    offer: &[
        Them(
            "Wash your hands before you touch anything. Good. Now you may say good morning. Forgive me, I have not slept since Sunday. Eleven people in Reedham have the fever, and I have two hands.",
        ),
        You("Is nobody helping you?"),
        Them(
            "They would like to. But then they lie down as well. I came here for one night, three months ago. One does not leave when people hold on to one's sleeve.",
        ),
        You("What do you need?"),
        Them(
            "Red moss, from Leech Hollow in the south-east. And somebody who says to old Bettris that it will be all right. She does not believe me any more, and it hurts me more than it should.",
        ),
    ],
    accept: "You shall have both.",
    stages: &[
        stage(
            "A fever is raging in Reedham, and Sister Clemence is nursing the sick all by herself. Get red moss from Leech Hollow, south-east of Reedham, and comfort old Bettris in the village.",
            &[
                look(
                    "Cut red moss",
                    Clue::Plant,
                    At(LeechHollow, (-3, -2)),
                    "It grows on the north side of the stones, and there is plenty of it. Somebody has been cutting it here for a long time, in neat rows. Much longer than three months.",
                ),
                Talk(
                    Bettris,
                    &[
                        You("Sister Clemence says that it will be all right."),
                        Them(
                            "She says so every evening, when she brings the cup. And in the morning, I am worse. On Tuesday, I poured it into the flowers. On Wednesday, I walked as far as the door.",
                        ),
                        You("And the flowers?"),
                        Them(
                            "You are a polite one. You have asked about the flowers. Look at them yourself.",
                        ),
                    ],
                ),
            ],
        ),
        stage(
            "Bettris felt better on the day when she did not drink her medicine. Her flowers are dead. Talk to Clemence in Reedham.",
            &[Receive(
                Clemence,
                &[
                    You("Here is the moss. Bettris has poured away her medicine."),
                    Them(
                        "Oh, Bettris. And then she walked about, I suppose, and now it will be twice as bad tomorrow. It gets a little worse before it gets better. That is the hard part of my work, one is always believed too late.",
                    ),
                    You("You look tired."),
                    Them(
                        "You are the first to say so in three months. Here. I have made a cup for you as well. Drink it tonight, it keeps the fever away. Promise me. I could not bear it if you, too.",
                    ),
                ],
                ClemenceTonic,
            )],
        ),
        stage(
            "Clemence has given you a tonic against the fever. Do not drink it yet. At Saltreed Farm, west of Reedham, the fever is said to be over. Ask how.",
            &[
                Talk(
                    Garrow,
                    &[
                        You("You have had the fever here as well?"),
                        Them(
                            "All summer. Six of us. An angel of a woman nursed us, day and night. My wife died holding her hand. And when she went on to Reedham, we got well. Within a week. We thought that she had carried it off with her.",
                        ),
                        You("Did she look after your well, too?"),
                        Them(
                            "She blessed it. Every morning, before we got up. Why do you ask? Why are you looking at me like that?",
                        ),
                    ],
                ),
                look(
                    "Look at the well",
                    Clue::Glint,
                    At(SaltreedFarm, (4, -5)),
                    "The water is clear now. Something red has dried in the cracks of the rim, in neat little rows, as if somebody had wiped off a spoon there every morning.",
                ),
            ],
        ),
        stage(
            "Many of those who have died of the fever lie in the Bog Graves, far in the west. Look for what they have in common. And let Nolwen at the Eeler's Hut, who knows about herbs, have a look at the tonic.",
            &[
                find(
                    "Look at the newer graves",
                    Clue::Bones,
                    At(BogGraves, (-3, -6)),
                    "Thirty-one little wooden crosses, all carved by the same hand, all with fresh flowers. Between them, wrapped in wax cloth, lies a book. The names in it are not in the order in which people died. They are in the order in which they said thank you.",
                    BookOfThanks,
                ),
                Hand(
                    Nolwen,
                    &[
                        You("Can you tell me what is in this?"),
                        Them(
                            "Honey. Lemon balm. That is nice, somebody has taken trouble. And red moss, enough for a horse. It makes the blood thin and the eyes big. You would have lain down tonight and been very grateful to whoever wiped your forehead.",
                        ),
                        You("Is there a cure?"),
                        Them(
                            "There is. Stop drinking it. And for the worst of them, charcoal and salt. Where is she now?",
                        ),
                        You("In Reedham. She goes to the Sunken Abbey to pray, they say."),
                        Them("Then hurry. People like that do not stop. They only move house."),
                    ],
                    ClemenceTonic,
                ),
            ],
        ),
        stage(
            "You have the book from the graves, and you know what is in the cup. Clemence is praying at the Sunken Abbey, west of Greywater. Tell her whom you suspect.",
            &[Decide(
                ClemenceAtAbbey,
                &[
                    Them(
                        "You have not drunk it. I can see it in your eyes, they are so awfully clear. And you have found my book. Did you read how beautifully they say it?",
                    ),
                    You("Thirty-one people, Clemence."),
                    Them(
                        "I was nine when my whole village had the fever. I was the only one on her feet. They all looked at me as if I were the sun. And then they got well, and sent me to the pigs again. I have only ever wanted to be needed. Is that so terrible?",
                    ),
                ],
                &[
                    reply(
                        "It ends here. You will never touch a cup again.",
                        "You do not understand. You are ill. You are all so ill. Hold still, it only hurts for a moment.",
                        To::Stage(5),
                    ),
                    reply(
                        "They will need you one more time. Write down the cure.",
                        "One more time. Yes. Yes, I can do that. Here. They must take it all at once, before the night, and they shall know that it comes from me. Promise me that they will know.",
                        To::Stage(7),
                    ),
                    reply(
                        "Somebody is mixing poison into your medicine, sister. Nolwen knew at once what it was.",
                        "Nolwen? She did know it very quickly, did she not? Oh, and I have bought my herbs from her. Go to her, please. Do not let her talk you round. I will go back and sit with them until you come.",
                        To::Stage(10),
                    ),
                ],
            )],
        ),
        stage_to(
            "Clemence has lit the oil in her cup, and she is still speaking softly.",
            &[Betrayal(ClemenceAtAbbey, TurnedMage, &[], Flight)],
            To::Stage(12),
        ),
        stage_to(
            "Clemence is dead. Tell Bettris in Reedham to pour away the cups.",
            &[Talk(
                Bettris,
                &[
                    You("Pour all of it away. It was never a fever."),
                    Them(
                        "I knew it. And do you know what is the worst? I miss her. She used to comb my hair. My own daughter has not done that in forty years.",
                    ),
                    You("She has thirty-one graves behind her."),
                    Them(
                        "I know. I only say what is. Help me up. There are ten cups standing in this village, and I am the only one on her feet.",
                    ),
                ],
            )],
            To::End(0),
        ),
        stage(
            "Clemence has written down a cure and wants Reedham to take it all at once. Before anybody drinks, let Nolwen at the Eeler's Hut read it.",
            &[Talk(
                Nolwen,
                &[
                    You("She has written down the cure. Is it right?"),
                    Them(
                        "Her handwriting is lovely. Salt, yes. Charcoal, yes. And then the root of water hemlock, a handful for each. Nobody would have said anything any more after that. Not even thank you.",
                    ),
                    You("She wanted me to bring it to them."),
                    Them(
                        "Of course she did. They trust you. She is back in Reedham by now, I would wager, with a clean apron, waiting for the evening.",
                    ),
                ],
            )],
        ),
        stage(
            "The cure was meant to kill all of Reedham at once, and by your hand. Clemence is waiting in the village.",
            &[Betrayal(Clemence, TurnedMage, &[], Death)],
        ),
        stage_to(
            "Clemence fell in front of the doors behind which she nursed. Bettris has seen it all. Talk to her.",
            &[Talk(
                Bettris,
                &[
                    Them(
                        "I stood at the window. I saw you come with that paper in your hand, and I thought, now it is our turn.",
                    ),
                    You("I nearly brought it to you."),
                    Them(
                        "But you went and asked somebody first. I have been alive for eighty years, and I can count the people who ask somebody first on this hand. Sit down. I will make the tea. And you may watch me do it.",
                    ),
                ],
            )],
            To::End(1),
        ),
        stage(
            "Clemence suspects Nolwen, the herbalist who recognised the poison. Confront Nolwen at the Eeler's Hut.",
            &[Talk(
                Nolwen,
                &[
                    You("You knew at once what was in the cup. Did you put it there?"),
                    Them(
                        "I told you to stop drinking it! Is that what one does, when one wants to poison somebody? Who carved the crosses? Who wrote the book? Whose hand is that?",
                    ),
                    You("She said that she would sit with them until I come."),
                    Them(
                        "And you let her go? It is evening. She brings the cups in the evening. Run, you fool.",
                    ),
                ],
            )],
        ),
        stage_to(
            "The cup is empty, and it was the wrong word at the wrong time. Clemence is standing in Reedham with a clean apron and is no longer pretending.",
            &[Betrayal(Clemence, TurnedMage, &[], Death)],
            To::End(2),
        ),
        stage(
            "Clemence has run back to the people who need her. She is in Reedham, and she has got old Bettris by the arm.",
            &[Decide(
                Clemence,
                &[
                    Them(
                        "Quietly, please. This is a sickroom. Bettris and I are just having our cup. Drink, my dear. Are you not going to say thank you?",
                    ),
                    You("Let go of her, Clemence."),
                    Them(
                        "If you come closer, I will tip it up. She is eighty. Nobody will ask. Everybody will only say how good I was to her.",
                    ),
                ],
                &[
                    reply(
                        "Help me, sister. I have drunk it after all. Everything is spinning.",
                        "Oh. Oh, you poor thing. Why did you not say so? Sit down, I am coming. Let me see your eyes... But they are quite clear. You are not ill. You are not ill at all!",
                        To::Stage(13),
                    ),
                    reply(
                        "Put the cup down, or you are dead.",
                        "You see, Bettris, that is how they talk to me. Drink up. All of it. There. Now we are both calm.",
                        To::Stage(11),
                    ),
                ],
            )],
        ),
        stage_to(
            "Clemence has let go of Bettris, and the cup is lying broken on the ground. There is nobody between the two of you any more.",
            &[Betrayal(Clemence, TurnedMage, &[], Death)],
            To::Stage(6),
        ),
    ],
    endings: &[
        ending(
            "Reedham is well again. Nobody there accepts a cup that somebody else has poured, not even at weddings.",
            200,
            380,
        ),
        ending(
            "They burnt the paper in Reedham, and the apron. Bettris has kept the comb.",
            220,
            420,
        ),
        ending(
            "Bettris had drunk her cup, and did not say thank you. She was the thirty-second. The others in Reedham got up again, one after another, within a week.",
            150,
            300,
        ),
    ],
    ..SIMPLE
};
