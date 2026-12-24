//! Weiches Gelände (v0.29): aus den Feldhöhen der Simulation ein geglättetes
//! Relief für die Darstellung. Jede Rautenecke bekommt eine eigene Höhe, eigene
//! Helligkeit und eigene Anteile der Bodenbilder, die sich Nachbarfelder an
//! derselben Ecke teilen. So verlaufen Hänge, Licht und Böden ohne Kanten
//! ineinander. Nur echte Klippen trennen Felder: Gebirge mit großem
//! Höhensprung und Steilküsten; Erde bildet immer Hänge. Nur das Meer bleibt
//! eben; Teiche und Seen folgen dem Gelände. Reine Darstellung – die
//! Simulation rechnet weiter mit ganzen Feldern.

use nig_core::appearance::{self as ap, Ground};
use nig_core::{Terrain, World};
use std::cell::RefCell;

/// Überlagerungen, die über die Ecken verblendet werden (Reihenfolge wie
/// `appearance::overlays`).
pub const OVERLAYS: [&str; 6] = [
    "ground_grass_dry",
    "ground_grass_wet",
    "ground_shrub_floor",
    "ground_forest_floor",
    "ground_burnt",
    "ground_silt",
];

/// Ab diesem Höhensprung (m) zwischen Nachbarn steht eine Wand, wenn die
/// höhere Seite Gebirge ist.
pub const ROCK_CLIFF_M: f32 = 35.0;
/// Land, das höher als dies (m) direkt ans Meer stößt, bricht als Steilküste ab;
/// tieferes Land läuft als Strand ins Wasser.
pub const COAST_CLIFF_M: f32 = 8.0;
/// Wie oft das Relief geglättet wird (je ein 3×3-Mittel).
const SMOOTH_PASSES: usize = 2;
/// Bodenarten, deren Bilder an den Ecken verblendet werden.
pub const GROUNDS: [Ground; 6] = [
    Ground::Soil,
    Ground::Sand,
    Ground::Rock,
    Ground::ShallowWater,
    Ground::DeepWater,
    Ground::Pond,
];

pub struct Relief {
    w: u32,
    h: u32,
    seed: u64,
    elevation: Vec<f32>,
    /// geglättete Höhe je Feld (m, Meer = 0)
    level: Vec<f32>,
    pub ground: Vec<Ground>,
    ocean: Vec<bool>,
    /// Gebirge (Fels über der Baumgrenze)
    mountain: Vec<bool>,
    /// Deckkraft der Überlagerungen je Feld
    pub overlay: Vec<[f32; OVERLAYS.len()]>,
}

/// Was an einer Rautenecke zusammenkommt.
pub struct Corner {
    pub height: f32,
    /// Felder an diesem Gitterpunkt, die nicht durch eine Klippe vom eigenen
    /// Feld getrennt sind (das eigene ist immer dabei)
    pub members: [Option<usize>; 4],
}

impl Relief {
    pub fn build(world: &World) -> Relief {
        let n = world.tiles.len();
        let ground: Vec<Ground> = (0..n).map(|i| ap::ground(world, i)).collect();
        let ocean: Vec<bool> = world.tiles.iter().map(|t| t.is_ocean()).collect();
        let mountain: Vec<bool> = (0..n)
            .map(|i| world.terrain(i) == Terrain::Mountain)
            .collect();
        let elevation: Vec<f32> = world.tiles.iter().map(|t| t.elevation.max(0.0)).collect();
        let overlay = world
            .tiles
            .iter()
            .map(|t| {
                let mut a = [0.0; OVERLAYS.len()];
                for o in ap::overlays(t) {
                    if let Some(k) = OVERLAYS.iter().position(|id| *id == o.id) {
                        a[k] = o.alpha;
                    }
                }
                a
            })
            .collect();
        let mut r = Relief {
            w: world.width,
            h: world.height,
            seed: world.seed,
            level: elevation.clone(),
            elevation,
            ground,
            ocean,
            mountain,
            overlay,
        };
        for _ in 0..SMOOTH_PASSES {
            let mut next = r.level.clone();
            for y in 0..r.h as i32 {
                for x in 0..r.w as i32 {
                    let i = r.idx(x, y);
                    if r.ocean[i] {
                        continue;
                    }
                    let (mut sum, mut cnt) = (0.0, 0.0);
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            if let Some(j) = r.get(x + dx, y + dy)
                                && !r.cliff(i, j)
                            {
                                sum += r.level[j];
                                cnt += 1.0;
                            }
                        }
                    }
                    next[i] = sum / cnt;
                }
            }
            r.level = next;
        }
        r
    }

    fn idx(&self, x: i32, y: i32) -> usize {
        y as usize * self.w as usize + x as usize
    }

    fn get(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32).then(|| self.idx(x, y))
    }

    /// Liegt an diesem Gitterpunkt irgendwo eine Klippe? (für Tests)
    #[cfg(test)]
    pub fn cliff_at(&self, gx: i32, gy: i32) -> bool {
        let four: Vec<usize> = [(gx - 1, gy - 1), (gx, gy - 1), (gx - 1, gy), (gx, gy)]
            .iter()
            .filter_map(|&(x, y)| self.get(x, y))
            .collect();
        four.iter().any(|&a| four.iter().any(|&b| self.cliff(a, b)))
    }

    fn fits(&self, world: &World) -> bool {
        self.w == world.width && self.h == world.height && self.seed == world.seed
    }

    /// Trennt eine Klippe die Felder `a` und `b`?
    pub fn cliff(&self, a: usize, b: usize) -> bool {
        if self.ocean[a] && self.ocean[b] {
            return false;
        }
        if self.ocean[a] != self.ocean[b] {
            // Meer gegen Land: Steilküste oder Strand
            let land = if self.ocean[a] { b } else { a };
            return self.elevation[land] > COAST_CLIFF_M;
        }
        let jump = (self.elevation[a] - self.elevation[b]).abs();
        // Eine Felswand braucht Gebirge oben: Nackter Fels in einer Wiese
        // oder Mulde ist keine Klippe.
        let high = if self.elevation[a] >= self.elevation[b] {
            a
        } else {
            b
        };
        let rock = self.mountain[high];
        rock && jump > ROCK_CLIFF_M
    }

    /// Ecke am Gitterpunkt (gx, gy) des Feldes `i`; die vier Felder am Punkt
    /// sind (gx−1, gy−1), (gx, gy−1), (gx−1, gy), (gx, gy).
    pub fn corner(&self, i: usize, gx: i32, gy: i32) -> Corner {
        // Die vier Felder am Punkt in Gruppen teilen, die keine Klippe trennt.
        // Alle Felder einer Gruppe teilen sich dieselbe Ecke, so schließen
        // Nachbarn lückenlos aneinander. Zusammengelegt wird das ähnlichste Paar
        // zuerst und nur, wenn danach keine Klippe in derselben Gruppe liegt: So
        // bleibt eine Klippe an beiden Enden ihrer Kante getrennt (ganze Wand
        // statt auslaufender Keile).
        let four: [Option<usize>; 4] = [(gx - 1, gy - 1), (gx, gy - 1), (gx - 1, gy), (gx, gy)]
            .map(|(tx, ty)| self.get(tx, ty));
        let mut group = [0usize, 1, 2, 3];
        let mut pairs: Vec<(f32, usize, usize)> = Vec::with_capacity(6);
        for a in 0..4 {
            for b in a + 1..4 {
                if let (Some(ta), Some(tb)) = (four[a], four[b])
                    && !self.cliff(ta, tb)
                {
                    pairs.push(((self.elevation[ta] - self.elevation[tb]).abs(), a, b));
                }
            }
        }
        pairs.sort_by(|p, q| p.0.total_cmp(&q.0).then((p.1, p.2).cmp(&(q.1, q.2))));
        for (_, a, b) in pairs {
            let (ga, gb) = (group[a], group[b]);
            if ga == gb {
                continue;
            }
            let clash = (0..4).any(|p| {
                (0..4).any(|q| {
                    group[p] == ga
                        && group[q] == gb
                        && matches!((four[p], four[q]), (Some(tp), Some(tq)) if self.cliff(tp, tq))
                })
            });
            if !clash {
                for g in group.iter_mut() {
                    if *g == gb {
                        *g = ga;
                    }
                }
            }
        }
        let own = four
            .iter()
            .position(|t| *t == Some(i))
            .map_or(usize::MAX, |k| group[k]);
        let mut members = [None; 4];
        for k in 0..4 {
            if four[k] == Some(i) || (four[k].is_some() && group[k] == own) {
                members[k] = four[k];
            }
        }
        // Das Meer bleibt eben. Teiche und Seen folgen dem Gelände wie Land:
        // Ihr Wasser steht oft gestuft am Hang.
        if self.ocean[i] {
            return Corner {
                height: self.level[i],
                members,
            };
        }
        // Grenzt das Meer an die Ecke, liegt sie auf Meereshöhe: Strände laufen
        // flach ins Wasser.
        let water = members
            .iter()
            .flatten()
            .filter(|&&j| self.ocean[j])
            .map(|&j| self.level[j])
            .fold(None, |m: Option<f32>, l| Some(m.map_or(l, |m| m.min(l))));
        let height = match water {
            Some(l) => l,
            None => {
                let (s, c) = members
                    .iter()
                    .flatten()
                    .fold((0.0, 0.0), |(s, c), &j| (s + self.level[j], c + 1.0));
                s / c
            }
        };
        Corner { height, members }
    }
}

thread_local! {
    static RELIEF: RefCell<Option<Relief>> = const { RefCell::new(None) };
}

/// Relief für dieses Bild neu berechnen (einmal je Bild, zu Beginn).
pub fn refresh(world: &World) {
    RELIEF.with(|r| *r.borrow_mut() = Some(Relief::build(world)));
}

/// Mit dem aktuellen Relief arbeiten; fehlt es (oder gehört zu einer anderen
/// Welt), wird es berechnet.
pub fn with<T>(world: &World, f: impl FnOnce(&Relief) -> T) -> T {
    RELIEF.with(|r| {
        let mut r = r.borrow_mut();
        if !r.as_ref().is_some_and(|r| r.fits(world)) {
            *r = Some(Relief::build(world));
        }
        f(r.as_ref().unwrap())
    })
}
