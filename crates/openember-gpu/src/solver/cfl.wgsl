// One reduction pass for the CFL substep count. The largest positive speed
// is the largest f32 bit pattern, so atomicMax on u32 is enough.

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
};

@group(0) @binding(0) var<uniform> u: Uniforms;

@group(1) @binding(0) var<storage, read> vx: array<f32>;
@group(1) @binding(1) var<storage, read> vy: array<f32>;
@group(1) @binding(2) var<storage, read> vz: array<f32>;
@group(1) @binding(3) var<storage, read_write> max_speed: array<atomic<u32>>;

@compute @workgroup_size(8, 8, 2)
fn max_speed_pass(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let speed = sqrt(vx[i] * vx[i] + vy[i] * vy[i] + vz[i] * vz[i]);
    if (speed > 0.0 && speed < 3.402823e38) {
        atomicMax(&max_speed[0], bitcast<u32>(speed));
    }
}
