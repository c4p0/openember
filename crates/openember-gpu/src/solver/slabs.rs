//! How the grid is split into slabs, so no single buffer goes over the limit.
//!
//! A slab is a contiguous run of cells. The inject source needs six values a
//! cell, so at 256³ that one buffer would be 402 MB, which is more than many
//! devices allow. The plan keeps every slab under [`SLAB_LIMIT`], and under the
//! device's own limit when that is smaller.

/// The most one slab may take, in bytes.
pub const SLAB_LIMIT: u64 = 200 * 1024 * 1024;

/// The cells a grid is cut into, and their size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlabPlan {
    /// Cells in one slab. Every slab but the last is this long.
    pub cells_per_slab: u64,
    /// How many slabs the grid needs. Always at least one.
    pub count: u32,
}

impl SlabPlan {
    /// Plans `cells` cells at `bytes_per_cell` under `limit` bytes a slab.
    ///
    /// A limit of zero falls back to [`SLAB_LIMIT`], and an empty grid is one
    /// empty slab, so callers never have to special case it.
    pub fn new(cells: u64, bytes_per_cell: u64, limit: u64) -> Self {
        let limit = if limit == 0 { SLAB_LIMIT } else { limit };
        let per_slab = (limit / bytes_per_cell.max(1)).max(1);
        let count = cells.div_ceil(per_slab).max(1);
        Self {
            cells_per_slab: per_slab,
            count: u32::try_from(count).unwrap_or(u32::MAX),
        }
    }

    /// The plan for a grid at the device's limit, held under [`SLAB_LIMIT`].
    pub fn for_grid(cells: u64, bytes_per_cell: u64, device_limit: u64) -> Self {
        let limit = device_limit.min(SLAB_LIMIT);
        Self::new(cells, bytes_per_cell, limit)
    }

    /// The first cell and the length of slab `index`.
    pub fn range(&self, index: u32, cells: u64) -> (u64, u64) {
        let start = (index as u64).min(self.count as u64 - 1) * self.cells_per_slab;
        let length = self.cells_per_slab.min(cells.saturating_sub(start));
        (start, length)
    }

    /// Plans whole planes into slabs, so a slab is always a run of planes.
    ///
    /// A field is read plane by plane along z, so a slab that stopped part way
    /// through a plane would need a half plane of halo. Rounding down to whole
    /// planes keeps every slab a clean run, and never goes over `limit` bytes.
    pub fn for_planes(planes: u64, plane_cells: u64, bytes_per_cell: u64, limit: u64) -> Self {
        let limit = if limit == 0 { SLAB_LIMIT } else { limit };
        let per_slab_cells = (limit / bytes_per_cell.max(1)).max(1);
        let planes_per_slab = (per_slab_cells / plane_cells.max(1)).max(1);
        let count = planes.div_ceil(planes_per_slab).max(1);
        Self {
            cells_per_slab: planes_per_slab * plane_cells.max(1),
            count: u32::try_from(count).unwrap_or(u32::MAX),
        }
    }

    /// The bytes one full slab takes.
    pub fn bytes(&self, bytes_per_cell: u64) -> u64 {
        self.cells_per_slab.saturating_mul(bytes_per_cell)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slab_count_follows_the_buffer_limit() {
        // Six values a cell, the inject source buffer.
        let six = 24u64;
        let plan = SlabPlan::for_grid(256 * 256 * 256, six, 256 * 1024 * 1024);
        assert!(
            plan.count >= 2,
            "256³ needs more than one slab, got {}",
            plan.count
        );
        for index in 0..plan.count {
            let (_, length) = plan.range(index, 256 * 256 * 256);
            assert!(
                length * six <= SLAB_LIMIT,
                "slab {index} takes {} bytes",
                length * six
            );
        }
    }

    #[test]
    fn an_empty_grid_splits_to_one_slab() {
        let plan = SlabPlan::for_grid(0, 24, 256 * 1024 * 1024);
        assert_eq!(plan.count, 1);
        assert_eq!(plan.range(0, 0), (0, 0));
    }

    #[test]
    fn a_small_grid_stays_in_one_slab() {
        let plan = SlabPlan::for_grid(128 * 128 * 128, 24, 256 * 1024 * 1024);
        assert_eq!(plan.count, 1);
        assert_eq!(plan.range(0, 128 * 128 * 128).1, 128 * 128 * 128);
    }
}
