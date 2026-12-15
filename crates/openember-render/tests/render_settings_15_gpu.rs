//! The render settings of 0.15.0 on the device: spot light, colour override
//! and camera look at. Each case turns one row and compares the pixels.

use openember_core::{Grid, Volume};
use openember_render::{LookSettings, RenderSettings};

const WIDTH: u32 = 96;
const HEIGHT: u32 = 54;

fn grid() -> Grid {
    Grid {
        size: [24, 24, 24],
        cell_size: 0.06,
    }
}

fn volume() -> Volume {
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
                density.push(inside * 1.6);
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

fn graded() -> LookSettings {
    let mut look = LookSettings::fire();
    look.background = 0;
    look.background_top = [0.0; 3];
    look.background_bottom = [0.0; 3];
    look
}

fn shoot(gpu: &openember_gpu::HeadlessGpu, look: LookSettings) -> Vec<u8> {
    let mut renderer = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    renderer.set_look(look);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid(), &volume())
        .expect("volume");
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("settings 0.15 target"),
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
        label: Some("settings 0.15 readback"),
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
        &settings(),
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

fn none(_: &mut LookSettings) {}

/// A spot light from the front right, aimed at the volume centre.
fn spot(look: &mut LookSettings) {
    look.spot_on = 1;
    look.spot_position = [1.2, 0.9, 1.2];
    look.spot_color = [1.0, 0.75, 0.45];
    look.spot_intensity = 4.0;
    look.spot_direction_mode = 0;
    look.spot_target = [0.0, 0.0, 0.0];
    look.spot_cone_angle = 40.0;
}

/// The same spot aimed by azimuth and elevation toward the centre.
fn spot_angles(look: &mut LookSettings) {
    spot(look);
    look.spot_direction_mode = 1;
    look.spot_azimuth = -135.0;
    look.spot_elevation = -31.0;
    // Keep a different stored aim so switching the mode moves the cone.
    look.spot_target = [0.0, 0.0, 0.0];
}

fn colour(look: &mut LookSettings) {
    look.shade_colour_on = 1;
    look.shade_colour = [1.0, 0.18, 0.06];
}

fn look_at(look: &mut LookSettings) {
    look.camera_look_on = 1;
    look.camera_look_at = [0.35, 0.18, 0.12];
}

type Change = fn(&mut LookSettings);

struct Case {
    name: &'static str,
    base: fn(&mut LookSettings),
    turn: Change,
}

const CASES: &[Case] = &[
    // Spot light: every row of its two tabs.
    Case {
        name: "spot light active",
        base: |l| {
            spot(l);
            l.spot_on = 0;
        },
        turn: |l| l.spot_on = 1,
    },
    Case {
        name: "spot light color",
        base: spot,
        turn: |l| l.spot_color = [0.1, 0.2, 1.0],
    },
    Case {
        name: "spot light intensity",
        base: spot,
        turn: |l| l.spot_intensity = 0.5,
    },
    Case {
        name: "spot light position x",
        base: spot,
        turn: |l| l.spot_position[0] = -1.4,
    },
    Case {
        name: "spot light position y",
        base: spot,
        turn: |l| l.spot_position[1] = -1.0,
    },
    Case {
        name: "spot light position z",
        base: spot,
        turn: |l| l.spot_position[2] = -1.2,
    },
    Case {
        name: "spot light direction definition",
        base: |l| {
            spot(l);
            l.spot_azimuth = -90.0;
            l.spot_elevation = 20.0;
        },
        turn: |l| l.spot_direction_mode = 1,
    },
    Case {
        name: "spot light azimuth",
        base: spot_angles,
        turn: |l| l.spot_azimuth = -112.0,
    },
    Case {
        name: "spot light elevation",
        base: spot_angles,
        turn: |l| l.spot_elevation = -5.0,
    },
    Case {
        name: "spot light target x",
        base: spot,
        turn: |l| l.spot_target[0] = 0.8,
    },
    Case {
        name: "spot light target y",
        base: spot,
        turn: |l| l.spot_target[1] = 2.0,
    },
    Case {
        name: "spot light target z",
        base: spot,
        turn: |l| l.spot_target[2] = 2.0,
    },
    Case {
        name: "spot light cone angle",
        base: spot,
        turn: |l| l.spot_cone_angle = 10.0,
    },
    // Color and Color: Selector into the shading colour.
    Case {
        name: "color node",
        base: colour,
        turn: |l| l.shade_colour = [0.05, 0.25, 1.0],
    },
    Case {
        name: "color selector position",
        base: |l| {
            l.shade_colour_on = 1;
            l.shade_colour = [0.22, 0.03, 0.05];
        },
        turn: |l| l.shade_colour = [1.0, 0.72, 0.30],
    },
    // Camera: Look At.
    Case {
        name: "camera look at active",
        base: |l| {
            look_at(l);
            l.camera_look_on = 0;
        },
        turn: |l| l.camera_look_on = 1,
    },
    Case {
        name: "camera look at x",
        base: look_at,
        turn: |l| l.camera_look_at[0] = -0.35,
    },
    Case {
        name: "camera look at y",
        base: look_at,
        turn: |l| l.camera_look_at[1] = -0.25,
    },
    Case {
        name: "camera look at z",
        base: look_at,
        turn: |l| l.camera_look_at[2] = -0.30,
    },
];

#[test]
fn every_new_row_turns_the_pixels_when_it_is_turned() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut quiet = Vec::new();
    for case in CASES {
        let mut base = graded();
        (case.base)(&mut base);
        let mut turned = base;
        (case.turn)(&mut turned);
        if base == turned {
            quiet.push(format!("{} (no setting changed)", case.name));
            continue;
        }
        let before = shoot(&gpu, base);
        let after = shoot(&gpu, turned);
        if before == after {
            quiet.push(case.name.to_string());
        }
    }
    assert!(
        quiet.is_empty(),
        "these 0.15.0 rows did not change the frame when turned: {quiet:?}"
    );
}

#[test]
fn a_default_look_leaves_the_new_rows_off() {
    let _ = none;
    let look = LookSettings::default();
    assert_eq!(look.pack()[292], 0.0);
    assert_eq!(look.pack()[311], 0.0);
    assert_eq!(look.pack()[315], 0.0);
}
