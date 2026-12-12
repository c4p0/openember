//! One force, applied to the live fields.
//!
//! The velocity channels take an acceleration times the substep. The density
//! and temperature channels carry the scalar along the force: the scalar is
//! blended towards a copy of itself from the field texture, read one step old.
//!
//! `noise.wgsl` is pasted in front of this file at runtime, so `noise_direction`
//! and its helpers are already declared here.

struct GridInfo {
    nx: u32,
    ny: u32,
    nz: u32,
    pad: u32,
};

struct ForceInfo {
    kind: u32,
    mask: u32,
    octaves: u32,
    pull: f32,
    strength: f32,
    scale: f32,
    speed: f32,
    radius: f32,
    centre: vec4<f32>,
    axis: vec4<f32>,
    seed: u32,
    time: f32,
    dt: f32,
    cell: f32,
    size: vec4<f32>,
};

struct Uniforms {
    grid: GridInfo,
    force: ForceInfo,
};

const MASK_DENSITY: u32 = 1u;
const MASK_TEMPERATURE: u32 = 2u;
const MASK_VX: u32 = 4u;
const MASK_VY: u32 = 8u;
const MASK_VZ: u32 = 16u;

@group(0) @binding(0) var<uniform> u: Uniforms;

@group(1) @binding(12) var<storage, read_write> vx: array<f32>;
@group(1) @binding(13) var<storage, read_write> vy: array<f32>;
@group(1) @binding(14) var<storage, read_write> vz: array<f32>;
@group(1) @binding(15) var<storage, read_write> rho: array<f32>;
@group(1) @binding(16) var<storage, read_write> temp: array<f32>;
@group(1) @binding(34) var density_tex: texture_3d<f32>;
@group(1) @binding(35) var temperature_tex: texture_3d<f32>;

fn has_bit(mask: u32, bit: u32) -> bool {
    return (mask & bit) != 0u;
}

fn safe_normal(v: vec3<f32>) -> vec3<f32> {
    let len = length(v);
    if (len < 1.0e-6 || len != len) {
        return vec3<f32>(0.0);
    }
    return v / len;
}

/// Smooth falloff: 1 at the centre, 0 at the radius and beyond.
fn falloff(t: f32) -> f32 {
    let left = clamp(1.0 - t, 0.0, 1.0);
    return left * left;
}

/// Largest velocity one substep may gain from a force, in metres per second.
const MAX_ADDED: f32 = 1.5;

/// Weight of the force at `point`, 0 outside its box and 1 in its core.
fn box_weight(point: vec3<f32>) -> f32 {
    let f = u.force;
    let half = max(f.size.xyz * 0.5, vec3<f32>(1.0e-4));
    let t = abs(point - f.centre.xyz) / half;
    // `falloff` 0 is a hard box, 1 fades from the centre out.
    let soft = max(f.size.w * 0.5, 1.0e-4);
    var w = 1.0;
    if (t.x > 1.0 || t.y > 1.0 || t.z > 1.0) {
        return 0.0;
    }
    for (var i = 0; i < 3; i = i + 1) {
        let edge = clamp((t[i] - (1.0 - soft)) / soft, 0.0, 1.0);
        w = w * (1.0 - edge * edge);
    }
    return w;
}

/// Acceleration in metres per second squared at `point`, in metres.
fn acceleration(point: vec3<f32>) -> vec3<f32> {
    let f = u.force;
    let weight = box_weight(point);
    if (weight <= 0.0) {
        return vec3<f32>(0.0);
    }
    if (f.kind == 1u) {
        return safe_normal(f.axis.xyz) * (f.strength * weight);
    }
    if (f.kind == 2u) {
        let axis = safe_normal(f.axis.xyz);
        let d = point - f.centre.xyz;
        let radial = d - axis * dot(d, axis);
        let swirl = falloff(length(radial) / max(f.radius, 1.0e-4)) * weight;
        let tangential = safe_normal(cross(axis, radial)) * f.strength * swirl;
        // `pull` is signed: negative pulls toward the axis, positive pushes out,
        // so `pull` scales the outward radial direction once.
        let radial_force = safe_normal(radial) * f.strength * f.pull * swirl;
        return tangential + radial_force;
    }
    if (f.kind == 3u) {
        // Drag damps the velocity in `apply_force`; it adds no acceleration.
        return vec3<f32>(0.0);
    }
    let noise = noise_direction(point, f.scale, f.octaves, f.time, f.speed, f.seed);
    return noise * (f.strength * weight);
}

fn load_cell(t: texture_3d<f32>, cell: vec3<i32>, hi: vec3<i32>) -> f32 {
    return textureLoad(t, clamp(cell, vec3<i32>(0), hi), 0).x;
}

/// Reads a scalar field texture at a fractional cell coordinate, clamped.
fn sample_scalar(t: texture_3d<f32>, at: vec3<f32>) -> f32 {
    let hi = vec3<i32>(vec3<u32>(u.grid.nx, u.grid.ny, u.grid.nz)) - vec3<i32>(1);
    let base = vec3<i32>(floor(at));
    let f = fract(at);
    let c000 = load_cell(t, base, hi);
    let c100 = load_cell(t, base + vec3<i32>(1, 0, 0), hi);
    let c010 = load_cell(t, base + vec3<i32>(0, 1, 0), hi);
    let c110 = load_cell(t, base + vec3<i32>(1, 1, 0), hi);
    let c001 = load_cell(t, base + vec3<i32>(0, 0, 1), hi);
    let c101 = load_cell(t, base + vec3<i32>(1, 0, 1), hi);
    let c011 = load_cell(t, base + vec3<i32>(0, 1, 1), hi);
    let c111 = load_cell(t, base + vec3<i32>(1, 1, 1), hi);
    let x00 = mix(c000, c100, f.x);
    let x10 = mix(c010, c110, f.x);
    let x01 = mix(c001, c101, f.x);
    let x11 = mix(c011, c111, f.x);
    return mix(mix(x00, x10, f.y), mix(x01, x11, f.y), f.z);
}

/// How far the force carries a scalar, in cells, and how strongly.
fn transport(v: vec3<f32>) -> vec4<f32> {
    let steps = v * (u.force.dt / max(u.force.cell, 1.0e-6));
    return vec4<f32>(steps, clamp(length(steps), 0.0, 1.0));
}

@compute @workgroup_size(8, 8, 2)
fn apply_force(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.grid.nx || gid.y >= u.grid.ny || gid.z >= u.grid.nz) {
        return;
    }
    let f = u.force;
    if (f.mask == 0u) {
        return;
    }
    let i = gid.x + u.grid.nx * (gid.y + u.grid.ny * gid.z);
    let size = vec3<f32>(f32(u.grid.nx), f32(u.grid.ny), f32(u.grid.nz));
    let point = (vec3<f32>(gid) + vec3<f32>(0.5) - size * 0.5) * f.cell;
    var v = vec3<f32>(vx[i], vy[i], vz[i]);

    if (f.kind == 3u) {
        // Drag: damp the velocity inside the box, never add to it.
        let weight = box_weight(point);
        let damp = 1.0 / (1.0 + max(f.strength, 0.0) * f.dt * weight);
        v = v * damp;
        if (has_bit(f.mask, MASK_VX)) {
            vx[i] = v.x;
        }
        if (has_bit(f.mask, MASK_VY)) {
            vy[i] = v.y;
        }
        if (has_bit(f.mask, MASK_VZ)) {
            vz[i] = v.z;
        }
        return;
    }

    var a = acceleration(point) * f.dt;
    let added = length(a);
    if (added > MAX_ADDED) {
        a = a * (MAX_ADDED / added);
    }
    if (has_bit(f.mask, MASK_VX)) {
        v.x = v.x + a.x;
        vx[i] = v.x;
    }
    if (has_bit(f.mask, MASK_VY)) {
        v.y = v.y + a.y;
        vy[i] = v.y;
    }
    if (has_bit(f.mask, MASK_VZ)) {
        v.z = v.z + a.z;
        vz[i] = v.z;
    }

    // The force carries the scalars even when it touches no velocity channel.
    let push = transport(v + a);
    if (push.w > 0.0) {
        let back = vec3<f32>(gid) - push.xyz;
        if (has_bit(f.mask, MASK_DENSITY)) {
            rho[i] = mix(rho[i], sample_scalar(density_tex, back), push.w);
        }
        if (has_bit(f.mask, MASK_TEMPERATURE)) {
            temp[i] = mix(temp[i], sample_scalar(temperature_tex, back), push.w);
        }
    }
}
