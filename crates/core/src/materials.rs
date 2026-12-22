//! Rohstoffe (v0.26, ADR 0013 Schritt 2): Feuerstein und Ton.
//!
//! Wie auf der Erde liegen sie dort, wo die Geologie sie hingelegt hat:
//! Feuerstein im Kalk der Hügel, Ton an Ufern. Wo es keinen gibt, braucht
//! man mitgebrachten Vorrat – und der geht mit der Zeit zur Neige.

/// Ein Rohstoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    /// Für Steinbeile.
    Flint,
    /// Für Tongefäße.
    Clay,
}

/// Alle Rohstoffe in fester Reihenfolge.
pub const MATERIALS: [Material; 2] = [Material::Flint, Material::Clay];

/// Grundchance für Feuerstein auf einer flachen Insel.
pub const FLINT_FLAT: f32 = 0.2;
/// So viel mehr Chance auf Feuerstein auf einer hügeligen Insel.
pub const FLINT_HILLS: f32 = 0.55;
/// Ab dieser Höhe (m) beginnt Hügelland, bei der doppelten ist es voll.
pub const HILL_HEIGHT: f32 = 30.0;
/// Chance für Ton auf einer Insel.
pub const CLAY_CHANCE: f32 = 0.55;
/// So lange reicht ein mitgebrachter Vorrat (Jahre).
pub const SUPPLY_YEARS: u64 = 6;

impl Material {
    pub fn bit(self) -> u8 {
        match self {
            Material::Flint => 1,
            Material::Clay => 2,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Material::Flint => "Feuerstein",
            Material::Clay => "Ton",
        }
    }

    /// Was ohne den Rohstoff fehlt: „Steinbeile“.
    pub fn made(self) -> &'static str {
        match self {
            Material::Flint => "Steinbeile",
            Material::Clay => "Tongefäße",
        }
    }
}

/// Namen der Rohstoffe: „Feuerstein und Ton“.
pub fn names(bits: u8) -> String {
    let list: Vec<&str> = MATERIALS
        .iter()
        .filter(|m| bits & m.bit() != 0)
        .map(|m| m.name())
        .collect();
    list.join(" und ")
}

/// Kurze Liste: vorkommende Rohstoffe, mitgebrachte mit „+“ – „Ton +Feuerstein“.
pub fn short_list(found: u8, brought: u8) -> String {
    let mut parts: Vec<String> = MATERIALS
        .iter()
        .filter(|m| found & m.bit() != 0)
        .map(|m| m.name().to_string())
        .collect();
    parts.extend(
        MATERIALS
            .iter()
            .filter(|m| brought & m.bit() != 0 && found & m.bit() == 0)
            .map(|m| format!("+{}", m.name())),
    );
    if parts.is_empty() {
        "keine".to_string()
    } else {
        parts.join(", ")
    }
}
