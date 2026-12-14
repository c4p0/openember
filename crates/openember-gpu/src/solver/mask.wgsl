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
@group(1) @binding(38) var<storage, read> factor: array<f32>;


/// Where a global cell sits in the bound slab, or in the two-cell halo at a
/// seam. A slab depth of zero means the whole grid is bound.
fn cell_address(global: u32) -> u32 {
    let plane = u.nx * u.ny;
    let depth = select(u.nz, u.slab_depth, u.slab_depth > 0u);
    let z = global / plane;
    let in_plane = global - z * plane;
    if (z >= u.slab_start && z < u.slab_start + depth) {
        return (z - u.slab_start) * plane + in_plane;
    }
    let body = depth * plane;
    if (z < u.slab_start) {
        return body + (u.slab_start - 1u - z) * plane + in_plane;
    }
    return body + 2u * plane + (z - u.slab_start - depth) * plane + in_plane;
}

@compute @workgroup_size(8, 8, 2)
fn apply_masks(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny) {
        return;
    }
    // The dispatch covers one slab's planes; the seam plan maps the global
    // cell into the bound slab and its halo.
    let depth = select(u.nz, u.slab_depth, u.slab_depth > 0u);
    if (gid.z >= depth) {
        return;
    }
    let z = gid.z + u.slab_start;
    let i = gid.x + u.nx * (gid.y + u.ny * z);
    // The factor slab holds this slab's cells only.
    let local = i - u.slab_start * u.nx * u.ny;
    let f = clamp(factor[local], 0.0, 1.0);

    if ((u.channels & 1u) != 0u) {
        rho[cell_address(i)] = rho[cell_address(i)] * f;
    }
    if ((u.channels & 2u) != 0u) {
        temp[cell_address(i)] = temp[cell_address(i)] * f;
    }
    if ((u.channels & 4u) != 0u) {
        vx[cell_address(i)] = vx[cell_address(i)] * f;
    }
    if ((u.channels & 8u) != 0u) {
        vy[cell_address(i)] = vy[cell_address(i)] * f;
    }
    if ((u.channels & 16u) != 0u) {
        vz[cell_address(i)] = vz[cell_address(i)] * f;
    }
}
