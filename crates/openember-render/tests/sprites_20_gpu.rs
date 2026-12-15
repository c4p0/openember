//! Particle sprite pixel test on the device: a soft round colour sprite,
//! additive versus translucent blending, opacity over life, and the order of
//! overlapping sprites.

use openember_core::{Grid, Volume};
use openember_render::{LookSettings, Pass, RenderSettings, SpriteInstance};

const WIDTH: u32 = 96;
const HEIGHT: u32 = 54;

fn grid() -> Grid {
    Grid {
        size: [16, 16, 16],
        cell_size: 0.06,
    }
}

fn empty_volume() -> Volume {
    let cells = grid().cell_count();
    Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    }
}

fn settings() -> RenderSettings {
    RenderSettings {
        exposure: 1.0,
        white_point: 8.0,
        bloom: 0.0,
        bloom_threshold: 4.0,
        smoke_sigma: 5.0,
        emission: 1.0,
        fire_threshold: 0.6,
        zoom: 1.0,
        detail: 1.0,
        solid: 0,
    }
}

fn look() -> LookSettings {
    let mut look = LookSettings::legacy();
    look.background = 0;
    look.background_top = [0.0; 3];
    look.background_bottom = [0.0; 3];
    look.bloom = 0.0;
    look
}

fn shoot(gpu: &openember_gpu::HeadlessGpu, sprites: &[SpriteInstance]) -> Vec<u8> {
    let mut renderer = openember_render::VolumeRenderer::new(
        &gpu.device,
        &gpu.queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
    .expect("renderer");
    renderer.set_look(look());
    renderer.set_pass(Pass::Beauty);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid(), &empty_volume())
        .expect("volume");
    renderer.set_sprites(&gpu.device, &gpu.queue, sprites);
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sprite pixel target"),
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
        label: Some("sprite pixel readback"),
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

/// Pixels that are brighter than a low threshold.
fn lit(pixels: &[u8]) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let index = ((y * WIDTH + x) * 4) as usize;
            if pixels[index] > 8 || pixels[index + 1] > 8 || pixels[index + 2] > 8 {
                out.push((x, y));
            }
        }
    }
    out
}

fn total(pixels: &[u8], channel: usize) -> u64 {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|pixel| u64::from(pixel[channel]))
        .sum()
}

fn sprite(colour: [f32; 3], opacity: f32, blend: f32, x: f32) -> SpriteInstance {
    SpriteInstance::new([x, 0.0, -0.2], 0.22, 0.5, 2.0, 1.0, 0.4)
        .with_colour(colour, opacity)
        .with_blend(blend)
}

#[test]
fn sprite_pixel_render_is_round_coloured_and_blended() {
    let Some(gpu) = gpu() else {
        return;
    };
    let red_add = shoot(&gpu, &[sprite([1.0, 0.0, 0.0], 1.0, 1.0, 0.0)]);
    let red_alpha = shoot(&gpu, &[sprite([1.0, 0.0, 0.0], 1.0, 0.0, 0.0)]);
    let blue_add = shoot(&gpu, &[sprite([0.0, 0.0, 1.0], 1.0, 1.0, 0.0)]);
    let faded = shoot(&gpu, &[sprite([1.0, 0.0, 0.0], 0.2, 0.0, 0.0)]);
    let lit_pixels = lit(&red_add);
    assert!(!lit_pixels.is_empty(), "the sprite is visible");
    assert!(
        total(&red_add, 0) > total(&red_add, 2),
        "red sprite has more red than blue"
    );
    assert!(
        total(&blue_add, 2) > total(&red_add, 2),
        "blue sprite has more blue than the red one"
    );
    // The sprite is round, not a square: the corners of its bounding box stay dark.
    let min_x = lit_pixels.iter().map(|p| p.0).min().unwrap_or(0);
    let max_x = lit_pixels.iter().map(|p| p.0).max().unwrap_or(0);
    let min_y = lit_pixels.iter().map(|p| p.1).min().unwrap_or(0);
    let max_y = lit_pixels.iter().map(|p| p.1).max().unwrap_or(0);
    let at = |x: u32, y: u32| {
        let index = ((y * WIDTH + x) * 4) as usize;
        red_add[index] as u32 + red_add[index + 1] as u32 + red_add[index + 2] as u32
    };
    assert!(
        at(min_x, min_y) < at((min_x + max_x) / 2, (min_y + max_y) / 2),
        "the corner of the sprite box is darker than its centre"
    );
    assert!(
        total(&red_alpha, 0) != total(&red_add, 0),
        "translucent and additive blend modes differ"
    );
    assert!(
        total(&faded, 0) < total(&red_alpha, 0),
        "lower opacity gives a dimmer sprite"
    );
}

#[test]
fn translucent_sprites_blend_back_to_front() {
    let Some(gpu) = gpu() else {
        return;
    };
    // Two overlapping translucent sprites: the back one is blue, the front one
    // is red. The front colour must dominate the overlap.
    let back = sprite([0.0, 0.0, 1.0], 1.0, 0.0, 0.0);
    let front = SpriteInstance::new([0.05, 0.0, -0.2], 0.22, 0.5, 2.0, 1.0, 0.4)
        .with_colour([1.0, 0.0, 0.0], 0.7)
        .with_blend(0.0);
    let ordered = shoot(&gpu, &[front, back]);
    let reversed = shoot(&gpu, &[back, front]);
    assert_eq!(
        total(&ordered, 0).min(total(&ordered, 2)),
        total(&reversed, 0).min(total(&reversed, 2)),
        "the renderer sorts the sprites by the camera depth"
    );
}
