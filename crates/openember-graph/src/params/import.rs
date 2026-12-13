//! Nodes that read a file: a mesh, a volume grid and a camera.

use serde::{Deserialize, Serialize};

use super::shape::MeshShape;

/// A mesh file used as a solid or as an emitter surface.
///
/// The mesh is read from the working folder, and its triangle count and bounds
/// are filled in when it loads; those two are not saved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MeshImportParams {
    /// The mesh and its placement, the same block the Shape node uses.
    pub mesh: MeshShape,
    /// Triangle count of the file, 0 until it loads. Not saved.
    #[serde(skip)]
    pub triangles: u32,
    /// Low corner of the file's bounds. Not saved.
    #[serde(skip)]
    pub bounds_min: [f32; 3],
    /// High corner of the file's bounds. Not saved.
    #[serde(skip)]
    pub bounds_max: [f32; 3],
    /// Why the file could not be read, when it could not. Not saved.
    #[serde(skip)]
    pub error: Option<String>,
}

impl Default for MeshImportParams {
    fn default() -> Self {
        Self {
            mesh: MeshShape::collide("assets/meshes/chalice.obj", [0.0; 3], 1.0),
            triangles: 0,
            bounds_min: [0.0; 3],
            bounds_max: [0.0; 3],
            error: None,
        }
    }
}

impl MeshImportParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        let role = self.mesh.mode.label();
        if !self.mesh.path.trim().is_empty() {
            if self.triangles > 0 {
                format!("{role} · {} triangles", self.triangles)
            } else {
                format!("{role} · {}", self.mesh.path)
            }
        } else {
            "no file yet".to_string()
        }
    }

    /// Size of the file's bounds along each axis.
    pub fn extent(&self) -> [f32; 3] {
        let mut out = [0.0; 3];
        for axis in 0..3 {
            out[axis] = (self.bounds_max[axis] - self.bounds_min[axis]).abs();
        }
        out
    }

    /// Clears what a failed or missing file left behind.
    pub fn clear_loaded(&mut self) {
        self.triangles = 0;
        self.bounds_min = [0.0; 3];
        self.bounds_max = [0.0; 3];
    }
}

/// A volume grid read from a file, placed in the box as a starting volume.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VdbImportParams {
    /// The grid file, relative to the working folder.
    pub path: String,
    /// How much of the file's grid is written into the box.
    pub scale: f32,
    /// Density below this is left out, so a thin floor of noise stays out.
    pub threshold: f32,
    /// Where the grid is placed, in metres from the centre of the box.
    pub offset: [f32; 3],
    /// Cells along the longest side of the file, 0 until it loads. Not saved.
    #[serde(skip)]
    pub size: [u32; 3],
    /// Smallest density in the file, once loaded. Not saved.
    #[serde(skip)]
    pub minimum: f32,
    /// Largest density in the file, once loaded. Not saved.
    #[serde(skip)]
    pub maximum: f32,
    /// Why the file could not be read, when it could not. Not saved.
    pub error: Option<String>,
}

impl Default for VdbImportParams {
    fn default() -> Self {
        Self {
            path: String::new(),
            scale: 1.0,
            threshold: 0.0,
            offset: [0.0; 3],
            size: [0; 3],
            minimum: 0.0,
            maximum: 0.0,
            error: None,
        }
    }
}

impl VdbImportParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        if self.path.trim().is_empty() {
            "no file yet".to_string()
        } else if self.size[0] > 0 {
            format!(
                "{}×{}×{} · scale {:.2}",
                self.size[0], self.size[1], self.size[2], self.scale
            )
        } else {
            self.path.clone()
        }
    }

    /// True when the node should read a file.
    pub fn active(&self) -> bool {
        !self.path.trim().is_empty()
    }

    /// How many cells of the file pass the threshold.
    pub fn passes(&self, density: f32) -> bool {
        density >= self.threshold
    }
}

/// A camera read from a small JSON file, so a shot from another tool matches.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraImportParams {
    /// The JSON file, relative to the working folder.
    pub path: String,
    /// What the file held, once it loads. Not saved.
    #[serde(skip)]
    pub position: [f32; 3],
    /// The point the camera looks at. Not saved.
    #[serde(skip)]
    pub target: [f32; 3],
    /// Field of view across the frame, in degrees. Not saved.
    #[serde(skip)]
    pub field_of_view: f32,
    /// Why the file could not be read, when it could not. Not saved.
    pub error: Option<String>,
}

impl Default for CameraImportParams {
    fn default() -> Self {
        Self {
            path: String::new(),
            position: [2.0, 1.0, 2.0],
            target: [0.0; 3],
            field_of_view: 45.0,
            error: None,
        }
    }
}

impl CameraImportParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        if self.path.trim().is_empty() {
            "no file yet".to_string()
        } else {
            format!("{:.0}° from {}", self.field_of_view, self.path)
        }
    }

    /// True when the node should read a file.
    pub fn active(&self) -> bool {
        !self.path.trim().is_empty()
    }
}
