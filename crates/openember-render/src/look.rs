//! The graded look: ramp, tone curve, bloom, depth of field, lights and
//! background, packed for the shaders.
//!
//! The same values drive the GPU path and the small CPU mirrors here, so a
//! test can check the maths without a device.

/// How many point lights the look uses.
pub const MAX_LIGHTS: usize = 8;

/// The key light the look ships with: from the upper left, in front.
pub const DEFAULT_KEY: [f32; 3] = [-0.386_087, 0.858_123, 0.300_289];

/// How many ramp control points fit in the uniform block.
pub const RAMP_POINTS: usize = 4;

/// How many floats the packed uniform block holds.
pub const LOOK_FLOATS: usize = 168;

/// One point light in the volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookLight {
    /// Centre in metres from the box centre.
    pub position: [f32; 3],
    /// Radius of the glow in metres; zero turns the light off.
    pub radius: f32,
    /// Colour, 0 to 1 per channel.
    pub color: [f32; 3],
    /// Brightness multiplier.
    pub strength: f32,
}

impl LookLight {
    /// A light that adds nothing.
    pub const OFF: Self = Self {
        position: [0.0; 3],
        radius: 0.0,
        color: [0.0; 3],
        strength: 0.0,
    };
}

/// Everything the viewport needs for the new look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookSettings {
    /// False draws the old look, exactly as before.
    pub enabled: bool,
    /// Control points as `[kelvin, r, g, b]`, brightness folded into the
    /// colour, sorted by temperature.
    pub ramp: [[f32; 4]; RAMP_POINTS],
    /// 0 is the ACES fit, 1 is the filmic curve.
    pub tonemap: u32,
    /// Exposure in stops before the tone curve.
    pub exposure: f32,
    /// Display gamma after the tone curve.
    pub gamma: f32,
    /// How much of the glow is added back.
    pub bloom: f32,
    /// Brightness above which the glow starts.
    pub bloom_threshold: f32,
    /// Focus distance in metres.
    pub dof_focus: f32,
    /// Blur amount; zero keeps every depth sharp.
    pub dof_strength: f32,
    /// 0 is a flat colour, 1 is a vertical gradient.
    pub background: u32,
    /// Colour at the top of the frame.
    pub background_top: [f32; 3],
    /// Colour at the bottom of the frame.
    pub background_bottom: [f32; 3],
    /// Point lights, at most [`MAX_LIGHTS`].
    pub lights: [LookLight; MAX_LIGHTS],
    /// 0 is low quality, 1 is high.
    pub quality: u32,
    /// Which render pass the raymarch writes, see [`crate::Pass`].
    pub pass: u32,
    /// Speed in metres per second that maps to full colour in the velocity
    /// pass. Zero or less draws the speed through the ramp instead.
    pub velocity_scale: f32,
    /// Pressure magnitude that maps to white in the pressure pass.
    pub pressure_scale: f32,
    /// Density at which the isosurface pass finds its shell.
    pub iso_threshold: f32,
    /// Multiplier on the light term of the shaded pass.
    pub shade_gain: f32,
    /// What the ramp reads along: 0 temperature, 1 density, 2 age, 3 speed.
    pub ramp_source: u32,
    /// Multiplier from a 0 to 1 channel to the ramp's own scale. `1.0` keeps
    /// the ramp in kelvin, `1000.0` puts it on a 0 to 1 channel.
    pub ramp_scale: f32,
    /// Direction the key light travels, normalised by the renderer.
    pub key_direction: [f32; 3],
    /// Brightness of the key light.
    pub key_intensity: f32,
    /// Brightness of the light that comes from every side.
    pub ambient: f32,
    /// Tone curve control points, `[x, y]` in 0 to 1, in x order.
    pub curve: [[f32; 2]; 4],
    /// Zero turns the tone curve off.
    pub curve_on: u32,
    /// Contrast around the middle grey, applied after the tone curve.
    pub contrast: f32,
    /// Colour of the key light, 0 to 1 per channel.
    pub key_color: [f32; 3],
    /// Colour of the light from every side.
    pub ambient_color: [f32; 3],
    /// Sky colour at the top.
    pub sky_top: [f32; 3],
    /// Sky colour at the horizon.
    pub sky_horizon: [f32; 3],
    /// Sky colour below the horizon.
    pub sky_bottom: [f32; 3],
    /// Zero turns the sky node off, so the Render background is drawn.
    pub sky_strength: f32,
    /// Grain mixed into the sky.
    pub sky_noise: f32,
    /// How many stars show in the sky.
    pub sky_stars: f32,
    /// Zero turns the ground node off, so no floor is drawn.
    pub ground_on: u32,
    /// Height of the floor in metres from the box centre.
    pub ground_height: f32,
    /// Colour of the floor.
    pub ground_color: [f32; 3],
    /// 0 is a mirror, 1 is fully matte.
    pub ground_roughness: f32,
    /// How far the floor takes to fade into the sky, in metres.
    pub ground_soft: f32,
    /// True when the volume darkens the floor under it.
    pub ground_shadows: u32,
    /// The colour the smoke scatters.
    pub shade_albedo: [f32; 3],
    /// How much light the smoke scatters back.
    pub shade_scatter: f32,
    /// How dark the shadow side goes.
    pub shade_shadow: f32,
    /// A multiplier on the fire the volume gives off.
    pub shade_emission: f32,
    /// March steps on each ray, 0 keeps the quality setting.
    pub shade_steps: u32,
    /// Off gives a steady image, on trades the bands for grain.
    pub shade_jitter: u32,
    /// Set when a Volume Shade node is wired.
    pub shade_on: u32,
    /// Set when a Blur node is wired.
    pub blur_on: u32,
    /// How far one blur sample reaches, in cells.
    pub blur_radius: f32,
    /// How many widening blur passes run.
    pub blur_passes: u32,
    /// Set when a Remap node is wired.
    pub remap_on: u32,
    /// Density below this goes to zero.
    pub remap_low: f32,
    /// Density at or above this stays as it is.
    pub remap_high: f32,
    /// How hard the ramp leans towards the dense end.
    pub remap_curve: f32,
    /// Set when the remapped density stops at one.
    pub remap_clamp: u32,
    /// Set when a Transform node is wired.
    pub xform_on: u32,
    /// Where the volume sits, in metres.
    pub xform_position: [f32; 3],
    /// How far the volume turns about each axis, in radians.
    pub xform_rotation: [f32; 3],
    /// How much the volume grows about each axis.
    pub xform_scale: [f32; 3],
}

impl Default for LookSettings {
    fn default() -> Self {
        Self::legacy()
    }
}

impl LookSettings {
    /// The old look: no ramp, no lights, no depth of field.
    pub fn legacy() -> Self {
        Self {
            enabled: false,
            ramp: fire_ramp(),
            tonemap: 0,
            exposure: 0.0,
            gamma: 2.2,
            bloom: 0.10,
            bloom_threshold: 1.0,
            dof_focus: 1.0,
            dof_strength: 0.0,
            background: 0,
            background_top: [0.02, 0.03, 0.05],
            background_bottom: [0.05, 0.05, 0.06],
            lights: [LookLight::OFF; MAX_LIGHTS],
            quality: 1,
            pass: 0,
            velocity_scale: 0.0,
            pressure_scale: 1.0,
            iso_threshold: 0.35,
            shade_gain: 1.4,
            ramp_source: 0,
            ramp_scale: 1.0,
            key_direction: DEFAULT_KEY,
            key_intensity: 1.05,
            ambient: 0.14,
            curve: [
                [0.0, 0.0],
                [1.0 / 3.0, 1.0 / 3.0],
                [2.0 / 3.0, 2.0 / 3.0],
                [1.0, 1.0],
            ],
            curve_on: 0,
            contrast: 1.0,
            key_color: [1.0; 3],
            ambient_color: [1.0; 3],
            sky_top: [0.05, 0.09, 0.20],
            sky_horizon: [0.42, 0.30, 0.32],
            sky_bottom: [0.03, 0.03, 0.05],
            sky_strength: 0.0,
            sky_noise: 0.0,
            sky_stars: 0.0,
            ground_on: 0,
            ground_height: -1.0,
            ground_color: [0.16, 0.15, 0.15],
            ground_roughness: 0.85,
            ground_soft: 1.6,
            ground_shadows: 1,
            shade_albedo: [0.66, 0.68, 0.72],
            shade_scatter: 1.0,
            shade_shadow: 1.0,
            shade_emission: 1.0,
            shade_steps: 0,
            shade_jitter: 1,
            shade_on: 0,
            blur_on: 0,
            blur_radius: 2.0,
            blur_passes: 2,
            remap_on: 0,
            remap_low: 0.02,
            remap_high: 1.0,
            remap_curve: 1.0,
            remap_clamp: 1,
            xform_on: 0,
            xform_position: [0.0; 3],
            xform_rotation: [0.0; 3],
            xform_scale: [1.0; 3],
        }
    }

    /// The new look with the fire ramp and a gradient background.
    pub fn fire() -> Self {
        Self {
            enabled: true,
            ramp: fire_ramp(),
            tonemap: 0,
            exposure: 0.0,
            gamma: 2.2,
            bloom: 0.06,
            bloom_threshold: 1.0,
            dof_focus: 1.0,
            dof_strength: 0.0,
            background: 1,
            background_top: [0.02, 0.03, 0.05],
            background_bottom: [0.09, 0.07, 0.06],
            lights: [LookLight::OFF; MAX_LIGHTS],
            quality: 1,
            pass: 0,
            velocity_scale: 0.0,
            pressure_scale: 1.0,
            iso_threshold: 0.35,
            shade_gain: 1.4,
            ramp_source: 0,
            ramp_scale: 1.0,
            key_direction: DEFAULT_KEY,
            key_intensity: 1.05,
            ambient: 0.14,
            curve: [
                [0.0, 0.0],
                [1.0 / 3.0, 1.0 / 3.0],
                [2.0 / 3.0, 2.0 / 3.0],
                [1.0, 1.0],
            ],
            curve_on: 0,
            contrast: 1.0,
            key_color: [1.0; 3],
            ambient_color: [1.0; 3],
            sky_top: [0.05, 0.09, 0.20],
            sky_horizon: [0.42, 0.30, 0.32],
            sky_bottom: [0.03, 0.03, 0.05],
            sky_strength: 0.0,
            sky_noise: 0.0,
            sky_stars: 0.0,
            ground_on: 0,
            ground_height: -1.0,
            ground_color: [0.16, 0.15, 0.15],
            ground_roughness: 0.85,
            ground_soft: 1.6,
            ground_shadows: 1,
            shade_albedo: [0.66, 0.68, 0.72],
            shade_scatter: 1.0,
            shade_shadow: 1.0,
            shade_emission: 1.0,
            shade_steps: 0,
            shade_jitter: 1,
            shade_on: 0,
            blur_on: 0,
            blur_radius: 2.0,
            blur_passes: 2,
            remap_on: 0,
            remap_low: 0.02,
            remap_high: 1.0,
            remap_curve: 1.0,
            remap_clamp: 1,
            xform_on: 0,
            xform_position: [0.0; 3],
            xform_rotation: [0.0; 3],
            xform_scale: [1.0; 3],
        }
    }

    /// The uniform block, 18 `vec4`s in the order `look.wgsl` reads them.
    pub fn pack(&self) -> [f32; LOOK_FLOATS] {
        let mut out = [0.0f32; LOOK_FLOATS];
        out[0] = f32::from(u8::from(self.enabled));
        out[1] = self.tonemap as f32;
        out[2] = self.background as f32;
        out[3] = self.quality as f32;
        out[4] = self.exposure;
        out[5] = self.gamma.max(0.1);
        out[6] = self.bloom.max(0.0);
        out[7] = self.bloom_threshold.max(0.0);
        out[8] = self.dof_focus.max(0.0);
        out[9] = self.dof_strength.max(0.0);
        out[12..15].copy_from_slice(&self.background_top);
        out[16..19].copy_from_slice(&self.background_bottom);
        for (index, light) in self.lights.iter().enumerate() {
            let base = 20 + index * 4;
            out[base..base + 3].copy_from_slice(&light.position);
            out[base + 3] = light.radius.max(0.0);
            let color = 20 + MAX_LIGHTS * 4 + index * 4;
            out[color..color + 3].copy_from_slice(&light.color);
            out[color + 3] = light.strength.max(0.0);
        }
        for (index, point) in self.ramp.iter().enumerate() {
            let base = 84 + index * 4;
            out[base..base + 4].copy_from_slice(point);
        }
        // Pass id and the two data-pass scales, the last `vec4`.
        out[100] = self.pass as f32;
        out[101] = self.velocity_scale;
        out[102] = self.pressure_scale.max(1.0e-4);
        // Isosurface threshold and shaded gain, the last `vec4`.
        out[104] = self.iso_threshold.clamp(0.001, 4.0);
        out[105] = self.shade_gain.max(0.1);
        // What the ramp reads along, and the scale it is sampled on.
        out[106] = self.ramp_source as f32;
        out[107] = self.ramp_scale.max(1.0e-4);
        // Key and ambient light, colour and strength.
        out[108..111].copy_from_slice(&self.key_color);
        out[111] = self.key_intensity;
        out[112..115].copy_from_slice(&self.ambient_color);
        out[115] = self.ambient;
        // Sky: three stops, then strength, grain and stars.
        out[116..119].copy_from_slice(&self.sky_top);
        out[119] = self.sky_strength;
        out[120..123].copy_from_slice(&self.sky_horizon);
        out[123] = self.sky_noise;
        out[124..127].copy_from_slice(&self.sky_bottom);
        out[127] = self.sky_stars;
        // Ground: on, height, roughness, soft edge, then colour and shadows.
        out[128] = f32::from(u8::from(self.ground_on > 0));
        out[129] = self.ground_height;
        out[130] = self.ground_roughness;
        out[131] = self.ground_soft;
        out[132..135].copy_from_slice(&self.ground_color);
        out[135] = f32::from(u8::from(self.ground_shadows > 0));
        // Volume shade: albedo and steps, then the strengths and the switch.
        out[136..139].copy_from_slice(&self.shade_albedo);
        out[139] = self.shade_steps.min(512) as f32;
        out[140] = self.shade_scatter.max(0.0);
        out[141] = self.shade_shadow.clamp(0.0, 1.0);
        out[142] = self.shade_emission.max(0.0);
        out[143] = f32::from(u8::from(self.shade_on > 0));
        out[144] = f32::from(u8::from(self.shade_jitter > 0));
        // Volume processing: the blur, then the remap, then the transform.
        out[148] = self.blur_radius.max(0.0);
        out[149] = self.blur_passes.min(3) as f32;
        out[150] = f32::from(u8::from(self.blur_on > 0));
        out[152] = self.remap_low;
        out[153] = self.remap_high;
        out[154] = self.remap_curve.max(0.05);
        out[155] = f32::from(u8::from(self.remap_clamp > 0));
        out[151] = f32::from(u8::from(self.remap_on > 0));
        out[156] = self.xform_position[0];
        out[157] = self.xform_position[1];
        out[158] = self.xform_position[2];
        out[159] = f32::from(u8::from(self.xform_on > 0));
        out[160] = self.xform_rotation[0];
        out[161] = self.xform_rotation[1];
        out[162] = self.xform_rotation[2];
        out[164] = self.xform_scale[0];
        out[165] = self.xform_scale[1];
        out[166] = self.xform_scale[2];
        out
    }
}

/// Primary and shadow step counts for one frame, from the quality setting.
pub fn primary_steps(look: &LookSettings, detail: f32, paused: bool) -> [f32; 4] {
    let detail = detail.clamp(0.25, 4.0);
    if look.shade_on > 0 && look.shade_steps > 0 {
        // A Volume Shade node sets its own march length, so the cost follows
        // the step count the artist picked.
        return [look.shade_steps.clamp(8, 512) as f32, 10.0, 10.0, 5.0];
    }
    if paused {
        [320.0 * detail, 24.0, 24.0, 8.0]
    } else if look.enabled && look.quality == 0 {
        [96.0 * detail, 8.0, 8.0, 4.0]
    } else {
        [160.0 * detail, 10.0, 10.0, 5.0]
    }
}

/// The sky colour at a row of the frame, 0 at the top and 1 at the bottom, the
/// same as `look_sky` in `look.wgsl`.
pub fn sky_colour(
    top: [f32; 3],
    horizon_colour: [f32; 3],
    bottom: [f32; 3],
    row: f32,
    horizon_row: f32,
) -> [f32; 3] {
    let horizon_row = horizon_row.clamp(0.35, 0.75);
    let up_span = horizon_row.max(1.0e-3);
    let down_span = (1.0 - horizon_row).max(1.0e-3);
    let above = ((horizon_row - row) / up_span).clamp(0.0, 1.0).powf(0.8);
    let below = ((row - horizon_row) / down_span).clamp(0.0, 1.0).powf(0.8);
    let mut out = [0.0; 3];
    for channel in 0..3 {
        let upper = horizon_colour[channel] + (top[channel] - horizon_colour[channel]) * above;
        out[channel] = upper + (bottom[channel] - upper) * below;
    }
    out
}

/// Weight the bloom extraction gives one pixel, the same as `bloom.wgsl`.
pub fn bloom_weight(luminance: f32, threshold: f32) -> f32 {
    let knee = 0.15;
    let soft = ((luminance - threshold + knee) / (2.0 * knee)).clamp(0.0, 1.0);
    soft * (luminance - threshold).max(0.0) / luminance.max(1.0e-4)
}

/// The `fire` ramp: dark soot, orange flame, white-yellow core.
pub fn fire_ramp() -> [[f32; 4]; RAMP_POINTS] {
    [
        [300.0, 0.020, 0.020, 0.024],
        [600.0, 0.240, 0.050, 0.018],
        [1200.0, 0.950, 0.350, 0.080],
        [2200.0, 0.980, 0.950, 0.880],
    ]
}

/// The `smoke` ramp: grey at every temperature.
pub fn smoke_ramp() -> [[f32; 4]; RAMP_POINTS] {
    [
        [300.0, 0.050, 0.050, 0.050],
        [900.0, 0.250, 0.250, 0.250],
        [1500.0, 0.550, 0.550, 0.550],
        [2200.0, 0.850, 0.850, 0.850],
    ]
}

/// The `ember` ramp: red-orange all the way up.
pub fn ember_ramp() -> [[f32; 4]; RAMP_POINTS] {
    [
        [300.0, 0.080, 0.020, 0.010],
        [900.0, 0.500, 0.120, 0.030],
        [1500.0, 0.900, 0.250, 0.050],
        [2200.0, 1.000, 0.550, 0.150],
    ]
}

/// One of the three shipped ramps, by name.
pub fn ramp_by_name(name: &str) -> [[f32; 4]; RAMP_POINTS] {
    match name {
        "smoke" => smoke_ramp(),
        "ember" => ember_ramp(),
        _ => fire_ramp(),
    }
}
