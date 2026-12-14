//! Splitting one simulation over several grids.
//!
//! The main grid carries every field at the resolution the Simulation node
//! asks for. An extra grid is a second solver at a coarser resolution, so a
//! field that needs less detail costs less: its cells are `divisor` times
//! bigger and its step is `divisor` times longer, which keeps the CFL number,
//! and with it the stability, the same as the main grid.
//!
//! The order of a step is fixed: the main grid first, then the extras from the
//! finest to the coarsest, so a coarse grid reads a scene the fine grid has
//! already advanced.

use crate::Grid;

/// The field an extra grid carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridRole {
    /// Smoke density.
    Density,
    /// Flow velocity.
    Velocity,
    /// Heat.
    Temperature,
    /// Unburnt fuel.
    Fuel,
    /// The first custom grid.
    CustomA,
    /// The second custom grid.
    CustomB,
}

impl GridRole {
    /// Every role, in list order.
    pub const ALL: [GridRole; 6] = [
        Self::Density,
        Self::Velocity,
        Self::Temperature,
        Self::Fuel,
        Self::CustomA,
        Self::CustomB,
    ];

    /// The name a file takes and the export view lists: `density`, `custom_a`.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Density => "density",
            Self::Velocity => "velocity",
            Self::Temperature => "temperature",
            Self::Fuel => "fuel",
            Self::CustomA => "custom_a",
            Self::CustomB => "custom_b",
        }
    }

    /// The word the node details list shows.
    pub fn label(self) -> &'static str {
        match self {
            Self::Density => "Density",
            Self::Velocity => "Velocity",
            Self::Temperature => "Temperature",
            Self::Fuel => "Fuel",
            Self::CustomA => "Custom A",
            Self::CustomB => "Custom B",
        }
    }
}

/// One extra grid: its role and how much coarser it is than the main grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridSpec {
    /// The field the grid carries.
    pub role: GridRole,
    /// Cells per main cell: 1 is the main grid, 2 puts half the cells on an
    /// axis, 4 a quarter.
    pub divisor: u32,
}

/// The largest divisor a grid may have.
pub const MAX_DIVISOR: u32 = 4;
/// The smallest grid axis, so a coarse grid stays usable.
pub const MIN_AXIS: u32 = 4;

impl GridSpec {
    /// A spec with the divisor held to 1 through 4.
    pub fn new(role: GridRole, divisor: u32) -> Self {
        Self {
            role,
            divisor: divisor.clamp(1, MAX_DIVISOR),
        }
    }

    /// Cells on one axis of this grid, when the main grid has `main` of them.
    pub fn axis(&self, main: u32) -> u32 {
        (main.div_ceil(self.divisor)).max(MIN_AXIS)
    }

    /// The edge of one cell of this grid, in metres.
    pub fn cell_size(&self, main_cell: f32) -> f32 {
        main_cell * self.divisor as f32
    }

    /// The longest stable step for this grid, from the main grid's step.
    pub fn dt(&self, main_dt: f32) -> f32 {
        main_dt * self.divisor as f32
    }

    /// The grid itself, as the solver takes it.
    pub fn grid(&self, main: Grid) -> Grid {
        let axis = self.axis(main.size[0]);
        Grid {
            size: [axis, axis, axis],
            cell_size: self.cell_size(main.cell_size),
        }
    }
}

/// The grids one step runs: the main grid and every extra grid, in order.
#[derive(Clone, Debug, PartialEq)]
pub struct GridPlan {
    /// The main grid, which carries every field.
    pub main: Grid,
    /// The extra grids, finest first, each with the spec that made it.
    pub extra: Vec<(GridSpec, Grid)>,
}

impl GridPlan {
    /// Builds the plan. A spec with divisor 1 is the main grid itself, so it
    /// adds nothing; the extras come out finest first.
    pub fn build(main: Grid, specs: &[GridSpec]) -> Self {
        let mut extra: Vec<(GridSpec, Grid)> = specs
            .iter()
            .copied()
            .filter(|spec| spec.divisor > 1)
            .map(|spec| (spec, spec.grid(main)))
            .collect();
        extra.sort_by_key(|(spec, _)| spec.divisor);
        Self { main, extra }
    }

    /// Every grid of the step, the main one first.
    pub fn all(&self) -> Vec<Grid> {
        let mut out = Vec::with_capacity(self.extra.len() + 1);
        out.push(self.main);
        out.extend(self.extra.iter().map(|(_, grid)| *grid));
        out
    }

    /// Cells in the main grid and every extra grid.
    pub fn cells(&self) -> u64 {
        self.all().iter().map(|grid| grid.cell_count() as u64).sum()
    }

    /// Bytes the step holds: six `f32` per cell (density, temperature, fuel and
    /// the three velocity components), for every grid.
    pub fn memory_bytes(&self) -> u64 {
        self.cells() * 6 * 4
    }

    /// The extra cell count as a fraction of the main grid's, which is what the
    /// extra grids add to the cost of a step.
    pub fn extra_ratio(&self) -> f32 {
        let main = self.main.cell_count().max(1) as f32;
        let extra: u64 = self
            .extra
            .iter()
            .map(|(_, grid)| grid.cell_count() as u64)
            .sum();
        extra as f32 / main
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn main_grid() -> Grid {
        Grid {
            size: [64, 64, 64],
            cell_size: 0.02,
        }
    }

    #[test]
    fn a_half_grid_gets_its_own_cell_size_and_step() {
        let spec = GridSpec::new(GridRole::Density, 2);
        let grid = spec.grid(main_grid());
        assert_eq!(grid.size, [32, 32, 32], "half the cells on an axis");
        assert!(
            (grid.cell_size - 0.04).abs() < 1.0e-6,
            "the cell is twice as wide"
        );
        assert!(
            (spec.dt(1.0 / 60.0) - 2.0 / 60.0).abs() < 1.0e-6,
            "a bigger cell takes a longer step"
        );
    }

    #[test]
    fn a_quarter_grid_keeps_its_own_scale() {
        let spec = GridSpec::new(GridRole::Velocity, 4);
        let grid = spec.grid(main_grid());
        assert_eq!(grid.size, [16, 16, 16]);
        assert!((grid.cell_size - 0.08).abs() < 1.0e-6);
        assert!((spec.dt(0.01) - 0.04).abs() < 1.0e-6);
    }

    #[test]
    fn the_plan_runs_the_main_grid_first_then_finest_to_coarsest() {
        let specs = [
            GridSpec::new(GridRole::Fuel, 4),
            GridSpec::new(GridRole::Density, 2),
            GridSpec::new(GridRole::Temperature, 1),
        ];
        let plan = GridPlan::build(main_grid(), &specs);
        assert_eq!(plan.extra.len(), 2, "divisor 1 is the main grid");
        let order: Vec<u32> = plan.extra.iter().map(|(spec, _)| spec.divisor).collect();
        assert_eq!(order, vec![2, 4], "the finest extra grid steps first");
        let all = plan.all();
        assert_eq!(all[0], main_grid(), "the main grid is always first");
        assert_eq!(all[2].size, [16, 16, 16]);
    }

    #[test]
    fn the_memory_of_every_grid_is_counted() {
        let specs = [
            GridSpec::new(GridRole::Density, 2),
            GridSpec::new(GridRole::Velocity, 2),
        ];
        let plan = GridPlan::build(main_grid(), &specs);
        // 64³ cells plus two 32³ grids, six f32 per cell.
        let cells = 64u64.pow(3) + 2 * 32u64.pow(3);
        assert_eq!(plan.cells(), cells);
        assert_eq!(plan.memory_bytes(), cells * 24);
        assert!((plan.extra_ratio() - 0.25).abs() < 1.0e-6);
    }

    #[test]
    fn a_grid_never_gets_smaller_than_the_minimum_axis() {
        let main = Grid {
            size: [8, 8, 8],
            cell_size: 0.1,
        };
        let spec = GridSpec::new(GridRole::CustomA, 4);
        assert_eq!(spec.grid(main).size, [MIN_AXIS; 3]);
        // A divisor outside the range is held to the range.
        assert_eq!(GridSpec::new(GridRole::Fuel, 9).divisor, MAX_DIVISOR);
        assert_eq!(GridSpec::new(GridRole::Fuel, 0).divisor, 1);
    }

    #[test]
    fn a_lone_main_grid_costs_its_own_memory_nothing_more() {
        let plan = GridPlan::build(main_grid(), &[]);
        assert!(plan.extra.is_empty());
        assert_eq!(plan.memory_bytes(), 64u64.pow(3) * 24);
        assert!(plan.extra_ratio() < 1.0e-6);
    }
}
