//! Recursive multigrid pressure projection.
//!
//! Each level smooths with red-black Jacobi (two pre, two post), restricts the
//! residual, solves the next level recursively and prolongs the error back.
//! Red-black passes touch one colour at a time, so a slab split is safe and
//! deterministic: every cell writes only its own output.

use std::sync::OnceLock;

use super::Dims;

/// Largest divergence, in grid units, that the solver accepts.
const MAX_DIVERGENCE: f32 = 1.0e4;
/// Largest pressure, in grid units, that one iteration may produce.
const MAX_PRESSURE: f32 = 1.0e6;
/// Coarsest grid size; recursion stops at or below this on every axis.
const COARSEST: u32 = 4;
/// Jacobi sweeps before and after the coarse correction at every level.
const SWEEPS: u32 = 2;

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
}

impl PressureLevel {
    /// Builds the levels from `dims` down to at most `COARSEST` per axis.
    pub(crate) fn build(dims: Dims) -> Vec<Self> {
        let mut levels = Vec::new();
        let mut current = dims;
        loop {
            let cells = current.cells();
            levels.push(Self {
                dims: current,
                pressure: vec![0.0; cells],
                next: vec![0.0; cells],
                rhs: vec![0.0; cells],
            });
            if current.nx <= COARSEST as usize
                && current.ny <= COARSEST as usize
                && current.nz <= COARSEST as usize
            {
                break;
            }
            current = current.coarse();
        }
        levels
    }
}

/// Makes `velocity` divergence free with a recursive V-cycle.
///
/// Grid units are used inside the solve: `k` is `dt / cell_size`, so the
/// velocity becomes a displacement of cells per substep. Solid walls use a
/// zero normal velocity and a zero normal pressure gradient. The top uses a
/// zero pressure and an open outflow.
/// Makes `velocity` divergence free, with a relaxation per Jacobi sweep.
#[allow(clippy::too_many_arguments)]
pub(crate) fn project_with_relax(
    velocity: &mut [[f32; 3]],
    grid_velocity: &mut [[f32; 3]],
    divergence: &mut [f32],
    levels: &mut [PressureLevel],
    d: &Dims,
    iterations: u32,
    relax: f32,
    k: f32,
) {
    let coarse_sweeps = if iterations <= 2 { 1 } else { SWEEPS };
    compute_divergence(velocity, grid_velocity, divergence, d, k);
    levels[0].pressure.fill(0.0);
    vcycle(levels, 0, divergence, SWEEPS, coarse_sweeps, relax);
    subtract_gradient(velocity, grid_velocity, &levels[0].pressure, d, 1.0 / k);
}

fn vcycle(
    levels: &mut [PressureLevel],
    level: usize,
    divergence: &[f32],
    root_sweeps: u32,
    coarse_sweeps: u32,
    relax: f32,
) {
    let last = levels.len() - 1;
    let sweeps = if level == 0 {
        root_sweeps
    } else {
        coarse_sweeps
    };
    if level == 0 {
        let PressureLevel {
            dims,
            pressure,
            next,
            ..
        } = &mut levels[0];
        smooth(pressure, next, divergence, *dims, sweeps, relax);
    } else {
        let PressureLevel {
            dims,
            pressure,
            next,
            rhs,
        } = &mut levels[level];
        smooth(pressure, next, rhs, *dims, sweeps, relax);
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
            );
        }
        levels[level + 1].pressure.fill(0.0);
        vcycle(
            levels,
            level + 1,
            divergence,
            root_sweeps,
            coarse_sweeps,
            relax,
        );
        {
            let (current, rest) = levels.split_at_mut(level + 1);
            let fine = &mut current[level];
            let coarse = &rest[0];
            prolong_add(
                &mut fine.pressure,
                &coarse.pressure,
                &fine.dims,
                &coarse.dims,
            );
        }
    }

    if level == 0 {
        let PressureLevel {
            dims,
            pressure,
            next,
            ..
        } = &mut levels[0];
        smooth(pressure, next, divergence, *dims, sweeps, relax);
    } else {
        let PressureLevel {
            dims,
            pressure,
            next,
            rhs,
        } = &mut levels[level];
        smooth(pressure, next, rhs, *dims, sweeps, relax);
    }
}

#[allow(clippy::too_many_arguments)]
fn smooth(pressure: &mut [f32], next: &mut [f32], rhs: &[f32], d: Dims, sweeps: u32, relax: f32) {
    for sweep in 0..sweeps {
        if sweep.is_multiple_of(2) {
            jacobi(pressure, next, rhs, &d, relax);
        } else {
            jacobi(next, pressure, rhs, &d, relax);
        }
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
fn jacobi(pressure: &[f32], next: &mut [f32], rhs: &[f32], d: &Dims, relax: f32) {
    for color in 0..2u32 {
        parallel_rows(d, next, |z_start, out| {
            let rows = out.len() / d.sz;
            for local in 0..rows {
                let z = z_start + local;
                for y in 0..d.ny {
                    let start = ((color as usize) ^ ((y + z) & 1)) & 1;
                    for x in (start..d.nx).step_by(2) {
                        let i = d.index(x, y, z);
                        let xm = if x > 0 { i - 1 } else { i };
                        let xp = if x + 1 < d.nx { i + 1 } else { i };
                        let ym = if y > 0 { i - d.sy } else { i };
                        let yp = if y + 1 < d.ny {
                            pressure[i + d.sy]
                        } else {
                            0.0
                        };
                        let zm = if z > 0 { i - d.sz } else { i };
                        let zp = if z + 1 < d.nz { i + d.sz } else { i };
                        let sum = pressure[xm]
                            + pressure[xp]
                            + pressure[ym]
                            + yp
                            + pressure[zm]
                            + pressure[zp];
                        // A relaxation below one keeps the sweep from
                        // overshooting; one is the plain sweep, and the
                        // expression is unchanged then.
                        let mut value = (sum - rhs[i]) / 6.0;
                        if relax < 1.0 {
                            let old = pressure[i];
                            value = old + relax * (value - old);
                        }
                        out[(z - z_start) * d.sz + y * d.sy + x] = if value.is_finite() {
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

fn restrict_residual(pressure: &[f32], rhs: &[f32], coarse: &mut [f32], d: &Dims, c: &Dims) {
    parallel_rows(c, coarse, |z_start, out| {
        let rows = out.len() / c.sz;
        for local in 0..rows {
            let cz = z_start + local;
            for cy in 0..c.ny {
                for cx in 0..c.nx {
                    let mut sum = 0.0;
                    let mut count = 0.0;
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
                                if x >= d.nx {
                                    continue;
                                }
                                let i = d.index(x, y, z);
                                let xm = if x > 0 { i - 1 } else { i };
                                let xp = if x + 1 < d.nx { i + 1 } else { i };
                                let ym = if y > 0 { i - d.sy } else { i };
                                let yp = if y + 1 < d.ny {
                                    pressure[i + d.sy]
                                } else {
                                    0.0
                                };
                                let zm = if z > 0 { i - d.sz } else { i };
                                let zp = if z + 1 < d.nz { i + d.sz } else { i };
                                let applied = 6.0 * pressure[i]
                                    - (pressure[xm]
                                        + pressure[xp]
                                        + pressure[ym]
                                        + yp
                                        + pressure[zm]
                                        + pressure[zp]);
                                sum += rhs[i] - applied;
                                count += 1.0;
                            }
                        }
                    }
                    out[(cz - z_start) * c.sz + cy * c.sy + cx] = sum / count;
                }
            }
        }
    });
}

fn prolong_add(pressure: &mut [f32], coarse: &[f32], d: &Dims, c: &Dims) {
    parallel_rows(d, pressure, |z_start, out| {
        let rows = out.len() / d.sz;
        let weights = |position: usize, count: usize| {
            let g = position as f32 * 0.5 - 0.25;
            let low = g.floor();
            let high = low + 1.0;
            let t = (g - low).clamp(0.0, 1.0);
            let low = (low.max(0.0) as usize).min(count - 1);
            let high = (high.max(0.0) as usize).min(count - 1);
            (low, high, t)
        };
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let sample = |x: usize, y: usize, z: usize| {
                        coarse[c.index(x.min(c.nx - 1), y.min(c.ny - 1), z.min(c.nz - 1))]
                    };
                    let (x0, x1, tx) = weights(x, c.nx);
                    let (y0, y1, ty) = weights(y, c.ny);
                    let (z0, z1, tz) = weights(z, c.nz);
                    let c00 = sample(x0, y0, z0) * (1.0 - tx) + sample(x1, y0, z0) * tx;
                    let c10 = sample(x0, y1, z0) * (1.0 - tx) + sample(x1, y1, z0) * tx;
                    let c01 = sample(x0, y0, z1) * (1.0 - tx) + sample(x1, y0, z1) * tx;
                    let c11 = sample(x0, y1, z1) * (1.0 - tx) + sample(x1, y1, z1) * tx;
                    let c0 = c00 * (1.0 - ty) + c10 * ty;
                    let c1 = c01 * (1.0 - ty) + c11 * ty;
                    out[(z - z_start) * d.sz + y * d.sy + x] += c0 * (1.0 - tz) + c1 * tz;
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
    inverse: f32,
) {
    parallel_rows(d, velocity, |z_start, out| {
        let rows = out.len() / d.sz;
        for local in 0..rows {
            let z = z_start + local;
            for y in 0..d.ny {
                for x in 0..d.nx {
                    let i = d.index(x, y, z);
                    let xm = if x > 0 { i - 1 } else { i };
                    let xp = if x + 1 < d.nx { i + 1 } else { i };
                    let xd = if x > 0 && x + 1 < d.nx { 0.5 } else { 1.0 };
                    let ym = if y > 0 { i - d.sy } else { i };
                    let (yp, yd) = if y + 1 == d.ny {
                        (0.0, 1.0)
                    } else {
                        (pressure[i + d.sy], if y > 0 { 0.5 } else { 1.0 })
                    };
                    let zm = if z > 0 { i - d.sz } else { i };
                    let zp = if z + 1 < d.nz { i + d.sz } else { i };
                    let zd = if z > 0 && z + 1 < d.nz { 0.5 } else { 1.0 };
                    let gradient = [
                        (pressure[xp] - pressure[xm]) * xd,
                        (yp - pressure[ym]) * yd,
                        (pressure[zp] - pressure[zm]) * zd,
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
