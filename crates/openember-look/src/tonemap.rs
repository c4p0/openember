//! Exposure, a tone curve and gamma.

use serde::{Deserialize, Serialize};

/// The shape of the tone curve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Curve {
    /// An ACES-like film curve.
    #[default]
    Aces,
    /// A filmic curve that keeps more contrast in the mid tones.
    Filmic,
}

impl Curve {
    /// Word used in the UI and in the document.
    pub fn label(self) -> &'static str {
        match self {
            Self::Aces => "aces",
            Self::Filmic => "filmic",
        }
    }
}

/// Exposure, curve and gamma of one frame.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tonemap {
    /// Tone curve.
    pub curve: Curve,
    /// Exposure in stops, applied before the curve.
    pub exposure: f32,
    /// Display gamma, applied after the curve.
    pub gamma: f32,
}

impl Default for Tonemap {
    fn default() -> Self {
        Self {
            curve: Curve::Aces,
            exposure: 0.0,
            gamma: 2.2,
        }
    }
}

impl Tonemap {
    /// One linear colour, exposed, curved and gamma corrected into 0..1.
    pub fn apply(&self, rgb: [f32; 3]) -> [f32; 3] {
        let gain = 2.0_f32.powf(self.exposure);
        let gamma = if self.gamma > 0.0 { self.gamma } else { 1.0 };
        let mut out = [0.0; 3];
        for (slot, &value) in out.iter_mut().zip(rgb.iter()) {
            let exposed = (value * gain).max(0.0);
            let curved = match self.curve {
                Curve::Aces => aces(exposed),
                Curve::Filmic => filmic(exposed),
            };
            *slot = curved.powf(1.0 / gamma).clamp(0.0, 1.0);
        }
        out
    }
}

/// Narkowicz's ACES approximation.
fn aces(x: f32) -> f32 {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    ((x * (a * x + b)) / (x * (c * x + d) + e)).clamp(0.0, 1.0)
}

/// A filmic curve that saturates more slowly than ACES.
fn filmic(x: f32) -> f32 {
    let shoulder = x / (x + 0.155) * 1.019;
    shoulder.clamp(0.0, 1.0)
}
