//! One box of source cells, held at the source values.
//!
//! Density, temperature and velocity are each pulled towards the target by the
//! per-cell weight, so a steady emitter holds its gas instead of piling it up.
//! The source buffer holds six values per cell, row-major from the low corner
//! of the box: density, temperature, velocity x, y, z and weight.

struct Uniforms {
    nx: u32,
    ny: u32,
    nz: u32,
    pad: u32,
    min: vec4<u32>,
    size: vec4<u32>,
};

/// Values per cell in the source buffer.
const STRIDE: u32 = 6u;

@group(0) @binding(0) var<uniform> u: Uniforms;

@group(1) @binding(12) var<storage, read_write> vx: array<f32>;
@group(1) @binding(13) var<storage, read_write> vy: array<f32>;
@group(1) @binding(14) var<storage, read_write> vz: array<f32>;
@group(1) @binding(15) var<storage, read_write> rho: array<f32>;
@group(1) @binding(16) var<storage, read_write> temp: array<f32>;
@group(1) @binding(36) var<storage, read> source: array<f32>;

@compute @workgroup_size(8, 8, 2)
fn inject_fields(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.size.x || gid.y >= u.size.y || gid.z >= u.size.z) {
        return;
    }
    let cell = u.min.xyz + gid;
    let i = cell.x + u.nx * (cell.y + u.ny * cell.z);
    let s = (gid.x + u.size.x * (gid.y + u.size.y * gid.z)) * STRIDE;

    let w = clamp(source[s + 5u], 0.0, 1.0);
    rho[i] = mix(rho[i], source[s], w);
    temp[i] = mix(temp[i], source[s + 1u], w);
    vx[i] = mix(vx[i], source[s + 2u], w);
    vy[i] = mix(vy[i], source[s + 3u], w);
    vz[i] = mix(vz[i], source[s + 4u], w);
}
