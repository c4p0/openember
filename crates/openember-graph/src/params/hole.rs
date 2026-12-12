//! Regions cut out of a shape.

use serde::{Deserialize, Serialize};

/// A primitive that can be subtracted from a shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoleKind {
    /// A box of `size`.
    Box,
    /// A ball with diameter `size[0]`.
    #[default]
    Sphere,
    /// A cylinder with diameter `size[0]` and height `size[1]`.
    Cylinder,
}

impl HoleKind {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Sphere => "sphere",
            Self::Cylinder => "cylinder",
        }
    }
}

/// One hole. `position` is measured from the shape's centre, so a hole moves
/// and turns with its shape.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hole {
    /// Hole primitive.
    pub kind: HoleKind,
    /// Full extents in metres; a sphere and a cylinder use `size[0]` as their
    /// diameter and a cylinder uses `size[1]` as its height.
    pub size: [f32; 3],
    /// Centre of the hole in the shape's local space.
    pub position: [f32; 3],
}

impl Default for Hole {
    fn default() -> Self {
        Self {
            kind: HoleKind::Sphere,
            size: [0.1; 3],
            position: [0.0; 3],
        }
    }
}

impl Hole {
    /// A sphere-shaped hole of `diameter` at `position`.
    pub fn sphere(diameter: f32, position: [f32; 3]) -> Self {
        Self {
            kind: HoleKind::Sphere,
            size: [diameter; 3],
            position,
        }
    }

    /// True when `point` (in the shape's local space) is inside the hole.
    pub fn contains(&self, point: [f32; 3]) -> bool {
        let local = [
            point[0] - self.position[0],
            point[1] - self.position[1],
            point[2] - self.position[2],
        ];
        match self.kind {
            HoleKind::Box => {
                let half = [self.size[0] * 0.5, self.size[1] * 0.5, self.size[2] * 0.5];
                (0..3).all(|axis| local[axis].abs() <= half[axis])
            }
            HoleKind::Sphere => {
                let radius = self.size[0] * 0.5;
                length_squared(local) <= radius * radius
            }
            HoleKind::Cylinder => {
                let radius = self.size[0] * 0.5;
                let half_height = self.size[1] * 0.5;
                let radial = local[0] * local[0] + local[2] * local[2];
                radial <= radius * radius && local[1].abs() <= half_height
            }
        }
    }
}

fn length_squared(point: [f32; 3]) -> f32 {
    point[0] * point[0] + point[1] * point[1] + point[2] * point[2]
}
