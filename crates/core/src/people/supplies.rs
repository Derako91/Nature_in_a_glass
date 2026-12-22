//! Mitgebrachte Rohstoffe (v0.26, ADR 0013): Wer von einer Insel mit
//! Feuerstein oder Ton übersetzt, nimmt einen Vorrat mit. Er reicht einige
//! Jahre; danach gibt es dort Steinbeile oder Tongefäße nur noch, wenn neuer
//! kommt.

use super::{NewsKind, People, PeopleNews};
use crate::materials::{MATERIALS, Material, SUPPLY_YEARS};
use crate::world::World;
use serde::{Deserialize, Serialize};

/// Ein mitgebrachter Vorrat auf einer Insel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Supply {
    pub island: u32,
    /// Bit von `materials::Material`.
    pub material: u8,
    /// Bis zu diesem Tag reicht er.
    pub until_day: u64,
}

fn island_of(world: &World, tile: u32) -> Option<u32> {
    world.island_at(tile as usize).map(|i| i.id)
}

/// Rohstoffe, die auf einer Insel vorkommen oder noch als Vorrat da sind.
pub fn materials_on(people: &People, world: &World, island: Option<u32>, day: u64) -> u8 {
    let Some(id) = island else {
        return 0;
    };
    let found = world
        .islands
        .iter()
        .find(|i| i.id == id)
        .map(|i| i.materials)
        .unwrap_or(0);
    let brought = people
        .supplies
        .iter()
        .filter(|s| s.island == id && s.until_day > day)
        .fold(0, |a, s| a | s.material);
    found | brought
}

/// Hat man an diesem Feld den Rohstoff zur Hand?
pub fn has(people: &People, world: &World, tile: u32, m: Material, day: u64) -> bool {
    materials_on(people, world, island_of(world, tile), day) & m.bit() != 0
}

/// Wer von `from_island` nach `to_island` fährt, nimmt einen Vorrat der
/// Rohstoffe mit, die man drüben nicht findet und für die man das Werkzeug
/// kennt (`tools`: Bits der Werkzeuge der Mitfahrenden). Liefert, was neu ist.
pub(super) fn carry(
    people: &mut People,
    world: &World,
    from_island: Option<u32>,
    to_island: u32,
    tools: u8,
    day: u64,
) -> u8 {
    let have = materials_on(people, world, from_island, day);
    let there = materials_on(people, world, Some(to_island), day);
    let found_there = world
        .islands
        .iter()
        .find(|i| i.id == to_island)
        .map(|i| i.materials)
        .unwrap_or(0);
    let mut new = 0;
    for m in MATERIALS {
        let needed = match m {
            Material::Flint => super::Tool::Axe,
            Material::Clay => super::Tool::Pot,
        };
        if have & m.bit() == 0 || found_there & m.bit() != 0 || tools & needed.bit() == 0 {
            continue;
        }
        if there & m.bit() == 0 {
            new |= m.bit();
        }
        // Vorrat auffrischen
        let until = day + SUPPLY_YEARS * 365;
        match people
            .supplies
            .iter_mut()
            .find(|s| s.island == to_island && s.material == m.bit())
        {
            Some(s) => s.until_day = s.until_day.max(until),
            None => people.supplies.push(Supply {
                island: to_island,
                material: m.bit(),
                until_day: until,
            }),
        }
    }
    new
}

/// Ein Tag: aufgebrauchte Vorräte melden und entfernen.
pub(super) fn supplies_day(
    people: &mut People,
    world: &World,
    now: u64,
    news: &mut Vec<PeopleNews>,
) {
    let day = now / 24;
    let mut k = 0;
    while k < people.supplies.len() {
        let s = &people.supplies[k];
        if s.until_day > day {
            k += 1;
            continue;
        }
        let s = people.supplies.remove(k);
        let Some(isl) = world.islands.iter().find(|i| i.id == s.island) else {
            continue;
        };
        let Some(m) = MATERIALS.into_iter().find(|m| m.bit() == s.material) else {
            continue;
        };
        // Nur melden, wenn dort jemand lebt.
        let lives = people
            .list
            .iter()
            .any(|p| p.visit.is_none() && island_of(world, p.tile) == Some(s.island));
        if lives {
            news.push(PeopleNews {
                kind: NewsKind::ToolLost,
                tile: isl.center,
                text: format!(
                    "Auf {} ist der mitgebrachte {} aufgebraucht – {} gibt es dort erst wieder, wenn jemand neuen bringt.",
                    isl.name,
                    m.name(),
                    m.made()
                ),
            });
        }
    }
}
