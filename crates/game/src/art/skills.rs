//! A sign for every skill.

use emberfall_core::skill::SkillId;

use super::canvas::{Canvas, Rgb, shade};

const GOLD: Rgb = [232, 188, 84];
const STEEL: Rgb = [186, 194, 208];
const SKIN: Rgb = [214, 174, 140];
const WOOD: Rgb = [132, 90, 56];
const LEATHER: Rgb = [146, 102, 62];
const BLOOD: Rgb = [190, 48, 50];
const LEAF: Rgb = [92, 146, 84];
const SKY: Rgb = [104, 156, 226];
const PALE: Rgb = [232, 230, 216];
const DARK: Rgb = [46, 42, 54];

/// A 16 by 16 picture for the skill page.
pub fn sign(skill: SkillId) -> Canvas {
    let mut c = Canvas::new(16, 16);
    match skill {
        // A purse with its string cut.
        SkillId::Theft => {
            c.ellipse((7.0, 10.0), (5.0, 4.5), LEATHER);
            c.rect(5, 3, 4, 3, LEATHER);
            c.rect(4, 5, 6, 1, shade(LEATHER, 0.6));
            c.ellipse((12.5, 12.5), (2.2, 2.2), GOLD);
            c.line((11, 6), (14, 2), STEEL);
            c.line((12, 6), (14, 3), shade(STEEL, 0.7));
        }
        // Scales with coins on one side.
        SkillId::Haggling => {
            c.rect(7, 2, 2, 11, WOOD);
            c.rect(4, 13, 8, 1, WOOD);
            c.line((2, 5), (13, 3), WOOD);
            c.rect(1, 9, 5, 2, STEEL);
            c.rect(10, 7, 5, 2, STEEL);
            c.line((3, 6), (3, 8), shade(STEEL, 0.6));
            c.line((12, 4), (12, 6), shade(STEEL, 0.6));
            c.rect(2, 7, 3, 2, GOLD);
        }
        // A bag so full that things look out of it.
        SkillId::Scavenging => {
            c.line((4, 1), (7, 7), STEEL);
            c.rect(9, 2, 3, 5, [150, 60, 60]);
            c.ellipse((8.0, 10.5), (6.0, 4.5), LEATHER);
            c.rect(3, 6, 10, 2, shade(LEATHER, 0.7));
            c.rect(7, 9, 3, 2, GOLD);
        }
        // A bubbling flask.
        SkillId::Alchemy => {
            c.rect(6, 2, 4, 5, [196, 212, 220]);
            c.rect(5, 1, 6, 1, WOOD);
            c.triangle((8.0, 4.0), (1.5, 14.0), (14.5, 14.0), [196, 212, 220]);
            c.triangle((8.0, 7.5), (3.5, 13.0), (12.5, 13.0), [106, 190, 108]);
            c.set(7, 10, [206, 246, 196]);
            c.set(9, 11, [206, 246, 196]);
            c.set(8, 5, [106, 190, 108]);
        }
        // Somebody sitting with a light above them.
        SkillId::Meditation => {
            c.ellipse((8.0, 2.0), (1.6, 1.6), SKY);
            c.ellipse((8.0, 6.0), (2.0, 2.2), SKIN);
            c.triangle((8.0, 6.5), (3.5, 13.0), (12.5, 13.0), SKY);
            c.ellipse((8.0, 13.0), (6.0, 1.8), shade(SKY, 0.7));
        }
        // A shield.
        SkillId::IronSkin => {
            shield(&mut c, STEEL);
            c.rect(7, 3, 2, 10, shade(STEEL, 0.6));
            c.rect(4, 6, 8, 2, shade(STEEL, 0.6));
        }
        // An eye.
        SkillId::KeenEye => {
            c.ellipse((8.0, 8.0), (6.8, 4.2), PALE);
            c.ellipse((8.0, 8.0), (3.2, 3.2), [86, 140, 88]);
            c.ellipse((8.0, 8.0), (1.6, 1.6), DARK);
            c.set(9, 6, [255, 255, 255]);
        }
        // A boot with the wind behind it.
        SkillId::QuickStep => {
            boot(&mut c, 6);
            for (y, x) in [(4, 2), (7, 1), (10, 2)] {
                c.rect(x, y, 3, 1, PALE);
            }
        }
        // A drop of blood.
        SkillId::Bloodthirst => {
            c.triangle((8.0, 1.0), (3.6, 9.0), (12.4, 9.0), BLOOD);
            c.ellipse((8.0, 10.0), (4.6, 4.4), BLOOD);
            c.rect(6, 9, 1, 3, [240, 140, 132]);
        }
        // A compass.
        SkillId::Pathfinding => {
            c.ellipse((8.0, 8.0), (6.5, 6.5), shade(GOLD, 0.75));
            c.ellipse((8.0, 8.0), (5.0, 5.0), PALE);
            c.triangle((12.0, 4.0), (6.8, 7.2), (8.8, 9.2), BLOOD);
            c.triangle((4.0, 12.0), (6.8, 7.2), (8.8, 9.2), DARK);
        }
        // Three steps up.
        SkillId::Discipline => {
            c.rect(2, 11, 4, 3, shade(GOLD, 0.6));
            c.rect(6, 8, 4, 6, shade(GOLD, 0.8));
            c.rect(10, 5, 4, 9, GOLD);
            c.triangle((12.0, 0.5), (9.5, 3.6), (14.5, 3.6), PALE);
        }
        // A padlock.
        SkillId::Lockpicking => {
            c.ellipse((8.0, 6.0), (4.0, 4.5), STEEL);
            c.ellipse((8.0, 6.5), (2.2, 3.0), DARK);
            c.rect(3, 7, 10, 7, GOLD);
            c.ellipse((8.0, 10.0), (1.4, 1.4), DARK);
            c.rect(7, 10, 2, 3, DARK);
        }
        // A hood with nothing but eyes in it.
        SkillId::Sneaking => {
            let cloth = [84, 78, 116];
            c.triangle((8.0, 0.5), (2.0, 9.0), (14.0, 9.0), cloth);
            c.rect(2, 9, 12, 5, cloth);
            c.ellipse((8.0, 9.0), (3.8, 4.0), [22, 20, 30]);
            c.set(6, 8, GOLD);
            c.set(9, 8, GOLD);
        }
        // A dagger from behind.
        SkillId::Ambush => {
            c.triangle((8.0, 15.0), (5.8, 6.0), (10.2, 6.0), STEEL);
            c.rect(8, 6, 1, 7, shade(STEEL, 0.65));
            c.rect(4, 5, 8, 1, GOLD);
            c.rect(7, 1, 2, 4, LEATHER);
        }
        // Something said, with gold in it.
        SkillId::Persuasion => {
            c.ellipse((8.0, 6.5), (6.5, 5.0), PALE);
            c.triangle((4.0, 9.0), (8.0, 10.5), (3.0, 15.0), PALE);
            c.ellipse((8.0, 6.5), (2.6, 2.6), GOLD);
            c.rect(8, 5, 1, 3, shade(GOLD, 0.6));
        }
        // A heart that has been mended.
        SkillId::Stubbornness => {
            c.ellipse((5.2, 5.5), (3.4, 3.4), BLOOD);
            c.ellipse((10.8, 5.5), (3.4, 3.4), BLOOD);
            c.triangle((2.2, 7.0), (13.8, 7.0), (8.0, 14.5), BLOOD);
            c.line((8, 4), (6, 7), PALE);
            c.line((6, 7), (9, 9), PALE);
            c.line((9, 9), (8, 12), PALE);
        }
        // A banner.
        SkillId::Leadership => {
            c.rect(3, 1, 1, 14, WOOD);
            c.rect(4, 2, 9, 7, BLOOD);
            c.triangle((9.5, 5.5), (13.5, 1.5), (13.5, 9.5), DARK);
            for y in 2..9 {
                let cut = 4 - (y - 5i32).abs();
                for x in 0..cut {
                    c.set_alpha(13 - x, y, [0, 0, 0], 0);
                }
            }
            c.rect(6, 4, 2, 3, GOLD);
        }
        // A road to the horizon.
        SkillId::Wayfaring => {
            c.ellipse((11.0, 5.0), (2.6, 2.6), GOLD);
            c.rect(1, 7, 14, 7, LEAF);
            c.triangle((7.0, 6.5), (2.5, 14.0), (11.5, 14.0), [206, 180, 130]);
        }
        // A paw in a noose.
        SkillId::Taming => {
            c.ellipse((8.0, 10.5), (3.8, 3.2), LEATHER);
            for (x, y) in [(3.0, 7.0), (6.3, 4.5), (9.7, 4.5), (13.0, 7.0)] {
                c.ellipse((x, y), (1.5, 1.8), LEATHER);
            }
            c.ellipse((8.0, 11.0), (1.8, 1.4), shade(LEATHER, 1.4));
        }
        // A bandage with a cross on it.
        SkillId::Toughness => {
            c.ellipse((8.0, 8.0), (6.4, 6.4), PALE);
            c.rect(7, 4, 2, 8, BLOOD);
            c.rect(4, 7, 8, 2, BLOOD);
        }
        // Two blades that meet.
        SkillId::Parrying => {
            for (from, to) in [((2, 1), (12, 11)), ((13, 1), (3, 11))] {
                c.line(from, to, STEEL);
                c.line((from.0, from.1 + 1), (to.0, to.1 + 1), shade(STEEL, 0.65));
            }
            c.line((10, 13), (14, 9), GOLD);
            c.line((1, 9), (5, 13), GOLD);
            c.rect(13, 12, 2, 2, LEATHER);
            c.rect(1, 12, 2, 2, LEATHER);
        }
        // An arrow through a target.
        SkillId::PiercingArrows => {
            c.ellipse((8.0, 8.0), (3.0, 6.5), BLOOD);
            c.ellipse((8.0, 8.0), (1.6, 4.2), PALE);
            c.rect(1, 7, 11, 1, WOOD);
            c.triangle((15.5, 7.5), (11.0, 4.8), (11.0, 10.2), STEEL);
            c.rect(1, 6, 2, 1, PALE);
            c.rect(1, 8, 2, 1, PALE);
        }
        // A spark held between rings.
        SkillId::Focus => {
            c.ellipse((8.0, 8.0), (6.6, 6.6), shade(SKY, 0.55));
            c.ellipse((8.0, 8.0), (5.0, 5.0), DARK);
            c.ellipse((8.0, 8.0), (3.4, 3.4), SKY);
            c.ellipse((8.0, 8.0), (1.6, 1.6), [240, 250, 255]);
        }
        // Three cuts at once.
        SkillId::Flurry => {
            for (x, colour) in [(0, shade(STEEL, 0.65)), (4, shade(STEEL, 0.85)), (8, PALE)] {
                c.line((x + 6, 1), (x + 1, 13), colour);
                c.line((x + 6, 2), (x + 2, 11), colour);
            }
        }
    }
    c.outline()
}

fn shield(c: &mut Canvas, colour: Rgb) {
    c.rect(3, 2, 10, 6, colour);
    c.triangle((3.0, 8.0), (13.0, 8.0), (8.0, 15.0), colour);
}

fn boot(c: &mut Canvas, x: i32) {
    c.rect(x, 2, 4, 9, LEATHER);
    c.rect(x, 9, 8, 4, LEATHER);
    c.rect(x, 2, 4, 2, shade(LEATHER, 1.4));
    c.rect(x, 13, 8, 1, shade(LEATHER, 0.5));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_skill_has_a_sign_of_its_own() {
        let signs = SkillId::ALL.map(|skill| sign(skill).into_figure().data.unwrap());
        let different: HashSet<_> = signs.iter().collect();
        assert_eq!(different.len(), SkillId::ALL.len());
    }
}
