//! How the hero comes by the permit to travel by waylight.

use super::prelude::*;

pub const THE_OFFICE_OF_WAYS: Quest = Quest {
    title: "The Office of Ways",
    genre: Genre::Exploration,
    giver: Hedwig,
    level: 3,
    offer: &[
        Them(
            "You have walked here. I can tell by the boots. It was not always necessary, you know.",
        ),
        You("How else should I have come?"),
        Them(
            "By light. There is a waylight in each of the eight cities, and all of them were lit from one flame. One stepped into the one and out of the other. People went to Highspire for lunch. And this was the Office of Ways.",
        ),
        You("I see a table."),
        Them(
            "They tore down the office. They forgot the clerk. I still have the stamp, but nobody can tell me why the lights went out. It would be in the register, and that was carried to a cave in the war, with all the other books.",
        ),
    ],
    accept: "I will find your register.",
    stages: &[
        stage(
            "Hedwig is the last clerk of the Office of Ways in Aldermark. She wants to know why the waylights went out. The register of the office was taken to Hollowroot Cave in the war, south of the city.",
            &[
                Fight(
                    "Clear the way to the books",
                    Cave(HollowrootCave, 2),
                    &[Spider, Spider, Spider],
                ),
                find(
                    "Look for the register",
                    Clue::Papers,
                    Cave(HollowrootCave, 4),
                    "Most of the books have become one book, and roots are growing through it. But somebody has wrapped this one in oilcloth and tied a bow around it. It is a child's bow, with one loop too many.",
                    WayRegister,
                ),
            ],
        ),
        stage(
            "You have the Register of Ways. The last line in it has not been finished. Read it, then take it to Hedwig in Aldermark.",
            &[Talk(
                Hedwig,
                &[
                    You(
                        "The last one to go was a warden. Ansbert. He left for Highspire, and nobody has written that he arrived.",
                    ),
                    Them(
                        "I know the hand. He always made the A like a little roof. He said that he would be back for supper.",
                    ),
                    You("You knew him?"),
                    Them(
                        "He was my father. I was seven. I have been told that he fell off a wall, that he had a woman in Saltmere, and that I should stop asking. Nobody ever told me that he was at work.",
                    ),
                    Them("It was lentils, by the way. Take this. The office pays its debts."),
                ],
            )],
        ),
    ],
    endings: &[ending(
        "Hedwig has read the last line of the register eleven times. Under 'arrived', there is still room for one word.",
        100,
        230,
    )],
    ..SIMPLE
};

pub const BACK_FOR_SUPPER: Quest = Quest {
    title: "Back for Supper",
    genre: Genre::Rescue,
    giver: Hedwig,
    requires: &[QuestId::TheOfficeOfWays],
    level: 5,
    offer: &[
        Them(
            "'Departed', it says. Not 'dead', not 'lost'. In my trade, that means that somebody is still on the way.",
        ),
        You("After sixty years?"),
        Them(
            "The light cannot count. He had a hand lamp with him, lit from the same flame. If it still burns, it has to shine through somewhere. And people say that there is a ring in the forest in the west where the moss glows by night.",
        ),
        You("That could be mushrooms."),
        Them("It could. Would you go and ask them?"),
    ],
    accept: "I will go and look for a light.",
    stages: &[
        stage(
            "Hedwig believes that her father is still on his way, sixty years after he stepped into the waylight. Something glows in the Moonlit Ring, in the forest north-east of Pinehollow.",
            &[
                Fight(
                    "Drive off what the light has drawn",
                    At(MoonlitRing, (-3, -3)),
                    &[Wight, Wight, Wolf],
                ),
                look(
                    "Look at what glows",
                    Clue::Glint,
                    At(MoonlitRing, (3, 2)),
                    "It is not the mushrooms. A light hangs over the moss, as if it fell through a door that stands ajar. Below it is the print of a boot, a left one, and it is fresh. There is no right one. Whoever stood here has not finished his step.",
                ),
            ],
        ),
        stage(
            "Somebody is stuck in the light over the Moonlit Ring, in the middle of a step. Ilvane, the archmage in the Lantern Tower of Aldermark, may know how to get him out.",
            &[Talk(
                Ilvane,
                &[
                    You(
                        "A man stepped into a waylight and never came out. I have seen his footprint.",
                    ),
                    Them(
                        "One of the wardens? Hm. The light does not carry anybody. It only makes the way short between you and a place that you remember. Had he ever been where he wanted to go?",
                    ),
                    You("To Highspire? I do not know."),
                    Them(
                        "I do. He had not. So he had a way, and no end to it. Do not pull at him, or you will get half of him. Give him something that he remembers. He will do the rest himself.",
                    ),
                ],
            )],
        ),
        stage(
            "The light only leads to places that one remembers, and Ansbert had never been to Highspire. He needs something that he knows. Ask Hedwig on the market square of Aldermark.",
            &[Receive(
                Hedwig,
                &[
                    You("I need something that he would know again. Anything."),
                    Them(
                        "He never noticed much. He once wore two different shoes for a week. But he would know his bowl. He chipped it himself, and he always turned it so that my mother would not see.",
                    ),
                    You("You have kept it?"),
                    Them(
                        "I laid the table for him until I was twenty. Then I put it away, because it was in the way. That is what I say when people ask. Here. I have washed it.",
                    ),
                ],
                ChippedBowl,
            )],
        ),
        stage(
            "Hedwig has given you the bowl from which her father ate. Take it to the light in the Moonlit Ring.",
            &[look(
                "Set the bowl down in the light",
                Clue::Glint,
                At(MoonlitRing, (3, 2)),
                "You put the bowl on the moss and turn it, so that the chip is at the back. Nothing happens for a while. Then the light bends like a curtain, and a right boot comes down next to the left footprint. There is a man in it. He looks at the bowl first.",
            )],
        ),
        stage(
            "Ansbert has come out of the light, and he has not aged by a day. Speak to him in the Moonlit Ring.",
            &[Decide(
                AnsbertInRing,
                &[
                    Them("Is this Highspire? I had imagined it to be higher."),
                    You("This is the forest near Pinehollow."),
                    Them(
                        "Then I have gone wrong. How embarrassing. What time is it? I have to be home for supper. My girl is seven, and if I am late, she tries to light the stove herself.",
                    ),
                ],
                &[
                    reply(
                        "Sit down for a moment. You have been gone for sixty years.",
                        "Sixty. No, I only... Sixty. Then she has lit the stove herself. Often. Do not tell me whether she... Yes. Tell me. She is alive? She has my table? Then let us go. Let us go at once.",
                        To::Stage(5),
                    ),
                    reply(
                        "It is late. Come, she is waiting for you.",
                        "Then she will be cross. She gets that from her mother. Why do you look at me like that? Do I have something on my face?",
                        To::Stage(6),
                    ),
                ],
            )],
        ),
        stage_to(
            "Ansbert knows how long he has been gone. Take him to his daughter, on the market square of Aldermark.",
            &[Talk(
                Hedwig,
                &[
                    Them("You are late."),
                    You("He knows. I told him on the way."),
                    Them(
                        "He thought that I was my mother. Then he saw the stamp on the table, and he asked me whether I had eaten. Sixty years, and he asks me whether I have eaten.",
                    ),
                    You("And have you?"),
                    Them("There are lentils. There are always lentils. Sit down, both of you."),
                ],
            )],
            To::End(0),
        ),
        stage_to(
            "Ansbert believes that he is late for supper. Take him to his daughter, on the market square of Aldermark.",
            &[Talk(
                Hedwig,
                &[
                    Them(
                        "He walked right past me. He asked the old woman at the table whether she had seen a little girl.",
                    ),
                    You("I did not tell him."),
                    Them(
                        "No. So I did. I said, 'You are late', and then I said by how much. He sat down on the ground. You should have done it on the way. He would have had a road to get used to it.",
                    ),
                    Them(
                        "But you have brought him. I had put that bowl away, and you have brought him.",
                    ),
                ],
            )],
            To::End(1),
        ),
    ],
    endings: &[
        ending(
            "Ansbert is thirty-four and has a daughter of sixty-seven. She makes him wear a scarf.",
            160,
            330,
        ),
        ending(
            "Every evening, Ansbert asks what else he has missed. Hedwig tells him one year at a time. They have got to the one in which she turned twelve.",
            180,
            300,
        ),
    ],
    company: &[
        fellow(
            AnsbertInRing,
            5,
            5,
            &[
                "Is she married? No. Do not tell me. She will want to tell me that herself.",
                "These trees were smaller. I thought that I was only tired.",
                "I have missed sixty suppers. No. Many more. I was never good at sums.",
            ],
        ),
        fellow(
            AnsbertInRing,
            6,
            6,
            &[
                "Can we walk a little faster? She tries to reach the top shelf when nobody is looking.",
                "There used to be a hut here. Just this morning, I think.",
                "You are very quiet. Have I done something wrong?",
            ],
        ),
    ],
    ..SIMPLE
};

pub const PERMIT_NUMBER_ONE: Quest = Quest {
    title: "Permit Number One",
    genre: Genre::Delivery,
    giver: Hedwig,
    requires: &[QuestId::BackForSupper],
    level: 7,
    offer: &[
        Them(
            "We have talked about it, my father and I. The lights did not go out because they were old. They went out because he was stuck in them, like a cork.",
        ),
        You("And now he is out."),
        Them(
            "Now they could burn again. Somebody has to light them, on the spot and by hand. He is not allowed to. I have forbidden it. I shall not wait with the supper a second time.",
        ),
        You("And what would I get for it?"),
        Them("The first permit in sixty years. With a stamp."),
    ],
    accept: "Then I will light them.",
    stages: &[
        stage(
            "The waylights can burn again, now that nobody is stuck in them. Ansbert has the old flame in his hand lamp. He is with his daughter on the market square of Aldermark.",
            &[Receive(
                AnsbertAtOffice,
                &[
                    You("Hedwig says that you have a lamp for me."),
                    Them(
                        "It has burnt for sixty years, and there is still oil in it. I call that thrifty. Light the one in Saltmere and the one in Frosthold. The old way stone on the battlefield passes it on to the others.",
                    ),
                    You("Anything that I should look out for?"),
                    Them(
                        "Keep walking. The dead can see this flame from far away. They think that somebody has come to fetch them.",
                    ),
                ],
                WardensLamp,
            )],
        ),
        stage(
            "Carry the flame on foot to the waylights of Saltmere, in the east, and of Frosthold, in the north. Both stand on the market squares.",
            &[
                look(
                    "Light the waylight of Saltmere",
                    Clue::Glint,
                    At(Saltmere, (3, 6)),
                    "For years, people have hung their nets on it. You hold the lamp to the glass, and the flame leans over by itself, as if it had been waiting. It smells of pine for a moment, and of snow.",
                ),
                look(
                    "Light the waylight of Frosthold",
                    Clue::Glint,
                    At(Frosthold, (3, 6)),
                    "You have to knock off the ice first. When the flame jumps across, an old man takes off his hat. 'My mother came home that way,' he says, and then he goes on sweeping.",
                ),
            ],
        ),
        stage(
            "The waylights of Saltmere and Frosthold are burning. The old way stone on the battlefield, north-east of Aldermark, has to pass the flame on to the other cities.",
            &[
                Fight(
                    "Hold off those who have seen the flame",
                    At(OldBattlefield, (-3, -3)),
                    &[Wight, Wight, Wight],
                ),
                look(
                    "Light the way stone",
                    Clue::Glint,
                    At(OldBattlefield, (3, 2)),
                    "The stone is hollow, and there is soot in it from a thousand nights. It catches at once. Far away, one after the other, something answers: west, south, east, and last of all high up in the mountains. You count eight.",
                ),
            ],
        ),
        stage(
            "All eight waylights are burning. There is no permit without an examination, though, and Ansbert is the examiner. He is on the market square of Aldermark.",
            &[Decide(
                AnsbertAtOffice,
                &[
                    Them(
                        "The examination has one question. It used to have forty. I have thought about it for sixty years, or for one step, and the others do not matter.",
                    ),
                    You("Ask."),
                    Them(
                        "You want to go to a city in which you have never been. You are in a hurry, and the light is burning. What do you do?",
                    ),
                ],
                &[
                    reply(
                        "I walk.",
                        "Passed. I wish that I had been asked that. Go to my daughter, she has already opened the ink.",
                        To::Stage(5),
                    ),
                    reply(
                        "I step into the light and think of it very hard.",
                        "That is exactly what I did. Look at me. I am younger than my child. Come, we will do that once more.",
                        To::Stage(4),
                    ),
                ],
            )],
        ),
        stage(
            "You have failed the examination. Ansbert is going to explain it to you once more.",
            &[Talk(
                AnsbertAtOffice,
                &[
                    Them(
                        "The light leads to what you remember. If you have never been there, it leads to nothing, and that is a long way. So: the first time, one goes on foot. Every time. What do you do?",
                    ),
                    You("I walk."),
                    Them("Passed. At the second attempt, but I am hardly one to talk."),
                ],
            )],
        ),
        stage(
            "You have passed the examination. Hedwig has your permit, on the market square of Aldermark.",
            &[Receive(
                Hedwig,
                &[
                    Them(
                        "Name? I know your name. Purpose of travel? I shall put down 'various'. Hold still, it only counts if the stamp is straight.",
                    ),
                    You("How does it work?"),
                    Them(
                        "You open your map and choose a city in which you have been. Not from a boat, the light does not like water. And not with something at your heels, or it comes along.",
                    ),
                    Them("There. Number one. And be back for supper."),
                ],
                WaylightPermit,
            )],
        ),
    ],
    endings: &[ending(
        "You can travel by waylight now: open the map and choose a city that you have entered before. Hedwig has put up a sign that says 'Please queue here'. So far, there is only Ansbert.",
        200,
        420,
    )],
    road: &[meet(
        1,
        Attack(
            "The flame in the lamp ducks. Something has seen it.",
            &[Wight, Wight],
        ),
    )],
    ..SIMPLE
};
