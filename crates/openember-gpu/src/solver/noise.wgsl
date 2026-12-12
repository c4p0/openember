//! Value noise for the force passes.
//!
//! The functions take every value they need as an argument, so this file can
//! be pasted in front of any pass. It is joined with `force.wgsl` at runtime.

fn hash_value(p: vec3<i32>, seed: u32) -> f32 {
    var h = bitcast<u32>(p.x) * 374761393u
        + bitcast<u32>(p.y) * 668265263u
        + bitcast<u32>(p.z) * 2147483647u
        + seed * 97463448u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return f32(h & 0xffffffu) / 16777215.0;
}

/// Trilinear value noise in the range 0 to 1.
fn value_noise(p: vec3<f32>, seed: u32) -> f32 {
    let base = vec3<i32>(floor(p));
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let c000 = hash_value(base, seed);
    let c100 = hash_value(base + vec3<i32>(1, 0, 0), seed);
    let c010 = hash_value(base + vec3<i32>(0, 1, 0), seed);
    let c110 = hash_value(base + vec3<i32>(1, 1, 0), seed);
    let c001 = hash_value(base + vec3<i32>(0, 0, 1), seed);
    let c101 = hash_value(base + vec3<i32>(1, 0, 1), seed);
    let c011 = hash_value(base + vec3<i32>(0, 1, 1), seed);
    let c111 = hash_value(base + vec3<i32>(1, 1, 1), seed);
    let x00 = mix(c000, c100, w.x);
    let x10 = mix(c010, c110, w.x);
    let x01 = mix(c001, c101, w.x);
    let x11 = mix(c011, c111, w.x);
    let y0 = mix(x00, x10, w.y);
    let y1 = mix(x01, x11, w.y);
    return mix(y0, y1, w.z);
}

/// A three-channel noise vector in the range -1 to 1, with `octaves` octaves.
fn noise_direction(
    point: vec3<f32>,
    scale: f32,
    octaves_in: u32,
    time: f32,
    speed: f32,
    seed: u32,
) -> vec3<f32> {
    let span = max(scale, 1.0e-4);
    let octaves = clamp(octaves_in, 1u, 4u);
    var sum = vec3<f32>(0.0);
    var amplitude = 1.0;
    var frequency = 1.0;
    var total = 0.0;
    for (var o = 0u; o < octaves; o = o + 1u) {
        let p = point * (frequency / span) + vec3<f32>(time * speed);
        let channel = vec3<f32>(
            value_noise(p, seed),
            value_noise(p + vec3<f32>(31.7, 0.0, 0.0), seed + 7u),
            value_noise(p + vec3<f32>(0.0, 57.3, 0.0), seed + 13u),
        );
        sum = sum + (channel * 2.0 - vec3<f32>(1.0)) * amplitude;
        total = total + amplitude;
        amplitude = amplitude * 0.5;
        frequency = frequency * 2.0;
    }
    if (total <= 0.0) {
        return vec3<f32>(0.0);
    }
    return safe_normal(sum / total);
}
