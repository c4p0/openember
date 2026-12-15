//! Deterministic particle flight: emission, birth shape, initial speed,
//! forces, colliders and bounds.
//!
//! A puff is not a body in the grid solver: it is placed from its age, the
//! same way on every frame. This module walks its flight in fixed steps so a
//! given seed, time and environment always gives the same position.

use crate::CompiledForce;
use crate::params::{
    ColliderKind, ColliderParams, ForceFalloff, ForceKind, ParticleBlend, ParticleBounds,
    ParticleEmissionStyle, ParticleParams, ParticleSpawnShape, ParticleSpeedType, ShapeKind,
};
use crate::sample::shape;

/// Steps per second the puff flight is walked in.
const STEP_HZ: f32 = 60.0;
/// Most steps one puff may take, so a long life stays cheap.
const MAX_STEPS: u32 = 1_200;

/// One puff of a particle emitter, placed for one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Puff {
    /// Centre in metres from the box centre.
    pub at: [f32; 3],
    /// Radius in metres.
    pub radius: f32,
    /// Where it is in its life, 0 at birth and 1 at death.
    pub life: f32,
    /// Velocity in metres per second.
    pub velocity: [f32; 3],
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
    /// Colour over life at this point.
    pub colour: [f32; 3],
    /// Opacity at this point, 0 to 1.
    pub opacity: f32,
    /// Blend mode of the sprite.
    pub blend: ParticleBlend,
    /// Velocity in metres per second.
    pub velocity: [f32; 3],
}

/// Every puff of a particle emitter at `time`, for the sprite pass.
pub fn sprite_puffs(params: &ParticleParams, time: f32) -> Vec<SpritePuff> {
    sprite_puffs_with_env(params, time, &[], &[], &[], None)
}

/// Every puff of a particle emitter with its linked mesh samples, forces,
/// colliders and box bounds. The simulation and the viewport share it, so both
/// see the same positions for the same time and seed.
pub fn sprite_puffs_with_env(
    params: &ParticleParams,
    time: f32,
    samples: &[[f32; 3]],
    forces: &[CompiledForce],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
) -> Vec<SpritePuff> {
    puffs_with_env(params, time, samples, forces, colliders, bounds)
        .into_iter()
        .map(|puff| SpritePuff {
            at: puff.at,
            radius: puff.radius,
            life: puff.life,
            colour: params.sprite_colour_at(puff.life),
            opacity: params.opacity_at(puff.life),
            blend: params.blend,
            velocity: puff.velocity,
        })
        .collect()
}

/// Every puff of a particle emitter at `time`, in seconds, with its environment.
///
/// Each puff starts at a deterministic sample point on the spawn shape, flies
/// with its own initial speed inside the cone, and is integrated with drag,
/// gravity, the linked forces and the colliders over its age. The same seed,
/// time and environment always give the same cloud.
pub(crate) fn puffs_with_env(
    params: &ParticleParams,
    time: f32,
    samples: &[[f32; 3]],
    forces: &[CompiledForce],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
) -> Vec<Puff> {
    let mut out = Vec::new();
    let (life_min, life_max) = params.lifetime_range();
    let (size_min, size_max) = params.size_range();
    let sample_time = if params.subframe_emission {
        time
    } else {
        (time * STEP_HZ).floor() / STEP_HZ
    };
    if params.continuous_emission {
        let count = params.live_count();
        for index in 0..count {
            let r_life = hash_unit(params.seed, index, 11);
            let life = life_min + (life_max - life_min) * r_life;
            let timing = hash_unit(params.seed, index, 12) - 0.5;
            let phase = (index as f32 / count as f32
                + timing * params.timing_randomness.max(0.0) / count as f32)
                .rem_euclid(1.0);
            let age = (sample_time / life.max(0.05) + phase).rem_euclid(1.0) * life;
            if let Some(puff) = fly(
                params,
                index,
                age,
                life,
                size_min,
                size_max,
                samples,
                forces,
                colliders,
                bounds,
                time - age,
                false,
            ) {
                out.push(puff);
            }
        }
    }
    if params.burst_emission {
        let count = params
            .burst_size
            .clamp(1, crate::params::PARTICLE_COUNT_MAX);
        for index in 0..count {
            let r_life = hash_unit(params.seed, index, 21);
            let life = life_min + (life_max - life_min) * r_life;
            let timing = (hash_unit(params.seed, index, 22) - 0.5)
                * params.timing_randomness.max(0.0)
                * (1.0 / STEP_HZ);
            let age = sample_time - params.burst_time - timing;
            if age < 0.0 || age > life {
                continue;
            }
            if let Some(puff) = fly(
                params,
                1_000_000 + index,
                age,
                life,
                size_min,
                size_max,
                samples,
                forces,
                colliders,
                bounds,
                params.burst_time + timing,
                true,
            ) {
                out.push(puff);
            }
        }
    }
    out
}

/// Flies one puff from its birth to `age`.
#[allow(clippy::too_many_arguments)]
fn fly(
    params: &ParticleParams,
    index: u32,
    age: f32,
    life: f32,
    size_min: f32,
    size_max: f32,
    samples: &[[f32; 3]],
    forces: &[CompiledForce],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
    birth_time: f32,
    burst: bool,
) -> Option<Puff> {
    let life_fraction = (age / life.max(0.05)).clamp(0.0, 1.0);
    let mut at = spawn_point(params, index, samples, burst);
    let mut velocity = initial_velocity(params, index);
    let steps = if params.emit_frozen {
        0
    } else {
        ((age * STEP_HZ).ceil() as u32).min(MAX_STEPS)
    };
    let dt = if steps == 0 { 0.0 } else { age / steps as f32 };
    for step in 0..steps {
        crate::params::particle_step(&mut at, &mut velocity, params.drag, params.gravity, dt);
        apply_forces(
            &mut at,
            &mut velocity,
            forces,
            birth_time + step as f32 * dt,
            dt,
        );
        if !resolve_colliders(&mut at, &mut velocity, params, colliders, bounds) {
            return None;
        }
    }
    let r_size = hash_unit(params.seed, index, 31);
    let size = size_min + (size_max - size_min) * r_size;
    Some(Puff {
        at,
        radius: (size * params.size_at(life_fraction)).max(1.0e-4),
        life: life_fraction,
        velocity,
    })
}

/// A deterministic number in 0..1 for one particle and one purpose.
fn hash_unit(seed: u64, index: u32, salt: u64) -> f32 {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(index as u64)
        .wrapping_mul(0xBF58_476D_1CE4_E5B9)
        .wrapping_add(salt.wrapping_mul(0x94D0_49BB_1331_11EB));
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h >> 11) as f32 / (1u64 << 53) as f32
}

/// The birth position of one puff on the spawn shape.
fn spawn_point(params: &ParticleParams, index: u32, samples: &[[f32; 3]], burst: bool) -> [f32; 3] {
    let origin = params.shape.position;
    let scale = if params.shape.scale.is_finite() && params.shape.scale > 1.0e-4 {
        params.shape.scale
    } else {
        1.0
    };
    let mut local = [0.0f32; 3];
    match params.spawn_shape {
        ParticleSpawnShape::Point => {}
        ParticleSpawnShape::Box => {
            let mut p = [
                hash_unit(params.seed, index, 41) - 0.5,
                hash_unit(params.seed, index, 42) - 0.5,
                hash_unit(params.seed, index, 43) - 0.5,
            ];
            if params.spawn_on_surface {
                let axis = (hash_unit(params.seed, index, 44) * 3.0).floor().min(2.0) as usize;
                p[axis] = if hash_unit(params.seed, index, 45) < 0.5 {
                    -0.5
                } else {
                    0.5
                };
            }
            local = [
                p[0] * params.shape.size[0] * scale,
                p[1] * params.shape.size[1] * scale,
                p[2] * params.shape.size[2] * scale,
            ];
        }
        ParticleSpawnShape::Sphere => {
            let dir = random_unit_sphere(params.seed, index);
            let radius = params.shape.radius.max(0.0) * scale;
            let r = if params.spawn_on_surface {
                radius
            } else {
                radius * hash_unit(params.seed, index, 46).cbrt()
            };
            local = [dir[0] * r, dir[1] * r, dir[2] * r];
        }
        ParticleSpawnShape::MeshSurface => {
            if !samples.is_empty() {
                let n = samples.len() as u32;
                let pick = ((hash_unit(params.seed, index, 47) * n as f32) as u32).min(n - 1);
                local = samples[pick as usize];
            } else if params.shape.mesh.active() || params.shape.kind == ShapeKind::Sphere {
                let dir = random_unit_sphere(params.seed, index);
                let radius = params.shape.radius.max(0.0) * scale;
                local = [dir[0] * radius, dir[1] * radius, dir[2] * radius];
            }
        }
    }
    if params.spawn_shape != ParticleSpawnShape::MeshSurface || samples.is_empty() {
        local = rotate_shape(params.shape.rotation, local);
    }
    let jitter: [f32; 3] = match params.emission_style {
        ParticleEmissionStyle::Regular => scatter(params.seed, index),
        ParticleEmissionStyle::Entangled => {
            let group = index / params.entanglement_count.max(2);
            let base = scatter(params.seed, group + 500_000);
            let side = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
            let spread = params.spread.max(0.0);
            [
                base[0] + side * 0.25 * spread,
                base[1] + side * 0.15 * spread,
                base[2] - side * 0.25 * spread,
            ]
        }
        ParticleEmissionStyle::Clumped => {
            let group = index / params.clumped_count.max(1);
            let clump = scatter(params.seed, group + 900_000);
            let radius = params.clump_size.max(0.0);
            let inner = scatter(params.seed, index + 1_500_000);
            [
                clump[0] * radius + inner[0] * params.spread.max(0.0) * 0.15,
                clump[1] * radius + inner[1] * params.spread.max(0.0) * 0.15,
                clump[2] * radius + inner[2] * params.spread.max(0.0) * 0.15,
            ]
        }
    };
    let burst_jitter = if burst {
        [
            (hash_unit(params.seed, index, 48) - 0.5) * params.spread.max(0.0),
            (hash_unit(params.seed, index, 49) - 0.5) * params.spread.max(0.0),
            (hash_unit(params.seed, index, 50) - 0.5) * params.spread.max(0.0),
        ]
    } else {
        [0.0; 3]
    };
    [
        origin[0] + local[0] + jitter[0] * params.spread.max(0.0) * 0.35 + burst_jitter[0],
        origin[1] + local[1] + jitter[1] * params.spread.max(0.0) * 0.35 + burst_jitter[1],
        origin[2] + local[2] + jitter[2] * params.spread.max(0.0) * 0.35 + burst_jitter[2],
    ]
}

/// A deterministic point in the unit ball.
fn random_unit_sphere(seed: u64, index: u32) -> [f32; 3] {
    let z = hash_unit(seed, index, 51) * 2.0 - 1.0;
    let a = hash_unit(seed, index, 52) * std::f32::consts::TAU;
    let r = (1.0 - z * z).max(0.0).sqrt();
    [r * a.cos(), r * a.sin(), z]
}

/// Turns a local offset by the shape rotation.
fn rotate_shape(degrees: [f32; 3], local: [f32; 3]) -> [f32; 3] {
    let m = shape::rotation_matrix(degrees);
    [
        m[0][0] * local[0] + m[0][1] * local[1] + m[0][2] * local[2],
        m[1][0] * local[0] + m[1][1] * local[1] + m[1][2] * local[2],
        m[2][0] * local[0] + m[2][1] * local[1] + m[2][2] * local[2],
    ]
}

/// The initial velocity of one puff.
fn initial_velocity(params: &ParticleParams, index: u32) -> [f32; 3] {
    let (min, max) = params.speed_range();
    let speed = min + (max - min) * hash_unit(params.seed, index, 61);
    let mut axis = unit(params.velocity);
    if axis == [0.0; 3] {
        axis = [0.0, 1.0, 0.0];
    }
    let direction = match params.speed_type {
        ParticleSpeedType::None => [0.0; 3],
        ParticleSpeedType::Range => axis,
        ParticleSpeedType::Cone => {
            let spread = params.cone_spreading.clamp(0.0, 180.0).to_radians();
            if spread <= 1.0e-4 {
                axis
            } else {
                let up = if axis[1].abs() > 0.99 {
                    [1.0, 0.0, 0.0]
                } else {
                    [0.0, 1.0, 0.0]
                };
                let side = normalise(cross(up, axis));
                let lift = normalise(cross(axis, side));
                let cos_max = spread.cos();
                let cos_angle = 1.0 - hash_unit(params.seed, index, 62) * (1.0 - cos_max);
                let sin_angle = (1.0 - cos_angle * cos_angle).max(0.0).sqrt();
                let phi = hash_unit(params.seed, index, 63) * std::f32::consts::TAU;
                let fill = 1.0 - params.cone_filling.clamp(0.0, 1.0) * 0.75;
                let radial = sin_angle * fill;
                normalise([
                    axis[0] * cos_angle + (side[0] * phi.cos() + lift[0] * phi.sin()) * radial,
                    axis[1] * cos_angle + (side[1] * phi.cos() + lift[1] * phi.sin()) * radial,
                    axis[2] * cos_angle + (side[2] * phi.cos() + lift[2] * phi.sin()) * radial,
                ])
            }
        }
    };
    [
        direction[0] * speed,
        direction[1] * speed,
        direction[2] * speed,
    ]
}

/// Applies every linked force to one puff for one step.
fn apply_forces(
    at: &mut [f32; 3],
    velocity: &mut [f32; 3],
    forces: &[CompiledForce],
    time: f32,
    dt: f32,
) {
    if dt <= 0.0 {
        return;
    }
    for force in forces {
        if force.strength == 0.0 || force.mask.velocity.iter().all(|&on| !on) {
            continue;
        }
        let weight = force_weight(force, *at);
        if weight <= 0.0 {
            continue;
        }
        let strength = force.strength * weight;
        let mut delta = [0.0f32; 3];
        match force.kind {
            ForceKind::Wind => {
                delta = [
                    force.axis[0] * strength,
                    force.axis[1] * strength,
                    force.axis[2] * strength,
                ];
            }
            ForceKind::Drag => {
                let damping = (-strength.abs() * dt).exp();
                velocity[0] *= damping;
                velocity[1] *= damping;
                velocity[2] *= damping;
            }
            ForceKind::Vortex => {
                let rel = [
                    at[0] - force.centre[0],
                    at[1] - force.centre[1],
                    at[2] - force.centre[2],
                ];
                let axis = unit(force.axis);
                let swirl = cross(axis, rel);
                let radius = force.radius.max(0.05);
                let swirl_len = (swirl[0] * swirl[0] + swirl[1] * swirl[1] + swirl[2] * swirl[2])
                    .sqrt()
                    .max(1.0e-4);
                let swirl_weight = (radius / (radius + swirl_len * 0.5)).min(1.0);
                for axis_i in 0..3 {
                    delta[axis_i] += swirl[axis_i] / swirl_len * strength * swirl_weight;
                    delta[axis_i] += rel[axis_i] / radius.max(1.0e-4) * force.pull * strength;
                }
            }
            ForceKind::Turbulence => {
                let scale = force.scale.max(0.01);
                let p = [
                    at[0] / scale + time * force.speed,
                    at[1] / scale - time * force.speed * 0.7,
                    at[2] / scale + time * force.speed * 0.4,
                ];
                delta = noise_vector(p, force.seed);
                let amp = strength * 0.5;
                delta = [delta[0] * amp, delta[1] * amp, delta[2] * amp];
            }
            ForceKind::Point => {
                let rel = [
                    at[0] - force.centre[0],
                    at[1] - force.centre[1],
                    at[2] - force.centre[2],
                ];
                let distance = (rel[0] * rel[0] + rel[1] * rel[1] + rel[2] * rel[2])
                    .sqrt()
                    .max(1.0e-4);
                let radius = force.radius.max(0.05);
                let falloff = match force.falloff_mode {
                    ForceFalloff::Linear => (1.0 - distance / radius).clamp(0.0, 1.0),
                    ForceFalloff::InverseSquare => 1.0 / (1.0 + (distance / radius).powi(2)),
                    ForceFalloff::Smooth => {
                        let x = (1.0 - distance / radius).clamp(0.0, 1.0);
                        x * x * (3.0 - 2.0 * x)
                    }
                };
                let sign = if force.attract { -1.0 } else { 1.0 };
                let amount = strength * falloff * sign;
                for axis_i in 0..3 {
                    delta[axis_i] += rel[axis_i] / distance * amount;
                }
            }
            ForceKind::Line
            | ForceKind::Toroidal
            | ForceKind::VectorField
            | ForceKind::Vorticles => {
                let axis = unit(force.axis);
                delta = [
                    axis[0] * strength * 0.5,
                    axis[1] * strength * 0.5,
                    axis[2] * strength * 0.5,
                ];
            }
        }
        for axis_i in 0..3 {
            velocity[axis_i] += delta[axis_i] * dt;
        }
    }
}

/// How strongly a force acts at `at`, from its box falloff and region.
fn force_weight(force: &CompiledForce, at: [f32; 3]) -> f32 {
    let rel = [
        at[0] - force.centre[0],
        at[1] - force.centre[1],
        at[2] - force.centre[2],
    ];
    let half = [
        force.size[0].abs() * 0.5,
        force.size[1].abs() * 0.5,
        force.size[2].abs() * 0.5,
    ];
    let mut edge = 1.0f32;
    for axis in 0..3 {
        if half[axis] > 1.0e-5 {
            let d = (rel[axis].abs() / half[axis]).min(1.0);
            edge = edge.min(1.0 - d);
        }
    }
    if edge <= 0.0 {
        return 0.0;
    }
    let box_weight = if force.falloff > 0.0 {
        edge.powf(1.0 + force.falloff * 2.0)
    } else {
        1.0
    };
    let region_weight = if force.region.is_set() {
        let rr = [
            at[0] - force.region.centre[0],
            at[1] - force.region.centre[1],
            at[2] - force.region.centre[2],
        ];
        match force.region.kind {
            2 => {
                let radius = (force.region.size[0] * 0.5).max(1.0e-4);
                let d = (rr[0] * rr[0] + rr[1] * rr[1] + rr[2] * rr[2]).sqrt();
                (1.0 - d / (radius + force.region.softness.max(0.0))).clamp(0.0, 1.0)
            }
            1 => {
                let mut w: f32 = 1.0;
                for axis in 0..3 {
                    let half = (force.region.size[axis] * 0.5).max(1.0e-4)
                        + force.region.softness.max(0.0);
                    let soft = force.region.softness.max(0.0);
                    w = w.min(((half - rr[axis].abs()) / soft.max(1.0e-4)).clamp(0.0, 1.0));
                }
                w
            }
            _ => 1.0,
        }
    } else {
        1.0
    };
    (box_weight * region_weight).max(0.0)
}

/// A smooth deterministic noise vector in -1..1.
fn noise_vector(p: [f32; 3], seed: u32) -> [f32; 3] {
    let s = seed as f32 * 0.123_45;
    [
        (p[1] * 1.37 + s).sin() * (p[2] * 0.91 + s * 0.7).cos(),
        (p[2] * 1.13 + s * 1.3).sin() * (p[0] * 0.83 + s).cos(),
        (p[0] * 1.29 + s * 0.6).sin() * (p[1] * 0.97 + s * 1.1).cos(),
    ]
}

/// Resolves every collider and the box bounds for one puff. False when the
/// puff is killed.
fn resolve_colliders(
    at: &mut [f32; 3],
    velocity: &mut [f32; 3],
    params: &ParticleParams,
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
) -> bool {
    for collider in colliders {
        if hit_collider(at, velocity, params, collider) {
            return false;
        }
    }
    let Some(half) = bounds else {
        return true;
    };
    let bounce = params.bounce.clamp(0.0, 1.0);
    let friction = params.friction.clamp(0.0, 1.0);
    for axis in 0..3 {
        let mode = if axis == 1 && at[1] < 0.0 {
            params.ground_bound
        } else {
            params.bounds_mode
        };
        if mode == ParticleBounds::Ignore {
            continue;
        }
        let limit = half[axis].max(0.0);
        let beyond_high = at[axis] > limit;
        let beyond_low = at[axis] < -limit;
        if !beyond_high && !beyond_low {
            continue;
        }
        let normal = if beyond_high { 1.0 } else { -1.0 };
        match mode {
            ParticleBounds::Ignore => {}
            ParticleBounds::Kill => return false,
            ParticleBounds::Stop => {
                at[axis] = normal * limit;
                velocity[axis] = 0.0;
                for (other, value) in velocity.iter_mut().enumerate() {
                    if other != axis {
                        *value *= 1.0 - friction;
                    }
                }
            }
            ParticleBounds::Bounce => {
                at[axis] = normal * limit;
                if velocity[axis] * normal > 0.0 {
                    velocity[axis] = -velocity[axis] * bounce;
                }
                for (other, value) in velocity.iter_mut().enumerate() {
                    if other != axis {
                        *value *= 1.0 - friction;
                    }
                }
            }
        }
    }
    true
}

/// Resolves one collider. True when the puff is killed on contact.
fn hit_collider(
    at: &mut [f32; 3],
    velocity: &mut [f32; 3],
    params: &ParticleParams,
    collider: &ColliderParams,
) -> bool {
    let m = shape::rotation_matrix(collider.rotation);
    let d = [
        at[0] - collider.position[0],
        at[1] - collider.position[1],
        at[2] - collider.position[2],
    ];
    // Inverse rotation: world into collider local space.
    let local = [
        m[0][0] * d[0] + m[1][0] * d[1] + m[2][0] * d[2],
        m[0][1] * d[0] + m[1][1] * d[1] + m[2][1] * d[2],
        m[0][2] * d[0] + m[1][2] * d[1] + m[2][2] * d[2],
    ];
    let lv = [
        m[0][0] * velocity[0] + m[1][0] * velocity[1] + m[2][0] * velocity[2],
        m[0][1] * velocity[0] + m[1][1] * velocity[1] + m[2][1] * velocity[2],
        m[0][2] * velocity[0] + m[1][2] * velocity[1] + m[2][2] * velocity[2],
    ];
    let bounce = collider.bounce.max(params.bounce).clamp(0.0, 1.0);
    let friction = collider.friction.clamp(0.0, 1.0);
    let mut pushed = None;
    match collider.kind {
        ColliderKind::Box => {
            let mut half = [
                collider.size[0].abs() * 0.5,
                collider.size[1].abs() * 0.5,
                collider.size[2].abs() * 0.5,
            ];
            for h in &mut half {
                *h = h.max(1.0e-4);
            }
            if local[0].abs() < half[0] && local[1].abs() < half[1] && local[2].abs() < half[2] {
                let mut axis = 0usize;
                let mut best = f32::MAX;
                for i in 0..3 {
                    let pen = half[i] - local[i].abs();
                    if pen < best {
                        best = pen;
                        axis = i;
                    }
                }
                let sign = if local[axis] >= 0.0 { 1.0 } else { -1.0 };
                pushed = Some((axis, sign * half[axis]));
            }
        }
        ColliderKind::Sphere => {
            let distance = (local[0] * local[0] + local[1] * local[1] + local[2] * local[2])
                .sqrt()
                .max(1.0e-5);
            if distance < collider.radius {
                pushed = Some((3, collider.radius));
            }
        }
        ColliderKind::Plane => {
            let n = unit(collider.normal);
            let signed = local[0] * n[0] + local[1] * n[1] + local[2] * n[2];
            let thickness = collider.radius.abs().max(1.0e-4);
            if signed.abs() < thickness {
                pushed = Some((4, signed));
            }
        }
        ColliderKind::Cylinder => {
            let radial = local[0].hypot(local[2]);
            let half_height = collider.size[1].abs() * 0.5;
            if radial < collider.radius && local[1].abs() < half_height {
                let pen_r = collider.radius - radial;
                let pen_y = half_height - local[1].abs();
                if pen_y < pen_r {
                    let sign = if local[1] >= 0.0 { 1.0 } else { -1.0 };
                    pushed = Some((1, sign * half_height));
                } else {
                    let r = radial.max(1.0e-5);
                    pushed = Some((5, collider.radius / r));
                }
            }
        }
        ColliderKind::Mesh => {}
    }
    let Some((axis, amount)) = pushed else {
        return false;
    };
    if collider.kill_on_contact {
        return true;
    }
    let mut local_after = local;
    let mut normal_local = [0.0f32; 3];
    match axis {
        0..=2 => {
            let sign = if amount >= 0.0 { 1.0 } else { -1.0 };
            local_after[axis] = amount;
            normal_local[axis] = sign;
        }
        3 => {
            let distance = (local[0] * local[0] + local[1] * local[1] + local[2] * local[2])
                .sqrt()
                .max(1.0e-5);
            let scale = amount / distance;
            for i in 0..3 {
                local_after[i] = local[i] * scale;
                normal_local[i] = local_after[i] / amount.max(1.0e-5);
            }
        }
        4 => {
            let n = unit(collider.normal);
            let signed = local[0] * n[0] + local[1] * n[1] + local[2] * n[2];
            let sign = if signed >= 0.0 { 1.0 } else { -1.0 };
            let delta = sign * collider.radius.abs() - signed;
            for i in 0..3 {
                local_after[i] += n[i] * delta;
                normal_local[i] = sign * n[i];
            }
        }
        5 => {
            let r = amount;
            local_after[0] *= r;
            local_after[2] *= r;
            let radial = local_after[0].hypot(local_after[2]).max(1.0e-5);
            normal_local[0] = local_after[0] / radial;
            normal_local[2] = local_after[2] / radial;
        }
        _ => {}
    }
    // Reflect the local normal velocity and damp the tangent.
    let normal_speed = lv[0] * normal_local[0] + lv[1] * normal_local[1] + lv[2] * normal_local[2];
    let mut lv_after = lv;
    if normal_speed < 0.0 {
        for i in 0..3 {
            let tangent = lv[i] - normal_local[i] * normal_speed;
            lv_after[i] = tangent * (1.0 - friction) - normal_local[i] * normal_speed * bounce;
        }
    } else {
        for i in 0..3 {
            let tangent = lv[i] - normal_local[i] * normal_speed;
            lv_after[i] = tangent * (1.0 - friction * 0.25) + normal_local[i] * normal_speed;
        }
    }
    // Back to world space.
    let world = [
        m[0][0] * local_after[0] + m[0][1] * local_after[1] + m[0][2] * local_after[2],
        m[1][0] * local_after[0] + m[1][1] * local_after[1] + m[1][2] * local_after[2],
        m[2][0] * local_after[0] + m[2][1] * local_after[1] + m[2][2] * local_after[2],
    ];
    let world_v = [
        m[0][0] * lv_after[0] + m[0][1] * lv_after[1] + m[0][2] * lv_after[2],
        m[1][0] * lv_after[0] + m[1][1] * lv_after[1] + m[1][2] * lv_after[2],
        m[2][0] * lv_after[0] + m[2][1] * lv_after[1] + m[2][2] * lv_after[2],
    ];
    *at = [
        collider.position[0] + world[0],
        collider.position[1] + world[1],
        collider.position[2] + world[2],
    ];
    *velocity = world_v;
    false
}

/// Cross product of two vectors.
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Normalises a vector, or zero when it has no length.
fn normalise(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !length.is_finite() || length <= 1.0e-8 {
        return [0.0; 3];
    }
    [v[0] / length, v[1] / length, v[2] / length]
}

/// Unit vector in the direction of `v`, or zero when `v` has no length.
fn unit(v: [f32; 3]) -> [f32; 3] {
    normalise(v)
}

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
