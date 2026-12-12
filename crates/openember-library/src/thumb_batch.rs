//! One GPU device for a whole batch of thumbnails.
//!
//! Creating a device costs about a second, so a batch of presets shares one
//! device, one renderer and one render target. Only the solver is new for each
//! scene, because it holds the simulation state.

use openember_core::Grid;
use openember_gpu::GpuSolver;
use openember_graph::document::Document;
use openember_graph::{force_scale, mask_fields};
use openember_render::{Pass, RenderSettings, VolumeRenderer, render_to_buffer};

use crate::look::look_from;
use crate::scene::{self, GraphScene, SEED_FRAMES};
use crate::thumb::THUMB_OFFSET;

/// Solver size used for a thumbnail. Small on purpose: a card is 320 wide.
const THUMB_RESOLUTION: u32 = 64;

/// The grid a preset resolution maps to, capped for a thumbnail.
fn grid_for(resolution: u32) -> Grid {
    let size = match resolution {
        0..=32 => 32,
        33..=64 => 64,
        _ => 128,
    };
    Grid {
        size: [size; 3],
        cell_size: 2.16 / size as f32,
    }
}

/// A device and a renderer that stay alive between scenes.
pub struct ThumbnailRenderer {
    gpu: openember_gpu::HeadlessGpu,
    renderer: VolumeRenderer,
}

impl ThumbnailRenderer {
    /// Makes the device and the renderer once.
    pub fn new() -> Result<Self, String> {
        let gpu = openember_gpu::headless().map_err(|error| error.to_string())?;
        let renderer =
            VolumeRenderer::new(&gpu.device, &gpu.queue, wgpu::TextureFormat::Rgba8UnormSrgb)
                .map_err(|error| error.to_string())?;
        Ok(Self { gpu, renderer })
    }

    /// Renders one scene at `width` wide, 16:9, at the timeline start plus
    /// [`THUMB_OFFSET`]. Returns RGBA8 pixels.
    pub fn render(&mut self, document: &Document, width: u32) -> Result<Vec<u8>, String> {
        let root = crate::mesh_root::root_for(None);
        let compiled = document
            .compile_with_root(&root)
            .map_err(|error| error.to_string())?;
        let grid = grid_for(compiled.resolution.min(THUMB_RESOLUTION));
        let mut solver = GpuSolver::new(self.gpu.device.clone(), self.gpu.queue.clone(), grid)
            .map_err(|error| error.to_string())?;
        let colliders = scene::load_colliders(grid, &compiled.colliders, None)?;
        let masks = mask_fields(grid, &compiled.masks);
        let force_scale = force_scale(&compiled.masks);
        let scene = GraphScene {
            emitters: &compiled.emitters,
            forces: &compiled.forces,
            masks: &masks,
            force_scale,
            colliders: &colliders,
        };
        let sim = compiled.params;
        scene::seed(&mut solver, grid, &scene, &sim, SEED_FRAMES)?;
        let target = document.timeline.start + THUMB_OFFSET;
        for frame in SEED_FRAMES..=u64::from(target) {
            scene::step(&mut solver, grid, &scene, &sim, frame as f32 * sim.dt)?;
        }
        let mut look = look_from(&compiled.render);
        // Thumbnails use a slightly darker sky than the viewport, so pale smoke
        // separates from it at card size. Exports and the live view are unaffected.
        look.background_top = look.background_top.map(|channel| channel * 0.75);
        look.background_bottom = look.background_bottom.map(|channel| channel * 0.75);
        look.quality = 1;
        self.renderer.set_look(look);
        self.renderer.set_pass(Pass::Beauty);
        self.renderer
            .set_volume_gpu(
                &self.gpu.device,
                grid,
                solver.density_texture(),
                solver.temperature_texture(),
            )
            .map_err(|error| error.to_string())?;
        let settings = RenderSettings {
            exposure: compiled.render.exposure,
            white_point: 8.0,
            bloom: compiled.render.bloom_strength,
            bloom_threshold: compiled.render.bloom_threshold,
            smoke_sigma: 5.0,
            emission: compiled.render.emission_strength,
            fire_threshold: compiled.render.blackbody_ramp_position,
            zoom: 1.0,
            detail: 1.0,
            solid: 0,
        };
        let height = (width * 9 / 16).max(1);
        render_to_buffer(
            &self.gpu.device,
            &self.gpu.queue,
            &mut self.renderer,
            width,
            height,
            &settings,
            1,
        )
        .map_err(|error| error.to_string())
    }
}

/// Renders a batch in order, on one device, and hands each picture to
/// `on_done` as soon as it is ready.
pub fn render_thumbnails(
    items: &[(String, Document)],
    width: u32,
    mut on_done: impl FnMut(&str, Vec<u8>),
) -> Result<(), String> {
    if items.is_empty() {
        return Ok(());
    }
    let mut renderer = ThumbnailRenderer::new()?;
    for (key, document) in items {
        match renderer.render(document, width) {
            Ok(rgba) => on_done(key, rgba),
            Err(error) => eprintln!("openember: thumbnail {key} failed: {error}"),
        }
    }
    Ok(())
}
