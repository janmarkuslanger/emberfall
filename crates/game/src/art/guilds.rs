//! The emblem of every guild, and the halls that carry it.

use emberfall_core::guild::GuildId;
use emberfall_core::world::PropKind;

use super::buildings::{Finish, banner, building};
use super::canvas::{Canvas, Rgb, shade};

const GOLD: Rgb = [232, 188, 84];
const STEEL: Rgb = [186, 194, 208];
const PALE: Rgb = [232, 230, 216];
const WOOD: Rgb = [132, 90, 56];
const DARK: Rgb = [46, 42, 54];

/// The cloth that a guild hangs out.
fn cloth(guild: GuildId) -> Rgb {
    match guild {
        GuildId::Mages => [74, 62, 132],
        GuildId::Hunters => [52, 92, 66],
        GuildId::Thieves => [62, 62, 74],
        GuildId::Mercenaries => [140, 46, 48],
        GuildId::Wayfinders => [34, 104, 112],
    }
}

/// A 16 by 16 picture for the pages about a guild.
pub fn emblem(guild: GuildId) -> Canvas {
    let mut c = Canvas::new(16, 16);
    let cloth = cloth(guild);
    c.rect(2, 1, 12, 11, cloth);
    c.triangle((2.0, 12.0), (14.0, 12.0), (8.0, 16.0), cloth);
    c.rect(2, 1, 12, 1, shade(cloth, 1.5));
    c.rect(13, 2, 1, 10, shade(cloth, 0.7));
    match guild {
        // A flame in a bowl.
        GuildId::Mages => {
            c.triangle((8.0, 2.0), (5.0, 9.0), (11.0, 9.0), [240, 140, 58]);
            c.ellipse((8.0, 8.0), (2.8, 2.4), [240, 140, 58]);
            c.ellipse((8.0, 8.4), (1.5, 1.6), [255, 226, 140]);
            c.rect(4, 10, 8, 1, GOLD);
            c.rect(6, 11, 4, 1, GOLD);
        }
        // The head of a wolf.
        GuildId::Hunters => {
            c.triangle((4.0, 3.0), (4.0, 8.0), (8.0, 7.0), STEEL);
            c.triangle((12.0, 3.0), (12.0, 8.0), (8.0, 7.0), STEEL);
            c.ellipse((8.0, 7.5), (4.0, 2.6), STEEL);
            c.triangle((5.0, 9.0), (11.0, 9.0), (8.0, 13.5), shade(STEEL, 0.8));
            c.set(6, 7, DARK);
            c.set(9, 7, DARK);
            c.rect(7, 11, 2, 1, DARK);
        }
        // A key in a loop of rope.
        GuildId::Thieves => {
            c.ellipse((8.0, 5.0), (3.2, 3.0), GOLD);
            c.ellipse((8.0, 5.0), (1.5, 1.4), cloth);
            c.rect(7, 7, 2, 6, GOLD);
            c.rect(9, 9, 2, 1, GOLD);
            c.rect(9, 11, 2, 1, GOLD);
        }
        // Two crossed swords.
        GuildId::Mercenaries => {
            c.line((4, 3), (11, 10), STEEL);
            c.line((11, 3), (4, 10), STEEL);
            c.line((9, 11), (11, 9), GOLD);
            c.line((4, 9), (6, 11), GOLD);
            c.set(12, 11, WOOD);
            c.set(3, 11, WOOD);
        }
        // The rose of a compass.
        GuildId::Wayfinders => {
            c.triangle((8.0, 2.0), (6.2, 7.0), (9.8, 7.0), PALE);
            c.triangle((8.0, 13.0), (6.2, 7.0), (9.8, 7.0), shade(PALE, 0.7));
            c.triangle((3.0, 7.5), (8.0, 5.8), (8.0, 9.2), GOLD);
            c.triangle((13.0, 7.5), (8.0, 5.8), (8.0, 9.2), shade(GOLD, 0.8));
            c.rect(7, 7, 2, 1, DARK);
        }
    }
    c
}

/// What hangs at the hall of the thieves. They make ropes, if anybody asks.
fn coil() -> Canvas {
    let mut c = Canvas::new(16, 16);
    let rope = [204, 172, 116];
    c.rect(2, 1, 12, 13, shade(WOOD, 0.6));
    c.rect(3, 2, 10, 11, WOOD);
    c.ellipse((8.0, 7.0), (4.4, 4.4), rope);
    c.ellipse((8.0, 7.0), (3.2, 3.2), shade(rope, 0.6));
    c.ellipse((8.0, 7.0), (2.4, 2.4), rope);
    c.ellipse((8.0, 7.0), (1.2, 1.2), WOOD);
    c.line((10, 10), (11, 12), rope);
    c
}

/// A guild hall in the colours of whoever meets in it.
pub fn hall(guild: GuildId, finish: Option<Finish>) -> Option<Canvas> {
    let mut c = building(PropKind::GuildHall, finish, 0)?;
    let (width, height, middle) = (c.width, c.height, c.width / 2);
    let sign = emblem(guild);
    let cloth = cloth(guild);
    // The thieves do not want to be found. They make ropes, if anybody asks.
    if guild == GuildId::Thieves {
        let coil = coil();
        for x in [middle - 33, middle + 19] {
            c.paste(&coil, (0, 0, 16, 16), (x, height - 36));
        }
        return Some(c);
    }
    for x in [7, middle - 36, middle + 20, width - 23] {
        banner(&mut c, (x, height - 41, 16, 36), cloth);
        c.paste(&sign, (2, 2, 12, 13), (x + 2, height - 34));
    }
    // A flag that can be seen over the roofs, and a shield on the gable.
    c.rect(middle, 1, 1, 14, [92, 72, 50]);
    c.rect(middle + 1, 1, 14, 8, cloth);
    c.rect(middle + 1, 4, 14, 2, shade(cloth, 1.6));
    c.ellipse((middle as f32, 32.0), (13.0, 13.0), shade(GOLD, 0.75));
    c.ellipse((middle as f32, 32.0), (11.5, 11.5), cloth);
    c.paste(&sign, (2, 2, 12, 13), (middle - 6, 26));
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_guild_has_an_emblem_and_a_hall_of_its_own() {
        let emblems = GuildId::ALL.map(|guild| emblem(guild).into_figure().data.unwrap());
        assert_eq!(HashSet::from(emblems).len(), GuildId::ALL.len());
        let halls = GuildId::ALL.map(|guild| hall(guild, None).unwrap().into_figure().data);
        assert_eq!(HashSet::from(halls).len(), GuildId::ALL.len());
    }
}
