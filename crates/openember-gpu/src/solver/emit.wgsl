// Device-side emitter and volume texture copy. The emitter keeps the whole
// live loop on the GPU: no density or temperature array crosses the bus.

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

@group(1) @binding(0) var<storage, read_write> density: array<f32>;
@group(1) @binding(1) var<storage, read_write> temperature: array<f32>;
@group(1) @binding(2) var<storage, read_write> velocity_y: array<f32>;
@group(1) @binding(3) var<storage, read> noise_x: array<f32>;
@group(1) @binding(4) var<storage, read> noise_y: array<f32>;
@group(1) @binding(5) var<storage, read> noise_z: array<f32>;

@group(1) @binding(6) var<storage, read> field_in: array<f32>;
@group(1) @binding(8) var<storage, read_write> age: array<f32>;
@group(1) @binding(7) var field_out: texture_storage_3d<r32float, write>;
// The other three fields of the fused field texture copy.
@group(1) @binding(9) var<storage, read> field_temp_in: array<f32>;
@group(1) @binding(10) var<storage, read> field_fuel_in: array<f32>;
@group(1) @binding(11) var<storage, read> field_age_in: array<f32>;
@group(1) @binding(12) var field_temp_out: texture_storage_3d<r32float, write>;
@group(1) @binding(13) var field_fuel_out: texture_storage_3d<r32float, write>;
@group(1) @binding(14) var field_age_out: texture_storage_3d<r32float, write>;

// Maps a global cell index to its address in the bound slab. A cell in the
// two-cell halo at a seam is sent to the halo planes that follow the slab.
// One slab holds the whole grid, so the index comes back unchanged.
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

// True when a plane belongs to the slab this dispatch was handed. A grid in
// one slab covers every plane, so the test is always true for it.
fn in_slab(z: u32) -> bool {
    let depth = select(u.nz, u.slab_depth_z, u.slab_depth_z > 0u);
    return z >= u.slab_start_z && z < u.slab_start_z + depth;
}

fn hash01(x: u32, y: u32, z: u32, seed: u32) -> f32 {
    var h = (x * 0x8da6b343u) ^ (y * 0xd8163841u) ^ (z * 0xcb1ab31fu) ^ (seed * 0x165667b1u);
    h = h ^ (h >> 15u);
    h = h * 0x2c1b3c6du;
    h = h ^ (h >> 12u);
    return f32(h & 0xffffu) / 65535.0;
}

@compute @workgroup_size(8, 8, 2)
fn emit(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let base = vec3<f32>(u.origin_x, u.origin_y, u.origin_z);
    let side = u32(u.origin_axis) == 1u;
    let depth = select(gid.y, gid.x, side);
    let depth_base = select(base.y, base.x, side);
    if (depth < u32(depth_base) || depth >= u32(depth_base) + 3u) {
        return;
    }
    let u_coord = select(f32(gid.x), f32(gid.y), side);
    let v_coord = f32(gid.z);
    let center = select(vec2<f32>(base.x, base.z), vec2<f32>(base.y, base.z), side);
    let holes = clamp(u.burner_holes, 1u, 12u);
    let cols = u32(ceil(sqrt(f32(holes))));
    let rows = (holes + cols - 1u) / cols;
    let spacing = u.burner_spacing / u.cell_size;
    let radius = max(u.emit_radius / u.cell_size, 1.0);
    let radius_squared = radius * radius;

    var falloff = 0.0;
    var hole = 0u;
    for (var h = 0u; h < holes; h = h + 1u) {
        var du = 0.0;
        var dv = 0.0;
        if (holes == 3u) {
            let angle = f32(h) * 2.0943951;
            du = cos(angle) * spacing * 0.5;
            dv = sin(angle) * spacing * 0.5;
        } else {
            du = (f32(h % cols) - f32(cols - 1u) * 0.5) * spacing;
            dv = (f32(h / cols) - f32(rows - 1u) * 0.5) * spacing;
        }
        let dx = u_coord - (center.x + du);
        let dz = v_coord - (center.y + dv);
        let distance = dx * dx + dz * dz;
        if (distance < radius_squared) {
            falloff = 1.0 - distance / radius_squared;
            hole = h;
            break;
        }
    }
    if (falloff <= 0.0) {
        return;
    }

    let i = slab_address(gid.x + u.nx * (gid.y + u.ny * gid.z));
    let n = noise_x[i] + noise_y[i] + noise_z[i];
    let phase = hash01(gid.x / 2u, gid.y, gid.z / 2u, u.seed + hole * 131u + u.emit_phase * 977u);
    let ragged = hash01(gid.x, gid.y, gid.z, u.seed + hole * 313u + u.emit_phase);
    let jitter = clamp(1.0 + u.emit_noise * n * 1.4 + (phase - 0.5) * 0.6, 0.05, 2.4);
    let strength = clamp(u.emit_heat / 0.9, 0.5, 4.0);
    density[i] = min(2.8, density[i] + 0.7 * falloff * jitter * strength);
    temperature[i] = max(
        temperature[i],
        u.emit_heat * (0.25 + 0.75 * falloff) * max(jitter, 0.3) * (0.75 + 0.5 * ragged),
    );
    // New smoke starts its life here, so its age goes back to zero.
    age[i] = 0.0;
    let lift = select(0.3, 0.02, side) * clamp(u.emit_heat / 1.5, 0.3, 3.0);
    velocity_y[i] = velocity_y[i] + lift * falloff * (0.6 + 0.8 * jitter);
}

@compute @workgroup_size(8, 8, 2)
fn field_to_texture(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    textureStore(field_out, gid, vec4<f32>(field_in[slab_address(i)], 0.0, 0.0, 0.0));
}

// Density, temperature, fuel and age are copied to their volume textures in
// one dispatch: the four reads share the cell address and the four writes
// share the dispatch.
@compute @workgroup_size(8, 8, 2)
fn fields_to_texture(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let address = slab_address(i);
    textureStore(field_out, gid, vec4<f32>(field_in[address], 0.0, 0.0, 0.0));
    textureStore(field_temp_out, gid, vec4<f32>(field_temp_in[address], 0.0, 0.0, 0.0));
    textureStore(field_fuel_out, gid, vec4<f32>(field_fuel_in[address], 0.0, 0.0, 0.0));
    textureStore(field_age_out, gid, vec4<f32>(field_age_in[address], 0.0, 0.0, 0.0));
}
