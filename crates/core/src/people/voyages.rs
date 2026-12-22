//! Überfahrten (v0.20, ADR 0012 Etappe 2): mit dem Einbaum zu anderen Inseln.
//!
//! Niemand schickt Menschen über das Meer (Prinzip 1). Wer einen Einbaum
//! bauen kann und am Ufer steht, sieht bei klarem Wetter manchmal Land am
//! Horizont – eine andere Insel. Das Wissen ist persönlich (Prinzip 6): Nur
//! wer sie gesehen hat (oder gerade daneben steht), kennt sie.
//!
//! Wer eine andere Insel kennt und Grund hat, fortzugehen – das Lager ist zu
//! eng, Holz fehlt, man hungert –, fährt bei ruhigem Wetter mit Partner und
//! Kindern hinüber. Ohne Not geschieht das selten, aus Neugier. Auf der neuen
//! Insel kennt man nichts: keine Wasserstelle, keinen Futterplatz. Die Fahrt
//! selbst ist gefährlich, je weiter, desto mehr.
//!
//! Auslegerboote (v0.23): Wer es kann, baut am Lager mit vielen Händen und
//! viel Holz ein großes Boot. Damit fahren mehrere Familien mit Vorräten und
//! – wenn es drüben keine gibt – ein paar Kaninchen. Ein Dorf ohne Wald baut
//! kein Boot mehr. Boote fahren auch zurück: Wer drüben zu wenige ist und
//! hungert, kehrt heim; wer auf seiner Insel niemanden findet, sucht drüben
//! einen Partner.
//!
//! Besuche (v0.24): Wer ein Auslegerboot am Lager hat und drüben Menschen
//! weiß, fährt manchmal zu zweit oder dritt hinüber, bleibt ein bis drei
//! Wochen im fremden Lager und kehrt heim. Gäste schauen genau hin, und
//! Gastgeber zeigen gern, was sie können: So wandert Wissen zwischen den
//! Inseln. Wer drüben einen Partner findet, bleibt.

use serde::{Deserialize, Serialize};

use super::{Activity, Cause, NewsKind, People, PeopleNews, Person, PlaceKind, Sex, Tool};
use crate::animals::Animals;
use crate::climate::Weather;
use crate::rng::Rng;
use crate::world::World;

/// So weit sieht man vom Ufer aus Land (Felder).
pub const VIEW: i32 = 30;
/// Inseln ab dieser Größe sieht man und fährt man an (Felder).
pub const MIN_ISLAND: u32 = 40;
/// Bei mehr Wind als diesem fährt niemand los.
const CALM: f32 = 0.4;
/// Chance je Tag, Land zu entdecken (klare Sicht, am Ufer).
const SEE_CHANCE: f32 = 0.05;
/// Chance je Tag aufzubrechen: mit Grund …
const GO_PRESSED: f32 = 0.01;
/// … und aus reiner Neugier.
const GO_CURIOUS: f32 = 0.002;
/// So viele Menschen bleiben mindestens auf der Heimatinsel zurück.
const STAY_BEHIND: usize = 8;
/// Gefahr zu kentern je Feld offenen Meeres.
const RISK_PER_TILE: f32 = 0.001;
/// Im Auslegerboot ist die Fahrt viel sicherer (Faktor).
const OUTRIGGER_SAFETY: f32 = 0.25;
/// Holz für ein Auslegerboot (Tageslasten).
pub const BOAT_WOOD: f32 = 30.0;
/// So viel Holz über den Feuervorrat hinaus holt man für den Bootsbau.
pub const BOAT_WOOD_STOCK: f32 = 4.0;
/// Plätze im Auslegerboot.
pub const BOAT_SEATS: usize = 10;
/// Vorräte, die ein Auslegerboot mitnimmt (Rationen).
const BOAT_CARGO: f32 = 30.0;
/// So weit darf das Auslegerboot vom Aufbruchsort liegen (Felder).
const BOAT_REACH: i32 = 8;
/// So schnell verrottet ein Auslegerboot (Anteil je Tag): etwa 15 Jahre.
const BOAT_DECAY: f32 = 1.0 / (15.0 * 365.0);
/// So viele Kaninchen nimmt man mit, wenn es drüben keine gibt.
const RABBITS_ABOARD: f32 = 4.0;

/// Chance je Tag, dass ein Lager mit Auslegerboot Leute zu Besuch schickt
/// (etwa alle drei Jahre).
const VISIT_CHANCE: f32 = 0.001;
/// Höchstens so viele fahren zu Besuch.
const VISIT_CREW: usize = 3;
/// So viele bleiben mindestens im eigenen Lager.
const VISIT_STAY: usize = 3;
/// Ein Besuch dauert so viele Tage (plus bis zu `VISIT_EXTRA`).
const VISIT_DAYS: u32 = 10;
const VISIT_EXTRA: u32 = 11;
/// Chance je Tag auf eine Fahrt, wenn drüben etwas zu holen ist, das daheim
/// fehlt (Tausch, v0.27): etwa zweimal im Jahr statt alle drei Jahre.
const TRADE_CHANCE: f32 = 0.006;
/// Unter so viel Vorrat (Rationen) ist ein Lager knapp …
const FOOD_LOW: f32 = 20.0;
/// … über so viel hat es reichlich und gibt ab.
const FOOD_HIGH: f32 = 80.0;

/// Vorräte, die ein Lager mit reichlich einem knappen abgibt.
fn food_gift(giver: f32, taker: f32) -> f32 {
    if taker < FOOD_LOW && giver > FOOD_HIGH {
        ((giver - taker) / 2.0).min(BOAT_CARGO)
    } else {
        0.0
    }
}

fn camp_store(people: &People, camp: u32) -> f32 {
    people
        .camps
        .iter()
        .find(|c| c.id == camp)
        .map(|c| c.store)
        .unwrap_or(0.0)
}

fn move_food(people: &mut People, from: u32, to: u32, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    for c in &mut people.camps {
        if c.id == from {
            c.store -= amount;
        } else if c.id == to {
            c.store += amount;
        }
    }
}

/// Getauschtes in Worten: „Feuerstein, Saatgut von Wildgetreide und Vorräte
/// (20 Rationen)“.
fn goods(materials: u8, seeds: u8, food: f32) -> String {
    let mut list: Vec<String> = Vec::new();
    if materials != 0 {
        list.push(crate::materials::names(materials));
    }
    if seeds != 0 {
        list.push(format!("Saatgut von {}", crate::crops::names(seeds)));
    }
    if food >= 1.0 {
        list.push(format!("Vorräte ({:.0} Rationen)", food));
    }
    match list.len() {
        0 => String::new(),
        1 => list.remove(0),
        n => format!("{} und {}", list[..n - 1].join(", "), list[n - 1]),
    }
}

/// Gartenpflanzen eines Lagers, die es auf einer anderen Insel nicht gibt.
fn seeds_missing(people: &People, world: &World, camp: u32, island: u32) -> u8 {
    people
        .gardens
        .iter()
        .filter(|g| g.camp == camp)
        .fold(0u8, |a, g| a | g.crop)
        & !super::gardens::available(people, world, Some(island))
}

/// Unterwegs zu Besuch: woher man kommt, wo man zu Gast ist, wann es heimgeht.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Visit {
    pub home_camp: u32,
    pub home_island: u32,
    /// Ufer, an dem das Boot daheim lag.
    pub home_shore: u32,
    pub host_camp: u32,
    pub host_island: u32,
    /// Ufer drüben, an dem das Boot liegt.
    pub boat_tile: u32,
    pub until_day: u64,
    /// Was der Gast vor der Fahrt konnte (Werkzeug-Bits).
    pub tools_before: u8,
    /// Was die Gastgeber zusammen vor dem Besuch konnten.
    pub hosts_before: u8,
    /// Was die Gäste zum Tausch mitbrachten (seit Format 25): Rohstoffe,
    /// Saatgut (Bits) und Vorräte (Rationen).
    #[serde(default)]
    pub gave_materials: u8,
    #[serde(default)]
    pub gave_seeds: u8,
    #[serde(default)]
    pub gave_food: f32,
    /// Ob das Mitgebrachte drüben etwas Neues war.
    #[serde(default)]
    pub gave_new: bool,
}

/// Ein Auslegerboot, das am Ufer liegt.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BigBoat {
    /// Ufer, an dem es liegt.
    pub tile: u32,
    pub built_hours: u64,
    /// 1 = neu, 0 = verrottet.
    pub condition: f32,
}

/// Warum ein Boot ablegt.
#[derive(Clone, Copy, PartialEq)]
enum Why {
    /// Eine oder mehrere Familien suchen neues Land.
    Settle,
    /// Wenige, die drüben nicht zurechtkommen, kehren heim.
    Return,
    /// Allein auf der Suche nach einem Partner.
    Partner,
}

/// Wer gerade zu Besuch ist, bricht nicht anderswohin auf.
fn visiting(p: &Person) -> bool {
    p.visit.is_some()
}

/// Inseln, die groß genug zum Ansteuern sind (feste Reihenfolge).
pub(super) fn big_islands(world: &World) -> usize {
    world
        .islands
        .iter()
        .filter(|i| i.tiles >= MIN_ISLAND)
        .count()
}

fn island_id(world: &World, i: usize) -> Option<u32> {
    world
        .island_at(i)
        .filter(|is| is.tiles >= MIN_ISLAND)
        .map(|is| is.id)
}

fn bit(id: u32) -> u32 {
    if id < 32 { 1 << id } else { 0 }
}

/// Wie weit es von jedem Feld übers Meer bis zu jeder großen Insel ist und
/// wo man dort zuerst an Land käme. Einmal je Welt berechnet.
#[derive(Debug, Clone, Default)]
pub struct Sight {
    key: (usize, usize),
    ids: Vec<u32>,
    dist: Vec<Vec<u16>>,
    landing: Vec<Vec<u32>>,
}

impl Sight {
    fn prepare(&mut self, world: &World) {
        let key = (world.tiles.len(), world.islands.len());
        if self.key == key && !self.ids.is_empty() {
            return;
        }
        self.key = key;
        self.ids = world
            .islands
            .iter()
            .filter(|i| i.tiles >= MIN_ISLAND)
            .map(|i| i.id)
            .collect();
        let n = world.tiles.len();
        self.dist.clear();
        self.landing.clear();
        for &id in &self.ids {
            // Breitensuche übers Meer, ausgehend von allem Land der Insel
            let mut dist = vec![u16::MAX; n];
            let mut landing = vec![u32::MAX; n];
            let mut queue: std::collections::VecDeque<usize> = Default::default();
            for i in 0..n {
                if super::standable(world, i) && island_id(world, i) == Some(id) {
                    dist[i] = 0;
                    landing[i] = i as u32;
                    queue.push_back(i);
                }
            }
            while let Some(i) = queue.pop_front() {
                let d = dist[i];
                if d as i32 >= VIEW {
                    continue;
                }
                for j in world.neighbors(i) {
                    if dist[j] != u16::MAX {
                        continue;
                    }
                    dist[j] = d + 1;
                    landing[j] = landing[i];
                    // Weiter geht es nur übers Meer; fremdes Ufer ist Ziel.
                    if world.tiles[j].is_ocean() {
                        queue.push_back(j);
                    }
                }
            }
            self.dist.push(dist);
            self.landing.push(landing);
        }
    }

    /// Andere Inseln in Sichtweite: (Insel, Landeplatz, Abstand), nach Insel.
    fn in_view(&self, from: u32, home: u32) -> Vec<(u32, u32, i32)> {
        let f = from as usize;
        self.ids
            .iter()
            .enumerate()
            .filter(|&(_, &id)| id != home)
            .filter_map(|(k, &id)| {
                let d = *self.dist[k].get(f)?;
                (d != u16::MAX && (d as i32) <= VIEW).then(|| (id, self.landing[k][f], d as i32))
            })
            .collect()
    }
}

fn island_name(world: &World, id: u32) -> String {
    world
        .islands
        .get(id as usize)
        .map(|i| i.name.clone())
        .unwrap_or_else(|| "eine andere Insel".to_string())
}

fn names(list: &[String]) -> String {
    match list.len() {
        0 => String::new(),
        1 => list[0].clone(),
        n => format!("{} und {}", list[..n - 1].join(", "), list[n - 1]),
    }
}

/// Ein Tag: Land sehen, aufbrechen, übersetzen.
#[allow(clippy::too_many_arguments)]
pub(super) fn voyages_day(
    people: &mut People,
    world: &World,
    weather: &Weather,
    now: u64,
    rng: &mut Rng,
    sight: &mut Sight,
    animals: &mut Animals,
    news: &mut Vec<PeopleNews>,
) {
    // Auf einer einzelnen Insel gibt es nichts zu sehen – und keinen Zufall
    // zu verbrauchen.
    if big_islands(world) < 2 {
        return;
    }
    // Wer schon Menschen auf einer Insel gesehen hat, gilt dort als angekommen.
    for p in &people.list {
        if let Some(id) = island_id(world, p.tile as usize) {
            people.reached |= bit(id);
        }
    }
    if weather.wind_speed >= CALM {
        return;
    }
    sight.prepare(world);

    // --- Land am Horizont ---
    for k in 0..people.list.len() {
        let p = &people.list[k];
        if p.is_child() || !p.knows(Tool::Boat) || !super::coastal(world, p.tile as usize) {
            continue;
        }
        let Some(home) = island_id(world, p.tile as usize) else {
            continue;
        };
        let tile = p.tile;
        let new: Vec<(u32, u32, i32)> = sight
            .in_view(tile, home)
            .into_iter()
            .filter(|v| people.list[k].seen & bit(v.0) == 0)
            .collect();
        let Some(&(id, _, d)) = new.first() else {
            continue;
        };
        if !rng.chance(SEE_CHANCE) {
            continue;
        }
        let name = island_name(world, id);
        let (x, y) = world.xy(tile as usize);
        for q in &mut people.list {
            if q.tile == tile && q.seen & bit(id) == 0 && !q.is_child() {
                q.seen |= bit(id);
                q.note(
                    now,
                    format!(
                        "Sieht vom Ufer bei ({x}, {y}) Land am Horizont, etwa {d} Felder übers Meer: {name}."
                    ),
                );
            }
        }
    }

    // --- Aufbruch: Familien suchen neues Land ---
    let mut gone: Vec<u32> = Vec::new();
    for k in 0..people.list.len() {
        let p = &people.list[k];
        if gone.contains(&p.id)
            || visiting(p)
            || p.is_child()
            || p.seen == 0
            || !p.knows(Tool::Boat)
            || p.settle != 0
            || p.partner == 0
            || p.injury >= 0.2
            || p.health <= 0.6
            || p.age_years() >= 40
            || !super::coastal(world, p.tile as usize)
        {
            continue;
        }
        let Some(home) = island_id(world, p.tile as usize) else {
            continue;
        };
        let partner = p.partner;
        let tile = p.tile;
        // Der Partner muss in der Nähe sein.
        let Some(pk) = people
            .list
            .iter()
            .position(|q| q.id == partner && super::cheb(world, q.tile, tile) <= 3)
        else {
            continue;
        };
        // Grund zum Fortgehen?
        let camp = people.camps.iter().find(|c| c.id == p.camp && !c.abandoned);
        let pressed = match camp {
            Some(c) => {
                let members = people.list.iter().filter(|q| q.camp == c.id).count();
                members > (c.huts.max(1) as usize) * super::camps::HUT_PEOPLE
                    || c.no_wood_days >= 90
                    || (c.store < 5.0 && p.hunger > 0.4)
            }
            None => p.hunger > 0.4,
        };
        // Eine kleine Gruppe lässt man nicht zurück: Es müssen genug bleiben.
        let staying = on_island(people, world, home);
        if staying < STAY_BEHIND + 2 {
            continue;
        }
        let chance = if pressed { GO_PRESSED } else { GO_CURIOUS };
        if !rng.chance(chance) {
            continue;
        }
        // Ziel: die gesehene Insel mit den wenigsten Menschen.
        let view = sight.in_view(tile, home);
        let target = view
            .iter()
            .filter(|v| people.list[k].seen & bit(v.0) != 0)
            .min_by_key(|v| (on_island(people, world, v.0), v.2, v.0))
            .copied();
        let Some(target) = target else {
            continue;
        };
        let mut crew = family(people, world, k, pk, tile, &gone);
        // Mit dem Auslegerboot kommen weitere Familien aus dem Lager mit –
        // wenn es eng ist und genug zurückbleiben.
        let boat = boat_near(people, world, home, tile);
        if let Some(_b) = boat
            && pressed
        {
            let cid = people.list[k].camp;
            for j in 0..people.list.len() {
                let q = &people.list[j];
                if crew.contains(&j)
                    || gone.contains(&q.id)
                    || visiting(q)
                    || q.is_child()
                    || q.partner == 0
                    || q.camp != cid
                    || cid == 0
                    || !super::camps::free(q)
                    || q.settle != 0
                {
                    continue;
                }
                let Some(qk) = people
                    .list
                    .iter()
                    .position(|r| r.id == q.partner && r.camp == cid && super::camps::free(r))
                else {
                    continue;
                };
                if crew.contains(&qk) {
                    continue;
                }
                let more = family(people, world, j, qk, q.tile, &gone);
                if crew.len() + more.len() > BOAT_SEATS
                    || staying - crew.len() - more.len() < STAY_BEHIND
                {
                    continue;
                }
                crew.extend(more);
            }
        }
        for &j in &crew {
            gone.push(people.list[j].id);
        }
        sail(
            people,
            animals,
            world,
            &crew,
            home,
            target,
            boat,
            Why::Settle,
            now,
            rng,
            news,
        );
    }

    // --- Heimkehr: zu wenige drüben, und sie hungern ---
    for k in 0..people.list.len() {
        let p = &people.list[k];
        if gone.contains(&p.id)
            || visiting(p)
            || p.is_child()
            || p.hunger <= 0.5
            || !super::coastal(world, p.tile as usize)
        {
            continue;
        }
        let Some(home) = island_id(world, p.tile as usize) else {
            continue;
        };
        let tile = p.tile;
        let boat = boat_near(people, world, home, tile);
        if !p.knows(Tool::Boat) && boat.is_none() {
            continue;
        }
        let here = on_island(people, world, home);
        if here > 4 || !rng.chance(GO_PRESSED) {
            continue;
        }
        // Zurück dorthin, wo die meisten Menschen leben (und man es gesehen hat)
        let seen = people.list[k].seen;
        let target = sight
            .in_view(tile, home)
            .into_iter()
            .filter(|v| seen & bit(v.0) != 0)
            .map(|v| (on_island(people, world, v.0), v))
            .filter(|(n, _)| *n > here)
            .max_by_key(|(n, v)| (*n, std::cmp::Reverse(v.0)))
            .map(|(_, v)| v);
        let Some(target) = target else {
            continue;
        };
        // Alle in der Nähe kommen mit.
        let crew: Vec<usize> = (0..people.list.len())
            .filter(|&j| {
                !gone.contains(&people.list[j].id)
                    && !visiting(&people.list[j])
                    && super::cheb(world, people.list[j].tile, tile) <= 3
            })
            .take(BOAT_SEATS)
            .collect();
        for &j in &crew {
            gone.push(people.list[j].id);
        }
        sail(
            people,
            animals,
            world,
            &crew,
            home,
            target,
            boat,
            Why::Return,
            now,
            rng,
            news,
        );
    }

    // --- Partner von drüben ---
    for k in 0..people.list.len() {
        let p = &people.list[k];
        if gone.contains(&p.id)
            || visiting(p)
            || p.is_child()
            || p.partner != 0
            || p.age_years() < 18
            || p.age_years() >= 35
            || p.injury >= 0.2
            || p.health <= 0.6
            || p.settle != 0
            || !super::coastal(world, p.tile as usize)
        {
            continue;
        }
        let Some(home) = island_id(world, p.tile as usize) else {
            continue;
        };
        let tile = p.tile;
        let boat = boat_near(people, world, home, tile);
        if !p.knows(Tool::Boat) && boat.is_none() {
            continue;
        }
        let sex = p.sex;
        let free_match =
            |q: &Person| q.sex != sex && !q.is_child() && q.partner == 0 && q.age_years() < 40;
        if people
            .list
            .iter()
            .any(|q| free_match(q) && island_id(world, q.tile as usize) == Some(home))
        {
            continue;
        }
        if !rng.chance(GO_CURIOUS * 2.0) {
            continue;
        }
        let seen = people.list[k].seen;
        let target = sight
            .in_view(tile, home)
            .into_iter()
            .filter(|v| seen & bit(v.0) != 0)
            .filter(|v| {
                people
                    .list
                    .iter()
                    .any(|q| free_match(q) && island_id(world, q.tile as usize) == Some(v.0))
            })
            .min_by_key(|v| (v.2, v.0));
        let Some(target) = target else {
            continue;
        };
        gone.push(people.list[k].id);
        sail(
            people,
            animals,
            world,
            &[k],
            home,
            target,
            boat,
            Why::Partner,
            now,
            rng,
            news,
        );
    }

    // --- Besuche: hinfahren und heimkehren ---
    visits_home(people, world, now, rng, sight, news);
    visits_out(people, world, now, rng, sight, &gone, news);
}

/// Menschen auf einer Insel.
fn on_island(people: &People, world: &World, id: u32) -> usize {
    people
        .list
        .iter()
        .filter(|q| island_id(world, q.tile as usize) == Some(id))
        .count()
}

/// Ein Paar und die Kinder, die noch keine eigenen Wege gehen und in der Nähe sind.
fn family(
    people: &People,
    world: &World,
    a: usize,
    b: usize,
    tile: u32,
    gone: &[u32],
) -> Vec<usize> {
    let (wid, mid) = if people.list[a].sex == Sex::Female {
        (people.list[a].id, people.list[b].id)
    } else {
        (people.list[b].id, people.list[a].id)
    };
    (0..people.list.len())
        .filter(|&j| {
            let q = &people.list[j];
            j == a
                || j == b
                || (q.is_child()
                    && !gone.contains(&q.id)
                    && (q.mother == wid || q.father == mid)
                    && super::cheb(world, q.tile, tile) <= 2)
        })
        .collect()
}

/// Ein Auslegerboot am Ufer derselben Insel in Reichweite.
fn boat_near(people: &People, world: &World, island: u32, tile: u32) -> Option<usize> {
    people
        .big_boats
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            island_id(world, b.tile as usize) == Some(island)
                && super::cheb(world, b.tile, tile) <= BOAT_REACH
        })
        .min_by_key(|(i, b)| (super::cheb(world, b.tile, tile), *i))
        .map(|(i, _)| i)
}

/// Die Fahrt selbst: kentern oder ankommen, Vorräte und Tiere an Bord.
#[allow(clippy::too_many_arguments)]
fn sail(
    people: &mut People,
    animals: &mut Animals,
    world: &World,
    crew: &[usize],
    home: u32,
    (to_id, landing, dist): (u32, u32, i32),
    boat: Option<usize>,
    why: Why,
    now: u64,
    rng: &mut Rng,
    news: &mut Vec<PeopleNews>,
) {
    let tile = people.list[crew[0]].tile;
    let from_camp = people.list[crew[0]].camp;
    let adults: Vec<String> = crew
        .iter()
        .filter(|&&j| !people.list[j].is_child())
        .map(|&j| people.list[j].name.clone())
        .collect();
    let kids = crew.len() - adults.len();
    let from_name = island_name(world, home);
    let to_name = island_name(world, to_id);
    let first = people.reached & bit(to_id) == 0;
    let who = names(&adults);
    let with_kids = match (kids, adults.len()) {
        (0, _) => String::new(),
        (1, 1) => " mit dem Kind".to_string(),
        (1, _) => " mit einem Kind".to_string(),
        (n, _) => format!(" mit {n} Kindern"),
    };
    let vessel = if boat.is_some() {
        "dem Auslegerboot"
    } else {
        "dem Einbaum"
    };
    let risk = RISK_PER_TILE
        * dist as f32
        * if boat.is_some() {
            OUTRIGGER_SAFETY
        } else {
            1.0
        };
    if rng.chance(risk) {
        for &j in crew {
            let q = &mut people.list[j];
            q.health = 0.0;
            q.harm = Some(Cause::Drowned);
            q.note(
                now,
                format!("Kentert auf der Überfahrt von {from_name} nach {to_name}."),
            );
        }
        if let Some(b) = boat {
            people.big_boats.remove(b);
        }
        news.push(PeopleNews {
            kind: NewsKind::Crossing,
            tile,
            text: format!(
                "{who}{with_kids} wollen mit {vessel} nach {to_name} übersetzen – das Boot kentert auf offenem Meer, niemand kommt an."
            ),
        });
        return;
    }
    // Saatgut aus den Gärten des Lagers kommt mit, Rohstoffe als Vorrat.
    let seeds = super::gardens::carry_seeds(people, world, from_camp, to_id);
    let crew_tools = crew.iter().fold(0u8, |a, &k| a | people.list[k].tools);
    let from_island = world.island_at(tile as usize).map(|i| i.id);
    let (stones, _) =
        super::supplies::carry(people, world, from_island, to_id, crew_tools, now / 24);
    // Vorräte aus dem Lager kommen mit an Bord (nur im Auslegerboot).
    let mut cargo = 0.0;
    if boat.is_some() && why == Why::Settle {
        let cid = people.list[crew[0]].camp;
        if let Some(c) = people
            .camps
            .iter_mut()
            .find(|c| c.id == cid && !c.abandoned)
        {
            cargo = c.store.min(BOAT_CARGO);
            c.store -= cargo;
        }
    }
    // Kaninchen, wenn es drüben keine gibt (nur im Auslegerboot).
    let mut rabbits = 0.0;
    if boat.is_some() && why == Why::Settle {
        let none_there = (0..world.tiles.len()).all(|i| {
            animals.rabbits.get(i).copied().unwrap_or(0.0) < 0.5
                || island_id(world, i) != Some(to_id)
        });
        let src = world
            .neighbors(tile as usize)
            .chain(std::iter::once(tile as usize))
            .filter(|&i| animals.rabbits.get(i).copied().unwrap_or(0.0) >= RABBITS_ABOARD + 2.0)
            .min();
        if none_there && let Some(i) = src {
            animals.rabbits[i] -= RABBITS_ABOARD;
            animals.rabbits[landing as usize] += RABBITS_ABOARD;
            rabbits = RABBITS_ABOARD;
        }
    }
    let (x, y) = world.xy(landing as usize);
    let share = cargo / crew.len() as f32;
    for &j in crew {
        let q = &mut people.list[j];
        land(q, world, landing, to_id, now / 24);
        q.pack = (q.pack + share).min(q.pack_max());
        if !q.is_child() {
            let why_text = match why {
                Why::Settle => "",
                Why::Return => " Drüben waren es zu wenige, um durchzukommen.",
                Why::Partner => {
                    " Auf der eigenen Insel gab es niemanden für ein gemeinsames Leben."
                }
            };
            q.note(
                now,
                format!(
                    "Fährt mit {vessel} von {from_name} hinüber nach {to_name} und landet bei ({x}, {y}).{why_text}"
                ),
            );
        }
    }
    if let Some(b) = boat {
        people.big_boats[b].tile = landing;
    }
    let mut extra = String::new();
    if cargo >= 1.0 {
        extra.push_str(&format!(
            " An Bord: Vorräte für {} Tage",
            (cargo / crew.len() as f32).round().max(1.0)
        ));
    }
    if rabbits > 0.0 {
        extra.push_str(if cargo >= 1.0 {
            " und ein paar Kaninchen – die ersten der Insel."
        } else {
            " An Bord: ein paar Kaninchen – die ersten der Insel."
        });
    } else if cargo >= 1.0 {
        extra.push('.');
    }
    let text = match why {
        Why::Settle if first => format!(
            "Zum ersten Mal betreten Menschen {to_name}: {who}{with_kids} setzen mit {vessel} von {from_name} über und landen bei ({x}, {y}).{extra}"
        ),
        Why::Settle => format!(
            "{who}{with_kids} fahren mit {vessel} von {from_name} nach {to_name} hinüber und landen bei ({x}, {y}).{extra}"
        ),
        Why::Return => format!(
            "{who}{with_kids} kehren mit {vessel} von {from_name} nach {to_name} zurück – drüben waren sie zu wenige und hungerten."
        ),
        Why::Partner => format!(
            "{who} fährt mit {vessel} von {from_name} nach {to_name} hinüber – auf der eigenen Insel gab es niemanden für ein gemeinsames Leben."
        ),
    };
    let mut text = text;
    if seeds != 0 {
        text.push_str(&seed_text(seeds, &to_name));
    }
    if stones != 0 {
        text.push_str(&stone_text(stones, &to_name));
    }
    people.reached |= bit(to_id);
    people.crossings += 1;
    news.push(PeopleNews {
        kind: NewsKind::Crossing,
        tile: landing,
        text,
    });
}

/// „ Im Gepäck: Saatgut von Wildgetreide – das wuchs auf X bisher nicht.“
fn stone_text(stones: u8, island: &str) -> String {
    format!(
        " Dazu einen Vorrat {} – den gibt es auf {island} nicht.",
        crate::materials::names(stones)
    )
}

/// „ Im Gepäck: …“
fn seed_text(seeds: u8, island: &str) -> String {
    format!(
        " Im Gepäck: Saatgut von {} – das wuchs auf {island} bisher nicht.",
        crate::crops::names(seeds)
    )
}

/// Bootsbau am Lager: Wer ein Auslegerboot bauen kann, legt mit anderen Holz
/// dafür beiseite. Liegt schon ein Boot in der Nähe, baut man keins.
pub(super) fn build_boats(
    people: &mut People,
    world: &World,
    now: u64,
    news: &mut Vec<PeopleNews>,
) {
    if big_islands(world) < 2 {
        return;
    }
    // Boote verrotten mit der Zeit.
    for b in &mut people.big_boats {
        b.condition -= BOAT_DECAY;
    }
    people.big_boats.retain(|b| b.condition > 0.0);
    for ci in 0..people.camps.len() {
        let c = &people.camps[ci];
        if c.abandoned {
            people.camps[ci].boat_project = false;
            continue;
        }
        let (cid, ctile) = (c.id, c.tile);
        let present: Vec<usize> = (0..people.list.len())
            .filter(|&k| {
                people.list[k].camp == cid && super::cheb(world, people.list[k].tile, ctile) <= 1
            })
            .collect();
        let knows = present
            .iter()
            .any(|&k| people.list[k].knows(Tool::Outrigger));
        let shore = shore_near(world, ctile);
        let island = island_id(world, ctile as usize);
        let has_boat = island.is_some_and(|id| boat_near(people, world, id, ctile).is_some());
        let project = knows && shore.is_some() && !has_boat;
        let camp = &mut people.camps[ci];
        camp.boat_project = project;
        if !project {
            continue;
        }
        let hands = present
            .iter()
            .filter(|&&k| super::camps::free(&people.list[k]))
            .count();
        if hands < 3 {
            continue;
        }
        let spare = (camp.wood - super::camps::FIRE_RESERVE).clamp(0.0, 2.0);
        if spare <= 0.0 {
            continue;
        }
        camp.wood -= spare;
        camp.boat_work += spare;
        if camp.boat_work < BOAT_WOOD {
            continue;
        }
        camp.boat_work = 0.0;
        camp.boat_project = false;
        let Some(shore) = shore else { continue };
        people.big_boats.push(BigBoat {
            tile: shore,
            built_hours: now,
            condition: 1.0,
        });
        let builders: Vec<String> = present
            .iter()
            .filter(|&&k| super::camps::free(&people.list[k]))
            .map(|&k| people.list[k].name.clone())
            .collect();
        for &k in &present {
            if super::camps::free(&people.list[k]) {
                people.list[k].note(now, "Baut mit anderen ein Auslegerboot.".to_string());
            }
        }
        let (x, y) = world.xy(shore as usize);
        news.push(PeopleNews {
            kind: NewsKind::BoatBuilt,
            tile: shore,
            text: format!(
                "Am Ufer bei ({x}, {y}) liegt ein neues Auslegerboot – {} haben es aus vielen Stämmen gebaut. Damit können ganze Familien übers Meer fahren.",
                names(&builders)
            ),
        });
    }
}

/// Nächstes Ufer (Landfeld am Meer) bis 4 Felder vom Lager.
fn shore_near(world: &World, at: u32) -> Option<u32> {
    let (cx, cy) = world.xy(at as usize);
    let mut best: Option<(i32, u32)> = None;
    for dy in -4i32..=4 {
        for dx in -4i32..=4 {
            let (x, y) = (cx as i32 + dx, cy as i32 + dy);
            if x < 0 || y < 0 || x >= world.width as i32 || y >= world.height as i32 {
                continue;
            }
            let i = world.idx(x as u32, y as u32);
            if !super::standable(world, i) || !super::coastal(world, i) {
                continue;
            }
            let d = dx.abs().max(dy.abs());
            if best.is_none_or(|b| (d, i as u32) < b) {
                best = Some((d, i as u32));
            }
        }
    }
    best.map(|b| b.1)
}

/// An Land gehen: Die neue Insel ist unbekannt.
fn land(q: &mut Person, world: &World, landing: u32, island: u32, day: u64) {
    q.tile = landing;
    q.prev_tile = landing;
    q.camp = 0;
    q.settle = 0;
    q.role = 0;
    q.activity = Activity::Idle;
    q.seen |= bit(island);
    q.memory
        .retain(|m| island_id(world, m.tile as usize) == Some(island));
    // Das Ufer kennt man: Dort gibt es Muscheln und Fisch.
    q.memory.push(super::Place {
        tile: landing,
        kind: PlaceKind::Shore,
        value: 1.0,
        seen_day: day,
    });
    q.flags.stay_tile = landing;
    q.flags.stay_days = 0;
    q.flags.knows_water = false;
}

/// Werkzeuge, die die Mitglieder eines Lagers zusammen kennen (ohne Gäste).
fn camp_tools(people: &People, camp: u32) -> u8 {
    people
        .list
        .iter()
        .filter(|q| q.camp == camp && q.visit.is_none() && !q.is_child())
        .fold(0, |a, q| a | q.tools)
}

/// Was man kann, in Worten: „wie man Töpfe brennt und Netze knüpft“.
fn crafts(bits: u8) -> String {
    let list: Vec<String> = super::tools::TOOLS
        .iter()
        .filter(|t| bits & t.bit() != 0)
        .map(|t| t.craft().to_string())
        .collect();
    names(&list)
}

/// Lager mit Auslegerboot schicken manchmal zwei, drei Leute zu Besuch auf
/// eine Insel, auf der sie Menschen wissen.
fn visits_out(
    people: &mut People,
    world: &World,
    now: u64,
    rng: &mut Rng,
    sight: &Sight,
    gone: &[u32],
    news: &mut Vec<PeopleNews>,
) {
    let day = now / 24;
    let camps: Vec<(u32, u32)> = people
        .camps
        .iter()
        .filter(|c| !c.abandoned)
        .map(|c| (c.id, c.tile))
        .collect();
    for &(cid, ctile) in &camps {
        let Some(home) = island_id(world, ctile as usize) else {
            continue;
        };
        let Some(b) = boat_near(people, world, home, ctile) else {
            continue;
        };
        let boat_tile = people.big_boats[b].tile;
        let members: Vec<usize> = (0..people.list.len())
            .filter(|&j| {
                let q = &people.list[j];
                q.camp == cid && q.visit.is_none() && !gone.contains(&q.id)
            })
            .collect();
        if !members
            .iter()
            .any(|&j| people.list[j].knows(Tool::Outrigger))
        {
            continue;
        }
        let seen = members.iter().fold(0u32, |a, &j| a | people.list[j].seen);
        // Drüben ein bewohntes Lager, dessen Insel man vom Bootsufer aus sieht
        let view = sight.in_view(boat_tile, home);
        let host = people
            .camps
            .iter()
            .filter(|h| !h.abandoned && h.id != cid)
            .filter_map(|h| {
                let id = island_id(world, h.tile as usize)?;
                if id == home || seen & bit(id) == 0 {
                    return None;
                }
                let v = view.iter().find(|v| v.0 == id)?;
                let n = people
                    .list
                    .iter()
                    .filter(|q| q.camp == h.id && q.visit.is_none())
                    .count();
                (n >= 2).then_some((v.2, std::cmp::Reverse(n), h.id, *v))
            })
            .min();
        let Some((_, _, host_id, target)) = host else {
            continue;
        };
        // Wer abkömmlich ist: gesund, erwachsen, nicht schwanger und keine
        // Mutter eines Kleinkinds
        let small_kids = |q: &Person| {
            q.sex == Sex::Female
                && q.children.iter().any(|c| {
                    people
                        .list
                        .iter()
                        .any(|r| r.id == *c && r.age_days < 3 * 365)
                })
        };
        let mut crew: Vec<usize> = Vec::new();
        for &j in &members {
            let q = &people.list[j];
            if crew.len() >= VISIT_CREW {
                break;
            }
            if !super::camps::free(q)
                || q.age_years() < 18
                || q.age_years() > 45
                || q.pregnant_days > 0
                || q.settle != 0
                || small_kids(q)
            {
                continue;
            }
            crew.push(j);
        }
        if crew.len() < 2 || members.len() - crew.len() < VISIT_STAY {
            continue;
        }
        // Gibt es drüben etwas, das daheim fehlt? Dann fährt man öfter.
        let home_tools = camp_tools(people, cid);
        let host_tools = camp_tools(people, host_id);
        let want = super::supplies::needed(people, world, target.0, home, home_tools, day) != 0
            || seeds_missing(people, world, host_id, home) != 0
            || food_gift(camp_store(people, host_id), camp_store(people, cid)) > 0.0;
        if !rng.chance(if want { TRADE_CHANCE } else { VISIT_CHANCE }) {
            continue;
        }
        let until = day + (VISIT_DAYS + rng.below(VISIT_EXTRA)) as u64;
        let hosts_before = camp_tools(people, host_id);
        let host_tile = people
            .camps
            .iter()
            .find(|h| h.id == host_id)
            .map(|h| h.tile)
            .unwrap_or(target.1);
        let (to_id, landing, dist) = target;
        let who = names(
            &crew
                .iter()
                .map(|&j| people.list[j].name.clone())
                .collect::<Vec<_>>(),
        );
        let from_name = island_name(world, home);
        let to_name = island_name(world, to_id);
        if rng.chance(RISK_PER_TILE * dist as f32 * OUTRIGGER_SAFETY) {
            for &j in &crew {
                let q = &mut people.list[j];
                q.health = 0.0;
                q.harm = Some(Cause::Drowned);
                q.note(
                    now,
                    format!("Kentert auf der Fahrt zu Besuch nach {to_name}."),
                );
            }
            people.big_boats.remove(b);
            news.push(PeopleNews {
                kind: NewsKind::Crossing,
                tile: boat_tile,
                text: format!(
                    "{who} wollen mit dem Auslegerboot zu Besuch nach {to_name} – das Boot kentert auf offenem Meer, niemand kommt an."
                ),
            });
            continue;
        }
        people.big_boats[b].tile = landing;
        // Was die Gäste zum Tausch mitbringen
        let seeds = super::gardens::carry_seeds(people, world, cid, to_id);
        let crew_tools = crew.iter().fold(0u8, |a, &k| a | people.list[k].tools);
        let (stones_new, stones) = super::supplies::carry(
            people,
            world,
            Some(home),
            to_id,
            crew_tools | host_tools,
            day,
        );
        let food = food_gift(camp_store(people, cid), camp_store(people, host_id));
        move_food(people, cid, host_id, food);
        let at = super::camps::xy_text(world, host_tile);
        for &j in &crew {
            let q = &mut people.list[j];
            q.visit = Some(Visit {
                home_camp: cid,
                home_island: home,
                home_shore: boat_tile,
                host_camp: host_id,
                host_island: to_id,
                boat_tile: landing,
                until_day: until,
                tools_before: q.tools,
                hosts_before,
                gave_materials: stones,
                gave_seeds: seeds,
                gave_food: food / crew.len() as f32,
                gave_new: stones_new != 0,
            });
            q.tile = host_tile;
            q.prev_tile = host_tile;
            q.camp = host_id;
            q.role = 0;
            q.activity = Activity::Idle;
            q.seen |= bit(to_id);
            q.flags.stay_tile = host_tile;
            q.flags.stay_days = 0;
            q.note(
                now,
                format!(
                    "Fährt mit dem Auslegerboot von {from_name} zu Besuch nach {to_name} und ist Gast im Lager bei {at}."
                ),
            );
        }
        people.reached |= bit(to_id);
        people.crossings += 1;
        people.visits += 1;
        // In die Chronik kommt nur der erste Besuch; die übrigen nur, wenn
        // bei der Heimkehr etwas zu berichten ist.
        if people.visits == 1 {
            news.push(PeopleNews {
                kind: NewsKind::Crossing,
                tile: host_tile,
                text: format!(
                    "Zum ersten Mal fahren Menschen zu Besuch auf eine andere Insel: {who} setzen mit dem Auslegerboot von {from_name} nach {to_name} über – im Lager bei {at} sind sie für ein paar Wochen Gäste."
                ),
            });
        }
    }
}

/// Wer zu Besuch ist, fährt nach Ablauf der Zeit heim – mit dem, was er drüben
/// gelernt hat. Wer drüben einen Partner gefunden hat, bleibt.
fn visits_home(
    people: &mut People,
    world: &World,
    now: u64,
    rng: &mut Rng,
    sight: &Sight,
    news: &mut Vec<PeopleNews>,
) {
    let day = now / 24;
    // Die nächste Gruppe, deren Zeit um ist (feste Reihenfolge)
    while let Some(v) = people
        .list
        .iter()
        .filter_map(|q| q.visit.clone())
        .find(|v| v.until_day <= day)
    {
        let group: Vec<usize> = (0..people.list.len())
            .filter(|&j| people.list[j].visit.as_ref() == Some(&v))
            .collect();
        let host_name = island_name(world, v.host_island);
        let home_name = island_name(world, v.home_island);
        // Wer drüben einen Partner gefunden hat, bleibt dort.
        let mut crew: Vec<usize> = Vec::new();
        for &j in &group {
            let partner = people.list[j].partner;
            let stays = partner != 0
                && people.list.iter().any(|r| {
                    r.id == partner
                        && r.visit.as_ref() != Some(&v)
                        && island_id(world, r.tile as usize) == Some(v.host_island)
                });
            if stays {
                let pname = people
                    .list
                    .iter()
                    .find(|r| r.id == partner)
                    .map(|r| r.name.clone())
                    .unwrap_or_default();
                let q = &mut people.list[j];
                q.visit = None;
                q.note(now, format!("Bleibt auf {host_name}, bei {pname}."));
                let who = q.name.clone();
                news.push(PeopleNews {
                    kind: NewsKind::Crossing,
                    tile: q.tile,
                    text: format!(
                        "{who} kam zu Besuch nach {host_name} und bleibt dort – bei {pname}."
                    ),
                });
            } else {
                crew.push(j);
            }
        }
        if crew.is_empty() {
            continue;
        }
        // Wer krank oder verletzt ist, wartet noch ein paar Tage.
        if crew.iter().any(|&j| {
            let q = &people.list[j];
            q.injury >= 0.2 || q.health <= 0.6
        }) {
            for &j in &crew {
                if let Some(w) = people.list[j].visit.as_mut() {
                    w.until_day = day + 3;
                }
            }
            continue;
        }
        let boat = people.big_boats.iter().position(|b| b.tile == v.boat_tile);
        let canoe = crew.iter().any(|&j| people.list[j].knows(Tool::Boat));
        if boat.is_none() && !canoe {
            // Kein Boot mehr: Man bleibt, wo man ist.
            for &j in &crew {
                let q = &mut people.list[j];
                q.visit = None;
                q.note(now, format!("Das Boot ist fort – bleibt auf {host_name}."));
            }
            continue;
        }
        let (landing, dist) = sight
            .in_view(v.boat_tile, v.host_island)
            .into_iter()
            .find(|t| t.0 == v.home_island)
            .map(|t| (t.1, t.2))
            .unwrap_or((v.home_shore, VIEW));
        let who = names(
            &crew
                .iter()
                .map(|&j| people.list[j].name.clone())
                .collect::<Vec<_>>(),
        );
        let vessel = if boat.is_some() {
            "dem Auslegerboot"
        } else {
            "dem Einbaum"
        };
        let safety = if boat.is_some() {
            OUTRIGGER_SAFETY
        } else {
            1.0
        };
        if rng.chance(RISK_PER_TILE * dist as f32 * safety) {
            for &j in &crew {
                let q = &mut people.list[j];
                q.visit = None;
                q.health = 0.0;
                q.harm = Some(Cause::Drowned);
                q.note(
                    now,
                    format!("Kentert auf der Heimfahrt von {host_name} nach {home_name}."),
                );
            }
            if let Some(b) = boat {
                people.big_boats.remove(b);
            }
            news.push(PeopleNews {
                kind: NewsKind::Crossing,
                tile: v.boat_tile,
                text: format!(
                    "{who} wollen von ihrem Besuch auf {host_name} heimkehren – das Boot kentert, niemand kommt an."
                ),
            });
            continue;
        }
        // Daheim: zurück ins eigene Lager, wenn es noch besteht
        let home_camp = people
            .camps
            .iter()
            .find(|c| c.id == v.home_camp && !c.abandoned)
            .map(|c| c.tile)
            .filter(|&t| island_id(world, t as usize) == Some(v.home_island));
        let dest = home_camp.unwrap_or(landing);
        // Was die Gäste gelernt und gezeigt haben
        let mut learned = 0u8;
        let mut guests = 0u8;
        for &j in &crew {
            let q = &people.list[j];
            learned |= q.tools & !v.tools_before;
            guests |= v.tools_before;
        }
        let taught = camp_tools(people, v.host_camp) & !v.hosts_before & guests;
        // Was die Gastgeber im Tausch mitgeben
        let seeds = super::gardens::carry_seeds(people, world, v.host_camp, v.home_island);
        let crew_tools = crew.iter().fold(0u8, |a, &k| a | people.list[k].tools);
        let home_tools = if home_camp.is_some() {
            camp_tools(people, v.home_camp)
        } else {
            0
        };
        let (stones_back_new, stones) = super::supplies::carry(
            people,
            world,
            Some(v.host_island),
            v.home_island,
            crew_tools | home_tools,
            day,
        );
        let food = if home_camp.is_some() {
            food_gift(
                camp_store(people, v.host_camp),
                camp_store(people, v.home_camp),
            )
        } else {
            0.0
        };
        move_food(people, v.host_camp, v.home_camp, food);
        // Was alle Gäste dieser Fahrt hinübergebracht hatten
        let (mut gm, mut gs, mut gf, mut gnew) = (0u8, 0u8, 0.0f32, false);
        for &j in &crew {
            if let Some(w) = &people.list[j].visit {
                gm |= w.gave_materials;
                gs |= w.gave_seeds;
                gf += w.gave_food;
                gnew |= w.gave_new;
            }
        }
        // Saatgut ist immer neu (sonst bringt man keins); Rohstoffe nur, wenn
        // es sie drüben vorher nicht gab.
        let seeds_new = seeds != 0 || gs != 0;
        let stones_new = stones_back_new != 0 || gnew;
        for &j in &crew {
            let q = &mut people.list[j];
            let mine = q.tools & !v.tools_before;
            q.visit = None;
            q.tile = dest;
            q.prev_tile = dest;
            q.camp = if home_camp.is_some() { v.home_camp } else { 0 };
            q.role = 0;
            q.activity = Activity::Idle;
            q.flags.stay_tile = dest;
            q.flags.stay_days = 0;
            let extra = if mine != 0 {
                format!(" Hat drüben gelernt, {}.", crafts(mine))
            } else {
                String::new()
            };
            q.note(
                now,
                format!(
                    "Kehrt mit {vessel} vom Besuch auf {host_name} heim nach {home_name}.{extra}"
                ),
            );
        }
        if let Some(b) = boat {
            people.big_boats[b].tile = if home_camp.is_some() {
                v.home_shore
            } else {
                landing
            };
        }
        // Einzahl oder Mehrzahl, damit die Sätze stimmen
        let one = crew.len() == 1;
        let (verb, they) = if one {
            let female = people.list[crew[0]].sex == Sex::Female;
            ("kehrt", if female { "sie" } else { "er" })
        } else {
            ("kehren", "sie")
        };
        let mut text =
            format!("{who} {verb} mit {vessel} vom Besuch auf {host_name} heim nach {home_name}.");
        let have = if one { "hat" } else { "haben" };
        if learned != 0 {
            text.push_str(&format!(
                " Drüben {have} {they} gelernt, {}.",
                crafts(learned)
            ));
        }
        if taught != 0 {
            text.push_str(&format!(
                " Den Gastgebern {have} {they} beigebracht, {}.",
                crafts(taught)
            ));
        }
        let out = goods(gm, gs, gf);
        let back = goods(stones, seeds, food);
        let (brought, takes) = if one {
            ("hatte", "nimmt")
        } else {
            ("hatten", "nehmen")
        };
        match (out.is_empty(), back.is_empty()) {
            (false, false) => text.push_str(&format!(
                " Getauscht wurde: Hinüber {brought} {they} {out} gebracht, mit nach Hause {takes} {they} {back}."
            )),
            (false, true) => text.push_str(&format!(" Mitgebracht {brought} {they} {out}.")),
            (true, false) => text.push_str(&format!(" Mit nach Hause {takes} {they} {back}.")),
            (true, true) => {}
        }
        let traded = !out.is_empty() || !back.is_empty();
        // In die Chronik: der erste Tausch zwischen zwei Inseln und jeder,
        // der etwas Neues bringt; Nachschub zählt nur in der Statistik.
        let route = (
            v.home_island.min(v.host_island),
            v.home_island.max(v.host_island),
        );
        let first_route = traded && !people.trade_routes.contains(&route);
        let news_worthy = learned != 0 || taught != 0 || first_route || seeds_new || stones_new;
        if traded {
            people.trades += 1;
            if first_route {
                people.trade_routes.push(route);
                text = format!("Zum ersten Mal tauschen {home_name} und {host_name}: {text}");
            }
        }
        people.crossings += 1;
        if news_worthy {
            news.push(PeopleNews {
                kind: NewsKind::Crossing,
                tile: dest,
                text,
            });
        }
    }
}
