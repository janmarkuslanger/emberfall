//! People without a name who are on their way through the country, and what happens to those who
//! walk through it, whatever quest they are on.

use crate::adventure::Adventure;
use crate::daytime::Daytime;
use crate::foe::FoeKind;
use crate::places::PlaceId;
use crate::world::{AreaMap, Ground, Region};
use Daytime::{Evening, Morning, Night};
use FoeKind::{Bandit, BanditArcher};

/// What robbers leave somebody at least, and what they ask of a beginner and of everybody else.
const TOLL: (u32, u32) = (20, 10);
/// Experience for helping somebody who could not have helped themselves, and for every level.
const KINDNESS: (u32, u32) = (20, 6);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wayfarer {
    Traveller,
    /// Carries a shop on the back.
    Pedlar,
    Pilgrim,
    /// Runs, by night as well.
    Courier,
    /// Lives on what lives in the woods.
    Hunter,
    /// Somebody who has got away from the orcs.
    Runaway,
}

impl Wayfarer {
    pub const ALL: [Self; 6] = [
        Self::Traveller,
        Self::Pedlar,
        Self::Pilgrim,
        Self::Courier,
        Self::Hunter,
        Self::Runaway,
    ];

    /// Who walks the roads of a country at some time of the day, if anybody. `roll` is uniform in
    /// `0.0..1.0`.
    pub fn on_the_road(region: Region, daytime: Daytime, roll: f32) -> Option<Self> {
        if region.is_overseas() {
            // The roads belong to the orcs, and by day they use them.
            let share = if daytime == Night { 0.6 } else { 0.25 };
            return (roll < share).then_some(Self::Runaway);
        }
        // Few people have business where nothing grows.
        let crowd = match region {
            Region::PaleWaste | Region::Ashlands => 0.5,
            Region::FrozenNorth | Region::ShatteredPeaks | Region::BlackFen => 0.75,
            _ => 1.0,
        };
        let roll = roll / crowd;
        let (traveller, pedlar, pilgrim, courier) = match daytime {
            Morning => (0.45, 0.7, 0.9, 1.0),
            Daytime::Day => (0.4, 0.7, 0.85, 1.0),
            Evening => (0.5, 0.55, 0.65, 0.8),
            Night => (0.1, 0.1, 0.1, 0.4),
        };
        match roll {
            _ if roll < traveller => Some(Self::Traveller),
            _ if roll < pedlar => Some(Self::Pedlar),
            _ if roll < pilgrim => Some(Self::Pilgrim),
            _ if roll < courier => Some(Self::Courier),
            _ => None,
        }
    }

    /// Who is to be met away from the roads.
    pub fn in_the_wilds(map: &AreaMap, tile: (i32, i32), daytime: Daytime) -> Option<Self> {
        let has_game = matches!(
            map.ground(tile.0, tile.1),
            Ground::Forest | Ground::Gloom | Ground::Amber | Ground::Tundra | Ground::Snow
        );
        // Whoever hunts by night is hunted.
        (has_game && daytime != Night).then_some(Self::Hunter)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Traveller => "Traveller",
            Self::Pedlar => "Pedlar",
            Self::Pilgrim => "Pilgrim",
            Self::Courier => "Courier",
            Self::Hunter => "Hunter",
            Self::Runaway => "Runaway",
        }
    }

    /// Walking speed in world units per second.
    pub fn pace(self) -> f32 {
        match self {
            Self::Traveller => 38.0,
            Self::Pedlar | Self::Pilgrim => 30.0,
            Self::Courier => 84.0,
            Self::Hunter => 42.0,
            Self::Runaway => 62.0,
        }
    }

    /// What they say. `pick` chooses among it.
    pub fn talk(self, region: Region, daytime: Daytime, pick: usize) -> &'static str {
        const DARK: [&str; 4] = [
            "I meant to be there before dark. I mean that every day.",
            "Do not stand still for long. The ones who stand still are found in the morning.",
            "Keep your light low. Mine went out, and I have never walked so well.",
            "I thought you were one of the dead. You would be surprised how many of them nod back.",
        ];
        const DUSK: [&str; 3] = [
            "An hour of light left, and two hours of road. I have done that sum several times.",
            "If you see a fire tonight, look who sits at it before you do.",
            "The wolves have started early today.",
        ];
        let own: &[&str] = match self {
            Self::Traveller => &[
                "I count the milestones. There are none, so it goes quickly.",
                "There were three of us when I set out. The others have found work. I hope.",
                "If you meet a grey mule, it is mine. If it bites, it is certainly mine.",
                "Everybody asks where I am going. Nobody asks why.",
                "My feet are older than the rest of me.",
                "Keep to the road. It is not safe either, but they find you sooner.",
            ],
            Self::Pedlar => &[
                "Needles, ribbons, potions. The potions sell best next to a wood.",
                "I have been robbed four times this year. They know me by now. We talk.",
                "I do not buy weapons. I have seen who sells them.",
                "People hide their purse when I come, and show it when I go. It should be the other way.",
            ],
            Self::Pilgrim => &[
                "I have prayed at three shrines. At the fourth something had moved in.",
                "I have promised to walk until I am forgiven. I did not ask by whom.",
                "The stones answer, if you wait. Mostly they say no.",
                "My knees have seen more of this country than most people.",
            ],
            Self::Courier => &[
                "No time. That is not rudeness, it is what they pay me for.",
                "Two letters, and both say that it is urgent. I have looked.",
                "The last courier on this road was faster than me. That is why there is an opening.",
                "I sleep when it rains.",
            ],
            Self::Hunter => &[
                "Walk on the moss and not on the leaves. You have just told everything here that you are coming.",
                "No tracks at all since this morning. I do not like it when there are none.",
                "I had it, and then it heard you. Never mind. It was thin.",
                "A wolf that runs away has seen you. A wolf that does not has seen that you are alone.",
                "The pelt pays for the arrows, and the arrows pay for the pelt. I live on the meat.",
            ],
            Self::Runaway => &[
                "They count us at dawn. Tomorrow they will be one short.",
                "Which way is the sea? No. Do not point. Just look there.",
                "I still wake up when somebody drops a hammer.",
                "There is a village of people who got away, by the pier. They say nobody asks you anything there.",
                "I had a name for every one of them. Not the one they use.",
            ],
        };
        let here = local_talk(region);
        let now: &[&str] = match daytime {
            Night => &DARK,
            Evening => &DUSK,
            _ => &[],
        };
        // By night, people talk about little else.
        if daytime == Night && !pick.is_multiple_of(3) {
            return DARK[pick / 3 % DARK.len()];
        }
        let all = own.iter().chain(here).chain(now);
        let count = own.len() + here.len() + now.len();
        all.copied().nth(pick % count).unwrap_or_default()
    }
}

/// What is only said in one part of the country.
fn local_talk(region: Region) -> &'static [&'static str] {
    match region {
        Region::Meadows => &[
            "Good land, this. Everybody who has burned it down says so.",
            "The farms bar their doors at dusk. Knock before that, and knock politely.",
        ],
        Region::Greenwood => &[
            "You can hear the Greenwood think. Mostly about rain.",
            "Apples, if you look for them. Wolves, if you do not.",
        ],
        Region::Gloomwood => &[
            "If a thread touches your face, do not wipe it off. Go back the way you came.",
            "It is noon. I have been told so by somebody who had been outside.",
        ],
        Region::BlackFen => &[
            "Step where the reeds stand. Where nothing grows, something lives.",
            "Somebody waves in the fen at times. Do not wave back.",
        ],
        Region::Ashlands => &[
            "It used to rain here. Now it snows, and it is not snow.",
            "Do not rest on a warm stone. It is warm for a reason.",
        ],
        Region::Tundra => &[
            "Every hill here has somebody in it. I walk around them, out of politeness.",
            "On the moors you see everything coming. That is not the comfort it sounds like.",
        ],
        Region::FrozenNorth => &[
            "Spit. If it clinks, go home.",
            "Nobody gets lost in the snow. They are all exactly where they lay down.",
        ],
        Region::PaleWaste => &[
            "You are the first I have met in nine days. I had begun to talk to my hat.",
            "There is nothing here. I have come to make sure.",
        ],
        Region::Amberwood => &[
            "The leaves have been falling for two hundred years. Nobody has seen the branches bare.",
            "They are polite in the Amberwood. They tell you that you are not welcome.",
        ],
        Region::DrownedCoast => &[
            "The tide comes in faster than you walk. It does not come in faster than I run.",
            "When the bells ring out there, it is calm. When they stop, get off the beach.",
        ],
        Region::Sunscar => &[
            "Drink before you are thirsty. After that it is arithmetic.",
            "Shake out your boots in the morning. Shake them twice.",
        ],
        Region::Windplains => &[
            "The wind takes hats, tents and small dogs. Hold on to something.",
            "You can see your goal for two days here before you get there. It does not help.",
        ],
        Region::ShatteredPeaks => &[
            "If a stone falls, look up. If nothing falls, look up as well.",
            "The goats know the way. They will not tell you that it is only for goats.",
        ],
        Region::RedShore => &["The clay keeps every footprint. Walk in theirs."],
        Region::Stumplands => &["I have cut some of these. I used to count the rings."],
        Region::Forgelands => &["As long as you hear the hammers, they are busy."],
        Region::HowlingRidge => &["It is only the wind. I say that every time."],
    }
}

/// Something that happens on the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Encounter {
    /// They would rather have gold than a fight.
    Robbers,
    /// Somebody runs, and so does what is after them.
    Hunted,
    /// Somebody lies by the way and cannot get up.
    Wounded,
    /// Somebody lies by the way and could get up very well.
    Bait,
}

impl Encounter {
    pub const ALL: [Self; 4] = [Self::Robbers, Self::Hunted, Self::Wounded, Self::Bait];

    /// What happens in a country at some time of the day. `roll` is uniform in `0.0..1.0`.
    pub fn at(region: Region, daytime: Daytime, roll: f32) -> Self {
        // Up to which roll it is robbers, somebody hunted, and somebody wounded.
        let (robbers, hunted, wounded) = match (region, daytime) {
            // Nobody over there has anything that could be taken.
            _ if region.is_overseas() => (0.0, 0.75, 1.0),
            // Robbers sleep by night, except for those who have thought about it.
            (_, Night) => (0.0, 0.55, 0.75),
            // There is not enough traffic to live on.
            (Region::PaleWaste | Region::FrozenNorth | Region::Ashlands, _) => (0.15, 0.65, 1.0),
            (_, Evening) => (0.35, 0.65, 0.8),
            (Region::Sunscar | Region::Windplains | Region::DrownedCoast, _) => (0.55, 0.8, 0.95),
            _ => (0.4, 0.75, 0.95),
        };
        match roll {
            _ if roll < robbers => Self::Robbers,
            _ if roll < hunted => Self::Hunted,
            _ if roll < wounded => Self::Wounded,
            _ => Self::Bait,
        }
    }
}

/// How robbers in a country introduce themselves.
pub fn demand(region: Region) -> &'static str {
    match region {
        Region::Meadows | Region::Greenwood => "This is a toll road. Since this morning.",
        Region::Gloomwood | Region::BlackFen => {
            "People vanish here all the time. It does not have to cost more than a purse."
        }
        Region::Ashlands | Region::Sunscar => "Water is dear out here. So is being left alone.",
        Region::Tundra | Region::FrozenNorth | Region::PaleWaste => {
            "Cold, is it not? Firewood costs money, and we are collecting."
        }
        Region::Amberwood => "All this gold on the trees, and still we have to ask.",
        Region::DrownedCoast => "The sea takes the whole ship. We only take the purse.",
        Region::Windplains => "You can see for miles here. Have a look. Nobody is coming.",
        Region::ShatteredPeaks => "It is a long way down. For a little gold, we step aside.",
        Region::RedShore | Region::Stumplands | Region::Forgelands | Region::HowlingRidge => {
            "Nobody counts one body more on this shore."
        }
    }
}

impl Adventure {
    /// What somebody on their way says to the hero. Some talk about where they are going, and some
    /// have heard of what lies around in the country and begins a quest. `pick` chooses among it.
    pub fn chat(
        &self,
        who: Wayfarer,
        region: Region,
        goal: Option<PlaceId>,
        pick: usize,
    ) -> String {
        if let (0, Some(goal)) = (pick % 4, goal) {
            let goal = goal.info().name;
            return match who {
                Wayfarer::Courier => format!("For {goal}, and it should be there already."),
                Wayfarer::Pilgrim => format!("To {goal}, and from there as far as my feet allow."),
                _ => format!("To {goal}, if the road still goes there. Did you come from there?"),
            };
        }
        let rumour = (pick % 4 == 1).then(|| self.rumour()).flatten();
        rumour.unwrap_or_else(|| who.talk(region, self.daytime(), pick / 2).into())
    }

    /// What robbers ask of the hero. They can see what somebody carries, and want to ask again.
    pub fn toll(&self) -> u32 {
        let most = TOLL.0 + TOLL.1 * self.hero.level;
        (self.hero.gold / 4).clamp(5, most).min(self.hero.gold)
    }

    /// Returns what has been paid.
    pub fn pay_toll(&mut self) -> u32 {
        let toll = self.toll();
        self.hero.gold -= toll;
        toll
    }

    /// How likely robbers are to think better of it when the hero says no.
    pub fn composure(&self) -> f32 {
        (0.15 + 0.025 * self.hero.level as f32).min(0.7)
    }

    /// The robbers that are sent to somebody like the hero.
    pub fn robbers(&self) -> Vec<FoeKind> {
        let count = (3 + self.hero.level as usize / 10).min(5);
        let band = [Bandit, BanditArcher, Bandit, Bandit, BanditArcher];
        band[..count].to_vec()
    }

    /// What somebody gives for their life. They would give more if they had more.
    pub fn reward(&self) -> u32 {
        8 + 3 * self.hero.level
    }

    /// Gives a health potion to somebody who needs it more, and returns the levels gained by what
    /// that teaches. `None` if there is no potion.
    pub fn tend(&mut self) -> Option<u32> {
        self.hero.health_potions = self.hero.health_potions.checked_sub(1)?;
        let xp = KINDNESS.0 + KINDNESS.1 * self.hero.level;
        Some(self.hero.gain_xp(xp))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::hero::{Class, Gender, Hero, Race};

    fn adventure() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Mage);
        Adventure::new(1, hero)
    }

    /// As many rolls as it takes to see everything that can come up.
    fn rolls() -> impl Iterator<Item = f32> {
        (0..100).map(|i| i as f32 / 100.0)
    }

    #[test]
    fn people_are_on_the_road_by_day_and_few_of_them_by_night() {
        for region in Region::ALL.into_iter().filter(|r| !r.is_overseas()) {
            let count = |daytime| {
                let met = rolls().filter_map(|roll| Wayfarer::on_the_road(region, daytime, roll));
                met.count()
            };
            assert!(count(Daytime::Day) >= 45, "{region:?}");
            assert!(count(Night) >= 10, "{region:?}");
            assert!(count(Night) < count(Daytime::Day), "{region:?}");
        }
    }

    #[test]
    fn overseas_one_only_meets_those_who_have_got_away() {
        for region in Region::ALL.into_iter().filter(|r| r.is_overseas()) {
            for daytime in Daytime::ALL {
                let met: HashSet<_> = rolls()
                    .filter_map(|roll| Wayfarer::on_the_road(region, daytime, roll))
                    .collect();
                assert_eq!(met, HashSet::from([Wayfarer::Runaway]), "{region:?}");
            }
        }
    }

    #[test]
    fn what_happens_on_the_way_depends_on_the_country_and_the_hour() {
        let odds = |region, daytime| {
            let all: Vec<_> = rolls().map(|r| Encounter::at(region, daytime, r)).collect();
            Encounter::ALL.map(|kind| all.iter().filter(|met| **met == kind).count())
        };
        let [home, desert] = [Region::Meadows, Region::Sunscar].map(|r| odds(r, Daytime::Day));
        assert!(home.iter().all(|count| *count > 0), "{home:?}");
        assert!(desert[0] > home[0], "the desert has more robbers");
        assert_ne!(home, odds(Region::Meadows, Night));
        assert_ne!(home, odds(Region::Meadows, Evening));
        for region in Region::ALL {
            let [robbers, hunted, wounded, _] = odds(region, Night);
            assert_eq!(robbers, 0, "{region:?}: robbers sleep");
            assert!(hunted > 0 && wounded > 0, "{region:?}");
        }
        assert_eq!(odds(Region::Forgelands, Daytime::Day)[0], 0);
    }

    #[test]
    fn everybody_has_something_to_say_and_it_changes_with_the_place_and_the_hour() {
        for who in Wayfarer::ALL {
            let said = |region, daytime| -> HashSet<_> {
                (0..60)
                    .map(|pick| who.talk(region, daytime, pick))
                    .collect()
            };
            for region in Region::ALL {
                for daytime in Daytime::ALL {
                    let lines = said(region, daytime);
                    assert!(lines.len() >= 5, "{who:?} in {region:?}: {lines:?}");
                    // The built-in font only covers ASCII.
                    assert!(lines.iter().all(|line| !line.is_empty() && line.is_ascii()));
                }
            }
            let here = said(Region::Meadows, Daytime::Day);
            assert_ne!(here, said(Region::Sunscar, Daytime::Day));
            assert_ne!(here, said(Region::Meadows, Night));
        }
    }

    #[test]
    fn some_say_where_they_are_going() {
        let adventure = adventure();
        for who in Wayfarer::ALL {
            let said = |goal| -> Vec<_> {
                let lines = 0..24;
                lines
                    .map(|pick| adventure.chat(who, Region::Meadows, goal, pick))
                    .collect()
            };
            let names =
                |lines: Vec<String>| lines.iter().filter(|l| l.contains("Saltmere")).count();
            assert_eq!(names(said(Some(PlaceId::Saltmere))), 6, "{who:?}");
            assert_eq!(names(said(None)), 0, "{who:?}");
        }
    }

    #[test]
    fn robbers_take_a_part_and_never_more_than_there_is() {
        let mut adventure = adventure();
        for (gold, level, toll) in [(0, 1, 0), (3, 1, 3), (12, 1, 5), (80, 1, 20), (9000, 4, 60)] {
            adventure.hero.gold = gold;
            adventure.hero.level = level;
            assert_eq!(adventure.toll(), toll, "of {gold}");
            assert_eq!(adventure.pay_toll(), toll);
            assert_eq!(adventure.hero.gold, gold - toll);
        }
    }

    #[test]
    fn the_more_experienced_impress_robbers_more_and_meet_more_of_them() {
        let mut adventure = adventure();
        let (calm, few) = (adventure.composure(), adventure.robbers().len());
        adventure.hero.level = 30;
        assert!(adventure.composure() > calm && adventure.composure() < 1.0);
        assert!(adventure.robbers().len() > few);
    }

    #[test]
    fn helping_costs_a_potion_and_teaches_something() {
        let mut adventure = adventure();
        adventure.hero.health_potions = 1;
        assert!(adventure.tend().is_some());
        assert_eq!(adventure.hero.health_potions, 0);
        assert!(adventure.hero.xp > 0);
        let before = adventure.hero.clone();
        assert_eq!(adventure.tend(), None);
        assert_eq!(adventure.hero, before);
    }
}
