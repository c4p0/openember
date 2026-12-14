//! The look of the finished volume: ramp, tonemap, bloom, depth of field,
//! background and lights.

use serde::{Deserialize, Serialize};

/// One point light in the volume.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LightParams {
    /// Centre in metres from the box centre.
    pub position: [f32; 3],
    /// Radius of the glow in metres.
    pub radius: f32,
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// Brightness multiplier.
    pub strength: f32,
}

impl Default for LightParams {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            radius: 0.4,
            color: [1.0, 0.75, 0.45],
            strength: 1.0,
        }
    }
}

impl LightParams {
    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "light r {:.2}, strength {:.2} at [{:.2}, {:.2}, {:.2}]",
            self.radius, self.strength, self.position[0], self.position[1], self.position[2]
        )
    }
}

/// How many lights the look uses.
pub const MAX_LIGHTS: usize = 8;

/// Look settings that belong to the Render node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RenderParams {
    /// Position on the blackbody ramp where emission starts, in temperature
    /// units.
    pub blackbody_ramp_position: f32,
    /// Multiplier on the blackbody emission.
    pub emission_strength: f32,
    /// Ambient light added to the volume.
    pub ambient_light: f32,
    /// Exposure in stops before tone mapping.
    pub exposure: f32,
    /// Colour ramp preset: `fire`, `smoke` or `ember`.
    pub ramp: String,
    /// Tone curve: `aces` or `filmic`.
    pub tonemap: String,
    /// Gamma applied after the tone curve.
    pub gamma: f32,
    /// How much of the glow is added back.
    pub bloom_strength: f32,
    /// Brightness above which the glow starts.
    pub bloom_threshold: f32,
    /// Focus distance in metres.
    pub dof_focus: f32,
    /// Blur amount; zero keeps every depth sharp.
    pub dof_strength: f32,
    /// `flat` or `gradient`.
    pub background: String,
    /// Colour at the top of a gradient background.
    pub background_top: [f32; 3],
    /// Colour at the bottom of a gradient background.
    pub background_bottom: [f32; 3],
    /// Point lights in the volume. At most [`MAX_LIGHTS`] are used.
    pub lights: Vec<LightParams>,
    /// `look` draws the graded look, `legacy` draws the old viewport look.
    pub grade: String,
    /// Output pass of the viewport: `beauty`, `density`, `temperature`,
    /// `velocity`, `pressure`, `matte`, `depth`, `isosurface` or `shaded`.
    pub pass: String,
    /// Density at which the isosurface pass places its shell, 0 to 1.
    pub iso_threshold: f32,
    /// True when an EXR export writes every pass as its own layer, false when
    /// it writes the beauty pass alone.
    pub export_all_passes: bool,
    /// True runs the light march, so the smoke shadows itself. Off draws every
    /// sample lit.
    pub shadows: bool,
    /// How dark the shadow side goes, 1 keeps the full shadow.
    pub shadow_strength: f32,
    /// True lets the smoke shadow the smoke inside the volume.
    pub self_shadow: bool,
    /// How dark the self shadow goes, 1 keeps the full shadow.
    pub self_shadow_strength: f32,
    /// Extra absorption per metre on the light march, on top of the density.
    pub smoke_absorption: f32,
    /// True lets the smoke scatter the key light.
    pub scattering: bool,
    /// Multiplier on the scattered light.
    pub scatter_amount: f32,
    /// Steps of the short light march, 0 picks them from the quality setting.
    pub shadow_steps: u32,
    /// True colours the emission with [`Self::emission_ramp`].
    pub emission_ramp_on: bool,
    /// What the ramp reads: `temperature` or `density`.
    pub emission_source: String,
    /// Emission control points as `[r, g, b, position]`, position 0 to 1. The
    /// stops match `openember_render::emission_stops`; this crate does not
    /// depend on the renderer, so they are written out here.
    pub emission_ramp: [[f32; 4]; 4],
    /// Angle around the up axis of the key light, in degrees.
    pub light_azimuth: f32,
    /// Angle of the key light above the ground, in degrees.
    pub light_elevation: f32,
}

impl Default for RenderParams {
    fn default() -> Self {
        Self {
            blackbody_ramp_position: 1.6,
            emission_strength: 0.0,
            ambient_light: 0.0,
            exposure: 1.2,
            ramp: "fire".to_string(),
            tonemap: "aces".to_string(),
            gamma: 2.2,
            bloom_strength: 0.06,
            bloom_threshold: 1.0,
            dof_focus: 1.0,
            dof_strength: 0.0,
            background: "flat".to_string(),
            background_top: [0.02, 0.03, 0.05],
            background_bottom: [0.05, 0.05, 0.06],
            lights: Vec::new(),
            grade: "look".to_string(),
            pass: "beauty".to_string(),
            iso_threshold: 0.35,
            export_all_passes: false,
            shadows: true,
            shadow_strength: 1.0,
            self_shadow: true,
            self_shadow_strength: 1.0,
            smoke_absorption: 0.0,
            scattering: true,
            scatter_amount: 1.0,
            shadow_steps: 0,
            emission_ramp_on: false,
            emission_source: "temperature".to_string(),
            emission_ramp: [
                [0.0, 0.0, 0.0, 0.0],
                [1.0, 0.28, 0.05, 0.35],
                [1.0, 0.62, 0.18, 0.70],
                [1.0, 0.95, 0.85, 1.0],
            ],
            light_azimuth: -52.0,
            light_elevation: 55.0,
        }
    }
}

impl RenderParams {
    /// The layers an EXR export writes, in order.
    pub fn export_layers(&self) -> Vec<&'static str> {
        if self.export_all_passes {
            vec!["beauty", "density", "temperature", "velocity", "pressure"]
        } else {
            vec!["beauty"]
        }
    }

    /// The output pass, or `beauty` when the name is not one we know.
    pub fn pass_name(&self) -> &str {
        match self.pass.as_str() {
            "density" | "temperature" | "velocity" | "pressure" | "matte" | "depth"
            | "isosurface" | "shaded" => self.pass.as_str(),
            _ => "beauty",
        }
    }

    /// True when the node asks for the old viewport look.
    pub fn legacy(&self) -> bool {
        self.grade == "legacy"
    }

    /// The first four lights with a radius above zero.
    pub fn used_lights(&self) -> Vec<LightParams> {
        self.lights
            .iter()
            .filter(|light| light.radius > 0.0)
            .take(MAX_LIGHTS)
            .copied()
            .collect()
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "{} ramp {:.2}, emission {:.2}, exposure {:.2}, {} tonemap, bloom {:.2}, {} light(s)",
            self.ramp,
            self.blackbody_ramp_position,
            self.emission_strength,
            self.exposure,
            self.tonemap,
            self.bloom_strength,
            self.used_lights().len()
        )
    }
}
