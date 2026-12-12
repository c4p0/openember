//! Fit the camera to the subject: the box of visible cells, not the whole box.
//!
//! The volume is scanned for the cells that carry density or heat, their
//! bounding box is turned into metres, and the camera is moved to its centre
//! and pulled back until the box spans about 70 % of the frame. All of this is
//! plain maths, so a test can check the projection without a device.

use openember_core::{Grid, Volume};

/// How much of the frame the subject should span.
pub const FILL: f32 = 0.7;
/// Vertical field of view of the renderer, in degrees.
pub const FOV_DEGREES: f32 = 42.0;
/// The eye offset of the default framing, in grid units.
pub const BASE_EYE: [f32; 3] = [0.85, 0.55, 1.05];
/// Density below this share of the peak is treated as clear air.
const PEAK_SHARE: f32 = 0.05;
/// Temperature above this counts as part of a flame.
const HOT: f32 = 0.5;

/// A camera that frames a box: where to look, and how far to pull back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// Point the camera looks at, in metres.
    pub target: [f32; 3],
    /// Camera distance multiplier, the `zoom` of the renderer.
    pub zoom: f32,
}

/// The length of the default eye offset.
pub fn base_length() -> f32 {
    (BASE_EYE[0] * BASE_EYE[0] + BASE_EYE[1] * BASE_EYE[1] + BASE_EYE[2] * BASE_EYE[2]).sqrt()
}

/// The largest side of the volume in metres.
pub fn extent(grid: Grid) -> f32 {
    let [nx, ny, nz] = grid.size;
    nx.max(ny).max(nz).max(1) as f32 * grid.cell_size
}

/// The box of cells that carry density or heat, as a centre and half sizes in
/// metres. None when the volume is empty.
pub fn subject_box(volume: &Volume, grid: Grid) -> Option<([f32; 3], [f32; 3])> {
    let peak = volume
        .density
        .iter()
        .copied()
        .fold(0.0f32, |best, value| best.max(value));
    let floor = peak * PEAK_SHARE;
    let [nx, ny, nz] = grid.size;
    let mut low = [f32::MAX; 3];
    let mut high = [f32::MIN; 3];
    let mut found = false;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let index = (z * ny * nx + y * nx + x) as usize;
                let density = volume.density.get(index).copied().unwrap_or(0.0);
                let heat = volume.temperature.get(index).copied().unwrap_or(0.0);
                if density <= floor && heat <= HOT {
                    continue;
                }
                found = true;
                let cell = [x as f32, y as f32, z as f32];
                for axis in 0..3 {
                    low[axis] = low[axis].min(cell[axis]);
                    high[axis] = high[axis].max(cell[axis]);
                }
            }
        }
    }
    if !found {
        return None;
    }
    let cell = grid.cell_size;
    let centre = [
        (low[0] + high[0]) * 0.5 * cell,
        (low[1] + high[1]) * 0.5 * cell,
        (low[2] + high[2]) * 0.5 * cell,
    ];
    let half = [
        (high[0] - low[0]) * 0.5 * cell + 0.5 * cell,
        (high[1] - low[1]) * 0.5 * cell + 0.5 * cell,
        (high[2] - low[2]) * 0.5 * cell + 0.5 * cell,
    ];
    Some((centre, half))
}

/// The camera that puts `half` at about [`FILL`] of the frame.
///
/// The vertical and the horizontal field of view both constrain the distance;
/// the larger of the two wins, so a wide subject is never cropped.
pub fn frame(target: [f32; 3], half: [f32; 3], extent: f32, aspect: f32) -> Fit {
    let tan = (FOV_DEGREES.to_radians() * 0.5).tan() * FILL;
    let aspect = if aspect > 0.0 { aspect } else { 16.0 / 9.0 };
    // The depth also has to fit, so it joins the taller side.
    let tall = half[1].max(half[0]);
    let wide = half[0].max(half[2]);
    let vertical = tall / tan;
    let horizontal = wide / (tan * aspect.min(1.0));
    let distance = vertical.max(horizontal).max(0.05);
    let zoom = (distance / (base_length() * extent.max(0.05))).clamp(0.1, 10.0);
    Fit { target, zoom }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much of the frame one axis of a box spans, from 0 to 1.
    fn fill_fraction(half: f32, zoom: f32, extent: f32, aspect: f32) -> f32 {
        let tan = (FOV_DEGREES.to_radians() * 0.5).tan();
        let distance = base_length() * extent.max(0.05) * zoom.clamp(0.1, 10.0);
        let aspect = if aspect > 0.0 { aspect } else { 16.0 / 9.0 };
        half / (distance * tan * aspect.min(1.0))
    }

    fn grid(size: [u32; 3], cell_size: f32) -> Grid {
        Grid { size, cell_size }
    }

    #[test]
    fn fit_subject_fills_the_frame() {
        // A dense blob off-centre, 20 cells wide and 10 tall in a 32 grid.
        let grid = grid([32, 32, 32], 0.0625);
        let mut volume = Volume {
            density: vec![0.0; 32 * 32 * 32],
            temperature: vec![0.0; 32 * 32 * 32],
            velocity: vec![[0.0; 3]; 32 * 32 * 32],
        };
        for z in 6..16 {
            for y in 10..20 {
                for x in 12..32 {
                    volume.density[(z * 32 * 32 + y * 32 + x) as usize] = 1.0;
                }
            }
        }
        let (centre, half) = subject_box(&volume, grid).expect("a subject");
        let fit = frame(centre, half, extent(grid), 16.0 / 9.0);
        // The blob is wider than tall, so the width sets the distance.
        let fraction = fill_fraction(half[0], fit.zoom, extent(grid), 16.0 / 9.0);
        assert!(
            fraction > 0.5,
            "the subject spans {fraction:.2} of the frame, wanted over half"
        );
        assert!(
            (fraction - FILL).abs() < 0.05,
            "the fit aims at {FILL}: got {fraction:.2}"
        );
        // The target is the blob centre, not the volume centre.
        assert!((centre[0] - 21.5 * 0.0625).abs() < 1e-4, "{centre:?}");
        assert!((fit.target[0] - centre[0]).abs() < 1e-6);
    }
}
