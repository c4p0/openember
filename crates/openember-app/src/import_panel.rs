//! The Import node: an OBJ mesh and a VDB volume from disk, with a Reload
//! button and one plain line for a file that cannot be read.

use egui::{DragValue, RichText, TextEdit, Ui};
use openember_graph::params::MeshMode;
use openember_graph::{Graph, NodeId, NodeKind};
use openember_ui::theme;

/// Draws the import rows. `tab` is 0 for Import (files) and 1 for Output
/// (sampling, scale, threshold and reload). True when the document changed.
pub fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Import(params) = &mut node.kind else {
        return false;
    };
    let mut changed = false;
    let mut reload = false;

    match tab {
        0 => {
            section(ui, "Asset", "◇ a mesh and a volume read from disk");
            if params.use_mesh {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mesh path")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    if ui
                        .add(TextEdit::singleline(&mut params.mesh.path).desired_width(190.0))
                        .changed()
                    {
                        changed = true;
                        reload = true;
                    }
                });
            }
            if params.use_volume {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Volume path")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    if ui
                        .add(TextEdit::singleline(&mut params.volume.path).desired_width(190.0))
                        .changed()
                    {
                        changed = true;
                        reload = true;
                    }
                });
            }
            ui.horizontal(|ui| {
                if ui
                    .button("Reload")
                    .on_hover_text("read both files again")
                    .clicked()
                {
                    reload = true;
                }
                ui.label(
                    RichText::new("files are read from the scene folder")
                        .size(theme::FONT_SMALL)
                        .color(theme::faint()),
                );
            });
        }
        2 => {
            section(ui, "Transform", "◇ scale and offset of the imported data");
            if params.use_mesh {
                changed |= row(ui, "Scale", &mut params.mesh.scale, 0.01, 0.01..=20.0);
                for axis in 0..3 {
                    changed |= row(
                        ui,
                        &format!("Position offset {}", ["X", "Y", "Z"][axis]),
                        &mut params.mesh.offset[axis],
                        0.02,
                        -10.0..=10.0,
                    );
                }
            }
            if params.use_volume {
                changed |= row(
                    ui,
                    "Volume scale",
                    &mut params.volume.scale,
                    0.01,
                    0.01..=8.0,
                );
                for axis in 0..3 {
                    changed |= row(
                        ui,
                        &format!("Position offset {}", ["X", "Y", "Z"][axis]),
                        &mut params.volume.offset[axis],
                        0.02,
                        -10.0..=10.0,
                    );
                }
            }
        }
        4 => {
            section(
                ui,
                "Simulation",
                "◇ mesh use, sampling and volume threshold",
            );
            if params.use_mesh {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Mode")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    for mode in [MeshMode::Emit, MeshMode::Collide] {
                        if ui
                            .selectable_label(params.mesh.mode == mode, mode.label())
                            .clicked()
                        {
                            params.mesh.mode = mode;
                            changed = true;
                        }
                    }
                });
                changed |= row(
                    ui,
                    "Samples",
                    &mut params.mesh.samples,
                    50.0,
                    0.0..=200_000.0,
                );
                if params.triangles > 0 {
                    ui.label(
                        RichText::new(format!(
                            "{} triangles · {:.2} × {:.2} × {:.2} m",
                            params.triangles,
                            params.extent()[0],
                            params.extent()[1],
                            params.extent()[2]
                        ))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                    );
                }
            }
            if params.use_volume {
                changed |= row(
                    ui,
                    "Threshold",
                    &mut params.volume.threshold,
                    0.005,
                    0.0..=1.0,
                );
                if params.volume.size[0] > 0 {
                    ui.label(
                        RichText::new(format!(
                            "{}×{}×{} cells · {:.3} to {:.3}",
                            params.volume.size[0],
                            params.volume.size[1],
                            params.volume.size[2],
                            params.volume.minimum,
                            params.volume.maximum
                        ))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                    );
                }
            }
        }
        6 => {
            section(ui, "Control", "◇ which imported assets take part");
            ui.horizontal(|ui| {
                changed |= ui.checkbox(&mut params.use_mesh, "Mesh").changed();
                changed |= ui.checkbox(&mut params.use_volume, "Volume").changed();
            });
        }
        _ => {
            let name = match tab {
                1 => "Animations",
                3 => "Playback",
                5 => "Rendering",
                _ => "Mask",
            };
            section(ui, name, "◇ import tab");
            ui.label(
                RichText::new(format!(
                    "No {name} controls are wired for the Import node in this build."
                ))
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
            );
        }
    }

    if let Some(error) = &params.mesh_error {
        ui.label(
            RichText::new(error.as_str())
                .size(theme::FONT_SMALL)
                .color(theme::notice()),
        );
    }
    if let Some(error) = &params.volume.error {
        ui.label(
            RichText::new(error.as_str())
                .size(theme::FONT_SMALL)
                .color(theme::notice()),
        );
    }
    if reload {
        params.reload = true;
        changed = true;
    }
    changed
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

fn row(
    ui: &mut Ui,
    label: &str,
    value: &mut impl egui::emath::Numeric,
    speed: f64,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        changed = ui
            .add(
                DragValue::new(value)
                    .speed(speed)
                    .range(*range.start()..=*range.end()),
            )
            .changed();
        openember_ui::details::chip(ui, label);
    });
    changed
}
