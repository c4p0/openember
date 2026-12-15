//! Typed pins. A pin knows its type and its direction, nothing else.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::NodeId;

/// Which end of a link a pin is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// A link ends here.
    Input,
    /// A link starts here.
    Output,
}

impl Direction {
    /// Word used in the UI and in errors.
    pub fn label(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Output => "output",
        }
    }
}

/// What a link carries. Two pins link only when the type matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinKind {
    /// A box, sphere or cylinder.
    Shape,
    /// A source of fuel and temperature.
    Emitter,
    /// A force, or a chain of forces.
    Force,
    /// A solid that smoke cannot enter.
    Collider,
    /// A volume mask, or a chain of masks.
    Mask,
    /// A solved volume.
    Simulation,
    /// A solved volume after the processing nodes.
    Volume,
    /// A number that moves over the timeline.
    Modulator,
    /// A colour ramp that colours the render.
    Colour,
    /// A Color Gradient ramp wired into a selector.
    Gradient,
    /// A scene setting: a light, the camera or the tone curve.
    Scene,
}

impl PinKind {
    /// Word used in the UI and in errors.
    pub fn label(self) -> &'static str {
        match self {
            Self::Shape => "shape",
            Self::Emitter => "emitter",
            Self::Force => "force",
            Self::Collider => "collider",
            Self::Mask => "mask",
            Self::Simulation => "simulation",
            Self::Volume => "volume",
            Self::Modulator => "modulator",
            Self::Colour => "colour",
            Self::Gradient => "gradient",
            Self::Scene => "scene",
        }
    }
}

impl fmt::Display for PinKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// A pin: a type and a direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Pin {
    /// Type of the value that travels through the pin.
    pub kind: PinKind,
    /// Whether a link ends or starts here.
    pub direction: Direction,
}

impl Pin {
    /// An input pin of `kind`.
    pub const fn input(kind: PinKind) -> Self {
        Self {
            kind,
            direction: Direction::Input,
        }
    }

    /// An output pin of `kind`.
    pub const fn output(kind: PinKind) -> Self {
        Self {
            kind,
            direction: Direction::Output,
        }
    }
}

impl fmt::Display for Pin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.direction.label(), self.kind)
    }
}

/// One pin on one node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PinRef {
    /// Node that owns the pin.
    pub node: NodeId,
    /// The pin itself.
    pub pin: Pin,
}

impl PinRef {
    /// Builds a reference to one pin of a node.
    pub const fn new(node: NodeId, pin: Pin) -> Self {
        Self { node, pin }
    }
}

impl fmt::Display for PinRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} of node #{}", self.pin, self.node.0)
    }
}
