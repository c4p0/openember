// CORE-OWNED FILE: only the Core agent may change the public interface in this file.

/// Simulation fields, one entry per grid cell.
///
/// Entries use x-major order: the index runs over x first, then y, then z.
/// All three vectors have the same length as [`crate::Grid::cell_count`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Volume {
    /// Smoke density, where 0 is clear air.
    pub density: Vec<f32>,
    /// Temperature in simulation units.
    pub temperature: Vec<f32>,
    /// Velocity in metres per second.
    pub velocity: Vec<[f32; 3]>,
}
