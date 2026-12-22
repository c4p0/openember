//! Forces that move the smoke.
//!
//! One Force node, four kinds. Every force acts inside its box (`position`,
//! `size`) with a soft edge (`falloff`) and touches only the channels its mask
//! allows. The compiler turns a node into a [`crate::CompiledForce`] and the
//! solver applies it every substep.
//!
//! Which fields each kind reads:
//!
//! - `wind`: `direction`, `strength`, box, `falloff`.
//! - `vortex`: `axis`, `radius`, `strength`, `pull`, box, `falloff`.
//! - `drag`: `strength` only; it damps the velocity inside the box.
//! - `turbulence`: `scale`, `speed`, `octaves`, `seed`, `strength`, box,
//!   `falloff`.
//!
//! A force applies to the whole simulation: the graph has one Simulation node
//! and the compiler collects every Force node wired into it. A Force node that
//! is not wired to the Simulation does nothing.

use serde::{Deserialize, Serialize};

use super::ChannelMask;
use crate::sample::rotation_matrix;

/// The kinds of force a graph can hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForceKind {
    /// A steady push along a direction.
    #[serde(alias = "directional")]
    Wind,
    /// A swirl around an axis, with a pull in or out.
    ///
    /// Old files wrote this kind as `point`, so that name still reads as a
    /// vortex. The newer point force saves as `point_push`.
    #[serde(alias = "point")]
    Vortex,
    /// Damping of the velocity inside the box.
    Drag,
    /// Noise that breaks the smoke into folds.
    #[default]
    #[serde(alias = "noise")]
    Turbulence,
    /// A push along a line, strongest on the line itself.
    Line,
    /// A swirl around a ring.
    Toroidal,
    /// A push away from, or towards, one point.
    #[serde(rename = "point_push")]
    Point,
    /// A fixed field of directions, the same every frame.
    #[serde(alias = "vector_field")]
    VectorField,
    /// A seeded set of small vortices.
    Vorticles,
}

impl ForceKind {
    /// Word used in the UI and in the kind chip.
    pub fn label(self) -> &'static str {
        match self {
            Self::Wind => "wind",
            Self::Vortex => "vortex",
            Self::Drag => "drag",
            Self::Turbulence => "turbulence",
            Self::Line => "line",
            Self::Toroidal => "toroidal",
            Self::Point => "point",
            Self::VectorField => "vector field",
            Self::Vorticles => "vorticles",
        }
    }

    /// Every kind, in menu order.
    pub const ALL: [ForceKind; 9] = [
        Self::Wind,
        Self::Vortex,
        Self::Drag,
        Self::Turbulence,
        Self::Line,
        Self::Toroidal,
        Self::Point,
        Self::VectorField,
        Self::Vorticles,
    ];
}

/// What a force moves: the smoke volume, the particle puffs, or both.
///
/// This is the EmberGen **Mode** row of every Force node. A force that is set
/// to `volume` runs only in the solver, a force set to `particles` runs only
/// on the particle flight, and `both` (the default, and what older files
/// read as) runs in both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForceMode {
    /// The smoke volume only.
    Volume,
    /// The particle puffs only.
    Particles,
    /// The smoke volume and the particle puffs.
    #[default]
    Both,
}

impl ForceMode {
    /// Word used in the UI and in the kind chip.
    pub fn label(self) -> &'static str {
        match self {
            Self::Volume => "volume",
            Self::Particles => "particles",
            Self::Both => "volume and particles",
        }
    }

    /// Every mode, in menu order.
    pub const ALL: [ForceMode; 3] = [Self::Volume, Self::Particles, Self::Both];

    /// True when the solver applies this force to the smoke.
    pub fn hits_volume(self) -> bool {
        matches!(self, Self::Volume | Self::Both)
    }

    /// True when the particle flight applies this force to the puffs.
    pub fn hits_particles(self) -> bool {
        matches!(self, Self::Particles | Self::Both)
    }
}

/// How a force fades with distance from its centre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForceFalloff {
    /// Straight line from the centre to the radius.
    Linear,
    /// Smooth at both ends.
    #[default]
    Smooth,
    /// Fast near the centre, long tail.
    InverseSquare,
}

impl ForceFalloff {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Smooth => "smooth",
            Self::InverseSquare => "inverse square",
        }
    }

    /// Every mode, in menu order.
    pub const ALL: [ForceFalloff; 3] = [Self::Linear, Self::Smooth, Self::InverseSquare];

    /// Code the solver reads.
    pub fn code(self) -> u32 {
        match self {
            Self::Linear => 0,
            Self::Smooth => 1,
            Self::InverseSquare => 2,
        }
    }
}

/// Parameters of one force.
///
/// `position` is in metres from the centre of the box and `rotation` is Euler
/// degrees about x, then y, then z, the same convention the Shape node uses.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ForceParams {
    /// Force kind.
    pub kind: ForceKind,
    /// What the force moves: the smoke, the particles, or both.
    #[serde(default)]
    pub mode: ForceMode,
    /// Overall strength. Metres per second squared for wind, vortex and
    /// turbulence; a damping rate per second for drag.
    pub strength: f32,
    /// Centre of the box the force acts in, in metres.
    pub position: [f32; 3],
    /// Full size of that box, in metres.
    pub size: [f32; 3],
    /// Soft edge of the box, 0 (sharp) to 1 (fades from the centre).
    pub falloff: f32,
    /// Euler degrees that turn `direction` and `axis`.
    pub rotation: [f32; 3],
    /// Direction of a wind, before rotation.
    pub direction: [f32; 3],
    /// Axis of a vortex, before rotation.
    pub axis: [f32; 3],
    /// Radius of the vortex swirl, in metres.
    pub radius: f32,
    /// Pull of the vortex: -1 inwards, 0 none, +1 outwards.
    pub pull: f32,
    /// Spatial scale of the turbulence, in metres.
    #[serde(alias = "frequency")]
    pub scale: f32,
    /// How fast the turbulence pattern moves, in cycles per second.
    pub speed: f32,
    /// Octaves of turbulence, 1 to 4.
    pub octaves: u32,
    /// Random seed for the turbulence.
    pub seed: u32,
    /// Old files stored "pull in" as a switch. Read when `pull` is 0.
    #[serde(default)]
    pub attract: bool,
    /// Channels the force may touch.
    pub mask: ChannelMask,
    /// Half length of a line force, in metres.
    pub length: f32,
    /// How hard a toroidal force swirls around its ring, 0 to 1.
    pub swirl: f32,
    /// How the force fades with distance.
    pub falloff_mode: ForceFalloff,
    /// Number of vorticles.
    pub vorticles: u32,
    /// Radius of one vorticle, in metres.
    pub vorticle_size: f32,
    /// Spin of a vorticle, -1 to +1.
    pub spin: f32,
}

impl Default for ForceParams {
    fn default() -> Self {
        Self {
            kind: ForceKind::default(),
            mode: ForceMode::default(),
            strength: 1.0,
            position: [0.0; 3],
            size: [1.0, 1.0, 1.0],
            falloff: 0.5,
            rotation: [0.0; 3],
            direction: [1.0, 0.0, 0.0],
            axis: [0.0, 1.0, 0.0],
            radius: 1.0,
            pull: 0.0,
            scale: 0.3,
            speed: 1.0,
            octaves: 2,
            seed: 0,
            attract: false,
            mask: ChannelMask::all(),
            length: 0.6,
            swirl: 0.6,
            falloff_mode: ForceFalloff::default(),
            vorticles: 12,
            vorticle_size: 0.18,
            spin: 0.7,
        }
    }
}

impl ForceParams {
    /// The pull of the vortex, -1 in to +1 out, honouring the old switch.
    pub fn pull_amount(&self) -> f32 {
        if self.pull != 0.0 {
            self.pull.clamp(-1.0, 1.0)
        } else if self.attract {
            -1.0
        } else {
            0.0
        }
    }

    /// The direction the force pushes along, turned by `rotation` and
    /// normalised. Wind uses `direction`; the vortex uses `axis`.
    pub fn vector(&self) -> [f32; 3] {
        let base = match self.kind {
            ForceKind::Wind | ForceKind::Line | ForceKind::VectorField => self.direction,
            _ => self.axis,
        };
        normalise(rotate(base, self.rotation))
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "{} strength {:.2}, {}, mask {}",
            self.kind.label(),
            self.strength,
            self.mode.label(),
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
