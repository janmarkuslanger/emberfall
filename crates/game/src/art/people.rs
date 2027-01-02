//! Drawings of everyone who walks on two legs.

use emberfall_core::coat::Coat;
use emberfall_core::foe::FoeKind;
use emberfall_core::hero::{Class, Gender, Race};
use emberfall_core::people::PersonId;
use emberfall_core::wayfarer::Wayfarer;

use super::canvas::{Canvas, Rgb, shade};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Headgear {
    None,
    Hood,
    WizardHat,
    Helm,
    Kabuto,
    Crown,
    /// Dark iron with two horns.
    Horns,
}

#[derive(Clone, Copy)]
pub struct Look {
    pub(super) skin: Rgb,
    pub(super) hair: Rgb,
    pub(super) eyes: Rgb,
    pub(super) gender: Gender,
    pub(super) elf: bool,
    /// Green skin, broad ears and tusks.
    pub(super) orc: bool,
    pub(super) beard: bool,
    pub(super) robe: bool,
    pub(super) cloth: Rgb,
    pub(super) trim: Rgb,
    pub(super) headgear: Headgear,
    /// The colour of a fur over the shoulders.
    pub(super) fur: Option<Rgb>,
}

const LEATHER: Rgb = [92, 64, 44];
const GOLD: Rgb = [222, 180, 84];
const STEEL: Rgb = [150, 160, 176];
const GREY: Rgb = [196, 194, 196];
const HORN: Rgb = [206, 196, 168];
const IRON: Rgb = [74, 72, 80];

impl Look {
    fn person(gender: Gender, race: Race) -> Self {
        let elf = race == Race::Elf;
        Self {
            skin: if elf {
                [238, 214, 184]
            } else {
                [224, 176, 140]
            },
            hair: match (elf, gender) {
                (true, Gender::Female) => [232, 226, 206],
                (true, Gender::Male) => [206, 196, 170],
                (false, Gender::Female) => [150, 72, 40],
                (false, Gender::Male) => [88, 58, 38],
            },
            eyes: if elf { [60, 150, 110] } else { [50, 60, 90] },
            gender,
            elf,
            orc: false,
            beard: !elf && gender == Gender::Male,
            robe: false,
            cloth: [110, 92, 70],
            trim: LEATHER,
            headgear: Headgear::None,
            fur: None,
        }
    }

    fn orc(gender: Gender, cloth: Rgb, trim: Rgb) -> Self {
        Self {
            skin: [106, 134, 74],
            hair: [34, 32, 36],
            eyes: [214, 74, 40],
            orc: true,
            beard: false,
            cloth,
            trim,
            ..Self::person(gender, Race::Human)
        }
    }

    pub fn hero(gender: Gender, race: Race, class: Class) -> Self {
        let base = Self::person(gender, race);
        let (cloth, trim, headgear) = match class {
            Class::Mage => ([64, 62, 140], GOLD, Headgear::WizardHat),
            Class::Archer => ([62, 104, 60], LEATHER, Headgear::Hood),
            Class::Swordsman => (STEEL, [140, 44, 44], Headgear::Helm),
            Class::Samurai => ([150, 38, 44], [34, 34, 44], Headgear::Kabuto),
        };
        Self {
            robe: class == Class::Mage,
            cloth,
            trim,
            headgear,
            ..base
        }
    }

    pub fn wearing(self, coat: Option<Coat>) -> Self {
        let fur = coat.map(|coat| match coat {
            Coat::BearFur => [104, 72, 46],
        });
        Self { fur, ..self }
    }

    pub fn of_person(person: PersonId) -> Self {
        let person = person.identity();
        let info = person.info();
        let base = Self::person(info.gender, info.race);
        let (cloth, trim, robe, headgear) = match person {
            PersonId::Ushka => {
                return Self {
                    hair: GREY,
                    eyes: [226, 180, 70],
                    robe: true,
                    fur: Some([122, 104, 84]),
                    ..Self::orc(info.gender, [92, 78, 66], [150, 52, 40])
                };
            }
            PersonId::Maren => ([120, 54, 54], GOLD, true, Headgear::None),
            PersonId::Ysolde => ([190, 200, 196], [80, 140, 120], true, Headgear::None),
            PersonId::Tomas => ([86, 96, 128], LEATHER, false, Headgear::None),
            PersonId::Bram => ([150, 112, 48], [70, 44, 34], false, Headgear::None),
            PersonId::Eirik => ([84, 92, 58], LEATHER, false, Headgear::Hood),
            PersonId::Liora => ([70, 110, 130], GOLD, true, Headgear::None),
            PersonId::Fenn => ([88, 120, 70], LEATHER, false, Headgear::None),
            PersonId::Sigrun => ([70, 80, 110], STEEL, false, Headgear::Crown),
            PersonId::Torvald => ([78, 62, 54], [60, 60, 66], false, Headgear::None),
            PersonId::Greta => ([178, 158, 120], LEATHER, true, Headgear::None),
            PersonId::Hedda => ([136, 74, 48], [206, 196, 172], true, Headgear::None),
            PersonId::Corvin => (STEEL, [64, 74, 120], false, Headgear::None),
            PersonId::Ilvane => ([96, 60, 130], GOLD, true, Headgear::WizardHat),
            PersonId::Aurel => ([176, 172, 160], [90, 110, 130], true, Headgear::Hood),
            PersonId::Odric => ([60, 72, 116], GOLD, false, Headgear::Helm),
            PersonId::Halvar => ([92, 84, 76], LEATHER, true, Headgear::Hood),
            PersonId::Varro => ([72, 58, 58], [126, 60, 40], false, Headgear::None),
            PersonId::Brynja => ([118, 124, 138], LEATHER, false, Headgear::Helm),
            PersonId::Nerys => ([44, 110, 116], GOLD, true, Headgear::None),
            PersonId::Joran => ([46, 56, 84], [196, 186, 160], false, Headgear::None),
            PersonId::Kaya => ([150, 92, 50], LEATHER, false, Headgear::None),
            PersonId::Runa | PersonId::Einar => (STEEL, [120, 48, 44], false, Headgear::Helm),
            PersonId::Lioba | PersonId::Solveig => ([214, 206, 184], GOLD, true, Headgear::Hood),
            PersonId::Emmerich | PersonId::Anselm => {
                ([150, 132, 98], [88, 60, 40], true, Headgear::None)
            }
            PersonId::Gardener => ([58, 78, 46], [96, 64, 40], true, Headgear::Hood),
            PersonId::Tamlin => ([40, 58, 70], [84, 110, 116], false, Headgear::Hood),
            _ => {
                const HAIR: [Rgb; 4] = [[88, 58, 38], [58, 42, 34], [150, 72, 40], [168, 130, 76]];
                let number = person as usize;
                let commoner = Self::commoner(info.gender, info.race, number);
                return Self {
                    hair: if person.info().is_old {
                        GREY
                    } else {
                        HAIR[number % HAIR.len()]
                    },
                    beard: commoner.beard && !info.is_child,
                    ..commoner
                };
            }
        };
        Self {
            hair: if person.info().is_old {
                GREY
            } else {
                base.hair
            },
            cloth,
            trim,
            robe,
            headgear,
            ..base
        }
    }

    /// Two of each kind, so that not everybody one meets is the same person.
    pub fn of_wayfarer(who: Wayfarer, second: bool) -> Self {
        let gender = Gender::ALL[second as usize];
        let base = Self::commoner(gender, Race::Human, second as usize);
        let (cloth, trim, robe, headgear, fur) = match who {
            Wayfarer::Traveller if second => ([94, 76, 104], LEATHER, true, Headgear::Hood, None),
            Wayfarer::Traveller => ([72, 92, 110], LEATHER, false, Headgear::Hood, None),
            // A pack, seen over the shoulders.
            Wayfarer::Pedlar => (
                if second {
                    [150, 88, 52]
                } else {
                    [134, 110, 48]
                },
                [70, 50, 38],
                false,
                Headgear::None,
                Some([160, 128, 86]),
            ),
            Wayfarer::Pilgrim => ([158, 150, 134], [110, 96, 78], true, Headgear::Hood, None),
            Wayfarer::Courier => ([140, 48, 44], GOLD, false, Headgear::None, None),
            Wayfarer::Hunter => (
                [66, 88, 50],
                LEATHER,
                false,
                Headgear::Hood,
                Some(if second {
                    [96, 70, 50]
                } else {
                    [122, 112, 100]
                }),
            ),
            Wayfarer::Runaway => ([112, 104, 92], [84, 76, 66], false, Headgear::None, None),
        };
        Self {
            cloth,
            trim,
            robe,
            headgear,
            fur,
            ..base
        }
    }

    pub fn of_resident(number: usize) -> Self {
        let race = if number % 5 == 3 {
            Race::Elf
        } else {
            Race::Human
        };
        Self::commoner(Gender::ALL[number % 2], race, number)
    }

    /// Somebody behind a stall, in the colour of their trade.
    pub fn of_seller(number: usize, cloth: Rgb) -> Self {
        Self {
            cloth,
            // An apron, as far as one can see it from the front.
            trim: [222, 214, 196],
            headgear: Headgear::None,
            ..Self::of_resident(number)
        }
    }

    /// Ordinary townsfolk and farmers in plain clothes.
    fn commoner(gender: Gender, race: Race, number: usize) -> Self {
        const CLOTHES: [(Rgb, Rgb); 8] = [
            ([112, 84, 62], LEATHER),
            ([84, 98, 84], [60, 52, 44]),
            ([126, 104, 78], [92, 52, 44]),
            ([82, 84, 104], LEATHER),
            ([122, 70, 58], [70, 60, 54]),
            ([96, 92, 88], [120, 92, 52]),
            ([72, 92, 96], LEATHER),
            ([140, 122, 92], [74, 66, 60]),
        ];
        let base = Self::person(gender, race);
        let (cloth, trim) = CLOTHES[number % CLOTHES.len()];
        Self {
            hair: match number % 4 {
                0 => [176, 172, 168],
                1 => [58, 42, 34],
                _ => base.hair,
            },
            beard: base.beard && number % 4 != 2,
            robe: gender == Gender::Female,
            headgear: if number % 8 == 6 {
                Headgear::Hood
            } else {
                Headgear::None
            },
            cloth,
            trim,
            ..base
        }
    }

    /// `None` for foes that are not humanoid.
    pub fn of_foe(foe: FoeKind) -> Option<Self> {
        let outlaw = Self::person(Gender::Male, Race::Human);
        let undead = Self {
            skin: [122, 142, 150],
            hair: [70, 76, 84],
            eyes: [120, 230, 255],
            beard: false,
            ..outlaw
        };
        Some(match foe {
            // Drawn as the person they are; this is for nobody in particular.
            FoeKind::TurnedBlade
            | FoeKind::TurnedArcher
            | FoeKind::TurnedMage
            | FoeKind::Citizen => outlaw,
            FoeKind::Guard => Self {
                cloth: STEEL,
                trim: [120, 48, 44],
                headgear: Headgear::Helm,
                ..outlaw
            },
            FoeKind::Bandit => Self {
                cloth: [104, 76, 52],
                trim: [60, 44, 36],
                ..outlaw
            },
            FoeKind::BanditArcher => Self {
                cloth: [88, 80, 60],
                trim: [60, 44, 36],
                headgear: Headgear::Hood,
                ..outlaw
            },
            FoeKind::BanditChief => Self {
                hair: [150, 60, 30],
                cloth: [120, 36, 30],
                trim: [50, 46, 50],
                headgear: Headgear::Helm,
                ..outlaw
            },
            FoeKind::Wight => Self {
                cloth: [72, 80, 86],
                trim: [52, 50, 52],
                headgear: Headgear::Helm,
                ..undead
            },
            FoeKind::BarrowKing => Self {
                cloth: [54, 46, 78],
                trim: GOLD,
                robe: true,
                headgear: Headgear::Crown,
                ..undead
            },
            FoeKind::Drowned => Self {
                skin: [104, 136, 116],
                hair: [44, 62, 50],
                eyes: [214, 240, 150],
                cloth: [52, 70, 66],
                trim: [66, 58, 46],
                ..undead
            },
            FoeKind::EmberFiend => Self {
                skin: [84, 42, 38],
                hair: [255, 120, 36],
                eyes: [255, 214, 90],
                cloth: [56, 34, 36],
                trim: [230, 96, 30],
                ..undead
            },
            FoeKind::FenWitch => Self {
                skin: [142, 160, 116],
                hair: [196, 200, 186],
                eyes: [190, 255, 120],
                gender: Gender::Female,
                cloth: [44, 56, 46],
                trim: [124, 96, 150],
                robe: true,
                headgear: Headgear::WizardHat,
                ..undead
            },
            FoeKind::CinderLord => Self {
                skin: [70, 34, 32],
                eyes: [255, 200, 70],
                cloth: [44, 36, 42],
                trim: [255, 110, 34],
                headgear: Headgear::Kabuto,
                ..undead
            },
            FoeKind::Orc => Self {
                headgear: Headgear::Horns,
                ..Self::orc(Gender::Male, [112, 44, 36], [64, 48, 40])
            },
            FoeKind::OrcArcher => Self {
                skin: [124, 142, 84],
                ..Self::orc(Gender::Male, [86, 74, 52], [120, 46, 36])
            },
            FoeKind::OrcShaman => Self {
                skin: [92, 118, 88],
                eyes: [255, 176, 60],
                robe: true,
                headgear: Headgear::Hood,
                ..Self::orc(Gender::Male, [70, 46, 62], HORN)
            },
            FoeKind::OrcBerserker => Self {
                skin: [88, 116, 60],
                hair: [150, 44, 32],
                fur: Some([70, 54, 44]),
                ..Self::orc(Gender::Male, [88, 116, 60], [60, 44, 38])
            },
            FoeKind::Warlord => Self {
                skin: [78, 102, 62],
                eyes: [255, 196, 60],
                headgear: Headgear::Horns,
                fur: Some([48, 42, 46]),
                ..Self::orc(Gender::Male, [126, 30, 30], GOLD)
            },
            FoeKind::Wolf
            | FoeKind::FrostTroll
            | FoeKind::Dragon
            | FoeKind::Bear
            | FoeKind::Scorpion
            | FoeKind::Spider => {
                return None;
            }
        })
    }
}

/// Draws one pose. `step` is 0 when standing and 1 or 2 for the two halves of a stride.
/// Somebody asleep, drawn on top of the picture of a bed and as large as that.
pub fn in_bed(look: &Look) -> Canvas {
    const BLANKET: Rgb = [134, 66, 68];
    let mut c = Canvas::new(16, 32);
    c.rect(5, 14, 6, 12, BLANKET);
    c.rect(4, 15, 8, 9, BLANKET);
    c.rect(5, 15, 2, 9, shade(BLANKET, 1.2));
    c.paste(&dreaming(look), (3, 1, 12, 9), (2, 3));
    c
}

/// Somebody asleep on the ground, under a blanket.
pub fn bedded_down(look: &Look) -> Canvas {
    let blanket = shade(look.cloth, 0.85);
    let mut c = dreaming(look).turned();
    c.rect(9, 2, 15, 14, blanket);
    c.rect(8, 4, 1, 10, blanket);
    c.rect(10, 5, 13, 3, shade(blanket, 1.2));
    c.rect(9, 2, 1, 14, shade(blanket, 1.35));
    c
}

/// Somebody who did not choose where they sleep.
pub fn knocked_out(look: &Look) -> Canvas {
    dreaming(look).turned()
}

/// With closed eyes and nothing on their head.
fn dreaming(look: &Look) -> Canvas {
    let look = Look {
        eyes: shade(look.skin, 0.55),
        headgear: Headgear::None,
        fur: None,
        ..*look
    };
    humanoid(&look, false, 0)
}

pub fn humanoid(look: &Look, back: bool, step: usize) -> Canvas {
    let mut c = Canvas::new(18, 25);
    let dark = shade(look.cloth, 0.7);
    let bob = (step != 0) as i32;
    let female = look.gender == Gender::Female;

    // Legs, or the hem of a robe.
    if look.robe {
        c.rect(5, 16, 8, 7, look.cloth);
        c.rect(4, 19, 10, 4, look.cloth);
        c.rect(4, 22, 10, 1, look.trim);
        c.rect(if step == 1 { 6 } else { 10 }, 17, 1, 5, dark);
    } else {
        let (left, right) = match step {
            1 => (5, 7),
            2 => (7, 5),
            _ => (7, 7),
        };
        c.rect(5, 16, 3, left, shade(look.trim, 0.8));
        c.rect(10, 16, 3, right, shade(look.trim, 0.8));
        c.rect(5, 16 + left - 2, 3, 2, [48, 36, 30]);
        c.rect(10, 16 + right - 2, 3, 2, [48, 36, 30]);
    }

    // Torso and arms.
    let top = 9 + bob;
    c.rect(4, top, 10, 5, look.cloth);
    if female {
        c.rect(6, top + 4, 6, 2, look.cloth);
        c.rect(5, top + 6, 8, 2, look.cloth);
    } else {
        c.rect(5, top + 4, 8, 4, look.cloth);
    }
    c.rect(5, top + 5, 8, 1, look.trim);
    c.rect(11, top + 1, 2, 4, dark);
    for x in [2, 14] {
        c.rect(x, top, 2, 5, dark);
        c.rect(x, top + 5, 2, 2, look.skin);
    }
    if !back {
        c.rect(8, top, 2, 2, look.trim);
    }

    if let Some(fur) = look.fur {
        c.rect(2, top, 14, 3, fur);
        if back {
            c.rect(4, top, 10, 9, fur);
        } else {
            c.rect(4, top, 2, 8, fur);
            c.rect(12, top, 2, 8, fur);
        }
        // Tufts along the edge.
        for x in (2..16).step_by(3) {
            c.set(x, top + 3, fur);
            c.set(x + 1, top + 1, shade(fur, 1.35));
        }
    }

    // Head.
    let y = 2 + bob;
    c.rect(5, y, 8, 7, look.hair);
    if back {
        c.rect(5, y, 8, if female { 10 } else { 7 }, look.hair);
    } else {
        c.rect(6, y + 2, 6, 5, look.skin);
        c.set(7, y + 4, look.eyes);
        c.set(10, y + 4, look.eyes);
        if look.beard {
            c.rect(6, y + 6, 6, 1, look.hair);
            c.rect(7, y + 7, 4, 1, look.hair);
        }
        if female {
            c.rect(4, y + 2, 2, 8, look.hair);
            c.rect(12, y + 2, 2, 8, look.hair);
        }
    }
    if look.elf {
        for (near, far) in [(4, 3), (13, 14)] {
            c.set(near, y + 4, look.skin);
            c.set(near, y + 3, look.skin);
            c.set(far, y + 2, look.skin);
        }
    }
    if look.orc {
        for (near, far) in [(4, 3), (13, 14)] {
            c.set(near, y + 3, look.skin);
            c.set(near, y + 4, look.skin);
            c.set(far, y + 3, look.skin);
        }
        if !back {
            c.set(7, y + 6, HORN);
            c.set(10, y + 6, HORN);
        }
    }
    draw_headgear(&mut c, look, back, y);
    c.outline()
}

fn draw_headgear(c: &mut Canvas, look: &Look, back: bool, y: i32) {
    match look.headgear {
        Headgear::None => {}
        Headgear::Hood => {
            c.rect(5, y - 1, 8, 3, look.cloth);
            c.rect(4, y, 1, 6, look.cloth);
            c.rect(13, y, 1, 6, look.cloth);
            if back {
                c.rect(5, y, 8, 8, look.cloth);
            }
        }
        Headgear::WizardHat => {
            c.rect(3, y + 1, 12, 1, shade(look.cloth, 0.8));
            c.rect(5, y, 8, 1, look.trim);
            c.rect(6, y - 1, 6, 1, look.cloth);
            c.rect(8, y - 2, 4, 1, look.cloth);
        }
        Headgear::Helm => {
            c.rect(5, y - 1, 8, 3, STEEL);
            c.rect(6, y - 1, 3, 1, shade(STEEL, 1.3));
            if back {
                c.rect(5, y, 8, 5, STEEL);
            } else {
                c.rect(8, y + 2, 2, 2, shade(STEEL, 0.8));
            }
        }
        Headgear::Kabuto => {
            c.rect(5, y - 1, 8, 3, look.trim);
            c.rect(3, y + 2, 3, 2, look.cloth);
            c.rect(12, y + 2, 3, 2, look.cloth);
            if back {
                c.rect(4, y + 2, 10, 4, look.cloth);
            } else {
                c.line((8, y), (5, y - 2), GOLD);
                c.line((9, y), (12, y - 2), GOLD);
            }
        }
        Headgear::Horns => {
            c.rect(5, y - 1, 8, 3, IRON);
            c.rect(6, y - 1, 3, 1, shade(IRON, 1.4));
            if back {
                c.rect(5, y, 8, 4, IRON);
            }
            for (near, far) in [(4, 3), (13, 14)] {
                c.set(near, y, HORN);
                c.set(far, y - 1, HORN);
                c.set(far, y - 2, HORN);
            }
        }
        Headgear::Crown => {
            c.rect(5, y, 8, 1, GOLD);
            for x in [5, 8, 9, 12] {
                c.set(x, y - 1, GOLD);
            }
        }
    }
}
