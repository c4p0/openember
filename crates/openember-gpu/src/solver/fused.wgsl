// Fused passes for a grid held in one buffer a field.
//
// This file is joined to `passes.wgsl` and uses its uniforms, bindings and
// samplers. Each pass does the work of two or three passes of the slab path
// with the same expressions in the same order, reading one set of fields and
// writing the other, so the step needs no field copies. The passes bind up to
// ten storage buffers, which is over the WebGPU default of eight.

@group(1) @binding(37) var<storage, read> curl_mag_ro: array<f32>;

// `advect_velocity_fuel_clamped`, then `forces`.
@compute @workgroup_size(8, 8, 2)
fn advect_velocity_forces(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let v = vec3<f32>(vx_src[i], vy_src[i], vz_src[i]);
    let back = vec3<f32>(f32(gid.x), f32(gid.y), f32(gid.z)) - v * u.k;
    var result = vec3<f32>(0.0);
    if (u.mac != 0u) {
        let first = sample_velocity_limited(back);
        let rewind = back + first.value * u.k;
        let second = sample_velocity(rewind);
        result = clamp(first.value + 0.5 * (v - second), first.low, first.high);
        let fuel_first = sample_fuel_limited(back);
        let fuel_second = sample_fuel(rewind);
        fuel_dst[i] = clamp(
            fuel_first.value + 0.5 * (fuel_src[i] - fuel_second),
            fuel_first.low,
            fuel_first.high,
        );
    } else {
        let sampled = sample_velocity_fuel(back);
        result = sampled.xyz;
        fuel_dst[i] = sampled.w;
    }
    result = clamp_velocity_edges(gid, result);

    let heat = max(temp_ro[i] - u.ambient, 0.0);
    let ragged = hash01(gid.x / 2u, gid.y / 2u, gid.z / 2u, u.seed);
    let lift = u.buoyancy * (temp_ro[i] - u.ambient) * u.dt
        + u.buoyancy * 0.18 * (ragged - 0.5) * min(heat, 4.0) * u.dt;
    let gravity = (u.gravity + vec3<f32>(u.wind_x, u.wind_y, u.wind_z)) * u.dt;
    vx_dst[i] = result.x + gravity.x;
    vy_dst[i] = result.y + (gravity.y + lift);
    vz_dst[i] = result.z + gravity.z;
}

// The curl of the source velocity at one cell, as `curl` finds it.
fn source_curl(gid: vec3<u32>, i: u32) -> vec3<f32> {
    let scale = 1.0 / u.cell_size;
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let xd = select(scale, 0.5 * scale, gid.x > 0u && gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let yp = select(i, i + u.nx, gid.y + 1u < u.ny);
    let yd = select(scale, 0.5 * scale, gid.y > 0u && gid.y + 1u < u.ny);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    let zd = select(scale, 0.5 * scale, gid.z > 0u && gid.z + 1u < u.nz);

    let dudy = (vx_src[yp] - vx_src[ym]) * yd;
    let dudz = (vx_src[zp] - vx_src[zm]) * zd;
    let dvdx = (vy_src[xp] - vy_src[xm]) * xd;
    let dvdz = (vy_src[zp] - vy_src[zm]) * zd;
    let dwdx = (vz_src[xp] - vz_src[xm]) * xd;
    let dwdy = (vz_src[yp] - vz_src[ym]) * yd;
    return vec3<f32>(dwdy - dvdz, dudz - dwdx, dvdx - dudy);
}

// `curl`, keeping only the magnitude. The next pass needs the magnitude of its
// neighbours, and finds the curl of its own cell again from the velocity it
// reads anyway, so three fields are neither written nor read back.
@compute @workgroup_size(8, 8, 2)
fn curl_magnitude(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let omega = source_curl(gid, i);
    curl_mag[i] = sqrt(omega.x * omega.x + omega.y * omega.y + omega.z * omega.z);
}

// `vorticity_confinement`, then `turbulence_clamped` or `boundaries`.
@compute @workgroup_size(8, 8, 2)
fn confine_and_stir(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    var v = vec3<f32>(vx_src[i], vy_src[i], vz_src[i]);

    if (u.vorticity != 0.0 || u.confinement != 0.0) {
        let scale = 1.0 / u.cell_size;
        let xm = select(i, i - 1u, gid.x > 0u);
        let xp = select(i, i + 1u, gid.x + 1u < u.nx);
        let xd = select(1.0, 0.5, gid.x > 0u && gid.x + 1u < u.nx);
        let ym = select(i, i - u.nx, gid.y > 0u);
        let yp = select(i, i + u.nx, gid.y + 1u < u.ny);
        let yd = select(1.0, 0.5, gid.y > 0u && gid.y + 1u < u.ny);
        let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
        let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
        let zd = select(1.0, 0.5, gid.z > 0u && gid.z + 1u < u.nz);
        let gradient = vec3<f32>(
            (curl_mag_ro[xp] - curl_mag_ro[xm]) * xd * scale,
            (curl_mag_ro[yp] - curl_mag_ro[ym]) * yd * scale,
            (curl_mag_ro[zp] - curl_mag_ro[zm]) * zd * scale,
        );
        let length = sqrt(
            gradient.x * gradient.x + gradient.y * gradient.y + gradient.z * gradient.z,
        );
        if (length >= 1.0e-6 && is_finite_value(length)) {
            let normal = gradient / length;
            let base = cross(normal, source_curl(gid, i));
            if (u.vorticity != 0.0) {
                let gain = u.vorticity * u.cell_size * u.dt;
                v = v + base * gain;
            }
            if (u.confinement != 0.0) {
                let gain = u.confinement * u.cell_size * u.dt;
                v = v + base * gain;
            }
        }
    }

    if (u.turbulence != 0.0) {
        let gain = u.turbulence * u.dt;
        let x = f32(gid.x);
        let y = f32(gid.y);
        let z = f32(gid.z);
        let h = (y + 0.5) / max(f32(u.ny), 1.0);
        let twist = 1.65 * h * sin(u.time * 0.55 + h * 4.2 + x * 0.04 + z * 0.04);
        let c = cos(twist);
        let s = sin(twist);
        let cross = 0.72 * h * sin(u.time * 0.34 + y * 0.11);
        let nx0 = noise_x[i];
        let ny0 = noise_y[i];
        let nz0 = noise_z[i];
        let sx = nx0 * c - nz0 * s + cross * ny0;
        let sy = ny0 + 0.25 * h * s * nx0;
        let sz = nx0 * s + nz0 * c - cross * ny0;
        v = v + vec3<f32>(sx, sy, sz) * gain;
    }

    v = clamp_velocity_edges(gid, v);
    vx_dst[i] = v.x;
    vy_dst[i] = v.y;
    vz_dst[i] = v.z;
}

// `gradient_scalars`, taking the advected scalars from the source fields.
@compute @workgroup_size(8, 8, 2)
fn gradient_scalars_from(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let velocity = project_velocity(gid, i, i);
    let settled = settle_scalars(gid, velocity, rho_src[i], temp_src[i], fuel_src[i]);
    vx[i] = settled.velocity.x;
    vy[i] = settled.velocity.y;
    vz[i] = settled.velocity.z;
    rho_dst[i] = settled.density;
    temp_dst[i] = settled.heat;
    fuel_dst[i] = settled.fuel;
}
