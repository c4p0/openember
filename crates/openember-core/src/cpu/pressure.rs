//! Recursive multigrid pressure projection.
//!
//! Each level smooths with red-black Jacobi before and after the coarse
//! correction, as often as [`level_sweeps`] says, restricts the residual, solves
//! the next level recursively and prolongs the error back.
//! Red-black passes touch one colour at a time, so a slab split is safe and
//! deterministic: every cell writes only its own output.

use std::sync::OnceLock;

use super::Dims;
use crate::pressure_grid::{OpenAxis, PressureGrid, pressure_grids};
use crate::projection::level_sweeps;

/// Largest divergence, in grid units, that the solver accepts.
const MAX_DIVERGENCE: f32 = 1.0e4;
/// Largest pressure, in grid units, that one iteration may produce.
const MAX_PRESSURE: f32 = 1.0e6;
/// Weight of one fine residual in its coarse cell. A coarse cell holds eight
/// fine ones, and the stencil has no cell size in it, so the mean is times four
/// for a cell twice as wide. A coarse cell that hangs over a wall holds fewer
/// and gets less.
const RESTRICT_WEIGHT: f32 = 0.5;

/// One preallocated multigrid level.
pub(crate) struct PressureLevel {
    /// Grid dimensions of this level.
    pub(crate) dims: Dims,
    /// Current pressure guess.
    pub(crate) pressure: Vec<f32>,
    /// Second pressure buffer.
    pub(crate) next: Vec<f32>,
    /// Restricted right-hand side (unused at level 0).
    pub(crate) rhs: Vec<f32>,
    /// Where the walls of this level are.
    walls: Walls,
}

/// The walls of one level: closed or open sides, and the open top.
#[derive(Clone, Copy)]
struct Walls {
    grid: PressureGrid,
    open: bool,
}

impl Walls {
    /// False for a cell on or over an open side, which holds zero pressure.
    #[inline(always)]
    fn live(&self, x: usize, z: usize) -> bool {
        !self.open || (x as u32 <= self.grid.open_x.last && z as u32 <= self.grid.open_z.last)
    }

    /// The stencil diagonal of a cell.
    #[inline(always)]
    fn diagonal(&self, x: usize, y: usize, z: usize, d: &Dims) -> f32 {
        let base = if y + 1 < d.ny {
            6.0
        } else {
            self.grid.top_diagonal
        };
        if !self.open {
            return base;
        }
        let side = |axis: OpenAxis, at: usize| {
            let low = if at == 0 { axis.low } else { 0.0 };
            let high = if at as u32 == axis.last {
                axis.high
            } else {
                0.0
            };
            low + high
        };
        base + side(self.grid.open_x, x) + side(self.grid.open_z, z)
    }

    /// The sum of the six neighbours. A closed wall repeats the cell, and an
    /// open one holds zero.
    #[inline(always)]
    fn neighbours(&self, pressure: &[f32], x: usize, y: usize, z: usize, d: &Dims) -> f32 {
        let i = d.index(x, y, z);
        let wall = if self.open { 0.0 } else { pressure[i] };
        let xm = if x > 0 { pressure[i - 1] } else { wall };
        let xp = if x + 1 < d.nx { pressure[i + 1] } else { wall };
        let ym = if y > 0 {
            pressure[i - d.sy]
        } else {
            pressure[i]
        };
        let yp = if y + 1 < d.ny {
            pressure[i + d.sy]
        } else {
            0.0
        };
        let zm = if z > 0 { pressure[i - d.sz] } else { wall };
        let zp = if z + 1 < d.nz {
            pressure[i + d.sz]
        } else {
            wall
        };
        xm + xp + ym + yp + zm + zp
    }

    /// The two coarse cells a fine position lies between, and their weights.
    /// Past an open side the pressure runs through zero at the plane.
    #[inline(always)]
    fn weights(&self, position: usize, count: usize, axis: OpenAxis) -> (usize, usize, f32, f32) {
        let g = position as f32 * 0.5 - 0.25;
        let low = g.floor();
        let t = g - low;
        let last = if self.open {
            axis.last as usize
        } else {
            count - 1
        };
        let high = ((low + 1.0) as usize).min(last);
        let (mut near, mut far) = (1.0 - t, t);
        if self.open && low < 0.0 {
            near *= -axis.low;
        }
        if self.open && low as usize == last && low >= 0.0 {
            far *= -axis.high;
        }
        ((low.max(0.0) as usize).min(last), high, near, far)
    }
}

impl PressureLevel {
    /// Builds the levels of [`pressure_grids`].
    pub(crate) fn build(dims: Dims) -> Vec<Self> {
        let size = [dims.nx as u32, dims.ny as u32, dims.nz as u32];
        pressure_grids(size)
            .iter()
            .map(|grid| {
                let dims = Dims::from_size(grid.size);
                let cells = dims.cells();
                Self {
                    dims,
                    pressure: vec![0.0; cells],
                    next: vec![0.0; cells],
                    rhs: vec![0.0; cells],
                    walls: Walls {
                        grid: *grid,
                        open: false,
                    },
                }
            })
            .collect()
    }
}

/// Makes `velocity` divergence free with a recursive V-cycle.
///
/// Grid units are used inside the solve: `k` is `dt / cell_size`, so the
/// velocity becomes a displacement of cells per substep. Solid walls use a
/// zero normal velocity and a zero normal pressure gradient. The top, and the
/// sides when they are open, use a zero pressure.
#[allow(clippy::too_many_arguments)]
pub(crate) fn project_with_relax(
    velocity: &mut [[f32; 3]],
    grid_velocity: &mut [[f32; 3]],
    divergence: &mut [f32],
    levels: &mut [PressureLevel],
    d: &Dims,
    iterations: u32,
    relax: f32,
    open_sides: bool,
    k: f32,
) {
    for level in levels.iter_mut() {
        level.walls.open = open_sides;
    }
    let walls = levels[0].walls;
    let sweeps = level_sweeps(iterations, relax);
    compute_divergence(velocity, grid_velocity, divergence, d, k);
    levels[0].pressure.fill(0.0);
    vcycle(levels, 0, divergence, sweeps, relax);
    subtract_gradient(
        velocity,
        grid_velocity,
        &levels[0].pressure,
        d,
        walls,
        1.0 / k,
    );
}

fn vcycle(levels: &mut [PressureLevel], level: usize, divergence: &[f32], sweeps: u32, relax: f32) {
    let last = levels.len() - 1;
    if level == 0 {
        let PressureLevel {
            dims,
            pressure,
            next,
            walls,
            ..
        } = &mut levels[0];
        smooth(pressure, next, divergence, *dims, *walls, sweeps, relax);
    } else {
        let PressureLevel {
            dims,
            pressure,
            next,
            rhs,
            walls,
        } = &mut levels[level];
        smooth(pressure, next, rhs, *dims, *walls, sweeps, relax);
    }

    if level < last {
        {
            let (current, rest) = levels.split_at_mut(level + 1);
            let fine = &current[level];
            let rhs = if level == 0 { divergence } else { &fine.rhs };
            restrict_residual(
                &fine.pressure,
                rhs,
                &mut rest[0].rhs,
                &fine.dims,
                &rest[0].dims,
                fine.walls,
            );
        }
        levels[level + 1].pressure.fill(0.0);
        vcycle(levels, level + 1, divergence, sweeps, relax);
        {
            let (current, rest) = levels.split_at_mut(level + 1);
            let fine = &mut current[level];
            let coarse = &rest[0];
            prolong_add(
                &mut fine.pressure,
                &coarse.pressure,
                &fine.dims,
                &coarse.dims,
                fine.walls,
                coarse.walls,
            );
        }
    }

    if level == 0 {
        let PressureLevel {
            dims,
            pressure,
            next,
            walls,
            ..
        } = &mut levels[0];
        smooth(pressure, next, divergence, *dims, *walls, sweeps, relax);
    } else {
        let PressureLevel {
            dims,
            pressure,
            next,
            rhs,
            walls,
        } = &mut levels[level];
        smooth(pressure, next, rhs, *dims, *walls, sweeps, relax);
    }
}

#[allow(clippy::too_many_arguments)]
fn smooth(
    pressure: &mut [f32],
    next: &mut [f32],
    rhs: &[f32],
    d: Dims,
    walls: Walls,
    sweeps: u32,
    relax: f32,
) {
    for sweep in 0..sweeps {
        if sweep.is_multiple_of(2) {
            jacobi(pressure, next, rhs, &d, walls, relax);
        } else {
            jacobi(next, pressure, rhs, &d, walls, relax);
        }
    }
    if !sweeps.is_multiple_of(2) {
        // The last sweep wrote the other buffer, and the caller reads this one.
        pressure.copy_from_slice(next);
    }
}

fn compute_divergence(
    velocity: &[[f32; 3]],
    w: &mut [[f32; 3]],
    divergence: &mut [f32],
    d: &Dims,
    k: f32,
) {
    parallel_rows2(d, w, divergence, |z_start, w, divergence| {
        let rows = w.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    let scaled = [velocity[i][0] * k, velocity[i][1] * k, velocity[i][2] * k];
                    w[(z - z_start) * d.sz + y * d.sy + x] = if scaled[0].is_finite()
                        && scaled[1].is_finite()
                        && scaled[2].is_finite()
                    {
                        scaled
                    } else {
                        [0.0; 3]
                    };

                    let xm = if x > 0 { i - 1 } else { i };
                    let xp = if x + 1 < d.nx { i + 1 } else { i };
                    let xd = if x > 0 && x + 1 < d.nx { 0.5 } else { 1.0 };
                    let ym = if y > 0 { i - d.sy } else { i };
                    let yp = if y + 1 < d.ny { i + d.sy } else { i };
                    let yd = if y > 0 && y + 1 < d.ny { 0.5 } else { 1.0 };
                    let zm = if z > 0 { i - d.sz } else { i };
                    let zp = if z + 1 < d.nz { i + d.sz } else { i };
                    let zd = if z > 0 && z + 1 < d.nz { 0.5 } else { 1.0 };

                    let value = ((velocity[xp][0] - velocity[xm][0]) * xd
                        + (velocity[yp][1] - velocity[ym][1]) * yd
                        + (velocity[zp][2] - velocity[zm][2]) * zd)
                        * k;
                    divergence[(z - z_start) * d.sz + y * d.sy + x] = if value.is_finite() {
                        value.clamp(-MAX_DIVERGENCE, MAX_DIVERGENCE)
                    } else {
                        0.0
                    };
                }
            }
        }
    });
}

/// Red-black Jacobi: each colour writes only its own cells and reads the old
/// pressure, so two colours fill the next buffer without a race.
fn jacobi(pressure: &[f32], next: &mut [f32], rhs: &[f32], d: &Dims, walls: Walls, relax: f32) {
    for color in 0..2u32 {
        parallel_rows(d, next, |z_start, out| {
            let rows = out.len() / d.sz;
            for local in 0..rows {
                let z = z_start + local;
                for y in 0..d.ny {
                    let start = ((color as usize) ^ ((y + z) & 1)) & 1;
                    for x in (start..d.nx).step_by(2) {
                        let i = d.index(x, y, z);
                        let sum = walls.neighbours(pressure, x, y, z, d);
                        // A relaxation below one keeps the sweep from
                        // overshooting; one is the plain sweep, and the
                        // expression is unchanged then.
                        let diagonal = walls.diagonal(x, y, z, d);
                        let mut value = (sum - rhs[i]) / diagonal;
                        if relax < 1.0 {
                            let old = pressure[i];
                            value = old + relax * (value - old);
                        }
                        out[(z - z_start) * d.sz + y * d.sy + x] =
                            if value.is_finite() && walls.live(x, z) {
                                value.clamp(-MAX_PRESSURE, MAX_PRESSURE)
                            } else {
                                0.0
                            };
                    }
                }
            }
        });
    }
}

fn restrict_residual(
    pressure: &[f32],
    rhs: &[f32],
    coarse: &mut [f32],
    d: &Dims,
    c: &Dims,
    walls: Walls,
) {
    parallel_rows(c, coarse, |z_start, out| {
        let rows = out.len() / c.sz;
        for local in 0..rows {
            let cz = z_start + local;
            for cy in 0..c.ny {
                for cx in 0..c.nx {
                    let mut sum = 0.0;
                    for dz in 0..2 {
                        let z = cz * 2 + dz;
                        if z >= d.nz {
                            continue;
                        }
                        for dy in 0..2 {
                            let y = cy * 2 + dy;
                            if y >= d.ny {
                                continue;
                            }
                            for dx in 0..2 {
                                let x = cx * 2 + dx;
                                if x >= d.nx || !walls.live(x, z) {
                                    continue;
                                }
                                let i = d.index(x, y, z);
                                let applied = walls.diagonal(x, y, z, d) * pressure[i]
                                    - walls.neighbours(pressure, x, y, z, d);
                                // Jacobi solves `neighbours - 6 p = rhs`, and
                                // `applied` is that left side negated.
                                sum += rhs[i] + applied;
                            }
                        }
                    }
                    out[(cz - z_start) * c.sz + cy * c.sy + cx] = RESTRICT_WEIGHT * sum;
                }
            }
        }
    });
}

/// Adds the coarse pressure, interpolated. Past the last coarse row it runs
/// through zero at the open top, as the stencil there does.
fn prolong_add(
    pressure: &mut [f32],
    coarse: &[f32],
    d: &Dims,
    c: &Dims,
    fine: Walls,
    walls: Walls,
) {
    let PressureGrid {
        top_diagonal,
        open_x,
        open_z,
        ..
    } = walls.grid;
    parallel_rows(d, pressure, |z_start, out| {
        let rows = out.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            let (z0, z1, z_near, z_far) = walls.weights(z, c.nz, open_z);
            for y in 0..d.ny {
                let g = y as f32 * 0.5 - 0.25;
                let ty = g - g.floor();
                let y0 = (g.max(0.0) as usize).min(c.ny - 1);
                let y1 = ((g.floor() + 1.0) as usize).min(c.ny - 1);
                let ty_high = if y0 == y1 && y > 0 {
                    ty * (6.0 - top_diagonal)
                } else {
                    ty
                };
                for x in 0..d.nx {
                    if !fine.live(x, z) {
                        continue;
                    }
                    let sample = |x: usize, y: usize, z: usize| coarse[c.index(x, y, z)];
                    let (x0, x1, x_near, x_far) = walls.weights(x, c.nx, open_x);
                    let c00 = sample(x0, y0, z0) * x_near + sample(x1, y0, z0) * x_far;
                    let c10 = sample(x0, y1, z0) * x_near + sample(x1, y1, z0) * x_far;
                    let c01 = sample(x0, y0, z1) * x_near + sample(x1, y0, z1) * x_far;
                    let c11 = sample(x0, y1, z1) * x_near + sample(x1, y1, z1) * x_far;
                    let c0 = c00 * (1.0 - ty) + c10 * ty_high;
                    let c1 = c01 * (1.0 - ty) + c11 * ty_high;
                    out[(z - z_start) * d.sz + y * d.sy + x] += c0 * z_near + c1 * z_far;
                }
            }
        }
    });
}

fn subtract_gradient(
    velocity: &mut [[f32; 3]],
    w: &[[f32; 3]],
    pressure: &[f32],
    d: &Dims,
    walls: Walls,
    inverse: f32,
) {
    parallel_rows(d, velocity, |z_start, out| {
        let rows = out.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    // A closed wall takes the one-sided difference. An open one
                    // holds zero a cell outside, so the difference is central.
                    let side = |low: bool, high: bool, step: usize| {
                        let wall = if walls.open { 0.0 } else { pressure[i] };
                        let before = if low { pressure[i - step] } else { wall };
                        let after = if high { pressure[i + step] } else { wall };
                        let scale = if walls.open || (low && high) {
                            0.5
                        } else {
                            1.0
                        };
                        (after - before) * scale
                    };
                    let ym = if y > 0 { i - d.sy } else { i };
                    let (yp, yd) = if y + 1 == d.ny {
                        (0.0, 1.0)
                    } else {
                        (pressure[i + d.sy], if y > 0 { 0.5 } else { 1.0 })
                    };
                    let gradient = [
                        side(x > 0, x + 1 < d.nx, 1),
                        (yp - pressure[ym]) * yd,
                        side(z > 0, z + 1 < d.nz, d.sz),
                    ];
                    let corrected = [
                        (w[i][0] - gradient[0]) * inverse,
                        (w[i][1] - gradient[1]) * inverse,
                        (w[i][2] - gradient[2]) * inverse,
                    ];
                    out[(z - z_start) * d.sz + y * d.sy + x] = if corrected[0].is_finite()
                        && corrected[1].is_finite()
                        && corrected[2].is_finite()
                    {
                        corrected
                    } else {
                        [0.0; 3]
                    };
                }
            }
        }
    });
}

fn thread_count() -> usize {
    static COUNT: OnceLock<usize> = OnceLock::new();
    *COUNT.get_or_init(|| {
        std::thread::available_parallelism()
            .map_or(1, |value| value.get())
            .min(4)
    })
}

/// Runs `body` over contiguous z slabs. Every slab writes a disjoint range of
/// `out`, so the result does not depend on the thread count.
fn parallel_rows<T: Copy + Default + Send>(
    d: &Dims,
    out: &mut [T],
    body: impl Fn(usize, &mut [T]) + Sync,
) {
    let threads = thread_count();
    if threads == 1 || d.cells() < 64 * 64 * 64 {
        body(0, out);
        return;
    }
    let rows = d.nz.div_ceil(threads);
    std::thread::scope(|scope| {
        for (index, slab) in out.chunks_mut(rows * d.sz).enumerate() {
            let body = &body;
            scope.spawn(move || body(index * rows, slab));
        }
    });
}

/// The same split for two outputs that share one z-slab range.
fn parallel_rows2<A: Copy + Default + Send, B: Copy + Default + Send>(
    d: &Dims,
    first: &mut [A],
    second: &mut [B],
    body: impl Fn(usize, &mut [A], &mut [B]) + Sync,
) {
    let threads = thread_count();
    if threads == 1 || d.cells() < 64 * 64 * 64 {
        body(0, first, second);
        return;
    }
    let rows = d.nz.div_ceil(threads);
    std::thread::scope(|scope| {
        let mut first = first.chunks_mut(rows * d.sz);
        let mut second = second.chunks_mut(rows * d.sz);
        let mut index = 0;
        while let (Some(a), Some(b)) = (first.next(), second.next()) {
            let body = &body;
            scope.spawn(move || body(index * rows, a, b));
            index += 1;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is left of `rhs`, a smooth field, after each of `cycles` V-cycles
    /// on the residual, relative to the start.
    fn residuals(size: [u32; 3], sweeps: u32, relax: f32, cycles: usize, open: bool) -> Vec<f32> {
        let mut levels = PressureLevel::build(Dims::from_size(size));
        for level in &mut levels {
            level.walls.open = open;
        }
        let walls = levels[0].walls;
        let d = levels[0].dims;
        let mut rhs: Vec<f32> = (0..d.cells())
            .map(|i| {
                let (x, y) = (i % d.nx, i / d.sy % d.ny);
                (x as f32 * 0.2).sin() + (y as f32 * 0.15).cos()
            })
            .collect();
        let size_of = |values: &[f32]| values.iter().map(|v| v * v).sum::<f32>().sqrt();
        let start = size_of(&rhs);
        let mut left = Vec::new();
        for _ in 0..cycles {
            levels[0].pressure.fill(0.0);
            vcycle(&mut levels, 0, &rhs, sweeps, relax);
            let p = &levels[0].pressure;
            rhs = (0..d.cells())
                .map(|i| {
                    let (x, y, z) = (i % d.nx, i / d.sy % d.ny, i / d.sz);
                    rhs[i] - (walls.neighbours(p, x, y, z, &d) - walls.diagonal(x, y, z, &d) * p[i])
                })
                .collect();
            left.push(size_of(&rhs) / start);
        }
        left
    }

    #[test]
    fn every_cycle_brings_the_pressure_closer() {
        let cubes = [1, 2, 5, 8, 13, 16, 17, 31, 32, 33, 49, 64, 65].map(|side| [side; 3]);
        let boxes = [
            [29, 41, 22],
            [64, 8, 64],
            [5, 100, 7],
            [128, 16, 3],
            [32, 32, 1],
        ];
        for size in cubes.into_iter().chain(boxes) {
            for (sweeps, relax) in [(1, 1.0), (2, 1.0), (4, 0.9), (2, 0.5)] {
                for open in [false, true] {
                    let left = residuals(size, sweeps, relax, 12, open);
                    let case =
                        format!("{size:?}, {sweeps} sweeps, relax {relax}, open {open}: {left:?}");
                    assert!(left[0] < 1.0, "the first cycle adds divergence. {case}");
                    assert!(left[11] < left[0].max(1.0e-4), "it grows. {case}");
                }
            }
        }
    }

    #[test]
    fn one_cycle_removes_most_of_a_smooth_divergence() {
        for (sweeps, relax, limit) in [(1, 1.0, 0.4), (2, 1.0, 0.25), (4, 0.9, 0.16)] {
            for open in [false, true] {
                let left = residuals([64; 3], sweeps, relax, 1, open)[0];
                assert!(left < limit, "{sweeps} sweeps leave {left}, open {open}");
            }
        }
    }
}
