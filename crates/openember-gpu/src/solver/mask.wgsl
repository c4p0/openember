//! Multiplies the live fields by one per-cell mask.
//!
//! `factor` holds one value per cell, row-major with x fastest, the same order
//! as the solver's own fields. Each channel bit picks what the mask touches:
//! 1 density, 2 temperature, 4 velocity x, 8 velocity y, 16 velocity z.

struct Uniforms {
    nx: u32,
    ny: u32,
    nz: u32,
    channels: u32,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

@group(1) @binding(12) var<storage, read_write> vx: array<f32>;
@group(1) @binding(13) var<storage, read_write> vy: array<f32>;
@group(1) @binding(14) var<storage, read_write> vz: array<f32>;
@group(1) @binding(15) var<storage, read_write> rho: array<f32>;
@group(1) @binding(16) var<storage, read_write> temp: array<f32>;
@group(1) @binding(38) var<storage, read> factor: array<f32>;

@compute @workgroup_size(8, 8, 2)
fn apply_masks(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let f = clamp(factor[i], 0.0, 1.0);

    if ((u.channels & 1u) != 0u) {
        rho[i] = rho[i] * f;
    }
    if ((u.channels & 2u) != 0u) {
        temp[i] = temp[i] * f;
    }
    if ((u.channels & 4u) != 0u) {
        vx[i] = vx[i] * f;
    }
    if ((u.channels & 8u) != 0u) {
        vy[i] = vy[i] * f;
    }
    if ((u.channels & 16u) != 0u) {
        vz[i] = vz[i] * f;
    }
}
