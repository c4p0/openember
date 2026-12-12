//! The saved camera: an orbit around the volume plus the lens.
//!
//! The renderer orbits a fixed look-at point at the volume centre, so the
//! camera is stored as that orbit (`yaw`, `pitch`, `zoom`) and the eye and
//! target are derived from it. Old scenes have no camera and load with the
//! default three-quarter framing, which is the look the app already had.

use serde::{Deserialize, Serialize};

/// The default eye direction, in grid units from the target. Matches the
/// renderer's built-in framing.
pub const BASE_EYE: [f32; 3] = [0.85, 0.55, 1.05];

/// Focal length range, in millimetres.
pub const FOCAL_MIN: f32 = 24.0;
/// Focal length range, in millimetres.
pub const FOCAL_MAX: f32 = 120.0;
/// Zoom range around the default framing.
pub const ZOOM_MIN: f32 = 0.35;
/// Zoom range around the default framing.
pub const ZOOM_MAX: f32 = 2.8;
/// Pitch clamp, radians. Away from the poles so the view never flips.
pub const PITCH_LIMIT: f32 = 1.2;

/// The camera saved in the scene.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraParams {
    /// Orbit around the volume centre, radians.
    pub yaw: f32,
    /// Orbit above the horizon, radians.
    pub pitch: f32,
    /// Distance multiplier around the default framing.
    pub zoom: f32,
    /// Lens focal length, millimetres.
    pub focal_length: f32,
    /// Lens aperture. Zero is a pinhole, so nothing is blurred.
    pub aperture: f32,
    /// True to draw an orthographic view.
    pub orthographic: bool,
    /// Eye position in grid units, derived from the orbit.
    pub position: [f32; 3],
    /// Look-at point in grid units, derived from the orbit.
    pub target: [f32; 3],
}

impl Default for CameraParams {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            zoom: 1.0,
            focal_length: 50.0,
            aperture: 0.0,
            orthographic: false,
            position: [0.0, 0.0, 0.0],
            target: [0.0, 0.0, 0.0],
        }
    }
}

impl CameraParams {
    /// The same camera with every field inside its range.
    pub fn normalised(self) -> Self {
        Self {
            yaw: wrap(self.yaw),
            pitch: self.pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT),
            zoom: self.zoom.clamp(ZOOM_MIN, ZOOM_MAX),
            focal_length: self.focal_length.clamp(FOCAL_MIN, FOCAL_MAX),
            aperture: self.aperture.clamp(0.0, 1.0),
            ..self
        }
    }

    /// Writes `position` and `target` from the orbit, so the file can be read
    /// by tools that only look at those two fields.
    pub fn with_eye(mut self, target: [f32; 3], distance: f32) -> Self {
        let eye = orbit_direction(self.yaw, self.pitch);
        self.target = target;
        self.position = [
            target[0] + eye[0] * distance,
            target[1] + eye[1] * distance,
            target[2] + eye[2] * distance,
        ];
        self
    }

    /// The direction from the target to the eye, for this orbit.
    pub fn direction(&self) -> [f32; 3] {
        orbit_direction(self.yaw, self.pitch)
    }
}

/// The unit eye direction the renderer builds for a yaw and a pitch.
pub fn orbit_direction(yaw: f32, pitch: f32) -> [f32; 3] {
    let base = normalise(BASE_EYE);
    // R_x(pitch) then R_y(yaw), the same order the renderer uses.
    let (sp, cp) = pitch.sin_cos();
    let (sy, cy) = yaw.sin_cos();
    let x = base[0];
    let y = base[1] * cp - base[2] * sp;
    let z = base[1] * sp + base[2] * cp;
    [x * cy + z * sy, y, -x * sy + z * cy]
}

/// The yaw and pitch that aim the eye along `direction`.
pub fn aim(direction: [f32; 3]) -> (f32, f32) {
    let base = normalise(BASE_EYE);
    let d = normalise(direction);
    let flat = (base[1] * base[1] + base[2] * base[2]).sqrt();
    // y' = flat * cos(phi + pitch), so pitch follows from the target height.
    let phi = base[2].atan2(base[1]);
    let pitch = (d[1] / flat).clamp(-1.0, 1.0).acos() - phi;
    let (sp, cp) = pitch.sin_cos();
    let z = base[1] * sp + base[2] * cp;
    let yaw = z.atan2(base[0]) - d[2].atan2(d[0]);
    (wrap(yaw), pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT))
}

fn wrap(angle: f32) -> f32 {
    let two_pi = std::f32::consts::TAU;
    let mut wrapped = angle % two_pi;
    if wrapped > std::f32::consts::PI {
        wrapped -= two_pi;
    }
    if wrapped < -std::f32::consts::PI {
        wrapped += two_pi;
    }
    wrapped
}

fn normalise(vector: [f32; 3]) -> [f32; 3] {
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    if length <= f32::EPSILON {
        return [0.0, 0.0, 1.0];
    }
    [vector[0] / length, vector[1] / length, vector[2] / length]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_camera_is_the_three_quarter_look() {
        let camera = CameraParams::default();
        let direction = camera.direction();
        let base = normalise(BASE_EYE);
        for axis in 0..3 {
            assert!((direction[axis] - base[axis]).abs() < 1e-6);
        }
    }

    #[test]
    fn aiming_at_a_direction_round_trips_through_the_orbit() {
        for direction in [
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.3, 0.5, -0.4],
        ] {
            let (yaw, pitch) = aim(direction);
            let found = orbit_direction(yaw, pitch);
            let want = normalise(direction);
            for axis in 0..3 {
                assert!(
                    (found[axis] - want[axis]).abs() < 1e-4,
                    "{found:?} vs {want:?}"
                );
            }
        }
    }

    #[test]
    fn the_ranges_clamp() {
        let camera = CameraParams {
            pitch: 9.0,
            zoom: 99.0,
            focal_length: 400.0,
            aperture: 2.0,
            ..CameraParams::default()
        }
        .normalised();
        assert_eq!(camera.pitch, PITCH_LIMIT);
        assert_eq!(camera.zoom, ZOOM_MAX);
        assert_eq!(camera.focal_length, FOCAL_MAX);
        assert_eq!(camera.aperture, 1.0);
    }
}
