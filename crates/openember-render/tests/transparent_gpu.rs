//! The transparent background: coverage in the alpha channel, nothing behind.

use openember_core::{Grid, Volume};
use openember_gpu::HeadlessGpu;
use openember_render::{
    LookSettings, Pass, RenderSettings, VolumeRenderer, render_frame_to_buffer,
};

const WIDTH: u32 = 160;
const HEIGHT: u32 = 90;

fn device() -> Option<HeadlessGpu> {
    if openember_gpu::test_support::skip_without_gpu() {
        return None;
    }
    openember_gpu::test_support::ensure_adapter();
    openember_gpu::headless().ok()
}

/// A ball of smoke with a soft edge and a hot core.
fn ball() -> (Grid, Volume) {
    let grid = Grid {
        size: [32; 3],
        cell_size: 2.0 / 32.0,
    };
    let mut volume = Volume {
        density: vec![0.0; grid.cell_count()],
        temperature: vec![0.0; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    };
    for index in 0..grid.cell_count() {
        let at = [index % 32, index / 32 % 32, index / 1024];
        let far = at.map(|axis| (axis as f32 - 15.5) / 10.0);
        let inside = 1.0 - (far[0] * far[0] + far[1] * far[1] + far[2] * far[2]).sqrt();
        volume.density[index] = inside.max(0.0) * 4.0;
        volume.temperature[index] = inside.max(0.0) * 2.0;
    }
    (grid, volume)
}

fn renderer(gpu: &HeadlessGpu, look: LookSettings) -> VolumeRenderer {
    let (grid, volume) = ball();
    let mut renderer =
        VolumeRenderer::new(&gpu.device, &gpu.queue, wgpu::TextureFormat::Rgba8UnormSrgb)
            .expect("renderer");
    renderer.set_look(look);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid, &volume)
        .expect("volume");
    renderer
}

fn frame(gpu: &HeadlessGpu, renderer: &mut VolumeRenderer, samples: u32) -> (Vec<u8>, Vec<f32>) {
    let settings = RenderSettings {
        emission: 1.0,
        ..RenderSettings::default()
    };
    let (display, radiance) = render_frame_to_buffer(
        &gpu.device,
        &gpu.queue,
        renderer,
        WIDTH,
        HEIGHT,
        &settings,
        samples,
        true,
    )
    .expect("frame");
    (display, radiance.expect("radiance"))
}

fn pixel(values: &[f32], x: u32, y: u32) -> [f32; 4] {
    let at = ((y * WIDTH + x) * 4) as usize;
    [values[at], values[at + 1], values[at + 2], values[at + 3]]
}

/// A black sky with no floor, so the opaque frame shows the volume over black.
fn over_black() -> LookSettings {
    let mut look = LookSettings::fire();
    look.background = 0;
    look.background_bottom = [0.0; 3];
    look.background_top = [0.0; 3];
    look.stage_ground_on = 0;
    look
}

#[test]
fn the_background_is_empty_and_the_core_is_covered() {
    let Some(gpu) = device() else { return };
    let mut renderer = renderer(&gpu, LookSettings::fire());
    for pass in [Pass::Beauty, Pass::Shaded, Pass::Isosurface, Pass::SixPoint] {
        renderer.set_pass(pass);
        renderer.set_transparent(false);
        let (display, opaque) = frame(&gpu, &mut renderer, 2);
        assert!(
            opaque
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| pixel[3] == 1.0),
            "{pass:?} is opaque by default"
        );
        assert!(
            display
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| pixel[3] == 255)
        );

        renderer.set_transparent(true);
        let (display, clear) = frame(&gpu, &mut renderer, 2);
        assert_eq!(pixel(&clear, 1, 1), [0.0; 4], "{pass:?} corner");
        assert_eq!(pixel(&clear, 1, HEIGHT - 2), [0.0; 4], "{pass:?} floor");
        assert_eq!(&display[..4], &[0; 4], "{pass:?} display corner");
        let core = pixel(&clear, WIDTH / 2, HEIGHT / 2);
        assert!(core[3] > 0.95 && core[3] <= 1.0, "{pass:?} core {core:?}");
        assert!(core[0] > 0.0, "{pass:?} core has colour");
    }
}

#[test]
fn a_soft_edge_has_part_coverage_and_premultiplied_colour() {
    let Some(gpu) = device() else { return };
    let mut renderer = renderer(&gpu, over_black());
    let (_, opaque) = frame(&gpu, &mut renderer, 4);
    renderer.set_transparent(true);
    let (display, clear) = frame(&gpu, &mut renderer, 4);
    let soft = clear
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[3] > 0.1 && pixel[3] < 0.9)
        .count();
    assert!(soft > 50, "only {soft} pixels have part coverage");
    // Premultiplied colour over black is the colour itself.
    for (left, right) in clear
        .as_chunks::<4>()
        .0
        .iter()
        .zip(opaque.as_chunks::<4>().0)
    {
        for channel in 0..3 {
            let gap = (left[channel] - right[channel]).abs();
            assert!(gap <= 0.02 * right[channel].max(0.05), "{left:?} {right:?}");
        }
    }
    // The 8-bit image is straight: a soft pixel is as bright as the smoke.
    let brightest = |low: u8, high: u8| {
        let pixels = display.as_chunks::<4>().0.iter();
        pixels
            .filter(|pixel| (low..high).contains(&pixel[3]))
            .map(|pixel| pixel[0])
            .max()
            .unwrap_or(0)
    };
    assert!(brightest(20, 128) > 40, "a soft pixel lost its colour");
}

#[test]
fn the_radiance_is_the_mean_of_every_sample() {
    let Some(gpu) = device() else { return };
    let mut renderer = renderer(&gpu, LookSettings::fire());
    let (_, reference) = frame(&gpu, &mut renderer, 64);
    let error = |values: &[f32]| -> f64 {
        let gaps = values.iter().zip(&reference);
        gaps.map(|(a, b)| f64::from(a - b).powi(2)).sum()
    };
    let one = error(&frame(&gpu, &mut renderer, 1).1);
    let many = error(&frame(&gpu, &mut renderer, 16).1);
    println!("squared error: one sample {one}, sixteen samples {many}");
    assert!(many < one * 0.5, "one {one}, sixteen {many}");
}
