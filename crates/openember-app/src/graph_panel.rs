//! The Node Info panel: the rows of the selected node and of the scene.

use egui::{RichText, Ui};
use openember_graph::{Document, NodeId};
use openember_ui::theme::{self, Theme};

/// Draws the rows of the selected node, in a scroll area. True when a value of
/// the selected node changed.
pub(crate) fn inspector(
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
    egui::ScrollArea::vertical()
        .id_salt("openember_node_info_rows")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(4.0);
            let id = *selected;
            // A filter that is set hides the header too, so the rows it keeps
            // start at the top of the panel.
            if !openember_ui::details::filtering(ui.ctx()) {
                node_header(ui, document, id);
            }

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
                    Some(openember_graph::NodeKind::Import(_))
                )
            {
                shape_changed |= crate::import_panel::panel(ui, &mut document.graph, id);
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::Oscillator(_))
                )
            {
                shape_changed |= crate::oscillator_panel::panel(
                    ui,
                    &mut document.graph,
                    id,
                    state.frame as f32,
                    60.0,
                );
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(kind) if crate::shape_nodes_panel::owns(kind)
                )
            {
                shape_changed |= crate::shape_nodes_panel::panel(ui, &mut document.graph, id);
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
            ui.add_space(6.0);
        });
    let _ = theme;
    force_changed || mesh_changed || shape_changed || mask_changed
}

/// The row labels the timeline holds a key on: the keyed paths mapped to the
/// names the rows show, so the key filter and the rows agree.
pub(crate) fn keyed_labels(document: &Document) -> Vec<String> {
    let keyed = document.timeline.keyed_paths();
    let mut labels = crate::node_details::keyed_labels(&crate::keyed_params::SIM, &keyed);
    labels.extend(crate::node_details::keyed_labels(
        &crate::keyed_params::EMITTER,
        &keyed,
    ));
    labels.extend(crate::node_details::keyed_labels(
        &crate::keyed_params::RENDER,
        &keyed,
    ));
    labels
}

/// The selected node: its name, its type and its summary.
fn node_header(ui: &mut Ui, document: &mut Document, selected: Option<NodeId>) {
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
