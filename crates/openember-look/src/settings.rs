//! The whole look of one frame, and the three shipped presets.

use serde::{Deserialize, Serialize};

use crate::background::Background;
use crate::bloom::Bloom;
use crate::dof::Dof;
use crate::light::Light;
use crate::ramp::BlackbodyRamp;
use crate::tonemap::{Curve, Tonemap};

/// Everything the look needs: ramp, tone curve, bloom, focus, background and
/// lights.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Look {
    /// Temperature to colour.
    pub ramp: BlackbodyRamp,
    /// Exposure, curve and gamma.
    pub tonemap: Tonemap,
    /// Glow on the bright parts.
    pub bloom: Bloom,
    /// Blur away from the focus distance.
    pub dof: Dof,
    /// What sits behind the smoke.
    pub background: Background,
    /// Point lights in the volume.
    pub lights: Vec<Light>,
}

impl Look {
    /// The `fire` look: blackbody hot ramp, ACES, hot-core bloom, a warm background.
    pub fn fire() -> Self {
        Self {
            ramp: BlackbodyRamp::blackbody(),
            tonemap: Tonemap {
                curve: Curve::Aces,
                exposure: 1.0,
                gamma: 2.2,
            },
            bloom: Bloom {
                strength: 0.25,
                threshold: 1.2,
            },
            dof: Dof::default(),
            background: Background::Gradient {
                top: [0.045, 0.030, 0.020],
                bottom: [0.010, 0.008, 0.006],
            },
            lights: vec![Light::default()],
        }
    }

    /// The `smoke` look: grey ramp, filmic, soft bloom, a cool background, and
    /// one light inside the cloud.
    pub fn smoke() -> Self {
        Self {
            ramp: BlackbodyRamp::smoke(),
            tonemap: Tonemap {
                curve: Curve::Filmic,
                exposure: 0.5,
                gamma: 2.2,
            },
            bloom: Bloom {
                strength: 0.20,
                threshold: 1.2,
            },
            dof: Dof {
                focus: 3.0,
                strength: 0.4,
            },
            background: Background::Gradient {
                top: [0.050, 0.060, 0.080],
                bottom: [0.008, 0.010, 0.014],
            },
            lights: vec![Light {
                position: [0.0, -0.4, 0.0],
                radius: 1.2,
                color: [0.55, 0.75, 1.0],
                strength: 2.0,
            }],
        }
    }

    /// The `ember` look: red-orange ramp, filmic, low exposure.
    pub fn ember() -> Self {
        Self {
            ramp: BlackbodyRamp::ember(),
            tonemap: Tonemap {
                curve: Curve::Filmic,
                exposure: -0.5,
                gamma: 2.4,
            },
            bloom: Bloom {
                strength: 0.20,
                threshold: 1.2,
            },
            dof: Dof::default(),
            background: Background::Flat([0.010, 0.006, 0.005]),
            lights: vec![Light {
                position: [0.0, 0.0, 0.0],
                radius: 1.0,
                color: [1.0, 0.45, 0.15],
                strength: 1.2,
            }],
        }
    }

    /// One of the three shipped looks, by name.
    pub fn preset(name: &str) -> Option<Self> {
        match name {
            "fire" => Some(Self::fire()),
            "smoke" => Some(Self::smoke()),
            "ember" => Some(Self::ember()),
            _ => None,
        }
    }

    /// The lights the shader will take.
    pub fn lights(&self) -> Vec<Light> {
        crate::light::clamp_lights(&self.lights)
    }
}
