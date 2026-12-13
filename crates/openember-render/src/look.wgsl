//! The graded look, shared by the raymarch and the tone pass.
//!
//! The block is written from `LookSettings::pack`, 19 `vec4`s in this order.

struct Look {
    // enabled, tonemap (0 aces, 1 filmic), background (0 flat, 1 gradient), quality
    flags: vec4<f32>,
    // exposure, gamma, bloom strength, bloom threshold
    grade: vec4<f32>,
    // focus distance, blur amount, unused, unused
    dof: vec4<f32>,
    top: vec4<f32>,
    bottom: vec4<f32>,
    // position.xyz, radius
    light_pos: array<vec4<f32>, 4>,
    // colour.xyz, strength
    light_color: array<vec4<f32>, 4>,
    // kelvin, r, g, b
    ramp: array<vec4<f32>, 4>,
    // pass id, velocity scale, pressure scale, unused
    pass_info: vec4<f32>,
    // isosurface threshold, shaded light gain, ramp source, ramp scale
    pass_extra: vec4<f32>,
};

// The render pass the raymarch writes, see `Pass::id`.
fn pass_id() -> u32 {
    return u32(look.pass_info.x + 0.5);
}

// Full colour speed of the velocity pass; negative means "through the ramp".
fn pass_velocity_scale() -> f32 {
    return look.pass_info.y;
}

// Pressure magnitude that maps to white.
fn pass_pressure_scale() -> f32 {
    return max(look.pass_info.z, 1.0e-4);
}

// Density at which the isosurface pass finds its shell.
fn pass_iso_threshold() -> f32 {
    return max(look.pass_extra.x, 1.0e-4);
}

// Multiplier on the light term of the shaded pass.
fn pass_shade_gain() -> f32 {
    return max(look.pass_extra.y, 0.1);
}

fn look_on() -> bool {
    return look.flags.x > 0.5;
}

// Linear between the control points, clamped at both ends.
fn look_ramp(kelvin: f32) -> vec3<f32> {
    var color = look.ramp[0].yzw;
    var previous = look.ramp[0].x;
    for (var i = 1u; i < 4u; i = i + 1u) {
        let point = look.ramp[i];
        if (point.x > previous) {
            let t = clamp((kelvin - previous) / (point.x - previous), 0.0, 1.0);
            color = mix(color, point.yzw, t);
            previous = point.x;
        }
    }
    return color;
}

// Sum of the point lights at one sample, with a squared falloff to the radius.
fn look_light_at(point: vec3<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var i = 0u; i < 4u; i = i + 1u) {
        let light = look.light_pos[i];
        if (light.w > 0.0) {
            let distance = length(light.xyz - point);
            let falloff = clamp(1.0 - distance / light.w, 0.0, 1.0);
            sum = sum + look.light_color[i].xyz * (look.light_color[i].w * falloff * falloff);
        }
    }
    return sum;
}

fn look_background(direction: vec3<f32>) -> vec3<f32> {
    if (look.flags.z > 0.5) {
        return mix(look.bottom.xyz, look.top.xyz, clamp(direction.y * 0.5 + 0.5, 0.0, 1.0));
    }
    return look.bottom.xyz;
}

// The filmic curve of the tone pass, kept here so both passes agree.
fn look_filmic(color: vec3<f32>) -> vec3<f32> {
    let x = max(color - vec3<f32>(0.004), vec3<f32>(0.0));
    return clamp(
        (x * (6.2 * x + 0.5)) / (x * (6.2 * x + 1.7) + 0.06),
        vec3<f32>(0.0),
        vec3<f32>(1.0),
    );
}
