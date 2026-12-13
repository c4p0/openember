//! Nodes that change the volume after the solver and before the render.

use serde::{Deserialize, Serialize};

/// How a Blend node combines its two volumes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VolumeBlend {
    /// A moves towards B with the factor.
    #[default]
    Mix,
    /// B is added on top of A, held at one.
    Add,
    /// A moves towards the larger of the two with the factor.
    Max,
    /// A moves towards A times B with the factor.
    Multiply,
}

impl VolumeBlend {
    /// Every mode, in menu order.
    pub const ALL: [VolumeBlend; 4] = [
        VolumeBlend::Mix,
        VolumeBlend::Add,
        VolumeBlend::Max,
        VolumeBlend::Multiply,
    ];

    /// The name used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Mix => "Mix",
            Self::Add => "Add",
            Self::Max => "Max",
            Self::Multiply => "Multiply",
        }
    }

    /// The code the renderer reads.
    pub fn code(self) -> u32 {
        match self {
            Self::Mix => 0,
            Self::Add => 1,
            Self::Max => 2,
            Self::Multiply => 3,
        }
    }
}

/// A blend of two volumes: the smoke of both, not just their numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlendParams {
    /// True when the blend runs; off passes the first volume through.
    pub on: bool,
    /// How the two volumes are combined.
    pub mode: VolumeBlend,
    /// How far the blend moves towards the second volume, 0 to 1.
    pub factor: f32,
}

impl Default for BlendParams {
    fn default() -> Self {
        Self {
            on: true,
            mode: VolumeBlend::Mix,
            factor: 0.5,
        }
    }
}

impl BlendParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        if !self.on {
            return "blend off".to_string();
        }
        format!(
            "{} at {:.2}",
            self.mode.label(),
            self.factor.clamp(0.0, 1.0)
        )
    }

    /// The factor held to the range the shader reads.
    pub fn factor_or_default(&self) -> f32 {
        self.factor.clamp(0.0, 1.0)
    }
}

/// A soft blur over the density and the temperature, in cells.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlurParams {
    /// How far one sample reaches, in cells.
    pub radius: f32,
    /// How many widening passes the blur takes, 1 to 3.
    pub passes: u32,
}

impl Default for BlurParams {
    fn default() -> Self {
        Self {
            radius: 2.0,
            passes: 2,
        }
    }
}

impl BlurParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        format!("blur {:.1} cells · {} passes", self.radius, self.passes)
    }

    /// Passes held to the range the shader reads.
    pub fn passes_or_default(&self) -> u32 {
        self.passes.clamp(1, 3)
    }

    /// True when the node changes anything.
    pub fn is_on(&self) -> bool {
        self.radius > 0.0 && self.passes > 0
    }
}

/// Stretches the density between two levels, so thin haze can be cut away.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RemapParams {
    /// Density below this goes to zero.
    pub low: f32,
    /// Density at or above this stays as it is.
    pub high: f32,
    /// Above one the ramp leans towards the dense end and cuts haze harder.
    pub curve: f32,
    /// Off lets the remapped density pass above one instead of stopping at it.
    pub clamp: bool,
}

impl Default for RemapParams {
    fn default() -> Self {
        Self {
            low: 0.02,
            high: 1.0,
            curve: 1.0,
            clamp: true,
        }
    }
}

impl RemapParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        format!(
            "density {:.2} to {:.2} · curve {:.2} · {}",
            self.low,
            self.high,
            self.curve,
            if self.clamp { "clamped" } else { "open" }
        )
    }

    /// The remapped density at `density`, the same as the shader.
    pub fn sample(&self, density: f32) -> f32 {
        let span = (self.high - self.low).max(1.0e-4);
        let mut value = (density - self.low) / span;
        if self.clamp {
            value = value.clamp(0.0, 1.0);
        }
        value.max(0.0).powf(self.curve.max(0.05))
    }
}

/// Moves, turns and scales the whole volume inside the box.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TransformParams {
    /// Where the volume sits, in metres from the centre of the box.
    pub position: [f32; 3],
    /// How far the volume turns about each axis, in degrees.
    pub rotation: [f32; 3],
    /// How much the volume grows about each axis.
    pub scale: [f32; 3],
}

impl Default for TransformParams {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            rotation: [0.0; 3],
            scale: [1.0; 3],
        }
    }
}

impl TransformParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        format!(
            "at [{:.2}, {:.2}, {:.2}] · scale [{:.2}, {:.2}, {:.2}]",
            self.position[0],
            self.position[1],
            self.position[2],
            self.scale[0],
            self.scale[1],
            self.scale[2]
        )
    }

    /// True when the node changes anything.
    pub fn is_on(&self) -> bool {
        self.position.iter().any(|value| *value != 0.0)
            || self.rotation.iter().any(|value| *value != 0.0)
            || self.scale.iter().any(|value| (*value - 1.0).abs() > 1.0e-6)
    }

    /// Scale held away from zero, so the shader never divides by it.
    pub fn safe_scale(&self) -> [f32; 3] {
        self.scale.map(|value| {
            if value.abs() < 1.0e-3 {
                1.0e-3_f32.copysign(value)
            } else {
                value
            }
        })
    }
}
