//! The Shapes: Burst and Export: Particles inspectors.

use egui::{RichText, Ui};
use openember_graph::params::{ParticleFileFormat, ParticleStreamType};
use openember_graph::{Graph, NodeId, NodeKind};
use openember_ui::theme;

/// Draws the Burst rows. True when something changed.
pub fn burst_panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Burst(params) = &mut node.kind else {
        return false;
    };
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "Main", "✦ one packet of particles into the volume");
            changed |= active(ui, &mut params.active);
            changed |= int_row(ui, "Amount of shapes", &mut params.count, 1, 1..=20_000);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Random seed")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add_space(theme::SPACE_8);
                changed |= ui
                    .add(egui::DragValue::new(&mut params.seed).speed(1.0))
                    .changed();
            });
            changed |= row(ui, "Trigger", &mut params.burst_time, 0.01, 0.0..=30.0);
            changed |= row(ui, "Burst duration", &mut params.duration, 0.01, 0.0..=10.0);
        }
        1 => {
            section(ui, "Transform", "◇ where the burst sits in the box");
            changed |= xyz(ui, "Position", &mut params.position);
            changed |= xyz(ui, "Direction", &mut params.direction);
        }
        2 => {
            section(ui, "Positions", "◇ where the particles start");
            changed |= row(ui, "Initial radius", &mut params.radius, 0.01, 0.01..=4.0);
            changed |= row(
                ui,
                "Radius randomness",
                &mut params.radius_randomness,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Direction spread",
                &mut params.direction_spread,
                0.01,
                0.0..=1.0,
            );
        }
        _ => {
            section(ui, "Shapes", "◇ what each burst particle adds");
            changed |= row(
                ui,
                "Velocity injection",
                &mut params.velocity,
                0.01,
                0.0..=20.0,
            );
            changed |= row(
                ui,
                "Velocity randomness",
                &mut params.velocity_randomness,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Size distribution",
                &mut params.size,
                0.005,
                0.001..=1.0,
            );
            changed |= row(
                ui,
                "Size randomness",
                &mut params.size_randomness,
                0.01,
                0.0..=1.0,
            );
            changed |= row(
                ui,
                "Range of shapes duration",
                &mut params.lifespan,
                0.01,
                0.05..=30.0,
            );
            changed |= row(
                ui,
                "Lifespan randomness",
                &mut params.lifespan_randomness,
                0.01,
                0.0..=1.0,
            );
            changed |= row(ui, "Fuel", &mut params.fuel, 0.01, 0.0..=10.0);
            changed |= row(ui, "Temperature", &mut params.heat, 0.01, 0.0..=10.0);
        }
    }
    changed
}

/// Draws the Export: Particles rows. True when something changed or the
/// export ran.
pub fn export_panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let mut run = None;
    let changed = {
        let Some(node) = graph.node_mut(id) else {
            return false;
        };
        let NodeKind::ExportParticles(params) = &mut node.kind else {
            return false;
        };
        let mut changed = false;
        if tab == 0 {
            section(
                ui,
                "Export: Particles",
                "▤ writes the particle stream to disk",
            );
            changed |= active(ui, &mut params.active);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Directory")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                changed |= ui.text_edit_singleline(&mut params.filename).changed();
            });
            changed |= format_row(ui, &mut params.format);
            changed |= range_row(ui, "Spawn frame range", &mut params.spawn_range);
            changed |= int_row(
                ui,
                "First Frame",
                &mut params.frame_range[0],
                1,
                0..=100_000,
            );
            changed |= int_row(ui, "Num Frames", &mut params.frame_range[1], 1, 0..=100_000);
            changed |= int_row(ui, "Frame Stride", &mut params.frame_step, 1, 1..=120);
        } else {
            section(ui, "Controls", "◇ files, stream type and the export action");
            ui.horizontal(|ui| {
                changed |= ui
                    .checkbox(&mut params.one_file_per_frame, "Single file")
                    .changed();
                changed |= ui
                    .checkbox(&mut params.spawn_per_frame, "Spawn per frame")
                    .changed();
            });
            changed |= stream_row(ui, &mut params.stream_type);
            if ui.button("Export to file").clicked() {
                run = Some(params.clone());
            }
        }
        changed
    };
    if let Some(params) = run {
        match crate::particle_export::export_node(graph, &params) {
            Ok(files) => {
                ui.label(
                    RichText::new(format!("Wrote {} file(s)", files.len()))
                        .size(theme::FONT_SMALL)
                        .color(theme::accent()),
                );
            }
            Err(error) => {
                ui.label(
                    RichText::new(format!("Export failed: {error}"))
                        .size(theme::FONT_SMALL)
                        .color(theme::danger()),
                );
            }
        }
    }
    changed
}

fn active(ui: &mut Ui, value: &mut bool) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Active")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.checkbox(value, "").changed()
    })
    .inner
}

fn format_row(ui: &mut Ui, value: &mut ParticleFileFormat) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Format")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt("export_particles_format")
            .selected_text(value.name())
            .show_ui(ui, |ui| {
                for format in ParticleFileFormat::ALL {
                    if ui
                        .selectable_label(*value == format, format.name())
                        .clicked()
                    {
                        *value = format;
                        changed = true;
                    }
                }
            });
    });
    changed
}

fn stream_row(ui: &mut Ui, value: &mut ParticleStreamType) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Particle stream type")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt("export_particles_stream")
            .selected_text(value.name())
            .show_ui(ui, |ui| {
                for stream in ParticleStreamType::ALL {
                    if ui
                        .selectable_label(*value == stream, stream.name())
                        .clicked()
                    {
                        *value = stream;
                        changed = true;
                    }
                }
            });
    });
    changed
}

fn range_row(ui: &mut Ui, label: &str, value: &mut [u32; 2]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        changed |= ui
            .add(egui::DragValue::new(&mut value[0]).range(0..=100_000))
            .changed();
        changed |= ui.label("to").changed();
        changed |= ui
            .add(egui::DragValue::new(&mut value[1]).range(0..=100_000))
            .changed();
    });
    changed
}

fn int_row(
    ui: &mut Ui,
    label: &str,
    value: &mut u32,
    speed: u32,
    range: std::ops::RangeInclusive<u32>,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add(egui::DragValue::new(value).speed(speed as f64).range(range))
            .changed()
    })
    .inner
}

fn xyz(ui: &mut Ui, label: &str, value: &mut [f32; 3]) -> bool {
    let mut changed = false;
    for (axis, name) in [(0, "x"), (1, "y"), (2, "z")] {
        changed |= row(
            ui,
            &format!("{label} {name}"),
            &mut value[axis],
            0.01,
            -10.0..=10.0,
        );
    }
    changed
}

fn row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        ui.add(egui::DragValue::new(value).speed(speed).range(range))
            .changed()
    })
    .inner
}

fn section(ui: &mut Ui, title: &str, hint: &str) {
    ui.separator();
    ui.label(
        RichText::new(title)
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.label(
        RichText::new(hint)
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
}

#[cfg(test)]
mod tests {
    use openember_core::{Grid, Volume};
    use openember_graph::{
        BurstParams, Graph, NodeKind, Pin, PinKind, PinRef, compile, emitter_fields,
    };
    use openember_render::{LookSettings, RenderSettings};

    const WIDTH: u32 = 64;
    const HEIGHT: u32 = 36;

    fn shoot(gpu: &openember_gpu::HeadlessGpu, grid: Grid, volume: &Volume) -> Vec<u8> {
        let mut renderer = openember_render::VolumeRenderer::new(
            &gpu.device,
            &gpu.queue,
            wgpu::TextureFormat::Rgba8UnormSrgb,
        )
        .expect("renderer");
        let mut look = LookSettings::fire();
        look.background = 0;
        look.background_top = [0.0; 3];
        look.background_bottom = [0.0; 3];
        renderer.set_look(look);
        renderer
            .set_volume(&gpu.device, &gpu.queue, grid, volume)
            .expect("volume");
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("burst target"),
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
            label: Some("burst readback"),
            size: u64::from(bytes_per_row) * u64::from(HEIGHT),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        let settings = RenderSettings {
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
        };
        renderer.render(
            &gpu.device,
            &gpu.queue,
            &mut encoder,
            &view,
            None,
            [WIDTH, HEIGHT],
            WIDTH as f32 / HEIGHT as f32,
            1,
            &settings,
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

    #[test]
    fn a_burst_turns_the_pixels_of_the_frame() {
        if openember_gpu::test_support::skip_without_gpu() {
            return;
        }
        openember_gpu::test_support::ensure_adapter();
        let Ok(gpu) = openember_gpu::headless() else {
            return;
        };
        let grid = Grid {
            size: [16; 3],
            cell_size: 2.16 / 16.0,
        };
        let empty = Volume {
            density: vec![0.0; grid.cell_count()],
            temperature: vec![0.0; grid.cell_count()],
            velocity: vec![[0.0; 3]; grid.cell_count()],
        };
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .unwrap();
        let burst = graph
            .add_node(NodeKind::Burst(BurstParams {
                count: 96,
                burst_time: 0.0,
                duration: 0.0,
                lifespan: 5.0,
                velocity: 0.0,
                radius: 0.12,
                fuel: 2.0,
                heat: 3.0,
                ..BurstParams::default()
            }))
            .unwrap();
        graph
            .add_link(
                PinRef::new(burst, Pin::output(PinKind::Emitter)),
                PinRef::new(sim, Pin::input(PinKind::Emitter)),
            )
            .unwrap();
        let compiled = compile(&graph).expect("compiles");
        let fields = emitter_fields(grid, &compiled.emitters, 0.05);
        let cells = grid.cell_count();
        let mut density = vec![0.0; cells];
        let mut temperature = vec![0.0; cells];
        let mut velocity = vec![[0.0; 3]; cells];
        let [nx, ny, _] = grid.size;
        for z in 0..fields.size[2] {
            for y in 0..fields.size[1] {
                for x in 0..fields.size[0] {
                    let sx = fields.min[0] as usize + x as usize;
                    let sy = fields.min[1] as usize + y as usize;
                    let sz = fields.min[2] as usize + z as usize;
                    if sx >= nx as usize || sy >= ny as usize || sz >= grid.size[2] as usize {
                        continue;
                    }
                    let src =
                        (x + y * fields.size[0] + z * fields.size[0] * fields.size[1]) as usize;
                    let dst = sx + nx as usize * (sy + ny as usize * sz);
                    density[dst] = fields.density[src];
                    temperature[dst] = fields.temperature[src];
                    velocity[dst] = fields.velocity[src];
                }
            }
        }
        let filled = Volume {
            density,
            temperature,
            velocity,
        };
        let before = shoot(&gpu, grid, &empty);
        let after = shoot(&gpu, grid, &filled);
        assert_ne!(before, after, "the burst must show up in the pixels");
    }
}
