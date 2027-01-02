//! What is sold at the stalls of the cities, and what the sellers shout about it.

/// What a stall is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trade {
    /// A bit of everything, at a plain stall.
    Pedlar,
    Antiques,
    Arms,
    Birds,
    Books,
    Bread,
    Carpets,
    Cheese,
    Cloth,
    Fish,
    Flowers,
    Fruit,
    Furs,
    Glass,
    Herbs,
    Honey,
    Jewels,
    Lanterns,
    Lutes,
    Maps,
    Meat,
    Peat,
    Potions,
    Pots,
    Ropes,
    Shells,
    Shoes,
    Spices,
    Sweets,
    Tools,
}

impl Trade {
    pub const ALL: [Self; 30] = [
        Self::Pedlar,
        Self::Antiques,
        Self::Arms,
        Self::Birds,
        Self::Books,
        Self::Bread,
        Self::Carpets,
        Self::Cheese,
        Self::Cloth,
        Self::Fish,
        Self::Flowers,
        Self::Fruit,
        Self::Furs,
        Self::Glass,
        Self::Herbs,
        Self::Honey,
        Self::Jewels,
        Self::Lanterns,
        Self::Lutes,
        Self::Maps,
        Self::Meat,
        Self::Peat,
        Self::Potions,
        Self::Pots,
        Self::Ropes,
        Self::Shells,
        Self::Shoes,
        Self::Spices,
        Self::Sweets,
        Self::Tools,
    ];

    /// What people call somebody who sells it.
    pub fn title(self) -> &'static str {
        match self {
            Self::Pedlar => "Pedlar",
            Self::Antiques => "Dealer in old things",
            Self::Arms => "Blade seller",
            Self::Birds => "Bird seller",
            Self::Books => "Bookseller",
            Self::Bread => "Baker",
            Self::Carpets => "Carpet seller",
            Self::Cheese => "Cheesemonger",
            Self::Cloth => "Cloth merchant",
            Self::Fish => "Fishmonger",
            Self::Flowers => "Flower seller",
            Self::Fruit => "Fruit seller",
            Self::Furs => "Furrier",
            Self::Glass => "Glass seller",
            Self::Herbs => "Herb seller",
            Self::Honey => "Honey seller",
            Self::Jewels => "Jeweller",
            Self::Lanterns => "Lantern seller",
            Self::Lutes => "Lute seller",
            Self::Maps => "Map seller",
            Self::Meat => "Butcher",
            Self::Peat => "Peat seller",
            Self::Potions => "Potion seller",
            Self::Pots => "Potter",
            Self::Ropes => "Rope seller",
            Self::Shells => "Shell seller",
            Self::Shoes => "Cobbler",
            Self::Spices => "Spice merchant",
            Self::Sweets => "Confectioner",
            Self::Tools => "Ironmonger",
        }
    }

    /// From when to when somebody sells it, in hours. `pick` tells the sellers apart.
    pub fn hours(self, pick: usize) -> (u32, u32) {
        let shift = (pick % 3) as u32;
        match self {
            // Bread has to be there before everybody else is.
            Self::Bread => (5, 18),
            Self::Lanterns => (9 + shift, 22),
            _ => (6 + shift, 18 + shift),
        }
    }

    /// What they shout across the street, and say to whoever stops.
    pub fn cries(self) -> [&'static str; 4] {
        match self {
            Self::Pedlar => [
                "Buttons! Needles! One left boot!",
                "If I don't have it, you don't need it!",
                "Everything must go! So must I, by sundown!",
                "Half price! Don't ask half of what!",
            ],
            Self::Antiques => [
                "Old things! Some of them on purpose!",
                "This spoon belonged to a king. He wants it back!",
                "Broken only twice! Once by a hero!",
                "Genuine! The dust alone is two hundred years old!",
            ],
            Self::Arms => [
                "Swords! Hold them at the other end!",
                "Daggers! The perfect gift for a friend, or the opposite!",
                "Sharp prices! Sharper goods!",
                "Shields, hardly dented! The owners won't complain!",
            ],
            Self::Birds => [
                "Singing birds! They take no requests!",
                "This one talks! I wish it wouldn't!",
                "Finches! Larks! A crow who says he's a lark!",
                "Buy a bird! Buy two, and they'll ignore you together!",
            ],
            Self::Books => [
                "Books! The ending is included!",
                "Read this one, and you'll never sleep again! It's about tax!",
                "Poems! By weight!",
                "Banned in two cities! Boring in all the others!",
            ],
            Self::Bread => [
                "Fresh bread! Yesterday's is over there, and it bites back!",
                "Hot rolls! Burn your fingers for a copper!",
                "Loaves! Round ones, long ones, and one that I sat on!",
                "Buns! My wife counts them, so please pay!",
            ],
            Self::Carpets => [
                "Carpets! None of them flies, and I have tried!",
                "Three hundred knots to the thumb! Two hundred were curses!",
                "Wipe your feet! Then buy what you wiped them on!",
                "Hides any stain! Ask no questions, I ask none!",
            ],
            Self::Cheese => [
                "Cheese! If it moves, it's extra!",
                "You smelled me from the gate! Now come and taste!",
                "Ripe cheese! Riper than the last king!",
                "The holes are free!",
            ],
            Self::Cloth => [
                "Linen! Wool! Silk, if nobody asks!",
                "You there! That colour is a cry for help!",
                "Cloth by the ell! And my arm is long!",
                "It won't shrink! You might!",
            ],
            Self::Fish => [
                "Fish! It was swimming this morning, ask it yourself!",
                "Eels! They hold still if you pay quickly!",
                "Herring! Look it in the eye and say no!",
                "Fresh crab! Mind your sleeve! Mind your other sleeve!",
            ],
            Self::Flowers => [
                "Flowers! For whatever it is that you did!",
                "Roses! Cheaper than saying sorry!",
                "Tulips! They'll be worth a house one day!",
                "Forgot what day it is? She hasn't!",
            ],
            Self::Fruit => [
                "Apples! The worm is a sign of quality!",
                "Pears! Ripe from noon until a bit past noon!",
                "Plums! Nobody has ever eaten just one!",
                "Don't squeeze them! Who raised you?",
            ],
            Self::Furs => [
                "Furs! The bear was more against it than I was!",
                "Warm hats! Your ears have called, they want to stay!",
                "It's cold! It will be colder! Buy a coat!",
                "Wolf, fox, and something that I never got a good look at!",
            ],
            Self::Glass => [
                "Glass! You look, I worry!",
                "Goblets! Every one of them is different, and that is the charm!",
                "You break it, you have bought two!",
                "Blown this morning! I still have not got my breath back!",
            ],
            Self::Herbs => [
                "Herbs! Against coughs, and against those who cough!",
                "Sage! Thyme! And we all need more of that!",
                "Nettles! They're fresh, and I have the hands to prove it!",
                "This one cures everything! This one cures that one!",
            ],
            Self::Honey => [
                "Honey! Every drop was stolen with courage!",
                "Nine hundred bees disagree with this price!",
                "Sweet, golden, and only a little stung!",
                "It never goes bad! I wish I could say that of my brothers!",
            ],
            Self::Jewels => [
                "Rings! She'll say yes! To the ring, at least!",
                "Rubies! Or red enough by lamplight!",
                "Pearls! An oyster suffered for this!",
                "Look with your eyes! The fingers cost extra!",
            ],
            Self::Lanterns => [
                "Lanterns! It gets dark every single day!",
                "Buy a light! Stop walking into my stall at night!",
                "Oil! Wicks! See what you have stepped in!",
                "The night is long! This one burns longer!",
            ],
            Self::Lutes => [
                "Lutes! Your neighbours will talk about you!",
                "Strings! Made from... well, strings!",
                "Anybody can learn it! Nobody has to listen!",
                "Flutes! Small enough to throw!",
            ],
            Self::Maps => [
                "Maps! You are here! That one is free!",
                "Every road is on it! Some of them exist!",
                "Here be dragons! I have counted them!",
                "Lost? Good! So are all my customers!",
            ],
            Self::Meat => [
                "Sausages! Don't ask! Just chew!",
                "Ham! It hung longer than my uncle!",
                "Fresh meat! Not you, guardsman!",
                "A bone for the dog, a chop for the master, a bill for both!",
            ],
            Self::Peat => [
                "Peat! It's mud, but it's ambitious!",
                "Burns all night! Smells all year!",
                "Dug by hand! Found two boots and a count!",
                "Dry peat! Or dry by our standards!",
            ],
            Self::Potions => [
                "Potions! The red one goes in, the other one goes on!",
                "Drink it at once! Don't look at it first!",
                "Nobody has ever come back to complain!",
                "Shake well! Then stand well back!",
            ],
            Self::Pots => [
                "Pots! They hold water, and grudges!",
                "Jugs! Bowls! One with my thumb in it for ever!",
                "Chipped ones at half price! Chip it yourself, pay in full!",
                "A pot for every lid! Lids are at the other market!",
            ],
            Self::Ropes => [
                "Ropes! Hold on to this offer!",
                "It has never snapped with anybody who came back!",
                "Rope by the fathom! Knots are on the house!",
                "Ties up ships, goats and loose ends!",
            ],
            Self::Shells => [
                "Shells! Hear the sea! It's over there, but still!",
                "Every shell was somebody's house! Cheap housing!",
                "Combs of mother-of-pearl! Father-of-pearl is sold out!",
                "She sells them cheaper down the shore? She does not!",
            ],
            Self::Shoes => [
                "Shoes! Left ones and right ones, in that order!",
                "I can hear your soles from here, and they are weeping!",
                "Boots! They have walked further than you!",
                "Pinch? They'll stop pinching when your feet give in!",
            ],
            Self::Spices => [
                "Pepper! Worth its weight in sneezing!",
                "Saffron! Each thread has a name!",
                "Hot? This one made a camel apologise!",
                "Cinnamon! Put it on everything! Hide everything!",
            ],
            Self::Sweets => [
                "Honey cakes! Your teeth won't thank you, but you will!",
                "Candied almonds! The children come back! They always come back!",
                "Nougat! It keeps the mouth busy, try it on your guests!",
                "Sweets! Be quick, I am eating them!",
            ],
            Self::Tools => [
                "Hammers! For nails, and for thumbs!",
                "Nails! Counted by somebody honest, for once!",
                "Shovels! I don't want to know!",
                "A good saw! It has seen things!",
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_trade_has_a_title_and_cries_of_its_own() {
        let titles: HashSet<_> = Trade::ALL.map(Trade::title).into();
        assert_eq!(titles.len(), Trade::ALL.len());
        let cries: HashSet<_> = Trade::ALL.into_iter().flat_map(Trade::cries).collect();
        assert_eq!(cries.len(), 4 * Trade::ALL.len());
    }

    #[test]
    fn a_cry_fits_over_the_head_of_whoever_shouts_it() {
        for cry in Trade::ALL.into_iter().flat_map(Trade::cries) {
            assert!(cry.len() <= 64, "{cry}");
        }
    }
}
