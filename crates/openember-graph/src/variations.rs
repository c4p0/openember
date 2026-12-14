//! Export variations: one seed, four numbers, and a patched document.
//!
//! A variation is a row of the export variations window. Its seed sets the
//! resolution, the frame count, the emitter rate and the colour, so the same
//! seed always gives the same run. [`Variation::apply`] returns a copy of the
//! document with those four values in place; the artist's document is not
//! touched.

use serde::{Deserialize, Serialize};

use crate::document::Document;
use crate::node::NodeKind;

/// Resolutions a variation picks from, longest axis in cells.
pub const VARIATION_RESOLUTIONS: [u32; 4] = [64, 96, 128, 160];

/// Frame counts a variation picks from.
pub const VARIATION_FRAMES_MIN: u32 = 8;
/// Longest run a variation picks, in frames.
pub const VARIATION_FRAMES_MAX: u32 = 24;

/// Rate multiplier a variation picks from.
pub const VARIATION_RATE_MIN: f32 = 0.5;
/// Largest rate multiplier a variation picks.
pub const VARIATION_RATE_MAX: f32 = 2.0;

/// One variation of the export: a name, a seed and the values the seed set.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Variation {
    /// Name of the row and of the folder it writes.
    pub name: String,
    /// Seed that sets the four values below.
    pub seed: u32,
    /// Grid resolution on the longest axis.
    pub resolution: u32,
    /// Frames the run writes.
    pub frames: u32,
    /// Multiplier on the fuel of every emitter and on every particle rate.
    pub rate: f32,
    /// Fire colour, 0 is the coolest and 1 the hottest end of the ramp.
    pub colour: f32,
}

impl Default for Variation {
    fn default() -> Self {
        Self::from_seed(1)
    }
}

impl Variation {
    /// A row for `seed`, with the four values that seed picks.
    pub fn from_seed(seed: u32) -> Self {
        let mut variation = Self {
            name: format!("seed {seed}"),
            seed,
            resolution: 128,
            frames: 16,
            rate: 1.0,
            colour: 0.5,
        };
        variation.reroll();
        variation
    }

    /// Picks the four values again from the seed. The name stays.
    pub fn reroll(&mut self) {
        let mut rng = Rng::new(self.seed);
        let pick = rng.below(VARIATION_RESOLUTIONS.len() as u32) as usize;
        self.resolution = VARIATION_RESOLUTIONS[pick];
        let span = VARIATION_FRAMES_MAX - VARIATION_FRAMES_MIN + 1;
        self.frames = VARIATION_FRAMES_MIN + rng.below(span);
        let rate = VARIATION_RATE_MIN + rng.unit() * (VARIATION_RATE_MAX - VARIATION_RATE_MIN);
        self.rate = round2(rate);
        self.colour = round2(rng.unit());
    }

    /// The document with this variation in place.
    ///
    /// The resolution goes to the Simulation node, the rate scales the fuel of
    /// every emitter and the birth rate of every particle emitter, and the
    /// colour moves the fire ramp of the Render node.
    pub fn apply(&self, document: &Document) -> Document {
        let mut out = document.clone();
        out.graph.set_resolution(self.resolution.max(2));
        let ids: Vec<crate::NodeId> = out.graph.nodes().iter().map(|node| node.id).collect();
        for id in ids {
            let Some(node) = out.graph.node_mut(id) else {
                continue;
            };
            match &mut node.kind {
                NodeKind::Emitter(params) => {
                    params.fuel = (params.fuel * self.rate).max(0.0);
                }
                NodeKind::ParticleEmitter(params) => {
                    params.rate = (params.rate * self.rate).max(0.0);
                }
                NodeKind::Render(params) => {
                    params.blackbody_ramp_position = ramp_position(self.colour);
                }
                _ => {}
            }
        }
        out
    }

    /// The folder this variation writes, safe for a file name.
    pub fn folder_name(&self) -> String {
        let mut out = String::with_capacity(self.name.len());
        for ch in self.name.chars() {
            let ch = ch.to_ascii_lowercase();
            if ch.is_ascii_alphanumeric() {
                out.push(ch);
            } else if !out.ends_with('-') && !out.is_empty() {
                out.push('-');
            }
        }
        let trimmed = out.trim_matches('-').to_string();
        if trimmed.is_empty() {
            format!("variation-{}", self.seed)
        } else {
            trimmed
        }
    }
}

/// The blackbody ramp position a colour in 0 to 1 means: 0.4 to 2.4.
pub fn ramp_position(colour: f32) -> f32 {
    let colour = if colour.is_finite() {
        colour.clamp(0.0, 1.0)
    } else {
        0.5
    };
    0.4 + colour * 2.0
}

/// Two decimals, so a row and a saved document show the same number.
fn round2(value: f32) -> f32 {
    (value * 100.0).round() / 100.0
}

/// Every variation applied in list order: the folder name and its document.
pub fn apply_all(document: &Document, variations: &[Variation]) -> Vec<(String, Document)> {
    variations
        .iter()
        .map(|variation| (variation.folder_name(), variation.apply(document)))
        .collect()
}

/// A small xorshift generator: the same seed gives the same rows everywhere.
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        // A zero state would stay zero, so it is moved to an odd number.
        Self(seed ^ 0x9e37_79b9)
    }

    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// A number from 0 up to but not including `bound`.
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        self.next() % bound
    }

    /// A number from 0 up to but not including 1.
    fn unit(&mut self) -> f32 {
        self.next() as f32 / u32::MAX as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets;

    /// The four values of a variation, for comparing two rows.
    fn values(variation: &Variation) -> (u32, u32, f32, f32) {
        (
            variation.resolution,
            variation.frames,
            variation.rate,
            variation.colour,
        )
    }

    #[test]
    fn the_same_seed_gives_the_same_four_values() {
        let a = Variation::from_seed(7);
        let b = Variation::from_seed(7);
        assert_eq!(values(&a), values(&b));
        assert_eq!(a, b);
        // Rerolling the same seed lands on the same numbers again.
        let mut again = a.clone();
        again.reroll();
        assert_eq!(again, a);
        assert!(VARIATION_RESOLUTIONS.contains(&a.resolution));
        assert!((VARIATION_FRAMES_MIN..=VARIATION_FRAMES_MAX).contains(&a.frames));
        assert!((VARIATION_RATE_MIN..=VARIATION_RATE_MAX).contains(&a.rate));
        assert!((0.0..=1.0).contains(&a.colour));
    }

    #[test]
    fn another_seed_gives_other_values() {
        let rows: Vec<Variation> = (1..=12).map(Variation::from_seed).collect();
        let mut seen = Vec::new();
        for row in &rows {
            seen.push(values(row));
        }
        let mut unique = seen.clone();
        unique.sort_by(|a, b| a.partial_cmp(b).expect("no NaN"));
        unique.dedup();
        assert!(
            unique.len() >= 8,
            "twelve seeds gave only {} different rows: {seen:?}",
            unique.len()
        );
        // Rerolling a changed seed moves the numbers, and the name stays.
        let mut row = Variation::from_seed(3);
        let before = values(&row);
        row.seed = 987;
        row.reroll();
        assert_eq!(row.name, "seed 3");
        assert_ne!(before, values(&row));
    }

    #[test]
    fn applying_a_variation_moves_the_resolution_the_rate_and_the_colour() {
        let document = presets::plume_document();
        let variation = Variation {
            name: "hot and small".to_string(),
            seed: 42,
            resolution: 64,
            frames: 10,
            rate: 2.0,
            colour: 1.0,
        };
        let applied = variation.apply(&document);
        assert_ne!(applied, document, "the variation changes the document");
        assert_eq!(
            applied.compile().expect("compile").resolution,
            64,
            "the compiled scene uses the variation resolution"
        );
        // The fuel of every emitter is scaled, and the artist's copy is whole.
        let fueled = |document: &Document| -> Vec<f32> {
            document
                .graph
                .nodes()
                .iter()
                .filter_map(|node| match &node.kind {
                    NodeKind::Emitter(params) => Some(params.fuel),
                    _ => None,
                })
                .collect()
        };
        let before = fueled(&document);
        let after = fueled(&applied);
        assert_eq!(before.len(), after.len());
        assert!(!before.is_empty(), "the plume has an emitter");
        for (was, now) in before.iter().zip(after.iter()) {
            assert!((now - was * 2.0).abs() < 1.0e-5, "{was} became {now}");
        }
        // The colour moves the fire ramp.
        let ramp = applied
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                NodeKind::Render(params) => Some(params.blackbody_ramp_position),
                _ => None,
            })
            .expect("a render node");
        assert!((ramp - ramp_position(1.0)).abs() < 1.0e-5, "{ramp}");
        assert_eq!(fueled(&document), before, "the document is untouched");
    }

    #[test]
    fn apply_all_keeps_the_list_order() {
        let document = presets::plume_document();
        let rows = vec![
            Variation::from_seed(11),
            Variation::from_seed(12),
            Variation::from_seed(13),
        ];
        let applied = apply_all(&document, &rows);
        assert_eq!(applied.len(), 3);
        let names: Vec<&str> = applied.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            rows.iter()
                .map(|row| row.folder_name())
                .collect::<Vec<String>>()
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>()
        );
        assert!(apply_all(&document, &[]).is_empty());
    }

    #[test]
    fn a_folder_name_is_safe() {
        let mut row = Variation::from_seed(5);
        assert_eq!(row.folder_name(), "seed-5");
        row.name = "  Hot / Smoky #2  ".to_string();
        assert_eq!(row.folder_name(), "hot-smoky-2");
        row.name = "!!!".to_string();
        assert_eq!(row.folder_name(), "variation-5");
        row.name = "MixedCase".to_string();
        assert_eq!(row.folder_name(), "mixedcase");
    }

    #[test]
    fn the_ramp_position_stays_in_range() {
        assert!((ramp_position(0.0) - 0.4).abs() < 1.0e-5);
        assert!((ramp_position(1.0) - 2.4).abs() < 1.0e-5);
        assert!((ramp_position(-3.0) - 0.4).abs() < 1.0e-5);
        assert!((ramp_position(f32::NAN) - 1.4).abs() < 1.0e-5);
    }
}
