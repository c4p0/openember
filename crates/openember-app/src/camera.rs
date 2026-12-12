//! The viewport camera helpers: view presets, framing, depth of field and the
//! preview orbit. The renderer owns the eye; the app only drives yaw, pitch
//! and zoom, so every helper here returns values in those three numbers.

use openember_core::Grid;
use openember_graph::camera::{BASE_EYE, PITCH_LIMIT, ZOOM_MAX, ZOOM_MIN};
use openember_graph::{CameraParams, aim};

/// One of the view buttons in the viewport corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewButton {
    /// Look from the front.
    Front,
    /// Look from the back.
    Back,
    /// Look from the left.
    Left,
    /// Look from the right.
    Right,
    /// Look from above, as far as the pitch clamp allows.
    Top,
    /// The default three-quarter view.
    Perspective,
    /// Fit the whole grid, with a small margin.
    FrameVolume,
}

impl ViewButton {
    /// The row of buttons, in display order.
    pub const ALL: [ViewButton; 7] = [
        Self::Front,
        Self::Back,
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Perspective,
        Self::FrameVolume,
    ];

    /// Text on the button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Front => "Front",
            Self::Back => "Back",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Top => "Top",
            Self::Perspective => "Persp",
            Self::FrameVolume => "Frame",
        }
    }
}

/// The yaw, pitch and zoom a button asks for.
pub fn view(button: ViewButton, grid: Grid, aspect: f32) -> (f32, f32, f32) {
    let current_zoom = 1.0;
    match button {
        ViewButton::Perspective => (0.0, 0.0, current_zoom),
        ViewButton::Top => {
            let (yaw, _) = aim([0.0, 0.0, 1.0]);
            (yaw, PITCH_LIMIT, current_zoom)
        }
        ViewButton::FrameVolume => (0.0, 0.0, frame_zoom(grid, aspect)),
        other => {
            let direction = match other {
                ViewButton::Front => [0.0, 0.0, 1.0],
                ViewButton::Back => [0.0, 0.0, -1.0],
                ViewButton::Left => [-1.0, 0.0, 0.0],
                _ => [1.0, 0.0, 0.0],
            };
            let (yaw, pitch) = aim(direction);
            (yaw, pitch, current_zoom)
        }
    }
}

/// The distance from the eye to the volume centre, in grid units.
pub fn distance(grid: Grid, zoom: f32) -> f32 {
    let extent = extent(grid);
    let base =
        (BASE_EYE[0] * BASE_EYE[0] + BASE_EYE[1] * BASE_EYE[1] + BASE_EYE[2] * BASE_EYE[2]).sqrt();
    (extent * base * zoom.clamp(ZOOM_MIN, ZOOM_MAX)).max(0.05)
}

/// The zoom that fits the grid in the viewport, with a small margin.
pub fn frame_zoom(grid: Grid, aspect: f32) -> f32 {
    let extent = extent(grid);
    let half = extent * 0.5 * 1.15;
    let aspect = if aspect > 0.0 { aspect } else { 16.0 / 9.0 };
    let fov = 42.0f32.to_radians() * 0.5;
    let vertical = half / fov.tan();
    let horizontal = vertical / aspect.min(1.0);
    let fit = vertical.max(horizontal);
    (fit / distance(grid, 1.0)).clamp(ZOOM_MIN, ZOOM_MAX)
}

/// The depth-of-field focus and strength for the lens.
///
/// The focus is the distance to the volume centre, so the blur follows the
/// camera instead of the old fixed ring. The strength grows with the lens
/// length and with the aperture, and reaches the old 0.6 at 50 mm and half
/// open.
pub fn dof(distance: f32, focal_length: f32, aperture: f32) -> (f32, f32) {
    let focus = distance.max(0.1);
    let strength = aperture.max(0.0) * (focal_length / 50.0).powi(2) * 1.2;
    (focus, strength.clamp(0.0, 4.0))
}

/// The yaw of the preview orbit at a frame. Deterministic: same frame, same
/// angle, and it never touches the document camera.
pub fn orbit_yaw(frame: u64) -> f32 {
    frame as f32 * 0.0035
}

/// The camera to save with the document, from the live view.
pub fn saved_camera(
    yaw: f32,
    pitch: f32,
    zoom: f32,
    focal_length: f32,
    aperture: f32,
    orthographic: bool,
    grid: Grid,
) -> CameraParams {
    let centre = centre(grid);
    CameraParams {
        yaw,
        pitch,
        zoom,
        focal_length,
        aperture,
        orthographic,
        ..CameraParams::default()
    }
    .with_eye(centre, distance(grid, zoom))
}

/// The volume centre in grid units.
pub fn centre(grid: Grid) -> [f32; 3] {
    let cell = grid.cell_size;
    let [nx, ny, nz] = grid.size;
    [
        (nx as f32 - 1.0) * 0.5 * cell,
        (ny as f32 - 1.0) * 0.5 * cell,
        (nz as f32 - 1.0) * 0.5 * cell,
    ]
}

fn extent(grid: Grid) -> f32 {
    let cell = grid.cell_size;
    let [nx, ny, nz] = grid.size;
    (nx.max(ny).max(nz) as f32 * cell).max(0.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid {
            size: [128, 128, 128],
            cell_size: 2.0 / 128.0,
        }
    }

    #[test]
    fn the_lens_changes_the_depth_of_field() {
        let (focus, close) = dof(2.0, 28.0, 0.5);
        let (_, far) = dof(2.0, 85.0, 0.5);
        assert!((focus - 2.0).abs() < 1e-6);
        assert!(far > close, "{far} should exceed {close}");
        let (_, wide) = dof(2.0, 85.0, 1.0);
        assert!(wide > far);
    }

    #[test]
    fn the_focus_follows_the_camera_distance() {
        let (near, _) = dof(1.0, 50.0, 0.5);
        let (far, _) = dof(6.0, 50.0, 0.5);
        assert!(far > near);
    }

    #[test]
    fn the_front_view_aims_along_the_front_axis() {
        let (yaw, pitch, _) = view(ViewButton::Front, grid(), 16.0 / 9.0);
        let direction = openember_graph::camera::orbit_direction(yaw, pitch);
        assert!((direction[2] - 1.0).abs() < 1e-3, "{direction:?}");
        assert!(direction[1].abs() < 1e-3);
    }

    #[test]
    fn framing_fits_the_volume() {
        let zoom = frame_zoom(grid(), 16.0 / 9.0);
        assert!((ZOOM_MIN..=ZOOM_MAX).contains(&zoom), "{zoom}");
        assert!(distance(grid(), zoom) > 1.0);
    }

    #[test]
    fn the_orbit_moves_with_the_frame() {
        assert!(orbit_yaw(120) > orbit_yaw(0));
        assert!(orbit_yaw(60) > orbit_yaw(30));
    }
}
