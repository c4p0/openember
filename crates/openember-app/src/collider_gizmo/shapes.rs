//! The local outline of one collider, as world-space line segments.

use glam::{EulerRot, Mat4, Vec3};
use openember_graph::{ColliderKind, ColliderParams};

/// Points of the local outline of one collider, in world space pairs.
pub(super) fn outline(params: &ColliderParams) -> Vec<(Vec3, Vec3)> {
    let rotation = Mat4::from_euler(
        EulerRot::XYZ,
        params.rotation[0].to_radians(),
        params.rotation[1].to_radians(),
        params.rotation[2].to_radians(),
    );
    let place = |local: Vec3| Vec3::from(params.position) + rotation.transform_vector3(local);
    let mut lines = Vec::new();
    let mut ring = |radius: f32, height: f32| {
        let mut last: Option<Vec3> = None;
        for step in 0..=24 {
            let angle = step as f32 / 24.0 * std::f32::consts::TAU;
            let point = place(Vec3::new(
                radius * angle.cos(),
                height,
                radius * angle.sin(),
            ));
            if let Some(from) = last {
                lines.push((from, point));
            }
            last = Some(point);
        }
    };
    match params.kind {
        ColliderKind::Box => {
            let h = Vec3::from(params.size) * 0.5;
            let corner = |x: f32, y: f32, z: f32| place(Vec3::new(x * h.x, y * h.y, z * h.z));
            for (a, b) in [
                (corner(-1., -1., -1.), corner(1., -1., -1.)),
                (corner(1., -1., -1.), corner(1., -1., 1.)),
                (corner(1., -1., 1.), corner(-1., -1., 1.)),
                (corner(-1., -1., 1.), corner(-1., -1., -1.)),
                (corner(-1., 1., -1.), corner(1., 1., -1.)),
                (corner(1., 1., -1.), corner(1., 1., 1.)),
                (corner(1., 1., 1.), corner(-1., 1., 1.)),
                (corner(-1., 1., 1.), corner(-1., 1., -1.)),
                (corner(-1., -1., -1.), corner(-1., 1., -1.)),
                (corner(1., -1., -1.), corner(1., 1., -1.)),
                (corner(1., -1., 1.), corner(1., 1., 1.)),
                (corner(-1., -1., 1.), corner(-1., 1., 1.)),
            ] {
                lines.push((a, b));
            }
        }
        ColliderKind::Sphere => {
            ring(params.radius, 0.0);
            let mut vertical: Option<Vec3> = None;
            for step in 0..=24 {
                let angle = step as f32 / 24.0 * std::f32::consts::TAU;
                let point = place(Vec3::new(
                    params.radius * angle.cos(),
                    params.radius * angle.sin(),
                    0.0,
                ));
                if let Some(from) = vertical {
                    lines.push((from, point));
                }
                vertical = Some(point);
            }
        }
        ColliderKind::Plane => {
            let (w, d) = (
                params.size[0].max(0.05) * 0.5,
                params.size[2].max(0.05) * 0.5,
            );
            let corner = |x: f32, z: f32| place(Vec3::new(x * w, 0.0, z * d));
            lines.push((corner(-1., -1.), corner(1., -1.)));
            lines.push((corner(1., -1.), corner(1., 1.)));
            lines.push((corner(1., 1.), corner(-1., 1.)));
            lines.push((corner(-1., 1.), corner(-1., -1.)));
            let normal = Vec3::from(params.normal).try_normalize().unwrap_or(Vec3::Y);
            lines.push((
                place(Vec3::ZERO),
                place(Vec3::ZERO) + rotation.transform_vector3(normal) * 0.12,
            ));
        }
        ColliderKind::Cylinder => {
            let half = params.size[1].max(0.05) * 0.5;
            ring(params.radius, -half);
            ring(params.radius, half);
            for step in 0..4 {
                let angle = step as f32 / 4.0 * std::f32::consts::TAU;
                let at = Vec3::new(
                    params.radius * angle.cos(),
                    0.0,
                    params.radius * angle.sin(),
                );
                lines.push((place(at - Vec3::Y * half), place(at + Vec3::Y * half)));
            }
        }
        ColliderKind::Mesh => {}
    }
    lines
}
