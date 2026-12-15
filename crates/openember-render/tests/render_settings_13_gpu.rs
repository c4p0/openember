//! The render settings of 0.13.0 on the device: one row at a time, and the
//! pixels must follow.
//!
//! Each case renders the same smoke ball twice, once with the row at its
//! 0.12.0 value and once with it turned, and compares the frames. A case is
//! given by a name, a base look and a change to that look. Rows that only show
//! with another row on (a colour picker behind its check box, a per-pass range
//! behind its pass) are given a base that has that other row on.

use openember_core::{Grid, Volume};
use openember_render::{LookSettings, Pass, RenderSettings, SpriteInstance};

const WIDTH: u32 = 96;
const HEIGHT: u32 = 54;

fn grid() -> Grid {
    Grid {
        size: [24, 24, 24],
        cell_size: 0.06,
    }
}

/// A dense ball of smoke around the centre of the box, warm enough to glow.
fn volume_scaled(scale: f32) -> Volume {
    let grid = grid();
    let cells = grid.cell_count();
    let mut density = Vec::with_capacity(cells);
    let mut temperature = Vec::with_capacity(cells);
    let mut velocity = Vec::with_capacity(cells);
    let [nx, ny, nz] = grid.size;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let point = [
                    x as f32 / nx as f32 - 0.5,
                    y as f32 / ny as f32 - 0.5,
                    z as f32 / nz as f32 - 0.5,
                ];
                let radius =
                    (point[0] * point[0] + point[1] * point[1] + point[2] * point[2]).sqrt();
                let inside = (0.32 - radius).max(0.0) / 0.32;
                density.push(inside * 1.6 * scale);
                temperature.push(inside * 6.0);
                velocity.push([0.0, 0.3 * inside, 0.0]);
            }
        }
    }
    Volume {
        density,
        temperature,
        velocity,
    }
}

fn settings() -> RenderSettings {
    RenderSettings {
        exposure: 0.0,
        white_point: 8.0,
        bloom: 0.0,
        bloom_threshold: 4.0,
        smoke_sigma: 5.0,
        emission: 1.6,
        fire_threshold: 0.6,
        zoom: 1.0,
        detail: 1.0,
        solid: 0,
    }
}

/// The graded look with the fire on, a dark background and the floor off.
fn graded() -> LookSettings {
    let mut look = LookSettings::fire();
    look.background = 0;
    look.background_top = [0.0; 3];
    look.background_bottom = [0.0; 3];
    look
}

/// One shot of the camera: beauty by default, or a data pass, with the candle
/// shape in the scene and a puff of particles in the smoke.
struct Shot {
    pass: Pass,
    solid: u32,
    sprites: bool,
    bloom: f32,
    /// A faint volume, so the smoke in front of a puff is thin enough to see
    /// the puff through it.
    thin: bool,
}

impl Shot {
    fn new() -> Self {
        Self {
            pass: Pass::Beauty,
            solid: 0,
            sprites: false,
            bloom: 0.0,
            thin: false,
        }
    }
}

fn puff() -> SpriteInstance {
    SpriteInstance {
        position: [0.0, 0.0, -0.2],
        radius: 0.22,
        life: 0.5,
        brightness: 3.0,
        roundness: 1.0,
        sharpness: 0.5,
        ..SpriteInstance::default()
    }
}

/// Renders one frame and returns the pixels.
fn shoot(gpu: &openember_gpu::HeadlessGpu, look: LookSettings, shot: &Shot) -> Vec<u8> {
    let mut renderer = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    renderer.set_look(look);
    renderer.set_pass(shot.pass);
    renderer
        .set_volume(
            &gpu.device,
            &gpu.queue,
            grid(),
            &volume_scaled(if shot.thin { 0.024 } else { 1.0 }),
        )
        .expect("volume");
    if shot.sprites {
        renderer.set_sprites(&gpu.device, &gpu.queue, &[puff()]);
    }
    let mut render_settings = settings();
    render_settings.solid = shot.solid;
    render_settings.bloom = shot.bloom;
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("settings 0.13 target"),
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let bytes_per_row = (WIDTH * 4).div_ceil(256) * 256;
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("settings 0.13 readback"),
        size: u64::from(bytes_per_row) * u64::from(HEIGHT),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    renderer.render(
        &gpu.device,
        &gpu.queue,
        &mut encoder,
        &view,
        None,
        [WIDTH, HEIGHT],
        WIDTH as f32 / HEIGHT as f32,
        1,
        &render_settings,
        true,
        true,
    );
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(HEIGHT),
            },
        },
        wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
    );
    let index = gpu.queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    gpu.device
        .poll(wgpu::PollType::Wait {
            submission_index: Some(index),
            timeout: None,
        })
        .expect("poll");
    let mapped = slice.get_mapped_range().expect("map");
    let mut pixels = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
    for row in mapped.chunks_exact(bytes_per_row as usize) {
        pixels.extend_from_slice(&row[..(WIDTH * 4) as usize]);
    }
    drop(mapped);
    readback.unmap();
    pixels
}

fn gpu() -> Option<openember_gpu::HeadlessGpu> {
    if openember_gpu::test_support::skip_without_gpu() {
        return None;
    }
    openember_gpu::test_support::ensure_adapter();
    match openember_gpu::headless() {
        Ok(gpu) => Some(gpu),
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            None
        }
    }
}

type Change = fn(&mut LookSettings);

/// One case: a name, the base, the row that is turned, and the shot.
struct Case {
    name: &'static str,
    shot: fn() -> Shot,
    base: fn(&mut LookSettings),
    turn: Change,
}

fn beauty() -> Shot {
    Shot::new()
}

fn candle() -> Shot {
    let mut shot = Shot::new();
    shot.solid = 1;
    shot
}

fn sprites() -> Shot {
    let mut shot = Shot::new();
    shot.sprites = true;
    shot.thin = true;
    shot
}

fn density() -> Shot {
    let mut shot = Shot::new();
    shot.pass = Pass::Density;
    shot
}

fn temperature() -> Shot {
    let mut shot = Shot::new();
    shot.pass = Pass::Temperature;
    shot
}

fn depth() -> Shot {
    let mut shot = Shot::new();
    shot.pass = Pass::Depth;
    shot
}

fn with_bloom() -> Shot {
    let mut shot = Shot::new();
    shot.bloom = 0.6;
    shot
}

fn none(_: &mut LookSettings) {}

fn vignette_on(look: &mut LookSettings) {
    look.vignette_intensity = 0.9;
    look.vignette_width = 0.4;
    look.vignette_roundness = 1.0;
}

fn pixelized(look: &mut LookSettings) {
    look.style = 1;
    look.pixel_size = 8.0;
}

fn quantized(look: &mut LookSettings) {
    look.style = 3;
    look.quantize_levels = 8.0;
}

fn alpha_mode(look: &mut LookSettings) {
    look.alpha_blend = 2;
}

fn ao_on(look: &mut LookSettings) {
    look.ao_active = 1;
    look.ao_intensity = 0.0;
}

fn ao_strong(look: &mut LookSettings) {
    look.ao_active = 1;
    look.ao_intensity = 0.8;
    look.ao_radius = 1.5;
}

fn ao_off(look: &mut LookSettings) {
    look.ao_active = 0;
    look.ao_intensity = 0.6;
}

fn remap_band(look: &mut LookSettings) {
    look.flames_remap_min = 0.2;
    look.flames_remap_max = 0.8;
    look.flames_remap_ramp = 1.0;
}

fn remap_wide(look: &mut LookSettings) {
    look.flames_remap_min = 0.2;
    look.flames_remap_max = 1.0;
}

fn flames_tint(look: &mut LookSettings) {
    look.flames_coloring = 1;
    look.flames_colour = [1.0, 0.5, 0.1];
}

fn flames_through(look: &mut LookSettings) {
    look.flames_translucent = 1;
    look.flames_translucent_level = 1.0;
    look.flames_translucent_width = 0.5;
}

fn flames_limit(look: &mut LookSettings) {
    look.flames_min_limit = 0.8;
    look.flames_density_scale = 1.0;
}

fn smoke_remap(look: &mut LookSettings) {
    look.smoke_remap_temperature = 1;
    look.smoke_remap_min = 0.0;
    look.smoke_remap_max = 1.0;
    look.smoke_remap_ramp = 1.0;
}

fn smoke_red(look: &mut LookSettings) {
    look.smoke_coloring = 0;
    look.smoke_colour = [1.0, 0.0, 0.0];
}

fn smoke_tint(look: &mut LookSettings) {
    look.smoke_coloring = 1;
    look.smoke_colour = [0.66, 0.68, 0.72];
}

const CASES: &[Case] = &[
    // Scene node: colour, tone map, dithering and the rendering styles.
    Case {
        name: "vibrance",
        shot: beauty,
        base: none,
        turn: |l| l.vibrance = 1.0,
    },
    Case {
        name: "brightness",
        shot: beauty,
        base: none,
        turn: |l| l.brightness = 1.4,
    },
    Case {
        name: "saturation",
        shot: beauty,
        base: none,
        turn: |l| l.saturation = 0.2,
    },
    Case {
        name: "swizzle",
        shot: beauty,
        base: none,
        turn: |l| l.swizzle = 1,
    },
    Case {
        name: "vignette width",
        shot: beauty,
        base: vignette_on,
        turn: |l| l.vignette_width = 0.05,
    },
    Case {
        name: "vignette offset",
        shot: beauty,
        base: vignette_on,
        turn: |l| l.vignette_offset = 0.25,
    },
    Case {
        name: "vignette roundness",
        shot: beauty,
        base: vignette_on,
        turn: |l| l.vignette_roundness = 0.1,
    },
    Case {
        name: "vignette intensity",
        shot: beauty,
        base: none,
        turn: |l| l.vignette_intensity = 1.0,
    },
    Case {
        name: "dithering",
        shot: beauty,
        base: none,
        turn: |l| l.dithering = 2.0,
    },
    Case {
        name: "style pixelized",
        shot: beauty,
        base: none,
        turn: |l| l.style = 1,
    },
    Case {
        name: "style edge detect",
        shot: beauty,
        base: none,
        turn: |l| l.style = 2,
    },
    Case {
        name: "style quantized",
        shot: beauty,
        base: none,
        turn: |l| l.style = 3,
    },
    Case {
        name: "pixel size",
        shot: beauty,
        base: pixelized,
        turn: |l| l.pixel_size = 2.0,
    },
    Case {
        name: "quantize levels",
        shot: beauty,
        base: quantized,
        turn: |l| l.quantize_levels = 2.0,
    },
    Case {
        name: "bloom radius",
        shot: with_bloom,
        base: none,
        turn: |l| l.bloom_radius = 3.0,
    },
    // Render node: alpha, shapes and the per-pass ranges.
    Case {
        name: "alpha blending mode",
        shot: beauty,
        base: none,
        turn: |l| l.alpha_blend = 1,
    },
    Case {
        name: "alpha blending mode straight",
        shot: beauty,
        base: none,
        turn: |l| l.alpha_blend = 2,
    },
    Case {
        name: "emissive alpha mode",
        shot: beauty,
        base: alpha_mode,
        turn: |l| l.emissive_alpha = 1,
    },
    Case {
        name: "invert render alpha",
        shot: beauty,
        base: none,
        turn: |l| l.invert_alpha = 1,
    },
    Case {
        name: "shapes rendering ignore",
        shot: candle,
        base: none,
        turn: |l| l.shapes_rendering = 0,
    },
    Case {
        name: "shapes rendering unlit",
        shot: candle,
        base: none,
        turn: |l| l.shapes_rendering = 2,
    },
    Case {
        name: "shapes rendering black",
        shot: candle,
        base: none,
        turn: |l| l.shapes_rendering = 3,
    },
    Case {
        name: "shapes rendering holdout",
        shot: candle,
        base: none,
        turn: |l| l.shapes_rendering = 4,
    },
    Case {
        name: "shapes masking",
        shot: candle,
        base: none,
        turn: |l| l.shapes_masking = 0.2,
    },
    Case {
        name: "invert shapes alpha",
        shot: candle,
        base: none,
        turn: |l| l.invert_shapes_alpha = 1,
    },
    Case {
        name: "render volume",
        shot: beauty,
        base: none,
        turn: |l| l.render_volume = 0,
    },
    Case {
        name: "render particles",
        shot: sprites,
        base: none,
        turn: |l| l.render_particles = 0,
    },
    Case {
        name: "smoke range min",
        shot: density,
        base: none,
        turn: |l| l.smoke_range_min = 0.3,
    },
    Case {
        name: "smoke range max",
        shot: density,
        base: none,
        turn: |l| l.smoke_range_max = 0.6,
    },
    Case {
        name: "temperature range min",
        shot: temperature,
        base: none,
        turn: |l| l.temperature_range_min = 0.3,
    },
    Case {
        name: "temperature range max",
        shot: temperature,
        base: none,
        turn: |l| l.temperature_range_max = 0.6,
    },
    Case {
        name: "depth min",
        shot: depth,
        base: none,
        turn: |l| l.depth_min = 0.3,
    },
    Case {
        name: "depth max",
        shot: depth,
        base: none,
        turn: |l| l.depth_max = 0.5,
    },
    // Shading node: Advanced and the scattering advanced rows.
    Case {
        name: "volumetric shadow intensity",
        shot: beauty,
        base: none,
        turn: |l| l.volumetric_shadow_intensity = 0.1,
    },
    Case {
        name: "shapes shadow intensity",
        shot: candle,
        base: none,
        turn: |l| l.shapes_shadow_intensity = 0.1,
    },
    Case {
        name: "shadow density clamp",
        shot: beauty,
        base: none,
        turn: |l| l.shadow_density_clamp = 0.02,
    },
    Case {
        name: "smoke shadow density",
        shot: beauty,
        base: none,
        turn: |l| l.smoke_shadow_density = 3.0,
    },
    Case {
        name: "smoke shadow intensity",
        shot: beauty,
        base: none,
        turn: |l| l.smoke_shadow_intensity = 0.1,
    },
    Case {
        name: "flames contribution",
        shot: beauty,
        base: none,
        turn: |l| l.flames_contribution = 1.0,
    },
    Case {
        name: "scattering radius",
        shot: beauty,
        base: none,
        turn: |l| l.scattering_radius = 3.0,
    },
    Case {
        name: "scattering occlusion",
        shot: beauty,
        base: none,
        turn: |l| l.scattering_occlusion = 0.8,
    },
    Case {
        name: "shadow softness",
        shot: beauty,
        base: none,
        turn: |l| l.shadow_softness = 1.0,
    },
    Case {
        name: "cloud powder",
        shot: beauty,
        base: none,
        turn: |l| l.cloud_powder = 1.5,
    },
    // Shading node: the AO tab.
    Case {
        name: "ao active",
        shot: beauty,
        base: ao_off,
        turn: |l| l.ao_active = 1,
    },
    Case {
        name: "ao intensity",
        shot: beauty,
        base: ao_on,
        turn: |l| l.ao_intensity = 0.8,
    },
    Case {
        name: "ao radius",
        shot: beauty,
        base: ao_strong,
        turn: |l| l.ao_radius = 5.0,
    },
    Case {
        name: "ao direct scale",
        shot: beauty,
        base: ao_strong,
        turn: |l| l.ao_direct_scale = 0.1,
    },
    Case {
        name: "ao direct max",
        shot: beauty,
        base: ao_strong,
        turn: |l| l.ao_direct_max = 0.2,
    },
    Case {
        name: "ao emissive scale",
        shot: beauty,
        base: ao_strong,
        turn: |l| l.ao_emissive_scale = 0.1,
    },
    Case {
        name: "ao emissive max",
        shot: beauty,
        base: ao_strong,
        turn: |l| l.ao_emissive_max = 0.2,
    },
    Case {
        name: "ao tint",
        shot: beauty,
        base: ao_strong,
        turn: |l| l.ao_tint = [1.0, 0.0, 0.0],
    },
    // Shading node: the Flames tab.
    Case {
        name: "render flames",
        shot: beauty,
        base: none,
        turn: |l| l.render_flames = 0,
    },
    Case {
        name: "flames remap min",
        shot: beauty,
        base: none,
        turn: |l| l.flames_remap_min = 0.5,
    },
    Case {
        name: "flames remap max",
        shot: beauty,
        base: remap_wide,
        turn: |l| l.flames_remap_max = 0.4,
    },
    Case {
        name: "flames remap ramp",
        shot: beauty,
        base: remap_band,
        turn: |l| l.flames_remap_ramp = 3.0,
    },
    Case {
        name: "flames remap clamp",
        shot: beauty,
        base: remap_band,
        turn: |l| l.flames_remap_clamp = 1,
    },
    Case {
        name: "shaping flames",
        shot: beauty,
        base: none,
        turn: |l| l.shaping_flames = 0.2,
    },
    Case {
        name: "shaping density",
        shot: beauty,
        base: none,
        turn: |l| l.shaping_density = 0.2,
    },
    Case {
        name: "flames coloring",
        shot: beauty,
        base: none,
        turn: |l| l.flames_coloring = 1,
    },
    Case {
        name: "flames colour",
        shot: beauty,
        base: flames_tint,
        turn: |l| l.flames_colour = [0.0, 0.0, 1.0],
    },
    Case {
        name: "flames translucent",
        shot: beauty,
        base: none,
        turn: |l| l.flames_translucent = 1,
    },
    Case {
        name: "flames translucent level",
        shot: beauty,
        base: flames_through,
        turn: |l| l.flames_translucent_level = 0.0,
    },
    Case {
        name: "flames translucent width",
        shot: beauty,
        base: flames_through,
        turn: |l| l.flames_translucent_width = 1.0,
    },
    Case {
        name: "flames min limit",
        shot: beauty,
        base: none,
        turn: |l| l.flames_min_limit = 0.8,
    },
    Case {
        name: "flames density scale",
        shot: beauty,
        base: flames_limit,
        turn: |l| l.flames_density_scale = 0.2,
    },
    Case {
        name: "flames opacity",
        shot: beauty,
        base: none,
        turn: |l| l.flames_opacity = 0.3,
    },
    // Shading node: the Smoke tab.
    Case {
        name: "render smoke",
        shot: beauty,
        base: none,
        turn: |l| l.render_smoke = 0,
    },
    Case {
        name: "smoke remap temperature",
        shot: beauty,
        base: none,
        turn: |l| l.smoke_remap_temperature = 1,
    },
    Case {
        name: "smoke remap min",
        shot: beauty,
        base: smoke_remap,
        turn: |l| l.smoke_remap_min = 0.5,
    },
    Case {
        name: "smoke remap max",
        shot: beauty,
        base: smoke_remap,
        turn: |l| l.smoke_remap_max = 0.3,
    },
    Case {
        name: "smoke remap ramp",
        shot: beauty,
        base: smoke_remap,
        turn: |l| l.smoke_remap_ramp = 3.0,
    },
    Case {
        name: "smoke coloring",
        shot: beauty,
        base: smoke_red,
        turn: |l| l.smoke_coloring = 1,
    },
    Case {
        name: "smoke colour",
        shot: beauty,
        base: smoke_tint,
        turn: |l| l.smoke_colour = [1.0, 0.0, 0.0],
    },
    Case {
        name: "smoke min limit",
        shot: beauty,
        base: none,
        turn: |l| l.smoke_min_limit = 0.5,
    },
    Case {
        name: "smoke density clamp",
        shot: beauty,
        base: none,
        turn: |l| l.smoke_density_clamp = 0.05,
    },
    Case {
        name: "smoke density scale",
        shot: beauty,
        base: none,
        turn: |l| l.smoke_density_scale = 0.3,
    },
];

#[test]
fn every_row_turns_the_pixels_when_it_is_turned() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut quiet = Vec::new();
    for case in CASES {
        let shot = (case.shot)();
        let mut base = graded();
        (case.base)(&mut base);
        let mut turned = base;
        (case.turn)(&mut turned);
        let before = shoot(&gpu, base, &shot);
        let after = shoot(&gpu, turned, &shot);
        if before == after {
            quiet.push(case.name);
        }
    }
    assert!(
        quiet.is_empty(),
        "these rows did not change the frame when turned: {quiet:?}"
    );
}

#[test]
fn the_default_look_renders_the_same_frame_twice_with_the_new_rows() {
    let Some(gpu) = gpu() else {
        return;
    };
    let first = shoot(&gpu, graded(), &beauty());
    let second = shoot(&gpu, graded(), &beauty());
    assert_eq!(first, second, "a default look must render the same frame");
}

#[test]
fn opaque_and_straight_alpha_render_different_frames() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut opaque = graded();
    opaque.alpha_blend = 0;
    let mut straight = graded();
    straight.alpha_blend = 2;
    // The divide branch reads the emissive alpha, so give it a channel to
    // divide with: luminance turns the frame into a partial alpha image.
    opaque.emissive_alpha = 1;
    straight.emissive_alpha = 1;
    let shot = beauty();
    let before = shoot(&gpu, opaque, &shot);
    let after = shoot(&gpu, straight, &shot);
    assert_ne!(
        before, after,
        "Opaque (0) and Straight Alpha (2) must not render the same frame"
    );
}

#[test]
fn the_default_tone_map_params_keep_a_full_alpha() {
    let look = LookSettings::default();
    let gpu = gpu();
    if let Some(gpu) = gpu {
        let pixels = shoot(&gpu, look, &beauty());
        assert!(
            pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255),
            "a default look writes alpha 1 everywhere"
        );
    }
}
