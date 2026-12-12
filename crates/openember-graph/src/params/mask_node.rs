//! The volume mask: scales one channel inside a shape.

use serde::{Deserialize, Serialize};

use super::{Falloff, ShapeKind, ShapeParams};

/// The two shapes a Mask node offers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskShape {
    /// A ball of `size` radius.
    #[default]
    Sphere,
    /// A box of `size` half-extent on every axis.
    Box,
}

impl MaskShape {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Sphere => "sphere",
            Self::Box => "box",
        }
    }

    /// Both shapes, in menu order.
    pub const ALL: [MaskShape; 2] = [Self::Sphere, Self::Box];
}

/// The channel a mask multiplies.
///
/// `Heat` was called `temperature` in older scenes; the alias keeps them
/// loading. `Force` is kept for the force masks that predate the `Cuts` row and
/// is not offered in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskChannel {
    /// Smoke.
    #[default]
    Density,
    /// Heat.
    #[serde(alias = "temperature")]
    Heat,
    /// Smoke and heat together.
    Both,
    /// The three velocity components.
    Velocity,
    /// Strength of the forces.
    Force,
}

impl MaskChannel {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Density => "density",
            Self::Heat => "heat",
            Self::Both => "both",
            Self::Velocity => "velocity",
            Self::Force => "force",
        }
    }

    /// The four choices of the `Cuts` row, in menu order.
    pub const CUTS: [MaskChannel; 4] = [Self::Density, Self::Heat, Self::Both, Self::Velocity];

    /// Number stored in a timeline key for this channel.
    pub fn cuts_code(self) -> f32 {
        match self {
            Self::Density => 0.0,
            Self::Heat => 1.0,
            Self::Both => 2.0,
            Self::Velocity => 3.0,
            Self::Force => 4.0,
        }
    }

    /// The channel a timeline key holds. A value between two keys rounds to the
    /// nearest choice, so a curve can switch the cut on a frame.
    pub fn from_cuts_code(code: f32) -> Self {
        match code.round() as i32 {
            1 => Self::Heat,
            2 => Self::Both,
            3 => Self::Velocity,
            4 => Self::Force,
            _ => Self::Density,
        }
    }
}

/// Parameter set of one Volume Mask node.
///
/// The shape comes from the Shape node linked to the mask's shape input; the
/// `shape` field is the fallback used when nothing is linked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VolumeMaskParams {
    /// Channel this mask multiplies.
    pub channel: MaskChannel,
    /// Multiplier inside the shape. 0 wipes the channel out.
    pub strength: f32,
    /// Multiply outside the shape instead.
    pub invert: bool,
    /// Shape used when no Shape node is linked.
    pub shape: ShapeParams,
}

impl Default for VolumeMaskParams {
    fn default() -> Self {
        Self {
            channel: MaskChannel::Density,
            strength: 0.0,
            invert: false,
            shape: ShapeParams::default(),
        }
    }
}

impl VolumeMaskParams {
    /// The shape this mask cuts with.
    pub fn mask_shape(&self) -> MaskShape {
        match self.shape.kind {
            ShapeKind::Box => MaskShape::Box,
            _ => MaskShape::Sphere,
        }
    }

    /// Picks the sphere or the box. The other shape fields are kept.
    pub fn set_mask_shape(&mut self, shape: MaskShape) {
        self.shape.kind = match shape {
            MaskShape::Sphere => ShapeKind::Sphere,
            MaskShape::Box => ShapeKind::Box,
        };
    }

    /// Centre of the mask in metres from the box centre.
    pub fn centre(&self) -> [f32; 3] {
        self.shape.position
    }

    /// Moves the mask.
    pub fn set_centre(&mut self, centre: [f32; 3]) {
        self.shape.position = centre;
    }

    /// Radius of the sphere, or the half-size of the box, in metres.
    pub fn size(&self) -> f32 {
        match self.mask_shape() {
            MaskShape::Sphere => self.shape.radius,
            MaskShape::Box => self.shape.size[0],
        }
    }

    /// Sets the radius of the sphere, or every half-extent of the box.
    pub fn set_size(&mut self, size: f32) {
        let size = size.max(0.0);
        match self.mask_shape() {
            MaskShape::Sphere => self.shape.radius = size,
            MaskShape::Box => self.shape.size = [size; 3],
        }
    }

    /// Width of the blended edge in metres. Zero is a hard cut.
    pub fn softness(&self) -> f32 {
        if self.shape.falloff.is_active() {
            self.shape.falloff.distance
        } else {
            0.0
        }
    }

    /// Sets the blended edge; zero turns the blend off.
    pub fn set_softness(&mut self, softness: f32) {
        self.shape.falloff = if softness > 0.0 {
            Falloff::radial(softness)
        } else {
            Falloff::none()
        };
    }

    /// One line for the read-only panel.
    ///
    /// `strength` is the factor that survives inside the shape, so the line
    /// calls it `keep`: keep 0 removes everything inside, keep 1 cuts nothing.
    pub fn summary(&self) -> String {
        format!(
            "{} keep {:.2}{}, {} {:.2} at {:?} soft {:.2}",
            self.channel.label(),
            self.strength,
            if self.invert { " outside" } else { "" },
            self.mask_shape().label(),
            self.size(),
            self.centre(),
            self.softness()
        )
    }
}
