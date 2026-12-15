//! Per-cell sources for the solver's field injection.
//!
//! An emitter writes three things: density from its `fuel`, its own
//! `temperature`, and a velocity target from `velocity` times
//! `velocity_rate`. The samples cover the box that holds every active emitter,
//! so the app uploads one small block instead of the whole grid.

use openember_core::Grid;

use crate::EmitterSource;
use crate::params::ParticleParams;
use crate::sample::{mesh, shape};

/// Per-cell sources over one box of cells, row-major with x fastest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmitterFields {
    /// First cell of the box, in cells.
    pub min: [u32; 3],
    /// Size of the box, in cells.
    pub size: [u32; 3],
    /// Density target per cell.
    pub density: Vec<f32>,
    /// Temperature target per cell.
    pub temperature: Vec<f32>,
    /// Velocity target per cell, in metres per second.
    pub velocity: Vec<[f32; 3]>,
    /// How strongly the velocity target applies, 0 to 1.
    pub weight: Vec<f32>,
}

/// Samples every active emitter into one box.
///
/// `time` is seconds since the run start. With no active emitter the box has a
/// zero size and every vector is empty.
pub fn emitter_fields(grid: Grid, emitters: &[EmitterSource], time: f32) -> EmitterFields {
    let active: Vec<&EmitterSource> = emitters
        .iter()
        .filter(|emitter| emitter.is_active(time))
        .collect();
    let size = grid.size;
    if active.is_empty() || size.contains(&0) {
        return EmitterFields::default();
    }

    let clouds: Vec<Vec<Puff>> = active
        .iter()
        .map(|emitter| match (&emitter.burst, &emitter.particles) {
            (Some(burst), _) => burst_puffs(burst, time),
            (None, Some(params)) => puffs(params, time),
            _ => Vec::new(),
        })
        .collect();
    let mut low = [f32::MAX; 3];
    let mut high = [f32::MIN; 3];
    for emitter in &active {
        let (min, max) = shape::bounds(&emitter.shape);
        for axis in 0..3 {
            low[axis] = low[axis].min(min[axis]);
            high[axis] = high[axis].max(max[axis]);
        }
        if !emitter.samples.is_empty() {
            let (min, max) = mesh::bounds(&emitter.samples);
            for axis in 0..3 {
                low[axis] = low[axis].min(min[axis]);
                high[axis] = high[axis].max(max[axis]);
            }
        }
    }
    // The puffs of every particle emitter and burst, placed from their own
    // age, so the same frame always gives the same cloud.
    for cloud in &clouds {
        for puff in cloud {
            for axis in 0..3 {
                low[axis] = low[axis].min(puff.at[axis] - puff.radius);
                high[axis] = high[axis].max(puff.at[axis] + puff.radius);
            }
        }
    }
    // Sample cells are computed once, not per cell: a mesh shape can hold
    // thousands of points.
    let sample_cells: Vec<Vec<u32>> = active
        .iter()
        .map(|emitter| mesh::sample_cells(grid, &emitter.samples))
        .collect();
    let cell = grid.cell_size;
    let half = [
        size[0] as f32 * 0.5,
        size[1] as f32 * 0.5,
        size[2] as f32 * 0.5,
    ];
    let mut min = [0u32; 3];
    let mut span = [0u32; 3];
    for axis in 0..3 {
        let (start, end) = cell_span(cell, half[axis], size[axis], low[axis], high[axis]);
        min[axis] = start;
        span[axis] = end + 1 - start;
    }
    let cells = span[0] as usize * span[1] as usize * span[2] as usize;
    let mut out = EmitterFields {
        min,
        size: span,
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
        weight: vec![0.0; cells],
    };

    for z in 0..span[2] {
        let pz = (min[2] + z) as f32 - half[2];
        for y in 0..span[1] {
            let py = (min[1] + y) as f32 - half[1];
            for x in 0..span[0] {
                let px = (min[0] + x) as f32 - half[0];
                let point = [px * cell, py * cell, pz * cell];
                let index =
                    x as usize + span[0] as usize * (y as usize + span[1] as usize * z as usize);
                let cell_index = [min[0] + x, min[1] + y, min[2] + z];
                if let Some((density, heat, target, weight)) =
                    cell_source(&active, &sample_cells, point, cell_index, size)
                {
                    out.density[index] = density;
                    out.temperature[index] = heat;
                    out.velocity[index] = target;
                    out.weight[index] = weight;
                }
            }
        }
    }
    // Puffs are splatted after the cell loop, so a cloud that rises above its
    // shape still lands in the block.
    for (emitter, cloud) in active.iter().zip(&clouds) {
        if cloud.is_empty() {
            continue;
        }
        if let Some(burst) = &emitter.burst {
            let params = ParticleParams {
                fuel: burst.fuel,
                heat: burst.heat,
                roundness: 1.0,
                sharpness: 0.5,
                colour_over_life: vec![crate::params::ColourStop::new(0.0, [1.0; 3])],
                ..ParticleParams::default()
            };
            splat(&mut out, grid, cloud, &params);
            continue;
        }
        let Some(params) = &emitter.particles else {
            continue;
        };
        splat(&mut out, grid, cloud, params);
    }
    out
}

/// One puff of a particle emitter, placed for one moment.
struct Puff {
    /// Centre in metres from the box centre.
    at: [f32; 3],
    /// Radius in metres.
    radius: f32,
    /// Where it is in its life, 0 at birth and 1 at death.
    life: f32,
}

/// One sprite of a particle emitter: where it is, how big, and where it sits
/// in its life.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpritePuff {
    /// Centre in metres from the box centre.
    pub at: [f32; 3],
    /// Radius in metres, already scaled by the size over life.
    pub radius: f32,
    /// Where it is in its life, 0 at birth and 1 at death.
    pub life: f32,
}

/// Every puff of a particle emitter at `time`, for the sprite pass.
pub fn sprite_puffs(params: &ParticleParams, time: f32) -> Vec<SpritePuff> {
    puffs(params, time)
        .into_iter()
        .map(|puff| SpritePuff {
            at: puff.at,
            radius: puff.radius,
            life: puff.life,
        })
        .collect()
}

/// Every particle of a burst at `time`, as puffs for the splat.
fn burst_puffs(params: &crate::params::BurstParams, time: f32) -> Vec<Puff> {
    crate::params::burst_particles(params, time)
        .into_iter()
        .map(|particle| Puff {
            at: particle.at,
            radius: particle.radius,
            life: particle.life,
        })
        .collect()
}

/// Every puff of a particle emitter at `time`, in seconds.
///
/// Each puff flies from its birth point with the emitter's own speed, and the
/// drag and the gravity of the node act on it over its age. The age is walked
/// in fixed steps, so the same frame always gives the same cloud.
fn puffs(params: &ParticleParams, time: f32) -> Vec<Puff> {
    let count = params.live_count();
    let life = params.life.max(0.05);
    let axis = unit(params.velocity);
    let origin = params.shape.position;
    let mut out = Vec::with_capacity(count as usize);
    for index in 0..count {
        let phase = index as f32 / count as f32;
        let age = (time / life + phase).rem_euclid(1.0) * life;
        let life_fraction = age / life;
        let jitter = scatter(params.seed, index);
        let mut at = [
            origin[0] + jitter[0] * params.spread,
            origin[1] + jitter[1] * params.spread,
            origin[2] + jitter[2] * params.spread,
        ];
        let mut velocity = [
            axis[0] * params.velocity_rate,
            axis[1] * params.velocity_rate,
            axis[2] * params.velocity_rate,
        ];
        let steps = ((age * STEP_HZ).ceil() as u32).min(MAX_STEPS);
        let dt = if steps == 0 { 0.0 } else { age / steps as f32 };
        for _ in 0..steps {
            crate::params::particle_step(&mut at, &mut velocity, params.drag, params.gravity, dt);
        }
        out.push(Puff {
            at,
            radius: (params.size * params.size_at(life_fraction)).max(1.0e-4),
            life: life_fraction,
        });
    }
    out
}

/// Steps per second the puff flight is walked in.
const STEP_HZ: f32 = 60.0;
/// Most steps one puff may take, so a long life stays cheap.
const MAX_STEPS: u32 = 1_200;

/// A point in a unit ball, the same for the same seed and index every time.
fn scatter(seed: u64, index: u32) -> [f32; 3] {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(index as u64);
    let mut next = || {
        h ^= h >> 30;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 27;
        h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^= h >> 31;
        (h >> 11) as f32 / (1u64 << 53) as f32
    };
    let a = next() * 2.0 - 1.0;
    let b = next() * 2.0 - 1.0;
    let c = next() * 2.0 - 1.0;
    [a, b, c]
}

/// Adds one cloud of puffs into the field block.
fn splat(out: &mut EmitterFields, grid: Grid, cloud: &[Puff], params: &ParticleParams) {
    let cell = grid.cell_size;
    let half = [
        grid.size[0] as f32 * 0.5,
        grid.size[1] as f32 * 0.5,
        grid.size[2] as f32 * 0.5,
    ];
    let sharpness = params.sharpness.clamp(0.0, 1.0);
    for puff in cloud {
        let colour = params.colour_at(puff.life);
        let heat =
            params.heat.max(0.0) * (0.2126 * colour[0] + 0.7152 * colour[1] + 0.0722 * colour[2]);
        let radius = puff.radius;
        let low = [
            ((puff.at[0] - radius) / cell + half[0]).floor() as i64,
            ((puff.at[1] - radius) / cell + half[1]).floor() as i64,
            ((puff.at[2] - radius) / cell + half[2]).floor() as i64,
        ];
        let high = [
            ((puff.at[0] + radius) / cell + half[0]).ceil() as i64,
            ((puff.at[1] + radius) / cell + half[1]).ceil() as i64,
            ((puff.at[2] + radius) / cell + half[2]).ceil() as i64,
        ];
        for z in low[2].max(out.min[2] as i64)..=high[2].min((out.min[2] + out.size[2]) as i64 - 1)
        {
            for y in
                low[1].max(out.min[1] as i64)..=high[1].min((out.min[1] + out.size[1]) as i64 - 1)
            {
                for x in low[0].max(out.min[0] as i64)
                    ..=high[0].min((out.min[0] + out.size[0]) as i64 - 1)
                {
                    let point = [
                        (x as f32 + 0.5 - half[0]) * cell,
                        (y as f32 + 0.5 - half[1]) * cell,
                        (z as f32 + 0.5 - half[2]) * cell,
                    ];
                    let d = [
                        point[0] - puff.at[0],
                        point[1] - puff.at[1],
                        point[2] - puff.at[2],
                    ];
                    // Roundness blends a round puff with a square one.
                    let round = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() / radius;
                    let square = d[0].abs().max(d[1].abs()).max(d[2].abs()) / radius;
                    let distance = round * params.roundness.clamp(0.0, 1.0)
                        + square * (1.0 - params.roundness.clamp(0.0, 1.0));
                    if distance >= 1.0 {
                        continue;
                    }
                    let mut w = 1.0 - distance;
                    w = w.powf(1.0 + sharpness * 3.0);
                    let index = (x - out.min[0] as i64) as usize
                        + out.size[0] as usize
                            * ((y - out.min[1] as i64) as usize
                                + out.size[1] as usize * (z - out.min[2] as i64) as usize);
                    out.density[index] += params.fuel.max(0.0) * w;
                    out.temperature[index] += heat * w;
                    out.weight[index] = out.weight[index].max(w);
                }
            }
        }
    }
}

/// Adds up every emitter that covers `point`. `None` when none does.
fn cell_source(
    emitters: &[&EmitterSource],
    sample_cells: &[Vec<u32>],
    point: [f32; 3],
    cell: [u32; 3],
    grid: [u32; 3],
) -> Option<(f32, f32, [f32; 3], f32)> {
    let index = cell[0] + grid[0] * (cell[1] + grid[1] * cell[2]);
    let mut density = 0.0;
    let mut heat = 0.0;
    let mut target = [0.0; 3];
    let mut sum = 0.0;
    let mut weight = 0.0_f32;
    for (emitter, cells) in emitters.iter().zip(sample_cells) {
        if !emitter.mask.contains(point) {
            continue;
        }
        let w = if cells.is_empty() {
            shape::weight(&emitter.shape, point)
        } else if cells.binary_search(&index).is_ok() {
            1.0
        } else {
            0.0
        };
        if w <= 0.0 {
            continue;
        }
        // The emitter's own masks scale what it injects, before the
        // simulation-wide masks run over the whole field.
        let own_mask = crate::masks::combined_mask_factor(&emitter.masks, point);
        if own_mask <= 0.0 {
            continue;
        }
        // The shape carries its own gain, so a keyed density or temperature
        // changes the injection without recompiling the graph.
        let density_gain = emitter.shape.density.max(0.0);
        let heat_gain = emitter.shape.temperature.max(0.0);
        let speed_gain = emitter.shape.emit_velocity.max(0.0);
        let (fuel, temperature) = if cells.is_empty() {
            (
                emitter.fuel.max(0.0) * density_gain,
                emitter.temperature.max(0.0) * heat_gain,
            )
        } else {
            (
                emitter.fuel.max(0.0) * emitter.sample_density * density_gain,
                emitter.sample_temperature.max(0.0) * heat_gain,
            )
        };
        density += fuel * w * own_mask;
        heat += temperature * w * own_mask;
        let axis = unit(emitter.velocity);
        for (channel, slot) in target.iter_mut().enumerate() {
            let speed = emitter.velocity_rate * speed_gain * (1.0 + jitter(cell, channel as u32));
            *slot += axis[channel] * speed * w;
        }
        sum += w;
        weight = weight.max(w);
    }
    if sum <= 0.0 {
        return None;
    }
    for slot in &mut target {
        *slot /= sum;
    }
    Some((density / sum, heat / sum, target, weight))
}

/// Unit vector in the direction of `v`, or zero when `v` has no length.
fn unit(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !length.is_finite() || length <= 0.0 {
        return [0.0; 3];
    }
    [v[0] / length, v[1] / length, v[2] / length]
}

/// About ±15 percent, the same for the same cell and channel every time.
fn jitter(cell: [u32; 3], channel: u32) -> f32 {
    let mut h = cell[0]
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(cell[1].wrapping_mul(0x85EB_CA77))
        .wrapping_add(cell[2].wrapping_mul(0xC2B2_AE3D))
        .wrapping_add(channel.wrapping_mul(0x27D4_EB2F));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    let unit = (h & 0xFFFF) as f32 / 65_535.0;
    (unit * 2.0 - 1.0) * 0.15
}

/// Inclusive first and last cell that cover `min..max` metres, inside the grid.
fn cell_span(cell: f32, half: f32, count: u32, min: f32, max: f32) -> (u32, u32) {
    let last = count.saturating_sub(1);
    if !(cell.is_finite() && cell > 0.0) || count == 0 {
        return (0, 0);
    }
    let low = (min / cell + half).floor() as i64;
    let high = (max / cell + half).ceil() as i64;
    let low = low.clamp(0, last as i64) as u32;
    let high = high.clamp(0, last as i64) as u32;
    (low.min(high), high)
}
