//! The grids of the multigrid pressure solve, shared by the CPU and the GPU.
//!
//! Every level doubles the cell width. The open top holds zero pressure one
//! cell above the last fine row, and that plane stays where it is on every
//! level: a coarse row whose centre would be on or over it is left out, and
//! the rows below keep their own distance to it. Without that, each coarse
//! level solves a taller box than the one below it and the correction
//! overshoots until the pressure grows without limit.
//!
//! Side walls are closed or open, and a scene can switch, so the level sizes do
//! not depend on it. With open sides a coarse cell on or over the zero pressure
//! plane stays in the grid and holds zero.

/// Coarsest grid size; the levels stop at or below this on every axis.
const COARSEST: u32 = 4;

/// One level of the pressure solve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PressureGrid {
    /// Cells along x, y and z.
    pub size: [u32; 3],
    /// Stencil diagonal of the top row: five neighbours, and one over the
    /// distance to the open top in cells of this level. Six on the fine grid,
    /// the same as every other row.
    pub top_diagonal: f32,
    /// The x and z axes when the side walls are open.
    pub open_x: OpenAxis,
    /// See [`Self::open_x`].
    pub open_z: OpenAxis,
}

/// One horizontal axis of a level between two open walls. The zero pressure
/// planes are one fine cell outside the grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpenAxis {
    /// The last cell with a pressure of its own; one over the plane holds zero.
    pub last: u32,
    /// What the first cell adds to its stencil diagonal: one over its distance
    /// to the plane, less the one that is there already.
    pub low: f32,
    /// The same for cell `last`.
    pub high: f32,
}

impl OpenAxis {
    fn new(fine: u32, cells: u32, width: f64) -> Self {
        let distance = |cell: u32| {
            let centre = width * f64::from(cell) + (width - 1.0) * 0.5;
            (f64::from(fine) - centre) / width
        };
        let mut last = cells - 1;
        if last > 0 && distance(last) <= 0.0 {
            last -= 1;
        }
        // The low side mirrors a last cell that ends where the grid does.
        let low = ((width - 1.0) * 0.5 + 1.0) / width;
        Self {
            last,
            low: (1.0 / low - 1.0) as f32,
            high: (1.0 / distance(last) - 1.0) as f32,
        }
    }
}

/// The levels for a grid, the fine one first.
pub fn pressure_grids(size: [u32; 3]) -> Vec<PressureGrid> {
    let mut grids = vec![PressureGrid {
        size,
        top_diagonal: 6.0,
        open_x: OpenAxis::new(size[0], size[0], 1.0),
        open_z: OpenAxis::new(size[2], size[2], 1.0),
    }];
    let mut current = size;
    let mut width = 1.0f64;
    while current.iter().any(|&axis| axis > COARSEST) {
        current = current.map(|axis| axis.div_ceil(2).max(1));
        width *= 2.0;
        // Distance in cells from the centre of the last row to the open top.
        let distance = |rows: u32| {
            let centre = width * f64::from(rows - 1) + (width - 1.0) * 0.5;
            (f64::from(size[1]) - centre) / width
        };
        if current[1] > 1 && distance(current[1]) <= 0.0 {
            current[1] -= 1;
        }
        grids.push(PressureGrid {
            size: current,
            top_diagonal: (5.0 + 1.0 / distance(current[1])) as f32,
            open_x: OpenAxis::new(size[0], current[0], width),
            open_z: OpenAxis::new(size[2], current[2], width),
        });
    }
    grids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_open_top_is_within_one_cell_of_the_last_row() {
        for side in 1..=1024 {
            for grid in pressure_grids([side; 3]) {
                let top = 1.0 / (grid.top_diagonal - 5.0);
                assert!(top > 0.0 && top <= 1.0, "{side}: {grid:?}");
                for axis in [grid.open_x, grid.open_z] {
                    assert!(axis.low >= 0.0 && axis.high >= 0.0, "{side}: {grid:?}");
                    assert!(axis.high.is_finite(), "{side}: {grid:?}");
                }
            }
        }
    }

    #[test]
    fn sides_that_are_powers_of_two_halve_down_to_four() {
        let sides: Vec<u32> = pressure_grids([64; 3]).iter().map(|g| g.size[1]).collect();
        assert_eq!(sides, [64, 32, 16, 8, 4]);
        assert_eq!(pressure_grids([1, 1, 1]).len(), 1);
    }

    #[test]
    fn a_row_over_the_open_top_is_left_out() {
        // Rows of four fine cells: the ninth would sit at 33.5, over the top.
        let sizes: Vec<[u32; 3]> = pressure_grids([33; 3]).iter().map(|g| g.size).collect();
        assert_eq!(sizes[1], [17, 17, 17]);
        assert_eq!(sizes[2], [9, 8, 9]);
    }
}
