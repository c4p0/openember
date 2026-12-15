//! Temperature to colour, with control points a document can edit.

use serde::{Deserialize, Serialize};

/// One control point of a ramp.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RampPoint {
    /// Temperature in kelvin.
    pub kelvin: f32,
    /// Linear colour at that temperature, 0 to 1.
    pub color: [f32; 3],
    /// Multiplier on the colour.
    pub brightness: f32,
}

impl RampPoint {
    const fn new(kelvin: f32, color: [f32; 3], brightness: f32) -> Self {
        Self {
            kelvin,
            color,
            brightness,
        }
    }
}

/// A colour ramp over temperature, linear between points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BlackbodyRamp {
    /// Control points, in any order.
    pub points: Vec<RampPoint>,
}

impl BlackbodyRamp {
    /// Colour at `kelvin`, clamped to the ends of the ramp.
    pub fn sample(&self, kelvin: f32) -> [f32; 3] {
        let mut points: Vec<&RampPoint> = self.points.iter().collect();
        if points.is_empty() {
            return [0.0; 3];
        }
        points.sort_by(|a, b| a.kelvin.total_cmp(&b.kelvin));
        let first = points[0];
        let last = points[points.len() - 1];
        if kelvin <= first.kelvin {
            return scaled(first);
        }
        if kelvin >= last.kelvin {
            return scaled(last);
        }
        for pair in points.windows(2) {
            let (low, high) = (pair[0], pair[1]);
            if kelvin >= low.kelvin && kelvin <= high.kelvin {
                let span = high.kelvin - low.kelvin;
                let t = if span > 0.0 {
                    (kelvin - low.kelvin) / span
                } else {
                    0.0
                };
                let a = scaled(low);
                let b = scaled(high);
                return [
                    a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    a[2] + (b[2] - a[2]) * t,
                ];
            }
        }
        scaled(last)
    }

    /// The blackbody ramp of the LOOK SPEC: zero below 700 K, dark red skirt,
    /// orange body, white-yellow core that clips, in linear sRGB.
    pub fn blackbody() -> Self {
        Self {
            points: vec![
                RampPoint::new(700.0, [0.0, 0.0, 0.0], 1.0),
                RampPoint::new(800.0, [0.15, 0.01, 0.00], 1.0),
                RampPoint::new(1000.0, [0.55, 0.08, 0.01], 1.0),
                RampPoint::new(1300.0, [1.00, 0.30, 0.04], 1.0),
                RampPoint::new(1700.0, [1.00, 0.62, 0.18], 1.0),
                RampPoint::new(2200.0, [1.00, 0.86, 0.55], 1.0),
                RampPoint::new(3000.0, [1.00, 0.95, 0.85], 1.0),
                RampPoint::new(5000.0, [0.95, 0.97, 1.00], 1.0),
            ],
        }
    }

    /// The artist `fire` ramp: dark soot, orange flame, white-yellow core.
    pub fn fire() -> Self {
        Self {
            points: vec![
                RampPoint::new(300.0, [0.020, 0.020, 0.024], 1.0),
                RampPoint::new(600.0, [0.240, 0.050, 0.018], 1.0),
                RampPoint::new(1200.0, [0.950, 0.350, 0.080], 1.0),
                RampPoint::new(2200.0, [0.980, 0.950, 0.880], 1.0),
            ],
        }
    }

    /// The `smoke` look: grey at every temperature.
    pub fn smoke() -> Self {
        Self {
            points: vec![
                RampPoint::new(300.0, [0.050, 0.050, 0.050], 1.0),
                RampPoint::new(1200.0, [0.450, 0.450, 0.450], 1.0),
                RampPoint::new(2200.0, [0.850, 0.850, 0.850], 1.0),
            ],
        }
    }

    /// The `ember` look: red-orange all the way up.
    pub fn ember() -> Self {
        Self {
            points: vec![
                RampPoint::new(300.0, [0.080, 0.020, 0.010], 1.0),
                RampPoint::new(1200.0, [0.900, 0.250, 0.050], 1.0),
                RampPoint::new(2200.0, [1.000, 0.550, 0.150], 1.0),
            ],
        }
    }

    /// One of the three shipped ramps, by name.
    pub fn preset(name: &str) -> Option<Self> {
        match name {
            "blackbody" => Some(Self::blackbody()),
            "fire" => Some(Self::fire()),
            "smoke" => Some(Self::smoke()),
            "ember" => Some(Self::ember()),
            _ => None,
        }
    }
}

impl Default for BlackbodyRamp {
    fn default() -> Self {
        Self::blackbody()
    }
}

fn scaled(point: &RampPoint) -> [f32; 3] {
    [
        point.color[0] * point.brightness,
        point.color[1] * point.brightness,
        point.color[2] * point.brightness,
    ]
}
