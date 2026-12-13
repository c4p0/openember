//! A read-only panel that lists the document's nodes and links.
//!
//! This is the first look at the graph in the window. The editable view comes
//! in a later piece; here the panel only shows what the document holds.

use egui::{RichText, Sense, Stroke, Ui};
use openember_graph::{Document, NodeId};
use openember_ui::theme::{self, Theme};

/// Width of the panel in logical points.
const WIDTH: f32 = 260.0;

/// Draws the node list, the link list and the compile result.
pub(crate) fn graph_panel(
    ui: &mut Ui,
    document: &mut Document,
    theme: Theme,
    selected: &mut Option<NodeId>,
    state: &mut openember_ui::UiState,
) -> bool {
    let mut force_changed = false;
    let mut mesh_changed = false;
    let mut shape_changed = false;
    let mut mask_changed = false;
    egui::Panel::right("openember_graph")
        .exact_size(WIDTH)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(theme::surface())
                .stroke(egui::Stroke::new(1.0, theme::line()))
                .inner_margin(egui::Margin {
                    left: theme::SPACE_8 as i8,
                    right: theme::SPACE_8 as i8,
                    top: 0,
                    bottom: theme::SPACE_8 as i8,
                }),
        )
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("openember_graph_list")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.heading("Node graph");
                    ui.label(
                        RichText::new(format!(
                            "{} · version {} · {} nodes · {} links",
                            document.name,
                            document.version,
                            document.graph.nodes().len(),
                            document.graph.links().len()
                        ))
                        .small(),
                    );
                    ui.separator();
                    let id = *selected;
                    inspector(ui, document, id);
                    if let Some(id) = id {
                        force_changed |= crate::force_panel::force_panel(
                            ui,
                            id,
                            &mut document.graph,
                            &mut document.timeline,
                            state.frame as u32,
                        );
                    }
                    if let Some(id) = id
                        && matches!(
                            document.graph.node(id).map(|node| &node.kind),
                            Some(openember_graph::NodeKind::Emitter(_))
                        )
                    {
                        shape_changed |= crate::emitter_panel::panel(ui, &mut document.graph, id);
                    }
                    if let Some(id) = id
                        && matches!(
                            document.graph.node(id).map(|node| &node.kind),
                            Some(openember_graph::NodeKind::Collider(_))
                                | Some(openember_graph::NodeKind::CylinderCollider(_))
                        )
                    {
                        shape_changed |= crate::collider_panel::panel(ui, &mut document.graph, id);
                    }
                    if let Some(id) = id
                        && matches!(
                            document.graph.node(id).map(|node| &node.kind),
                            Some(openember_graph::NodeKind::Modulator(_))
                        )
                    {
                        shape_changed |= crate::modulator_panel::panel(
                            ui,
                            &mut document.graph,
                            id,
                            state.frame as f32,
                            &document.timeline,
                        );
                    }
                    if let Some(id) = id
                        && matches!(
                            document.graph.node(id).map(|node| &node.kind),
                            Some(openember_graph::NodeKind::ColourRamp(_))
                                | Some(openember_graph::NodeKind::GradientMap(_))
                                | Some(openember_graph::NodeKind::ColourAdjust(_))
                        )
                    {
                        shape_changed |= crate::colour_panel::panel(ui, &mut document.graph, id);
                    }
                    if let Some(id) = id
                        && matches!(
                            document.graph.node(id).map(|node| &node.kind),
                            Some(openember_graph::NodeKind::PointLight(_))
                                | Some(openember_graph::NodeKind::DirectionalLight(_))
                                | Some(openember_graph::NodeKind::Ambient(_))
                                | Some(openember_graph::NodeKind::Camera(_))
                                | Some(openember_graph::NodeKind::ToneCurve(_))
                                | Some(openember_graph::NodeKind::Skybox(_))
                                | Some(openember_graph::NodeKind::Ground(_))
                                | Some(openember_graph::NodeKind::VolumeShade(_))
                                | Some(openember_graph::NodeKind::Blur(_))
                                | Some(openember_graph::NodeKind::Remap(_))
                                | Some(openember_graph::NodeKind::Transform(_))
                                | Some(openember_graph::NodeKind::Blend(_))
                                | Some(openember_graph::NodeKind::MeshImport(_))
                                | Some(openember_graph::NodeKind::VdbImport(_))
                                | Some(openember_graph::NodeKind::CameraImport(_))
                                | Some(openember_graph::NodeKind::MidiImport(_))
                        )
                    {
                        shape_changed |= crate::scene_panel::panel(ui, &mut document.graph, id);
                    }
                    if let Some(id) = id
                        && matches!(
                            document.graph.node(id).map(|node| &node.kind),
                            Some(openember_graph::NodeKind::ParticleEmitter(_))
                        )
                    {
                        shape_changed |= crate::particle_panel::panel(ui, &mut document.graph, id);
                    }
                    if let Some(id) = id
                        && matches!(
                            document.graph.node(id).map(|node| &node.kind),
                            Some(kind) if crate::shape_nodes_panel::owns(kind)
                        )
                    {
                        shape_changed |=
                            crate::shape_nodes_panel::panel(ui, &mut document.graph, id);
                    }
                    if let Some(id) = id
                        && matches!(
                            document.graph.node(id).map(|node| &node.kind),
                            Some(openember_graph::NodeKind::Shape(_))
                        )
                    {
                        mesh_changed |= crate::mesh_panel::mesh_panel(ui, &mut document.graph, id);
                        shape_changed |= crate::keyed_params::shape_key_rows(
                            ui,
                            &mut document.timeline,
                            state.frame as u32,
                            &mut document.graph,
                            id,
                        );
                    }
                    if let Some(id) = id
                        && matches!(
                            document.graph.node(id).map(|node| &node.kind),
                            Some(openember_graph::NodeKind::VolumeMask(_))
                        )
                    {
                        mask_changed |= crate::mask_panel::mask_panel(
                            ui,
                            &mut document.timeline,
                            state.frame as u32,
                            &mut document.graph,
                            id,
                        );
                    }
                    if let Some(id) = id {
                        shape_changed |= crate::keyed_params::node_key_rows(
                            ui,
                            &mut document.timeline,
                            state.frame as u32,
                            &mut document.graph,
                            id,
                        );
                    }
                    crate::keyed_params::panel(
                        ui,
                        &mut document.timeline,
                        state.frame as u32,
                        &mut state.sim,
                        &mut state.render,
                    );
                    crate::keyed_params::collider_panel(
                        ui,
                        &mut document.timeline,
                        state.frame as u32,
                        &mut document.graph,
                    );
                    ui.separator();
                    nodes(ui, document, theme, selected, state);
                    ui.separator();
                    links(ui, document, theme, *selected);
                    ui.separator();
                    compile_line(ui, document);
                    ui.add_space(6.0);
                });
        });
    force_changed || mesh_changed || shape_changed || mask_changed
}

/// The selected node: its name, its type and its summary.
fn inspector(ui: &mut Ui, document: &mut Document, selected: Option<NodeId>) {
    let Some(id) = selected else {
        return;
    };
    let Some(node) = document.graph.node(id) else {
        return;
    };
    let kind = node.kind.label();
    let summary = node.kind.summary();
    let mut name = node.name.clone();
    ui.label(
        RichText::new(format!("Inspector · {id}"))
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.horizontal(|ui| {
        ui.label(RichText::new("Name").color(theme::muted()));
        ui.add_space(theme::SPACE_8);
        if ui.text_edit_singleline(&mut name).changed() {
            document.graph.set_name(id, &name);
        }
    });
    ui.label(RichText::new(kind).color(theme::muted()));
    ui.label(
        RichText::new(summary)
            .size(theme::FONT_SMALL)
            .color(theme::text()),
    );
    ui.separator();
}

fn nodes(
    ui: &mut Ui,
    document: &Document,
    theme: Theme,
    selected: &mut Option<NodeId>,
    state: &openember_ui::UiState,
) {
    for node in document.graph.nodes() {
        let is_selected = *selected == Some(node.id);
        if theme.is_spectrum() {
            let (fill, stroke) = theme::node_colors(is_selected);
            let response = egui::Frame::new()
                .fill(fill)
                .stroke(stroke)
                .corner_radius(theme::RADIUS_CONTROL)
                .inner_margin(theme::SPACE_8)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!("{}  {}", node.id, node.name))
                            .size(theme::FONT_LABEL)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.label(
                        RichText::new(format!("      {}", node.kind.summary()))
                            .size(theme::FONT_SMALL)
                            .color(theme::muted()),
                    );
                })
                .response;
            if response.interact(Sense::click()).clicked() {
                *selected = Some(node.id);
            }
            ui.add_space(theme::SPACE_4);
        } else {
            ui.label(RichText::new(format!("{}  {}", node.id, node.name)).strong());
            ui.label(RichText::new(format!("      {}", node.kind.summary())).small());
        }
        if matches!(node.kind, openember_graph::NodeKind::Simulation(_)) {
            ui.label(
                RichText::new(format!("      {}", timing_text(state)))
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        }
    }
}

/// The measured timings, shortened for the node list.
fn timing_text(state: &openember_ui::UiState) -> String {
    if state.step_ms <= 0.0 || !state.step_ms.is_finite() {
        return "step — ms".to_string();
    }
    let rate = state.cells_per_s;
    let cells = if rate >= 1.0e6 {
        format!("{:.1} Mcell/s", rate / 1.0e6)
    } else {
        format!("{:.0} kcell/s", rate / 1.0e3)
    };
    format!(
        "step {:.1} ms (max {:.1}) · frame {:.1} ms · {cells}",
        state.step_ms, state.max_step_ms, state.frame_ms
    )
}

fn links(ui: &mut Ui, document: &Document, theme: Theme, selected: Option<NodeId>) {
    if theme.is_spectrum() {
        ui.label(
            RichText::new("Links")
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::muted()),
        );
    } else {
        ui.label(RichText::new("Links").strong());
    }
    for link in document.graph.links() {
        let from = node_name(document, link.from.node);
        let to = node_name(document, link.to.node);
        let text = format!("{from} · {} -> {to}", link.from.pin.kind.label());
        if theme.is_spectrum() {
            let active = selected.is_some_and(|id| id == link.from.node || id == link.to.node);
            ui.label(
                RichText::new(text)
                    .size(theme::FONT_SMALL)
                    .color(theme::link_color(active)),
            );
        } else {
            ui.label(RichText::new(text).small());
        }
    }
}

fn compile_line(ui: &mut Ui, document: &Document) {
    let root = crate::mesh_root::root_for(None);
    match document.compile_with_root(&root) {
        Ok(compiled) => {
            ui.label(
                RichText::new(format!(
                    "compiles to {}³, {} emitter(s), exposure {:.1}",
                    compiled.resolution,
                    compiled.emitters.len(),
                    compiled.render.exposure
                ))
                .small(),
            );
        }
        Err(error) => {
            ui.label(RichText::new(format!("does not compile: {error}")).small());
        }
    }
}

fn node_name(document: &Document, id: NodeId) -> String {
    document
        .graph
        .node(id)
        .map_or_else(|| id.to_string(), |node| node.name.clone())
}

/// A 1 px rule, used under a panel title in the Spectrum theme.
#[allow(dead_code)]
fn rule(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0, theme::line()),
    );
}
