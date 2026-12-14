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
    light_pos: array<vec4<f32>, 8>,
    // colour.xyz, strength
    light_color: array<vec4<f32>, 8>,
    // kelvin, r, g, b
    ramp: array<vec4<f32>, 4>,
    // pass id, velocity scale, pressure scale, unused
    pass_info: vec4<f32>,
    // isosurface threshold, shaded light gain, ramp source, ramp scale
    pass_extra: vec4<f32>,
    // key light colour, strength
    key: vec4<f32>,
    // ambient light colour, strength
    ambient: vec4<f32>,
    // sky top colour, strength
    sky_top: vec4<f32>,
    // sky horizon colour, grain
    sky_horizon: vec4<f32>,
    // sky bottom colour, stars
    sky_bottom: vec4<f32>,
    // ground on, height, roughness, soft edge
    ground: vec4<f32>,
    // ground colour, receives shadows
    ground_color: vec4<f32>,
    // shade albedo, march steps
    shade_color: vec4<f32>,
    // scatter, shadow density, emission scale, shade on
    shade: vec4<f32>,
    // jitter on, unused, unused, unused
    shade_extra: vec4<f32>,
    // blur radius in cells, blur passes, blur on, unused
    blur: vec4<f32>,
    // remap low, remap high, remap curve, remap clamp
    remap: vec4<f32>,
    // volume position, transform on
    xform_pos: vec4<f32>,
    // volume rotation in radians, unused
    xform_rot: vec4<f32>,
    // volume scale, unused
    xform_scale: vec4<f32>,
    // emission ramp on, source (0 temperature, 1 density), unused, unused
    emit: vec4<f32>,
    // r, g, b, position
    emit_colour: array<vec4<f32>, 4>,
};

// True runs the light march, so the smoke casts shadows on itself.
fn look_shadows_on() -> bool {
    return look.dof.z > 0.5;
}

// How dark the shadow side goes, 0 for no shadow und 1 for the full march.
fn look_shadow_strength() -> f32 {
    return clamp(look.dof.w, 0.0, 1.0);
}

// True lets the smoke shadow the smoke inside the volume.
fn look_self_shadow_on() -> bool {
    return look.shade_extra.y > 0.5;
}

// How dark the self shadow goes.
fn look_self_shadow_strength() -> f32 {
    return clamp(look.shade_extra.z, 0.0, 1.0);
}

// Extra absorption per metre on the light march.
fn look_absorption() -> f32 {
    return max(look.shade_extra.w, 0.0);
}

// True lets the smoke scatter the key light.
fn look_scatter_on() -> bool {
    return look.xform_rot.w > 0.5;
}

// Multiplier on the scattered light of a sample.
fn look_scatter_amount() -> f32 {
    return max(look.xform_scale.w, 0.0);
}

// Moves a shading term towards one by `strength`. A strength of one keeps the
// value exactly as the march left it.
fn look_towards_one(term: f32, strength: f32) -> f32 {
    let amount = clamp(strength, 0.0, 1.0);
    if (amount < 1.0) {
        return 1.0 + (term - 1.0) * amount;
    }
    return term;
}

// The light a sample of the smoke keeps after the march: the smoke shadowing
// itself. One means no self shadow.
fn look_shade_shadow(term: f32) -> f32 {
    if (!look_self_shadow_on()) {
        return 1.0;
    }
    return look_towards_one(term, look_self_shadow_strength());
}

// How much of the ground shadow the floor keeps. One means no shadow.
fn look_ground_shadow(term: f32) -> f32 {
    if (!look_shadows_on()) {
        return 1.0;
    }
    return look_towards_one(clamp(term, 0.0, 1.0), look_shadow_strength());
}

// The multiplier on the scattered light of one sample.
fn look_scatter_gain() -> f32 {
    if (!look_scatter_on()) {
        return 0.0;
    }
    return look_scatter_amount();
}

// Steps of the short light march, or `fallback` when the row is on auto.
fn look_light_steps(fallback: f32) -> f32 {
    let picked = look.pass_info.w;
    if (picked < 1.0) {
        return fallback;
    }
    return clamp(picked, 2.0, 256.0);
}

// True colours the emission with the emission ramp.
fn look_emission_ramp_on() -> bool {
    return look.emit.x > 0.5;
}

// The emission ramp at `position`, 0 at the first stop and 1 at the last.
fn look_emission_ramp(position: f32) -> vec3<f32> {
    var colour = look.emit_colour[0].rgb;
    for (var i = 1u; i < 4u; i = i + 1u) {
        let point = look.emit_colour[i];
        let previous = look.emit_colour[i - 1u].w;
        let span = max(point.w - previous, 1.0e-5);
        let t = clamp((position - previous) / span, 0.0, 1.0);
        colour = colour + (point.rgb - colour) * t;
    }
    return colour;
}

// What the emission ramp reads at a sample.
fn look_emission_position(temperature: f32, density: f32) -> f32 {
    if (look.emit.y > 0.5) {
        return clamp(density, 0.0, 1.0);
    }
    return clamp(temperature / 4.0, 0.0, 1.0);
}

// True when a Blur node is wired.
fn look_blur_on() -> bool {
    return look.blur.z > 0.5 && look.blur.x > 0.0;
}

// True when a Remap node is wired.
fn look_remap_on() -> bool {
    return look.remap.w > 0.5;
}

// The density after the remap: below the low level it goes to zero, at the
// high level it stays as it is, and the curve leans towards the dense end.
fn look_remap(density: f32) -> f32 {
    if (!look_remap_on()) {
        return density;
    }
    let span = max(look.remap.y - look.remap.x, 1.0e-4);
    var value = (density - look.remap.x) / span;
    if (look.blur.w > 0.5) {
        value = clamp(value, 0.0, 1.0);
    }
    return pow(max(value, 0.0), max(look.remap.z, 0.05));
}

// The point in the volume's own space, after the transform is undone.
fn look_volume_point(position: vec3<f32>) -> vec3<f32> {
    if (look.xform_pos.w <= 0.5) {
        return position;
    }
    var point = (position - look.xform_pos.xyz) / look.xform_scale.xyz;
    let turn = look.xform_rot.xyz;
    // Undo the turn in the reverse order it was applied.
    var out = point;
    let cz = cos(-turn.z);
    let sz = sin(-turn.z);
    out = vec3<f32>(out.x * cz - out.y * sz, out.x * sz + out.y * cz, out.z);
    let cy = cos(-turn.y);
    let sy = sin(-turn.y);
    out = vec3<f32>(out.x * cy + out.z * sy, out.y, -out.x * sy + out.z * cy);
    let cx = cos(-turn.x);
    let sx = sin(-turn.x);
    out = vec3<f32>(out.x, out.y * cx - out.z * sx, out.y * sx + out.z * cx);
    return out;
}

// True when a Volume Shade node is wired.
fn look_shade_on() -> bool {
    return look.shade.w > 0.5;
}

// The colour the smoke scatters.
fn look_albedo() -> vec3<f32> {
    return select(vec3<f32>(0.66, 0.68, 0.72), look.shade_color.rgb, look_shade_on());
}

// How much light the smoke scatters back.
fn look_scatter() -> f32 {
    return select(1.0, look.shade.x, look_shade_on());
}

// How dark the shadow side goes.
fn look_shadow_density() -> f32 {
    return select(1.0, look.shade.y, look_shade_on());
}

// A multiplier on the fire the volume gives off.
fn look_emission_scale() -> f32 {
    return select(1.0, look.shade.z, look_shade_on());
}

// Off gives a steady march, on staggers the first step per pixel.
fn look_jitter() -> bool {
    return !look_shade_on() || look.shade_extra.x > 0.5;
}

// The light that comes from every side, colour included.
fn look_ambient() -> vec3<f32> {
    return look.ambient.rgb * max(look.ambient.a, 0.0);
}

// The key light, colour included.
fn look_key() -> vec3<f32> {
    return look.key.rgb * max(look.key.a, 0.0);
}

// A cheap direction hash, so the sky grain has no seam.
fn sky_hash(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q = q + vec3<f32>(dot(q, q.yzx + 33.33));
    return fract((q.x + q.y) * q.z);
}

// The sky node: a three stop vertical gradient with grain and stars.
fn look_sky(direction: vec3<f32>, row: f32, horizon: f32) -> vec3<f32> {
    // The ray only says which half of the sky it sees: the gradient runs down
    // the frame, so the top colour always sits at the top of the picture and
    // the horizon colour always sits on the line where the ground meets the
    // sky, whenever the camera points.
    // When the eye looks steeply up or down the real horizon leaves the frame.
    // It is held between a third and three quarters of the way down then, so the
    // frame still shows the top colour at the top, the horizon colour on a line
    // across it and the bottom colour below.
    let line = clamp(horizon, 0.35, 0.75);
    let up_span = max(line, 1.0e-3);
    let down_span = max(1.0 - line, 1.0e-3);
    let above = clamp((line - row) / up_span, 0.0, 1.0);
    let below = clamp((row - line) / down_span, 0.0, 1.0);
    var color = mix(look.sky_horizon.rgb, look.sky_top.rgb, pow(above, 0.8));
    color = mix(color, look.sky_bottom.rgb, pow(below, 0.8));
    let grain = look.sky_horizon.w;
    if (grain > 0.0) {
        let cell = floor(normalize(direction) * 260.0);
        let shift = (sky_hash(cell) - 0.5) * grain;
        color = max(color + vec3<f32>(shift), vec3<f32>(0.0));
    }
    let stars = look.sky_bottom.w;
    if (stars > 0.0 && above > 0.02) {
        let cell = floor(normalize(direction) * 520.0);
        let pick = sky_hash(cell);
        if (pick > 1.0 - stars * 0.02) {
            let bright = (pick - (1.0 - stars * 0.02)) / max(stars * 0.02, 1.0e-5);
            color = color + vec3<f32>(0.85, 0.88, 1.0) * bright * 2.0;
        }
    }
    return color * max(look.sky_top.w, 0.0);
}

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
    for (var i = 0u; i < 8u; i = i + 1u) {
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
