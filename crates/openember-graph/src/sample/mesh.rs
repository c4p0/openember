//! Turns mesh sample points into the cell indices the field code reads.

use openember_core::Grid;

/// Grid cell index for each surface point, sorted and deduplicated.
///
/// The solver's field uses cell corners, not centres: a point at `p` metres
/// belongs to the cell whose corner `(x - size/2) * cell` is just below it.
pub fn sample_cells(grid: Grid, points: &[[f32; 3]]) -> Vec<u32> {
    let size = grid.size;
    if size.contains(&0) || points.is_empty() {
        return Vec::new();
    }
    let cell = grid.cell_size;
    if !(cell.is_finite() && cell > 0.0) {
        return Vec::new();
    }
    let half = [
        size[0] as f32 * 0.5,
        size[1] as f32 * 0.5,
        size[2] as f32 * 0.5,
    ];
    let mut out = Vec::with_capacity(points.len());
    for point in points {
        let mut cell_index = [0u32; 3];
        let mut inside = true;
        for axis in 0..3 {
            let value = (point[axis] / cell + half[axis]).floor();
            if !value.is_finite() {
                inside = false;
                break;
            }
            let last = size[axis].saturating_sub(1) as f32;
            cell_index[axis] = value.clamp(0.0, last) as u32;
        }
        if inside {
            out.push(cell_index[0] + size[0] * (cell_index[1] + size[1] * cell_index[2]));
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Lowest and highest corner of the point set, in metres.
pub fn bounds(points: &[[f32; 3]]) -> ([f32; 3], [f32; 3]) {
    let mut low = [f32::MAX; 3];
    let mut high = [f32::MIN; 3];
    for point in points {
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    (low, high)
}
