//! The solver's fields cut into z slabs, and the halo a pass needs at a seam.
//!
//! A slab is a contiguous run of cells along z, so a field becomes a list of
//! buffers and no binding goes past [`crate::solver::slabs::SLAB_LIMIT`] or the
//! device's own limit. A pass that reads the cell above or below the slab must
//! see the neighbour's real values, not a clamp, so each slab also carries two
//! cells of halo at each end. The halo is a copy of the cells either side of the
//! seam, made before the dispatch.
//!
//! The maths does not change: a slab is addressed by the same cell index it has
//! in the whole grid, and the halo is what the unsplit field would have shown
//! there.

use super::slabs::{SLAB_LIMIT, SlabPlan};

/// Halo depth at each end of a slab, in cells. Advection reads the cell one
/// neighbour away, and the pressure solve smooths it, so two cells are enough.
pub const HALO_CELLS: u64 = 2;

/// One field, its plan and the bytes a cell of it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldPlan {
    /// What the field is called in errors and logs.
    pub name: &'static str,
    /// Bytes one cell of this field takes.
    pub bytes_per_cell: u64,
    /// How the field is cut.
    pub plan: SlabPlan,
}

impl FieldPlan {
    /// Plans a field of `cells` cells.
    pub fn new(name: &'static str, cells: u64, bytes_per_cell: u64, limit: u64) -> Self {
        Self {
            name,
            bytes_per_cell,
            plan: SlabPlan::new(cells, bytes_per_cell, limit),
        }
    }

    /// The most one slab of this field takes, in bytes.
    pub fn slab_bytes(&self) -> u64 {
        self.plan.bytes(self.bytes_per_cell)
    }

    /// The halo one slab carries, in bytes.
    pub fn halo_bytes(&self, nx: u64, ny: u64) -> u64 {
        nx * ny * HALO_CELLS * self.bytes_per_cell
    }
}

/// Every field the solver slabs along z, with the plan for each.
#[derive(Clone, Debug)]
pub struct GridFields {
    /// The fields, widest first is not guaranteed: use [`Self::widest`].
    pub fields: Vec<FieldPlan>,
}

impl GridFields {
    /// Plans every field of a grid.
    ///
    /// `limit` is the largest binding the device allows, already capped by the
    /// caller. A limit of zero means one slab per field.
    pub fn new(nx: u32, ny: u32, nz: u32, limit: u64) -> Self {
        let cells = u64::from(nx) * u64::from(ny) * u64::from(nz);
        let fields = vec![
            FieldPlan::new("velocity", cells, 12, limit),
            FieldPlan::new("density", cells, 4, limit),
            FieldPlan::new("temperature", cells, 4, limit),
            FieldPlan::new("fuel", cells, 4, limit),
            FieldPlan::new("age", cells, 4, limit),
            FieldPlan::new("divergence", cells, 4, limit),
            FieldPlan::new("curl", cells, 12, limit),
            FieldPlan::new("pressure", cells, 4, limit),
        ];
        Self { fields }
    }

    /// The field that needs the most slabs.
    pub fn widest(&self) -> Option<&FieldPlan> {
        self.fields.iter().max_by_key(|field| field.plan.count)
    }

    /// How many slabs the widest field needs. One for an empty or small grid.
    pub fn slab_count(&self) -> u32 {
        self.widest().map(|field| field.plan.count).unwrap_or(1)
    }

    /// The plan for a named field.
    pub fn plan(&self, name: &str) -> Option<&FieldPlan> {
        self.fields.iter().find(|field| field.name == name)
    }

    /// True when every field fits in one slab, so the unsplit path can run.
    pub fn single_slab(&self) -> bool {
        self.slab_count() == 1
    }
}

/// Where a slab starts along z, and how deep it is.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlabSeam {
    /// First z layer of the slab.
    pub start_z: u64,
    /// Depth of the slab in layers.
    pub depth_z: u64,
}

#[allow(dead_code)]
impl SlabSeam {
    /// The z layers of slab `index`, for a grid `nz` layers deep.
    pub fn for_slab(plan: SlabPlan, index: u32, nx: u32, ny: u32, nz: u32) -> Self {
        let layer = u64::from(nx) * u64::from(ny);
        let (start, length) = plan.range(index, u64::from(nx) * u64::from(ny) * u64::from(nz));
        let (start_z, depth_z) = match (start.checked_div(layer), length.checked_div(layer)) {
            (Some(start_z), Some(depth_z)) => (start_z, depth_z),
            _ => (0, 0),
        };
        Self { start_z, depth_z }
    }

    /// The layers the low halo copies: the [`HALO_CELLS`] below the slab.
    ///
    /// A slab at the bottom of the grid has no layer below it, so the halo is
    /// empty and the shader clamps at the wall, exactly as the unsplit path did.
    pub fn halo_low(&self) -> Vec<u64> {
        let depth = self.depth_z.min(HALO_CELLS);
        (0..depth)
            .map(|step| self.start_z.saturating_sub(1 + step))
            .collect()
    }

    /// The layers the high halo copies: the [`HALO_CELLS`] above the slab.
    pub fn halo_high(&self, grid_layers: u64) -> Vec<u64> {
        let above = grid_layers.saturating_sub(self.start_z + self.depth_z);
        let depth = above.min(HALO_CELLS);
        (0..depth)
            .map(|step| self.start_z + self.depth_z + step)
            .collect()
    }

    /// The cell the halo starts at, for a layer `z`.
    pub fn cell_at(z: u64, nx: u32, ny: u32, x: u32, y: u32) -> usize {
        ((z * u64::from(nx) * u64::from(ny)) + u64::from(y) * u64::from(nx) + u64::from(x)) as usize
    }
}

/// Copies the layers either side of a seam into a halo, and reads them back.
///
/// Kept free of the GPU so the arithmetic can be tested: `layers` is the whole
/// field, `nx * ny` cells a layer, and the returned pair is the low and high
/// halo in the order [`SlabSeam::halo_low`] and [`SlabSeam::halo_high`] name.
#[allow(dead_code)]
pub fn copy_halo(
    layers: &[f32],
    nx: u32,
    ny: u32,
    grid_layers: u64,
    seam: SlabSeam,
) -> (Vec<f32>, Vec<f32>) {
    let layer_cells = u64::from(nx) * u64::from(ny);
    let low = seam
        .halo_low()
        .into_iter()
        .flat_map(|z| layers_cell_range(layers, z, layer_cells))
        .collect();
    let high = seam
        .halo_high(grid_layers)
        .into_iter()
        .flat_map(|z| layers_cell_range(layers, z, layer_cells))
        .collect();
    (low, high)
}

/// One layer's cells, or nothing when the layer is outside the field.
#[allow(dead_code)]
fn layers_cell_range(layers: &[f32], z: u64, layer_cells: u64) -> Vec<f32> {
    let start = (z * layer_cells) as usize;
    let end = start + layer_cells as usize;
    layers
        .get(start..end)
        .map(|cells| cells.to_vec())
        .unwrap_or_default()
}

/// The cell a read would find at `z`, using the halo when `z` is outside the
/// slab. This is the rule a pass follows: inside the slab read the slab, at a
/// seam read the halo, past the grid clamp.
///
/// `slab` holds the slab's own layers, `low` and `high` the halos, and `z` is
/// the layer wanted measured from the start of the grid.
#[allow(dead_code)]
pub fn read_layer(
    slab: &[f32],
    low: &[f32],
    high: &[f32],
    nx: u32,
    ny: u32,
    seam: SlabSeam,
    z: i64,
) -> Vec<f32> {
    let layer_cells = (u64::from(nx) * u64::from(ny)) as usize;
    let z = z.max(0) as u64;
    if z < seam.start_z {
        // Below the slab: the low halo is stacked nearest seam first.
        let back = (seam.start_z - z) as usize;
        let depth = seam.halo_low().len();
        if back <= depth {
            let index = back - 1;
            let start = index * layer_cells;
            return low.get(start..start + layer_cells).unwrap_or(&[]).to_vec();
        }
        return Vec::new();
    }
    if z >= seam.start_z + seam.depth_z {
        let forward = (z - (seam.start_z + seam.depth_z)) as usize;
        if forward < seam.halo_high(seam.start_z + seam.depth_z + 1).len() {
            let start = forward * layer_cells;
            return high.get(start..start + layer_cells).unwrap_or(&[]).to_vec();
        }
        return Vec::new();
    }
    let inside = (z - seam.start_z) as usize;
    let start = inside * layer_cells;
    slab.get(start..start + layer_cells).unwrap_or(&[]).to_vec()
}

/// The cap on one slab, for callers that have no device limit to hand.
#[allow(dead_code)]
pub const FALLBACK_LIMIT: u64 = SLAB_LIMIT;

#[cfg(test)]
mod tests {
    use super::*;

    /// A field where every cell holds its cell index, so a copy is checkable.
    fn ramp(cells: usize) -> Vec<f32> {
        (0..cells).map(|cell| cell as f32).collect()
    }

    #[test]
    fn a_fields_slab_count_follows_the_limit() {
        let limit = 128 * 1024 * 1024;
        let fields = GridFields::new(512, 512, 512, limit);
        let widest = fields.widest().expect("a field");
        assert!(
            widest.plan.count >= 4,
            "512³ needs several slabs, got {}",
            widest.plan.count
        );
        for field in &fields.fields {
            for index in 0..field.plan.count {
                let (_, length) = field.plan.range(index, 512 * 512 * 512);
                assert!(
                    length * field.bytes_per_cell <= limit,
                    "{} slab {index} takes {} bytes",
                    field.name,
                    length * field.bytes_per_cell
                );
            }
        }
        let small = GridFields::new(128, 128, 128, limit);
        assert!(small.single_slab(), "128³ fits in one slab");
    }

    #[test]
    fn a_halo_copy_matches_the_neighbours_real_cells() {
        let (nx, ny, nz) = (4u32, 4u32, 16u64);
        let layer = u64::from(nx) * u64::from(ny);
        let cells = (layer * nz) as usize;
        let field = ramp(cells);
        let plan = SlabPlan::new(layer * nz, 4, layer * 4 * 4);
        let seam = SlabSeam::for_slab(plan, 1, nx, ny, nz as u32);
        assert_eq!(seam.start_z, 4, "the first slab covers four layers");
        let (low, high) = copy_halo(&field, nx, ny, nz, seam);
        // The low halo starts with the layer just under the seam.
        let first_low = layers_cell_range(&field, seam.start_z - 1, layer);
        assert_eq!(&low[..layer as usize], &first_low[..]);
        // The high halo starts with the layer just over the seam.
        let first_high = layers_cell_range(&field, seam.start_z + seam.depth_z, layer);
        assert_eq!(&high[..layer as usize], &first_high[..]);
    }

    #[test]
    fn a_read_across_a_boundary_matches_the_unsplit_field() {
        let (nx, ny, nz) = (4u32, 4u32, 16u64);
        let layer = u64::from(nx) * u64::from(ny);
        let cells = (layer * nz) as usize;
        let field = ramp(cells);
        let plan = SlabPlan::new(layer * nz, 4, layer * 4 * 4);
        let seam = SlabSeam::for_slab(plan, 1, nx, ny, nz as u32);
        let slab: Vec<f32> = field
            [(seam.start_z * layer) as usize..((seam.start_z + seam.depth_z) * layer) as usize]
            .to_vec();
        let (low, high) = copy_halo(&field, nx, ny, nz, seam);
        // A read one layer under the seam and one over it, through the halo,
        // gives the same cells the whole field holds there.
        let below = read_layer(&slab, &low, &high, nx, ny, seam, seam.start_z as i64 - 1);
        let expected_below = layers_cell_range(&field, seam.start_z - 1, layer);
        assert_eq!(below, expected_below, "one cell under the seam");
        let above = read_layer(
            &slab,
            &low,
            &high,
            nx,
            ny,
            seam,
            (seam.start_z + seam.depth_z) as i64,
        );
        let expected_above = layers_cell_range(&field, seam.start_z + seam.depth_z, layer);
        assert_eq!(above, expected_above, "one cell over the seam");
        // A read inside the slab is the slab's own cells.
        let inside = read_layer(&slab, &low, &high, nx, ny, seam, seam.start_z as i64);
        assert_eq!(inside, layers_cell_range(&field, seam.start_z, layer));
    }
}
