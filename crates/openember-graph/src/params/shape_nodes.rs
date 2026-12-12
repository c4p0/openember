//! Shape nodes that reshape another shape: Transform, Blend, Modifier, Noise.
//!
//! Each of these takes a Shape on its input and gives a Shape on its output, so
//! it can sit between a Primitive and whatever reads the shape. The chain is
//! folded into one [`ShapeParams`] when the graph compiles, so the solver, the
//! emitters, the colliders and the thumbnails all read the same thing they read
//! before.

use serde::{Deserialize, Serialize};

use super::{ShapeParams, ShapeSource};

/// How two shapes combine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlendMode {
    /// Either shape counts, the stronger one wins.
    #[default]
    Union,
    /// Only the overlap counts.
    Intersect,
    /// The second shape is cut out of the first.
    Subtract,
}

impl BlendMode {
    /// Every mode, in menu order.
    pub const ALL: [Self; 3] = [Self::Union, Self::Intersect, Self::Subtract];

    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Union => "union",
            Self::Intersect => "intersect",
            Self::Subtract => "subtract",
        }
    }
}

/// The second shape of a blend, and how strong it is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeBlend {
    /// Union, intersect or subtract.
    pub mode: BlendMode,
    /// Weight of the second shape, 0 to 1.
    pub weight: f32,
    /// The second shape. `None` leaves the first alone.
    pub other: Option<Box<ShapeParams>>,
}

impl Default for ShapeBlend {
    fn default() -> Self {
        Self {
            mode: BlendMode::Union,
            weight: 1.0,
            other: None,
        }
    }
}

/// Surface noise of a shape.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeNoise {
    /// How far the surface moves in or out, in metres. 0 is a smooth surface.
    pub amplitude: f32,
    /// How tight the bumps are, in cycles per metre.
    pub frequency: f32,
    /// Seed of the noise; the same seed gives the same surface.
    pub seed: u64,
}

impl Default for ShapeNoise {
    fn default() -> Self {
        Self {
            amplitude: 0.0,
            frequency: 12.0,
            seed: 1,
        }
    }
}

impl ShapeNoise {
    /// True when the noise moves the surface.
    pub fn active(&self) -> bool {
        self.amplitude.abs() > 1.0e-5
    }
}

/// `Shape: Transform`: moves, turns and scales the shape it reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeTransformParams {
    /// Offset in metres, added to the shape's own position.
    pub offset: [f32; 3],
    /// Turn in degrees, added to the shape's own rotation.
    pub rotation: [f32; 3],
    /// Multiplier on the shape's own scale.
    pub scale: f32,
    /// Where the shape sits when it has no input of its own.
    pub shape: ShapeSource,
}

impl Default for ShapeTransformParams {
    fn default() -> Self {
        Self {
            offset: [0.0; 3],
            rotation: [0.0; 3],
            scale: 1.0,
            shape: ShapeSource::default(),
        }
    }
}

impl ShapeTransformParams {
    /// One line for the node card.
    pub fn summary(&self) -> String {
        format!(
            "offset {:?} turn {:?} × {:.2}",
            self.offset, self.rotation, self.scale
        )
    }
}

/// `Shape: Blend`: combines two shapes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeBlendParams {
    /// How the two shapes combine.
    pub mode: BlendMode,
    /// Weight of the second shape, 0 to 1.
    pub weight: f32,
    /// The second shape, used when only one Shape is linked in.
    pub second: ShapeSource,
}

impl Default for ShapeBlendParams {
    fn default() -> Self {
        Self {
            mode: BlendMode::Union,
            weight: 1.0,
            second: ShapeSource::sphere(),
        }
    }
}

impl ShapeBlendParams {
    /// One line for the node card.
    pub fn summary(&self) -> String {
        format!(
            "{} two shapes, weight {:.2}",
            self.mode.label(),
            self.weight
        )
    }
}

/// `Shape: Modifier`: inflates, sharpens or clips the shape it reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeModifierParams {
    /// Metres added to the surface; negative shrinks it.
    pub inflate: f32,
    /// Power applied to the falloff curve. 1 keeps it, 3 sharpens the edge.
    pub sharpen: f32,
    /// A region cut out of the shape, when enabled.
    pub clip_on: bool,
    /// The region to cut out.
    pub clip: ShapeSource,
    /// Fallback shape when nothing is linked in.
    pub shape: ShapeSource,
}

impl Default for ShapeModifierParams {
    fn default() -> Self {
        Self {
            inflate: 0.0,
            sharpen: 1.0,
            clip_on: false,
            clip: ShapeSource::boxed(),
            shape: ShapeSource::default(),
        }
    }
}

impl ShapeModifierParams {
    /// One line for the node card.
    pub fn summary(&self) -> String {
        let clip = if self.clip_on { ", clipping" } else { "" };
        format!(
            "inflate {:+.3} m, edge ×{:.2}{clip}",
            self.inflate, self.sharpen
        )
    }
}

/// `Shape: Noise`: roughens the surface of the shape it reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeNoiseParams {
    /// How far the surface moves, in metres.
    pub amplitude: f32,
    /// How tight the bumps are, in cycles per metre.
    pub frequency: f32,
    /// Seed of the noise.
    pub seed: u64,
    /// Fallback shape when nothing is linked in.
    pub shape: ShapeSource,
}

impl Default for ShapeNoiseParams {
    fn default() -> Self {
        Self {
            amplitude: 0.06,
            frequency: 12.0,
            seed: 1,
            shape: ShapeSource::default(),
        }
    }
}

impl ShapeNoiseParams {
    /// One line for the node card.
    pub fn summary(&self) -> String {
        format!(
            "noise {:.3} m at {:.0}/m, seed {}",
            self.amplitude, self.frequency, self.seed
        )
    }
}
