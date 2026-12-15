//! The render settings of 0.16.0 on the device: spot penumbra and bulb, and
//! the camera look-at rows. Each case turns one row and compares the pixels.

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
        label: Some("settings 0.16 target"),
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
        label: Some("settings 0.16 readback"),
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

fn spot(look: &mut LookSettings) {
    look.spot_on = 1;
    look.spot_position = [1.2, 0.9, 1.2];
    look.spot_color = [1.0, 0.75, 0.45];
    look.spot_intensity = 4.0;
    look.spot_direction_mode = 0;
    look.spot_target = [0.0, 0.0, 0.0];
    look.spot_cone_angle = 40.0;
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
    Case {
        name: "selector gradient colour",
        base: |l| {
            l.shade_colour_on = 1;
            l.shade_colour = [0.0, 1.0, 0.0];
        },
        turn: |l| l.shade_colour = [0.0, 0.0, 1.0],
    },
    Case {
        name: "spot penumbra angle",
        base: |l| {
            spot(l);
            l.spot_cone_angle = 5.0;
        },
        turn: |l| l.spot_penumbra = 30.0,
    },
    Case {
        name: "spot bulb size",
        base: |l| {
            spot(l);
            l.spot_cone_angle = 5.0;
        },
        turn: |l| l.spot_bulb = 1.5,
    },
    Case {
        name: "camera look at fov",
        base: look_at,
        turn: |l| l.camera_look_fov = 65.0,
    },
    Case {
        name: "camera look at coordinate space",
        base: |l| {
            look_at(l);
            l.camera_look_radius = 3.0;
            l.camera_look_yaw = 35.0;
            l.camera_look_pitch = 20.0;
        },
        turn: |l| l.camera_look_space = 1,
    },
    Case {
        name: "camera look at position x",
        base: look_at,
        turn: |l| l.camera_look_position[0] = 1.5,
    },
    Case {
        name: "camera look at position y",
        base: look_at,
        turn: |l| l.camera_look_position[1] = 1.2,
    },
    Case {
        name: "camera look at position z",
        base: look_at,
        turn: |l| l.camera_look_position[2] = 1.5,
    },
    Case {
        name: "camera look at radius",
        base: |l| {
            look_at(l);
            l.camera_look_space = 1;
            l.camera_look_yaw = 30.0;
            l.camera_look_pitch = 15.0;
        },
        turn: |l| l.camera_look_radius = 5.0,
    },
    Case {
        name: "camera look at yaw",
        base: |l| {
            look_at(l);
            l.camera_look_space = 1;
            l.camera_look_radius = 3.0;
            l.camera_look_pitch = 15.0;
        },
        turn: |l| l.camera_look_yaw = 60.0,
    },
    Case {
        name: "camera look at pitch",
        base: |l| {
            look_at(l);
            l.camera_look_space = 1;
            l.camera_look_radius = 3.0;
            l.camera_look_yaw = 30.0;
        },
        turn: |l| l.camera_look_pitch = 45.0,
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
        "these 0.16.0 rows did not change the frame when turned: {quiet:?}"
    );
}

#[test]
fn a_default_look_leaves_the_0_16_rows_off() {
    let look = LookSettings::default();
    assert_eq!(look.pack()[316], 0.0);
    assert_eq!(look.pack()[317], 0.0);
    assert_eq!(look.pack()[318], 0.0);
    assert_eq!(look.pack()[319], 0.0);
}
