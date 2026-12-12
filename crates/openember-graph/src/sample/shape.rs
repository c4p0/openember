//! Point tests for the source shapes.

use crate::params::{ShapeKind, ShapeParams};

/// Strength of a shape at `point`, in metres from the centre of the box.
///
/// Returns 0 outside the shape, 1 well inside it, and a value between the two
/// near the edge when the shape has a radial falloff. A hole turns the result
/// into 0.
pub fn weight(shape: &ShapeParams, point: [f32; 3]) -> f32 {
    let local = to_local(shape, point);
    let Some(depth) = inside_depth(shape, local) else {
        return 0.0;
    };
    let mut strength = 1.0;
    if shape.falloff.is_active() {
        let t = (depth / shape.falloff.distance).clamp(0.0, 1.0);
        strength = t * t * (3.0 - 2.0 * t);
    }
    if shape.holes.iter().any(|hole| hole.contains(local)) {
        return 0.0;
    }
    strength
}

/// Axis-aligned bounds of the shape in metres, wide enough for any rotation.
pub fn bounds(shape: &ShapeParams) -> ([f32; 3], [f32; 3]) {
    let radius = bounding_radius(shape).abs();
    let centre = shape.position;
    let min = [centre[0] - radius, centre[1] - radius, centre[2] - radius];
    let max = [centre[0] + radius, centre[1] + radius, centre[2] + radius];
    (min, max)
}

fn bounding_radius(shape: &ShapeParams) -> f32 {
    let scale = scale_of(shape);
    scale
        * match shape.kind {
            ShapeKind::Box => {
                0.5 * (shape.size[0] * shape.size[0]
                    + shape.size[1] * shape.size[1]
                    + shape.size[2] * shape.size[2])
                    .sqrt()
            }
            ShapeKind::Sphere => shape.radius,
            ShapeKind::Cylinder => {
                (shape.radius * shape.radius + shape.height * shape.height * 0.25).sqrt()
            }
            ShapeKind::Torus => shape.major_radius + shape.minor_radius,
        }
}

/// Uniform scale of the shape, never zero or negative.
pub(crate) fn scale_of(shape: &ShapeParams) -> f32 {
    let scale = shape.scale;
    if scale.is_finite() && scale > 1.0e-4 {
        scale
    } else {
        1.0e-4
    }
}

/// Moves `point` into the shape's local space: no translation, no rotation.
fn to_local(shape: &ShapeParams, point: [f32; 3]) -> [f32; 3] {
    // A scaled shape is the same shape measured in smaller or larger units.
    let scale = scale_of(shape);
    let d = [
        (point[0] - shape.position[0]) / scale,
        (point[1] - shape.position[1]) / scale,
        (point[2] - shape.position[2]) / scale,
    ];
    let m = rotation_matrix(shape.rotation);
    [
        m[0][0] * d[0] + m[1][0] * d[1] + m[2][0] * d[2],
        m[0][1] * d[0] + m[1][1] * d[1] + m[2][1] * d[2],
        m[0][2] * d[0] + m[1][2] * d[1] + m[2][2] * d[2],
    ]
}

/// Rotation matrix for Euler angles in degrees, about x, then y, then z.
pub(crate) fn rotation_matrix(degrees: [f32; 3]) -> [[f32; 3]; 3] {
    let [rx, ry, rz] = degrees.map(f32::to_radians);
    let (sx, cx) = rx.sin_cos();
    let (sy, cy) = ry.sin_cos();
    let (sz, cz) = rz.sin_cos();
    [
        [cz * cy, cz * sy * sx - sz * cx, cz * sy * cx + sz * sx],
        [sz * cy, sz * sy * sx + cz * cx, sz * sy * cx - cz * sx],
        [-sy, cy * sx, cy * cx],
    ]
}

/// Distance from `local` to the nearest surface, when the point is inside.
fn inside_depth(shape: &ShapeParams, local: [f32; 3]) -> Option<f32> {
    match shape.kind {
        ShapeKind::Box => {
            let half = [
                shape.size[0] * 0.5,
                shape.size[1] * 0.5,
                shape.size[2] * 0.5,
            ];
            let mut depth = f32::MAX;
            for axis in 0..3 {
                let d = half[axis] - local[axis].abs();
                if d < 0.0 {
                    return None;
                }
                depth = depth.min(d);
            }
            Some(depth)
        }
        ShapeKind::Sphere => {
            let radius = local[0].hypot(local[1]).hypot(local[2]);
            if radius > shape.radius {
                return None;
            }
            if shape.shell > 0.0 {
                let inner = shape.radius - shape.shell;
                if radius < inner {
                    return None;
                }
                return Some((shape.radius - radius).min(radius - inner));
            }
            Some(shape.radius - radius)
        }
        ShapeKind::Cylinder => {
            let radial = local[0].hypot(local[2]);
            let half_height = shape.height * 0.5;
            if shape.capped {
                if radial > shape.radius || local[1].abs() > half_height {
                    return None;
                }
                return Some((shape.radius - radial).min(half_height - local[1].abs()));
            }
            let wall = shape.shell.max(shape.radius * 0.15);
            let inner = (shape.radius - wall).max(0.0);
            if radial > shape.radius || radial < inner || local[1].abs() > half_height {
                return None;
            }
            Some((shape.radius - radial).min(radial - inner))
        }
        ShapeKind::Torus => {
            let ring = local[0].hypot(local[2]) - shape.major_radius;
            let distance = ring.hypot(local[1]);
            if distance > shape.minor_radius {
                return None;
            }
            Some(shape.minor_radius - distance)
        }
    }
}
