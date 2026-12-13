//! Running a pass once per slab.
//!
//! A field is held as a [`FieldList`](super::field_list::FieldList): one buffer
//! per z slab. A pass that reads such a field has to run once per slab, with the
//! slab's first plane and its depth in the pass uniform, and with the two-plane
//! halo from its neighbours copied in before the dispatch.
//!
//! [`plane_runs`] turns a plan into the runs for the grid, [`write_bounds`]
//! puts a run's bounds into a uniform, and [`for_each_slab`] drives the loop:
//! bounds, then halo, then bind and dispatch, then submit.
//!
//! A grid that fits one slab gives one run that covers all the planes, so a
//! caller that binds a whole field keeps working.

// The advection dispatch is the first caller; it lands in the next commit, so
// the pieces here are unused until then.
#![allow(dead_code)]

use super::slabs::SlabPlan;

/// One slab's place along z.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlabRun {
    /// The slab's place in the plan.
    pub index: u32,
    /// The first plane the slab covers.
    pub z_start: u32,
    /// How many planes the slab covers. The last slab may be short.
    pub depth: u32,
}

/// The runs a plan makes for a grid of `[nx, ny, nz]` cells.
///
/// A plan counts cells; a pass counts planes, so the first cell of a slab is
/// turned into its plane. An empty grid gives no runs.
pub fn plane_runs(plan: &SlabPlan, cells: [u32; 3], total_cells: u64) -> Vec<SlabRun> {
    let plane = u64::from(cells[0].max(1)) * u64::from(cells[1].max(1));
    let mut runs = Vec::with_capacity(plan.count as usize);
    for index in 0..plan.count {
        let (start, length) = plan.range(index, total_cells);
        if length == 0 {
            continue;
        }
        let z_start = (start / plane) as u32;
        let depth = length.div_ceil(plane) as u32;
        runs.push(SlabRun {
            index,
            z_start,
            depth,
        });
    }
    runs
}

/// Writes a run's bounds into a uniform's bytes.
///
/// `start_offset` and `depth_offset` are the byte offsets of the two `u32`
/// slots. A short buffer is left alone rather than panicking.
pub fn write_bounds(bytes: &mut [u8], start_offset: usize, depth_offset: usize, run: &SlabRun) {
    if start_offset + 4 <= bytes.len() {
        bytes[start_offset..start_offset + 4].copy_from_slice(&run.z_start.to_le_bytes());
    }
    if depth_offset + 4 <= bytes.len() {
        bytes[depth_offset..depth_offset + 4].copy_from_slice(&run.depth.to_le_bytes());
    }
}

/// Runs a pass once for each slab of a field.
///
/// For each run it calls `bounds` (write the uniform), then `halo` (copy the
/// planes this slab needs from its neighbours), then `dispatch` (make the bind
/// groups for this slab, record the dispatch and submit). The closures keep the
/// loop the same for every pass, so a converted pass is a loop and not a copy.
pub fn for_each_slab<B, H, D>(runs: &[SlabRun], mut bounds: B, mut halo: H, mut dispatch: D)
where
    B: FnMut(&SlabRun),
    H: FnMut(&SlabRun),
    D: FnMut(&SlabRun),
{
    for run in runs {
        bounds(run);
        halo(run);
        dispatch(run);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::slabs::SLAB_LIMIT;

    fn cells(n: u32) -> u64 {
        u64::from(n) * u64::from(n) * u64::from(n)
    }

    #[test]
    fn a_whole_field_gives_one_run_covering_every_plane() {
        let plan = SlabPlan::new(cells(32), 4, SLAB_LIMIT);
        let runs = plane_runs(&plan, [32, 32, 32], cells(32));
        assert_eq!(runs.len(), 1);
        assert_eq!(
            runs[0],
            SlabRun {
                index: 0,
                z_start: 0,
                depth: 32
            }
        );
    }

    #[test]
    fn a_forced_limit_splits_the_planes_without_a_gap() {
        // Two planes a slab: one plane is 16 cells, so 32 bytes a slab.
        let plan = SlabPlan::new(cells(4), 4, 4 * 4 * 4);
        let runs = plane_runs(&plan, [4, 4, 4], cells(4));
        assert!(runs.len() > 1, "a small limit splits the field");
        let mut next = 0;
        for run in &runs {
            assert_eq!(run.z_start, next, "the runs follow on without a gap");
            next += run.depth;
        }
        assert_eq!(next, 4, "every plane is covered once");
    }

    #[test]
    fn the_bounds_land_in_the_uniform() {
        let run = SlabRun {
            index: 2,
            z_start: 8,
            depth: 4,
        };
        let mut bytes = [0u8; 16];
        write_bounds(&mut bytes, 4, 8, &run);
        assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap()), 8);
        assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 4);
    }

    #[test]
    fn every_slab_gets_bounds_halo_and_dispatch_in_that_order() {
        let plan = SlabPlan::new(cells(4), 4, 4 * 4 * 4);
        let runs = plane_runs(&plan, [4, 4, 4], cells(4));
        let seen = std::cell::RefCell::new(Vec::new());
        for_each_slab(
            &runs,
            |run| seen.borrow_mut().push(("bounds", run.index)),
            |run| seen.borrow_mut().push(("halo", run.index)),
            |run| seen.borrow_mut().push(("dispatch", run.index)),
        );
        let order = seen.into_inner();
        assert_eq!(order.len(), runs.len() * 3);
        for (step, chunk) in order.chunks(3).enumerate() {
            assert_eq!(chunk[0], ("bounds", step as u32));
            assert_eq!(chunk[1], ("halo", step as u32));
            assert_eq!(chunk[2], ("dispatch", step as u32));
        }
    }
}
