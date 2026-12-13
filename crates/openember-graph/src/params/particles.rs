//! The particle emitter: a cloud of small puffs that writes into the same
//! density and temperature fields the solver already reads.

use serde::{Deserialize, Serialize};

use super::ShapeParams;

/// One stop of the colour over life ramp.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColourStop {
    /// Where it sits in the life, 0 at birth and 1 at death.
    pub at: f32,
    /// Red, green and blue, 0 to 1.
    pub rgb: [f32; 3],
}

impl Default for ColourStop {
    fn default() -> Self {
        Self {
            at: 0.0,
            rgb: [1.0, 1.0, 1.0],
        }
    }
}

impl ColourStop {
    /// A stop at `at` with a colour.
    pub fn new(at: f32, rgb: [f32; 3]) -> Self {
        Self { at, rgb }
    }
}

/// A particle emitter: many small puffs, each with a life, a size and a colour.
///
/// The puffs are not simulated as bodies. Each one is placed from its own age,
/// so the same frame always gives the same cloud, and the cloud is splatted
/// into the density and temperature fields the solver reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParticleParams {
    /// Puffs alive at any moment.
    pub count: u32,
    /// Seconds a puff lives.
    pub life: f32,
    /// Radius of a puff at birth, in metres.
    pub size: f32,
    /// Fuel each puff adds, 0 to 1.
    pub fuel: f32,
    /// Heat each puff adds.
    pub heat: f32,
    /// Direction the puffs leave along.
    pub velocity: [f32; 3],
    /// Speed of that push, in metres per second.
    pub velocity_rate: f32,
    /// How far the birth points scatter, in metres.
    pub spread: f32,
    /// Seed of the scatter; the same seed gives the same cloud.
    pub seed: u64,
    /// Lit puffs catch the light; unlit puffs only glow.
    pub lit: bool,
    /// Puffs cast shadows.
    pub shadows: bool,
    /// 0 is a square puff, 1 is a round one.
    pub roundness: f32,
    /// 0 is a soft puff, 1 has a crisp edge.
    pub sharpness: f32,
    /// Size multiplier at 0, 1/3, 2/3 and 1 of the life.
    pub size_over_life: [f32; 4],
    /// Colour over the life, as stops.
    pub colour_over_life: Vec<ColourStop>,
    /// Size multiplier on top of the size over life curve.
    pub size_scale: f32,
    /// How much the sprites glow, 0 turns them off.
    pub brightness: f32,
    /// Shape used when no Shape node is linked.
    pub shape: ShapeParams,
}

impl Default for ParticleParams {
    fn default() -> Self {
        Self {
            count: 400,
            life: 1.6,
            size: 0.05,
            fuel: 0.5,
            heat: 1.0,
            velocity: [0.0, 1.0, 0.0],
            velocity_rate: 1.2,
            spread: 0.12,
            seed: 7,
            lit: true,
            shadows: true,
            roundness: 0.8,
            sharpness: 0.5,
            size_over_life: [0.4, 1.0, 0.8, 0.2],
            colour_over_life: vec![
                ColourStop::new(0.0, [1.0, 0.85, 0.55]),
                ColourStop::new(0.5, [1.0, 0.45, 0.15]),
                ColourStop::new(1.0, [0.25, 0.22, 0.22]),
            ],
            size_scale: 1.0,
            brightness: 1.0,
            shape: ShapeParams::sphere(0.12, [0.0, -0.8, 0.0]),
        }
    }
}

impl ParticleParams {
    /// Size multiplier at `life`, 0 at birth and 1 at death.
    pub fn size_at(&self, life: f32) -> f32 {
        let t = life.clamp(0.0, 1.0) * 3.0;
        let index = (t.floor() as usize).min(2);
        let f = t - index as f32;
        let a = self.size_over_life[index];
        let b = self.size_over_life[index + 1];
        a + (b - a) * f
    }

    /// Colour at `life`, blended between the two stops around it.
    pub fn colour_at(&self, life: f32) -> [f32; 3] {
        if self.colour_over_life.is_empty() {
            return [1.0; 3];
        }
        let mut stops = self.colour_over_life.clone();
        stops.sort_by(|a, b| a.at.total_cmp(&b.at));
        let life = life.clamp(0.0, 1.0);
        if life <= stops[0].at {
            return stops[0].rgb;
        }
        for pair in stops.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if life <= b.at {
                let span = (b.at - a.at).max(1.0e-5);
                let f = (life - a.at) / span;
                return [
                    a.rgb[0] + (b.rgb[0] - a.rgb[0]) * f,
                    a.rgb[1] + (b.rgb[1] - a.rgb[1]) * f,
                    a.rgb[2] + (b.rgb[2] - a.rgb[2]) * f,
                ];
            }
        }
        stops[stops.len() - 1].rgb
    }

    /// One line for the node card.
    pub fn summary(&self) -> String {
        format!(
            "{} puffs, {:.2}s life, {} · {}",
            self.count,
            self.life,
            if self.lit { "lit" } else { "unlit" },
            if self.shadows {
                "shadows"
            } else {
                "no shadows"
            }
        )
    }
}
