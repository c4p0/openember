// CORE-OWNED FILE: only the Core agent may change the public interface in this file.

use std::path::Path;

use crate::{Grid, IoError, Volume};

/// Writes a volume to a local file.
pub trait Exporter {
    /// Writes `vol`, which must match `grid`, to `path`.
    fn write(&self, vol: &Volume, grid: &Grid, path: &Path) -> Result<(), IoError>;
}
