//! A field held as a list of z slabs, so no one buffer goes over the limit.
//!
//! A field is one value a cell, so the whole grid is `cells * 4` bytes. At 512³
//! that is 537 MB, more than many devices allow for one buffer. The list plans
//! the field as a run of slabs under [`SLAB_LIMIT`] and under the device's own
//! limit, and creates one buffer for each.
//!
//! A grid that fits one slab keeps today's shape: [`FieldList::single`] returns
//! that one buffer, and the list dereferences to it, so a caller that binds a
//! whole field still binds the whole field.

use super::slabs::{SLAB_LIMIT, SlabPlan};

/// One field of the grid, cut into slabs along z.
pub struct FieldList {
    /// Kept for the per-slab dispatch that follows this change.
    #[allow(dead_code)]
    plan: SlabPlan,
    buffers: Vec<wgpu::Buffer>,
    /// Cells in one z plane, so a slab can carry its halo planes.
    plane: u64,
}

#[allow(dead_code)]
impl FieldList {
    /// The plan for `cells` cells of `bytes_per_cell` under `limit` bytes.
    ///
    /// The limit is held under [`SLAB_LIMIT`] too, so a device that allows
    /// more still gets slabs of a sane size.
    pub fn plan(cells: u64, bytes_per_cell: u64, limit: u64, plane: u64) -> SlabPlan {
        let limit = if limit == 0 {
            SLAB_LIMIT
        } else {
            limit.min(SLAB_LIMIT)
        };
        let plane_cells = plane.max(1);
        SlabPlan::for_planes(cells / plane_cells, plane_cells, bytes_per_cell, limit)
    }

    /// Creates one buffer for each slab of the field.
    pub fn new(
        device: &wgpu::Device,
        label: &str,
        cells: u64,
        bytes_per_cell: u64,
        limit: u64,
        plane: u64,
    ) -> Self {
        let plane_cells = plane.max(1);
        let plan = Self::plan(cells, bytes_per_cell, limit, plane_cells);
        let mut buffers = Vec::with_capacity(plan.count as usize);
        for index in 0..plan.count {
            let (_, length) = plan.range(index, cells);
            let suffix = if plan.count > 1 {
                format!(" {label} slab {index}")
            } else {
                label.to_string()
            };
            let block = length + 2 * plane_cells;
            buffers.push(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(&suffix),
                size: (block * bytes_per_cell).max(4),
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        Self {
            plan,
            buffers,
            plane: plane_cells,
        }
    }

    /// Cells in one z plane.
    pub fn plane(&self) -> u64 {
        self.plane
    }

    /// The buffer of one slab, in order along z.
    pub fn slab(&self, index: u32) -> &wgpu::Buffer {
        &self.buffers[(index as usize).min(self.buffers.len() - 1)]
    }

    /// Where a slab's low halo plane starts, in cells.
    pub fn low_halo(&self, index: u32, cells: u64) -> u64 {
        self.plan.range(index, cells).1
    }

    /// Where a slab's high halo plane starts, in cells.
    pub fn high_halo(&self, index: u32, cells: u64) -> u64 {
        self.low_halo(index, cells) + self.plane
    }

    /// The plan the list was built from.
    pub fn slabs(&self) -> SlabPlan {
        self.plan
    }

    /// The one buffer of a field that fits a single slab.
    ///
    /// A field that needs several slabs still returns the first one here, so
    /// every caller keeps its current shape until the per-slab dispatch lands.
    pub fn single(&self) -> &wgpu::Buffer {
        &self.buffers[0]
    }

    /// Every slab buffer, in order along z.
    pub fn buffers(&self) -> &[wgpu::Buffer] {
        &self.buffers
    }

    /// How many slabs the field holds.
    pub fn len(&self) -> usize {
        self.buffers.len()
    }

    /// True when the field holds no slab at all.
    pub fn is_empty(&self) -> bool {
        self.buffers.is_empty()
    }
}

impl std::ops::Deref for FieldList {
    type Target = wgpu::Buffer;

    fn deref(&self) -> &wgpu::Buffer {
        self.single()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEVICE_LIMIT: u64 = 268_435_456;

    fn cells(n: u64) -> u64 {
        n * n * n
    }

    #[test]
    fn a_planned_field_list_has_one_slab_at_32_cubed() {
        let plan = FieldList::plan(cells(32), 4, DEVICE_LIMIT, cells(32) / 32);
        assert_eq!(plan.count, 1, "32³ fits one slab, got {}", plan.count);
        assert_eq!(plan.range(0, cells(32)).1, cells(32));
    }

    #[test]
    fn a_planned_field_list_splits_at_512_cubed() {
        // The device limit is smaller than SLAB_LIMIT on this machine.
        let plan = FieldList::plan(cells(512), 4, DEVICE_LIMIT, cells(512) / 512);
        assert!(plan.count > 1, "512³ needs more than one slab");
        for index in 0..plan.count {
            let (_, length) = plan.range(index, cells(512));
            assert!(
                length * 4 <= DEVICE_LIMIT,
                "slab {index} takes {} bytes",
                length * 4
            );
        }
    }
}
