//! Nutzpflanzen (v0.25, ADR 0013): Knollen, Wildgetreide, Hülsenfrüchte.
//!
//! Wie auf der Erde hängt zweierlei davon ab, was wo wächst: der Lebensraum
//! (Feuchte, Wärme) und die Herkunft. Welche Arten auf einer Insel wild
//! vorkommen, legt die Entstehung der Welt fest; übers Meer kommen weitere nur
//! mit Menschen, die Saatgut mitnehmen.

use crate::math::clamp01;

/// Eine Nutzpflanze.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crop {
    /// Knollen: feuchte Niederungen, verträgt keine Kälte.
    Tuber,
    /// Wildgetreide: offene, eher trockene Böden, braucht Wärme, trägt viel.
    Grain,
    /// Hülsenfrüchte: genügsam, auch kühler, trägt etwas weniger.
    Legume,
}

/// Alle Nutzpflanzen in fester Reihenfolge.
pub const CROPS: [Crop; 3] = [Crop::Tuber, Crop::Grain, Crop::Legume];

/// Chance, dass eine Art auf einer Insel wild vorkommt.
pub const WILD_CHANCE: f32 = 0.4;

impl Crop {
    pub fn bit(self) -> u8 {
        match self {
            Crop::Tuber => 1,
            Crop::Grain => 2,
            Crop::Legume => 4,
        }
    }

    pub fn from_bit(bit: u8) -> Option<Crop> {
        CROPS.into_iter().find(|c| c.bit() == bit)
    }

    /// Name für Oberfläche und Chronik.
    pub fn name(self) -> &'static str {
        match self {
            Crop::Tuber => "Knollen",
            Crop::Grain => "Wildgetreide",
            Crop::Legume => "Hülsenfrüchte",
        }
    }

    /// Kurzer Name für enge Anzeigen.
    pub fn short(self) -> &'static str {
        match self {
            Crop::Tuber => "Knollen",
            Crop::Grain => "Getreide",
            Crop::Legume => "Hülsen",
        }
    }

    /// Kurzname für Bildnamen (gestaltung.md).
    pub fn key(self) -> &'static str {
        match self {
            Crop::Tuber => "tuber",
            Crop::Grain => "grain",
            Crop::Legume => "legume",
        }
    }

    /// Was man beim Säen tut: „steckt Knollen in den Boden“.
    pub fn sowing(self) -> &'static str {
        match self {
            Crop::Tuber => "steckt Knollen in den Boden",
            Crop::Grain => "sät Wildgetreide aus",
            Crop::Legume => "legt Hülsenfrüchte in den Boden",
        }
    }

    /// Wie gut der Boden passt (0..1), nach dem Anteil der Bodenfeuchte.
    pub fn water(self, moisture: f32) -> f32 {
        match self {
            Crop::Tuber => clamp01((moisture - 0.1) / 0.3),
            // Getreide mag es eher trocken: zu nasser Boden lässt es faulen.
            Crop::Grain => {
                clamp01((moisture - 0.05) / 0.15) * (1.0 - 0.7 * clamp01((moisture - 0.55) / 0.3))
            }
            Crop::Legume => clamp01((moisture - 0.08) / 0.25),
        }
    }

    /// Wie gut die Wärme passt (0..1), nach der Temperatur in °C.
    pub fn warmth(self, temp: f32) -> f32 {
        match self {
            Crop::Tuber => {
                if temp > 6.0 {
                    1.0
                } else {
                    0.2
                }
            }
            Crop::Grain => {
                if temp > 8.0 {
                    1.0
                } else {
                    0.15
                }
            }
            Crop::Legume => {
                if temp > 4.0 {
                    1.0
                } else {
                    0.3
                }
            }
        }
    }

    /// Ertrag im Vergleich zu Knollen.
    pub fn yield_factor(self) -> f32 {
        match self {
            Crop::Tuber => 1.0,
            Crop::Grain => 1.25,
            Crop::Legume => 0.85,
        }
    }
}

/// Die Art, die auf einem Boden dieser Feuchte am meisten verspricht.
pub fn best(bits: u8, moisture: f32) -> Option<Crop> {
    let mut best: Option<(Crop, f32)> = None;
    for c in CROPS {
        if bits & c.bit() == 0 {
            continue;
        }
        let score = c.water(moisture) * c.yield_factor();
        if best.is_none_or(|b| score > b.1) {
            best = Some((c, score));
        }
    }
    best.map(|b| b.0)
}

/// Namen der Arten: „Knollen und Wildgetreide“.
pub fn names(bits: u8) -> String {
    let list: Vec<&str> = CROPS
        .iter()
        .filter(|c| bits & c.bit() != 0)
        .map(|c| c.name())
        .collect();
    match list.len() {
        0 => String::new(),
        1 => list[0].to_string(),
        n => format!("{} und {}", list[..n - 1].join(", "), list[n - 1]),
    }
}

/// Kurze Liste für enge Anzeigen: wild vorkommende Arten, mitgebrachte mit
/// „+“ davor – „Getreide, Hülsen +Knollen“.
pub fn short_list(wild: u8, brought: u8) -> String {
    let mut parts: Vec<String> = CROPS
        .iter()
        .filter(|c| wild & c.bit() != 0)
        .map(|c| c.short().to_string())
        .collect();
    let first = parts.join(", ");
    parts = CROPS
        .iter()
        .filter(|c| brought & c.bit() != 0 && wild & c.bit() == 0)
        .map(|c| format!("+{}", c.short()))
        .collect();
    let second = parts.join(" ");
    match (first.is_empty(), second.is_empty()) {
        (true, true) => "keine".to_string(),
        (false, true) => first,
        (true, false) => second,
        (false, false) => format!("{first} {second}"),
    }
}
