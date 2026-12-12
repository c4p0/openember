//! Small 3D value noise for source injection. No external crates.

fn hash(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let mut value = seed
        ^ (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ (z as u32).wrapping_mul(0xCB1A_B31F);
    value ^= value >> 13;
    value = value.wrapping_mul(0x5BD1_E995);
    value ^= value >> 15;
    (value & 0xFFFF) as f32 / 65_535.0
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn value_noise(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let x0 = x.floor();
    let y0 = y.floor();
    let z0 = z.floor();
    let tx = smooth(x - x0);
    let ty = smooth(y - y0);
    let tz = smooth(z - z0);
    let (ix, iy, iz) = (x0 as i32, y0 as i32, z0 as i32);
    let c000 = hash(ix, iy, iz, seed);
    let c100 = hash(ix + 1, iy, iz, seed);
    let c010 = hash(ix, iy + 1, iz, seed);
    let c110 = hash(ix + 1, iy + 1, iz, seed);
    let c001 = hash(ix, iy, iz + 1, seed);
    let c101 = hash(ix + 1, iy, iz + 1, seed);
    let c011 = hash(ix, iy + 1, iz + 1, seed);
    let c111 = hash(ix + 1, iy + 1, iz + 1, seed);
    let x00 = c000 + (c100 - c000) * tx;
    let x10 = c010 + (c110 - c010) * tx;
    let x01 = c001 + (c101 - c001) * tx;
    let x11 = c011 + (c111 - c011) * tx;
    let y0v = x00 + (x10 - x00) * ty;
    let y1v = x01 + (x11 - x01) * ty;
    y0v + (y1v - y0v) * tz
}

/// Fractal value noise in 0..1. Callers center it with `* 2 - 1`.
pub fn source_noise(position: [f32; 3], seed: u32) -> f32 {
    let mut amplitude = 0.55;
    let mut total = 0.0;
    let mut weight = 0.0;
    let mut frequency = 1.0;
    for octave in 0..3 {
        total += value_noise(
            position[0] * frequency,
            position[1] * frequency,
            position[2] * frequency,
            seed.wrapping_add(octave * 7919),
        ) * amplitude;
        weight += amplitude;
        amplitude *= 0.5;
        frequency *= 2.1;
    }
    total / weight
}
