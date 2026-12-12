// CORE-OWNED FILE: only the Core agent may change the public interface in this file.

/// A uniform Cartesian simulation grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    /// Number of cells along x, y and z. Each value is greater than zero.
    pub size: [u32; 3],
    /// Edge length of one cell in metres.
    pub cell_size: f32,
}

impl Grid {
    /// Total number of cells in the grid.
    pub fn cell_count(&self) -> usize {
        self.size.iter().map(|&n| n as usize).product()
    }
}
