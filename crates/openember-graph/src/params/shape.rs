//! The shape that a source injects into.

use serde::{Deserialize, Serialize};

use super::{Falloff, Hole};

/// A primitive source volume.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    /// A box with extents `size`.
    Box,
    /// A ball of `radius`, hollow when `shell` is above zero.
    #[default]
    Sphere,
    /// A cylinder of `radius` and `height`, solid or a tube wall.
    Cylinder,
    /// A ring of `major_radius` with a tube of `minor_radius`.
    Torus,
}

impl ShapeKind {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Sphere => "sphere",
            Self::Cylinder => "cylinder",
            Self::Torus => "torus",
        }
    }
}

/// Geometry, placement and falloff of a source shape.
///
/// Every length is in metres. `position` is measured from the centre of the
/// simulation box, so `[0, 0, 0]` is the middle. `rotation` is in degrees,
/// applied about x, then y, then z. Only the fields that `kind` uses are read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeParams {
    /// Which primitive this is.
    pub kind: ShapeKind,
    /// Box extents along x, y and z.
    pub size: [f32; 3],
    /// Sphere radius, also the cylinder radius.
    pub radius: f32,
    /// Wall thickness of a hollow sphere or of an open cylinder.
    pub shell: f32,
    /// Cylinder height.
    pub height: f32,
    /// A solid cylinder when true; a tube wall when false.
    pub capped: bool,
    /// Distance from the torus centre to the middle of its ring.
    pub major_radius: f32,
    /// Radius of the torus tube.
    pub minor_radius: f32,
    /// Centre of the shape in metres.
    pub position: [f32; 3],
    /// Euler rotation about x, y and z in degrees.
    pub rotation: [f32; 3],
    /// Falloff towards the edge.
    pub falloff: Falloff,
    /// Regions cut out of the shape.
    pub holes: Vec<Hole>,
}

impl Default for ShapeParams {
    fn default() -> Self {
        Self {
            kind: ShapeKind::Sphere,
            size: [0.4; 3],
            radius: 0.1,
            shell: 0.0,
            height: 0.4,
            capped: true,
            major_radius: 0.3,
            minor_radius: 0.1,
            position: [0.0; 3],
            rotation: [0.0; 3],
            falloff: Falloff::none(),
            holes: Vec::new(),
        }
    }
}

impl ShapeParams {
    /// A box with extents `size` at the given centre.
    pub fn boxed(size: [f32; 3], position: [f32; 3]) -> Self {
        Self {
            kind: ShapeKind::Box,
            size,
            position,
            ..Self::default()
        }
    }

    /// A ball of `radius` at the given centre.
    pub fn sphere(radius: f32, position: [f32; 3]) -> Self {
        Self {
            kind: ShapeKind::Sphere,
            radius,
            position,
            ..Self::default()
        }
    }

    /// A cylinder of `radius` and `height`. `capped` makes it solid; an open
    /// cylinder is a tube wall of `shell` metres.
    pub fn cylinder(radius: f32, height: f32, capped: bool, position: [f32; 3]) -> Self {
        Self {
            kind: ShapeKind::Cylinder,
            radius,
            height,
            capped,
            position,
            ..Self::default()
        }
    }

    /// A ring of `major_radius` with a tube of `minor_radius`.
    pub fn torus(major_radius: f32, minor_radius: f32, position: [f32; 3]) -> Self {
        Self {
            kind: ShapeKind::Torus,
            major_radius,
            minor_radius,
            position,
            ..Self::default()
        }
    }

    /// Sets a hollow shell thickness.
    pub fn with_shell(mut self, shell: f32) -> Self {
        self.shell = shell;
        self
    }

    /// Sets the falloff.
    pub fn with_falloff(mut self, falloff: Falloff) -> Self {
        self.falloff = falloff;
        self
    }

    /// Adds one hole.
    pub fn with_hole(mut self, hole: Hole) -> Self {
        self.holes.push(hole);
        self
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        let body = match self.kind {
            ShapeKind::Box => format!("box {:?}", self.size),
            ShapeKind::Sphere if self.shell > 0.0 => {
                format!("sphere r {:.3} shell {:.3}", self.radius, self.shell)
            }
            ShapeKind::Sphere => format!("sphere r {:.3}", self.radius),
            ShapeKind::Cylinder => format!(
                "cylinder r {:.3} h {:.3} {}",
                self.radius,
                self.height,
                if self.capped { "capped" } else { "open" }
            ),
            ShapeKind::Torus => format!(
                "torus R {:.3} r {:.3}",
                self.major_radius, self.minor_radius
            ),
        };
        let holes = match self.holes.len() {
            0 => String::new(),
            count => format!(", {count} hole(s)"),
        };
        format!(
            "{body} at {:?}{holes}, falloff {}",
            self.position,
            self.falloff.mode.label()
        )
    }
}
