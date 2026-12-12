//! A small frontal raymarch over the solved volume.

use openember_core::Volume;
use openember_look::BlackbodyRamp;

use crate::volume::{Raw, sample};

pub(crate) const WIDTH: usize = 1280;
pub(crate) const HEIGHT: usize = 720;
const STEPS: usize = 220;

/// One frontal raymarch with the ramp applied to temperature.
///
/// `copies` holds world offsets of the same volume, so a shot can show a near
/// plume and a far one at once.
pub(crate) fn raymarch(
    volume: &Volume,
    ramp: &BlackbodyRamp,
    gain: f32,
    copies: &[[f32; 3]],
) -> Raw {
    let mut hdr = vec![[0.0f32; 3]; WIDTH * HEIGHT];
    let mut depth = vec![0.0f32; WIDTH * HEIGHT];
    let mut world = vec![None; WIDTH * HEIGHT];
    let eye = [0.0f32, 0.10, -2.50];
    let step = 4.2 / STEPS as f32;
    for y in 0..HEIGHT {
        let v = 1.0 - 2.0 * (y as f32 + 0.5) / HEIGHT as f32;
        for x in 0..WIDTH {
            let u = 2.0 * (x as f32 + 0.5) / WIDTH as f32 - 1.0;
            let dir = [u * 0.62, v * 0.62, 1.0];
            let mut radiance = [0.0f32; 3];
            let mut transmittance = 1.0f32;
            let mut first: Option<[f32; 3]> = None;
            let mut t = 0.60;
            for _ in 0..STEPS {
                let point = [
                    eye[0] + dir[0] * t,
                    eye[1] + dir[1] * t,
                    eye[2] + dir[2] * t,
                ];
                let mut density = 0.0f32;
                let mut heat = 0.0f32;
                for offset in copies {
                    let sample_point = [
                        point[0] - offset[0],
                        point[1] - offset[1],
                        point[2] - offset[2],
                    ];
                    let d = sample(&volume.density, sample_point).max(0.0);
                    density = density.max(d);
                    if d > 0.0 {
                        heat = heat.max(sample(&volume.temperature, sample_point).max(0.0));
                    }
                }
                if density > 0.04 && first.is_none() {
                    first = Some(point);
                    depth[y * WIDTH + x] = t;
                }
                if density > 0.0 {
                    let colour = ramp.sample(300.0 + heat * 620.0);
                    let emitted = density * step * gain;
                    for channel in 0..3 {
                        radiance[channel] += colour[channel] * emitted * transmittance;
                    }
                    transmittance *= (-density * step * 2.6).exp();
                }
                if transmittance < 0.01 {
                    break;
                }
                t += step;
            }
            let index = y * WIDTH + x;
            hdr[index] = radiance;
            world[index] = first;
            if first.is_none() {
                depth[index] = t * 1.6;
            }
        }
    }
    Raw { hdr, depth, world }
}
