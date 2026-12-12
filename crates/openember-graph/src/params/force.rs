//! Forces that move the smoke.
//!
//! A force has a kind, a strength, a place in the box and a mask. The mask
//! says which channels it may touch. The compiler turns each Force node into a
//! [`crate::CompiledForce`], and the solver applies it every substep.

use serde::{Deserialize, Serialize};

use super::ChannelMask;
use crate::sample::rotation_matrix;

/// The kinds of force a graph can hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForceKind {
    /// Turbulence noise that breaks the smoke into puffs.
    #[default]
    Noise,
    /// A steady push along a direction.
    Wind,
    /// A swirl around an axis.
    Vortex,
    /// A radial push from a point, or a pull towards it.
    Point,
    /// A push along a fixed vector.
    Directional,
}

impl ForceKind {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Noise => "noise",
            Self::Wind => "wind",
            Self::Vortex => "vortex",
            Self::Point => "point",
            Self::Directional => "directional",
        }
    }
}

/// Parameters of one force.
///
/// Only the fields of the chosen kind are read. `position` is in metres from
/// the centre of the box, and `rotation` is Euler degrees about x, then y,
/// then z, the same convention the Shape node uses.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ForceParams {
    /// Force kind.
    pub kind: ForceKind,
    /// Overall strength, in metres per second squared.
    pub strength: f32,
    /// Centre of the force in metres.
    pub position: [f32; 3],
    /// Euler degrees that turn `direction` and `axis`.
    pub rotation: [f32; 3],
    /// Direction of a wind, before rotation.
    pub direction: [f32; 3],
    /// Axis of a vortex or a directional push, before rotation.
    pub axis: [f32; 3],
    /// Radius of effect in metres, for vortex and point.
    pub radius: f32,
    /// Spatial scale of the noise, in metres.
    #[serde(alias = "frequency")]
    pub scale: f32,
    /// How fast the noise pattern moves, in cycles per second.
    pub speed: f32,
    /// Octaves of noise, 1 to 4.
    pub octaves: u32,
    /// True pulls towards the centre, false pushes away.
    pub attract: bool,
    /// Random seed for noise forces.
    pub seed: u32,
    /// Channels the force may touch.
    pub mask: ChannelMask,
}

impl Default for ForceParams {
    fn default() -> Self {
        Self {
            kind: ForceKind::Noise,
            strength: 1.0,
            position: [0.0; 3],
            rotation: [0.0; 3],
            direction: [1.0, 0.0, 0.0],
            axis: [0.0, 1.0, 0.0],
            radius: 1.0,
            scale: 0.3,
            speed: 1.0,
            octaves: 2,
            attract: true,
            seed: 0,
            mask: ChannelMask::all(),
        }
    }
}

impl ForceParams {
    /// The vector the force pushes along, turned by `rotation` and normalised.
    ///
    /// Wind uses `direction`; every other kind uses `axis`.
    pub fn vector(&self) -> [f32; 3] {
        let base = match self.kind {
            ForceKind::Wind => self.direction,
            _ => self.axis,
        };
        normalise(rotate(base, self.rotation))
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "{} strength {:.2}, mask {}",
            self.kind.label(),
            self.strength,
            self.mask.label()
        )
    }
}

/// Turns `vector` by Euler degrees about x, then y, then z.
fn rotate(vector: [f32; 3], degrees: [f32; 3]) -> [f32; 3] {
    let m = rotation_matrix(degrees);
    [
        m[0][0] * vector[0] + m[0][1] * vector[1] + m[0][2] * vector[2],
        m[1][0] * vector[0] + m[1][1] * vector[1] + m[1][2] * vector[2],
        m[2][0] * vector[0] + m[2][1] * vector[1] + m[2][2] * vector[2],
    ]
}

/// Unit length, or the up axis when the input is too short to normalise.
fn normalise(vector: [f32; 3]) -> [f32; 3] {
    let length = vector[0].hypot(vector[1]).hypot(vector[2]);
    if !length.is_finite() || length < 1.0e-6 {
        return [0.0, 1.0, 0.0];
    }
    [vector[0] / length, vector[1] / length, vector[2] / length]
}
