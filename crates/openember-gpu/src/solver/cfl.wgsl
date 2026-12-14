// One reduction pass for the CFL substep count. The largest positive speed
// is the largest f32 bit pattern, so atomicMax on u32 is enough.
//
// The struct matches `Uniforms` in `passes.wgsl` field for field, so the same
// uniform buffer serves this pass. A grid cut into slabs runs this pass once a
// slab, and each slab reads its own cells through `slab_address`.

struct Uniforms {
    nx: u32,
    ny: u32,
    nz: u32,
    mac: u32,
    cell_size: f32,
    dt: f32,
    k: f32,
    buoyancy: f32,
    vorticity: f32,
    cooling: f32,
    ambient: f32,
    density_dissipation: f32,
    velocity_damping: f32,
    ignition: f32,
    turbulence: f32,
    emit_noise: f32,
    gravity: vec3<f32>,
    emit_heat: f32,
    burner_holes: u32,
    burner_spacing: f32,
    emit_phase: u32,
    confinement: f32,
    seed: u32,
    origin_x: f32,
    origin_y: f32,
    origin_z: f32,
    origin_axis: f32,
    emit_radius: f32,
    slab_start_z: u32,
    slab_depth_z: u32,
    pad2: f32,
    pad3: f32,
    pad4: f32,
    pad5: f32,
    pad6: f32,
    wind_x: f32,
    wind_y: f32,
    wind_z: f32,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

@group(1) @binding(0) var<storage, read> vx: array<f32>;
@group(1) @binding(1) var<storage, read> vy: array<f32>;
@group(1) @binding(2) var<storage, read> vz: array<f32>;
@group(1) @binding(3) var<storage, read_write> max_speed: array<atomic<u32>>;

// The address of a cell inside the bound slab. A grid in one slab gets its own
// flat index back.
fn slab_address(global: u32) -> u32 {
    let plane = u.nx * u.ny;
    let depth = select(u.nz, u.slab_depth_z, u.slab_depth_z > 0u);
    let z = global / plane;
    let in_plane = global - z * plane;
    if (z >= u.slab_start_z && z < u.slab_start_z + depth) {
        return (z - u.slab_start_z) * plane + in_plane;
    }
    let body = depth * plane;
    if (z < u.slab_start_z) {
        return body + (u.slab_start_z - 1u - z) * plane + in_plane;
    }
    return body + 2u * plane + (z - u.slab_start_z - depth) * plane + in_plane;
}

// True when a plane belongs to the slab this dispatch was handed.
fn in_slab(z: u32) -> bool {
    let depth = select(u.nz, u.slab_depth_z, u.slab_depth_z > 0u);
    return z >= u.slab_start_z && z < u.slab_start_z + depth;
}

@compute @workgroup_size(8, 8, 2)
fn max_speed_pass(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = slab_address(gid.x + u.nx * (gid.y + u.ny * gid.z));
    let speed = sqrt(vx[i] * vx[i] + vy[i] * vy[i] + vz[i] * vz[i]);
    if (speed > 0.0 && speed < 3.402823e38) {
        atomicMax(&max_speed[0], bitcast<u32>(speed));
    }
}
