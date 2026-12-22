//! The grids of the multigrid pressure solve, shared by the CPU and the GPU.
//!
//! Every level doubles the cell width. The open top holds zero pressure one
//! cell above the last fine row, and that plane stays where it is on every
//! level: a coarse row whose centre would be on or over it is left out, and
//! the rows below keep their own distance to it. Without that, each coarse
//! level solves a taller box than the one below it and the correction
//! overshoots until the pressure grows without limit.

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
}

/// The levels for a grid, the fine one first.
pub fn pressure_grids(size: [u32; 3]) -> Vec<PressureGrid> {
    let mut grids = vec![PressureGrid {
        size,
        top_diagonal: 6.0,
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
