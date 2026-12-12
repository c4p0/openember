// CORE-OWNED FILE: only the Core agent may change the public interface in this file.

use std::path::PathBuf;

/// A failure during a simulation step.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SimError {
    /// The grid has a zero-sized axis.
    #[error("grid size has a zero axis: {size:?}")]
    EmptyGrid { size: [u32; 3] },
    /// A volume field does not match the grid.
    #[error("volume does not match grid: expected {expected} cells, found {found}")]
    DimensionMismatch { expected: usize, found: usize },
    /// A parameter is not usable by the solver.
    #[error("parameter {field} is not valid")]
    InvalidParameter { field: &'static str },
    /// The solver backend failed and reported its own message.
    #[error("solver backend failed: {0}")]
    Backend(String),
}

/// A failure while exporting a volume.
#[derive(Debug, thiserror::Error)]
pub enum IoError {
    /// The file could not be written.
    #[error("cannot write volume to {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// The path has no supported format.
    #[error("unsupported export format: {extension}")]
    UnsupportedFormat { extension: String },
    /// A volume field does not match the grid.
    #[error("volume does not match grid: expected {expected} cells, found {found}")]
    DimensionMismatch { expected: usize, found: usize },
}
