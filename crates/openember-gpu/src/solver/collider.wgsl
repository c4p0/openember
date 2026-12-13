//! Pushes the live fields out of one collider.
//!
//! A solid cell keeps no flow. A free cell that touches a solid feels the
//! surface: the velocity into the solid is reflected by `bounce`, the sliding
//! velocity loses `friction`, and `kill` clears the smoke and heat there.
//! A one-way collider only removes velocity along its axis and clears the
//! scalars when the flow enters.
//!
//! `solid` holds one value per cell, row-major with x fastest, the same order
//! as the solver's own fields. Above 0.5 is solid.

struct Uniforms {
    nx: u32,
    ny: u32,
    nz: u32,
    one_way: u32,
    axis: vec4<f32>,
    // x bounce, y friction, z kill on contact, w gravity.
    feel: vec4<f32>,
    slab_start: u32,
    slab_depth: u32,
    pad0: u32,
    pad1: u32,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

@group(1) @binding(12) var<storage, read_write> vx: array<f32>;
@group(1) @binding(13) var<storage, read_write> vy: array<f32>;
@group(1) @binding(14) var<storage, read_write> vz: array<f32>;
@group(1) @binding(15) var<storage, read_write> rho: array<f32>;
@group(1) @binding(16) var<storage, read_write> temp: array<f32>;
@group(1) @binding(37) var<storage, read> solid: array<f32>;

/// Downward speed one collider pass adds per unit of the gravity row.
const GRAVITY_PER_PASS: f32 = 0.02;


/// Where a solid cell sits in the bound slab: the slab's own planes sit after
/// one halo plane, and the plane just past either end of the slab is the halo.
///
/// The solid buffer holds a low halo plane, the slab's planes, then a high halo
/// plane, so a lookup across a seam reads the neighbouring slab's real cells.
fn solid_address(z_global: u32, in_plane: u32) -> u32 {
    let plane = u.nx * u.ny;
    let depth = select(u.nz, u.slab_depth, u.slab_depth > 0u);
    if (z_global < u.slab_start) {
        return in_plane;
    }
    if (z_global >= u.slab_start + depth) {
        return (depth + 1u) * plane + in_plane;
    }
    return (z_global - u.slab_start + 1u) * plane + in_plane;
}

fn is_solid(x: i32, y: i32, z: i32) -> bool {
    if (x < 0 || y < 0 || z < 0) {
        return false;
    }
    if (u32(x) >= u.nx || u32(y) >= u.ny || u32(z) >= u.nz) {
        return false;
    }
    let in_plane = u32(x) + u.nx * u32(y);
    return solid[solid_address(u32(z), in_plane)] > 0.5;
}

@compute @workgroup_size(8, 8, 2)
fn apply_colliders(@builtin(global_invocation_id) gid: vec3<u32>) {
    // The dispatch covers one slab's planes; the solid buffer holds that slab
    // and its halo planes, while the fields are still whole.
    let depth = select(u.nz, u.slab_depth, u.slab_depth > 0u);
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= depth) {
        return;
    }
    let x = i32(gid.x);
    let y = i32(gid.y);
    let z = i32(gid.z + u.slab_start);
    let i = u32(x) + u.nx * (u32(y) + u.ny * u32(z));
    let at = solid_address(u32(z), u32(x) + u.nx * u32(y));
    if (solid[at] > 0.5) {
        if (u.one_way == 0u) {
            vx[i] = 0.0;
            vy[i] = 0.0;
            vz[i] = 0.0;
            rho[i] = 0.0;
            temp[i] = 0.0;
            return;
        }
        let n = normalize(u.axis.xyz);
        let v = vec3<f32>(vx[i], vy[i], vz[i]);
        let along = dot(v, n);
        if (along > 0.0) {
            let rest = v - n * along;
            vx[i] = rest.x;
            vy[i] = rest.y;
            vz[i] = rest.z;
            rho[i] = 0.0;
            temp[i] = 0.0;
        }
        return;
    }
    // Free cell: look for a solid neighbour and feel its surface.
    var axis = -1;
    var sign = 0.0;
    if (is_solid(x + 1, y, z)) {
        axis = 0; sign = 1.0;
    } else if (is_solid(x - 1, y, z)) {
        axis = 0; sign = -1.0;
    } else if (is_solid(x, y + 1, z)) {
        axis = 1; sign = 1.0;
    } else if (is_solid(x, y - 1, z)) {
        axis = 1; sign = -1.0;
    } else if (is_solid(x, y, z + 1)) {
        axis = 2; sign = 1.0;
    } else if (is_solid(x, y, z - 1)) {
        axis = 2; sign = -1.0;
    } else {
        return;
    }
    let bounce = clamp(u.feel.x, 0.0, 1.0);
    let keep = 1.0 - clamp(u.feel.y, 0.0, 1.0);
    var v = vec3<f32>(vx[i], vy[i], vz[i]);
    // Stop penetration, but let gas reach the wall: the solid cell clears what
    // enters it on the next pass, so the boundary cell must keep the incoming
    // normal flow. A bounce above zero reflects it instead.
    let normal = v[axis] * sign;
    if (normal > 0.0 && bounce > 0.0) {
        v[axis] = -normal * bounce;
    }
    for (var other = 0; other < 3; other = other + 1) {
        if (other != axis) {
            v[other] = v[other] * keep;
        }
    }
    // Gravity on the collider: a downward pull in the cell that touches the
    // surface, so smoke near it sinks. The pull is per collider pass, which is
    // one substep, so it is tuned rather than scaled by `dt`.
    if (u.feel.w > 0.0) {
        v.y = v.y - u.feel.w * GRAVITY_PER_PASS;
    }
    vx[i] = v.x;
    vy[i] = v.y;
    vz[i] = v.z;
    if (u.feel.z > 0.5) {
        rho[i] = 0.0;
        temp[i] = 0.0;
    }
}
