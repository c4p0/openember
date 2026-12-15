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
                state.node_tab = node_tab_bar(ui, document, id, state.node_tab);
            }

            if let Some(id) = id {
                force_changed |= crate::force_panel::force_panel(
                    ui,
                    id,
                    &mut document.graph,
                    &mut document.timeline,
                    state.frame as u32,
                    state.node_tab,
                );
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::Emitter(_))
                )
            {
                shape_changed |=
                    crate::emitter_panel::panel(ui, &mut document.graph, id, state.node_tab);
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::Collider(_))
                        | Some(openember_graph::NodeKind::CylinderCollider(_))
                )
            {
                shape_changed |=
                    crate::collider_panel::panel(ui, &mut document.graph, id, state.node_tab);
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::Modulator(_))
                        | Some(openember_graph::NodeKind::ModConstant(_))
                        | Some(openember_graph::NodeKind::ModCycle(_))
                        | Some(openember_graph::NodeKind::ModCombine(_))
                        | Some(openember_graph::NodeKind::ModAdsr(_))
                )
            {
                shape_changed |= crate::modulator_panel::panel(
                    ui,
                    &mut document.graph,
                    id,
                    state.frame as f32,
                    &document.timeline,
                    state.node_tab,
                );
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::ColourRamp(_))
                        | Some(openember_graph::NodeKind::GradientMap(_))
                        | Some(openember_graph::NodeKind::ColourAdjust(_))
                        | Some(openember_graph::NodeKind::Colour(_))
                        | Some(openember_graph::NodeKind::ColourSelector(_))
                )
            {
                shape_changed |=
                    crate::colour_panel::panel(ui, &mut document.graph, id, state.node_tab);
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::PointLight(_))
                        | Some(openember_graph::NodeKind::SpotLight(_))
                        | Some(openember_graph::NodeKind::DirectionalLight(_))
                        | Some(openember_graph::NodeKind::Ambient(_))
                        | Some(openember_graph::NodeKind::Camera(_))
                        | Some(openember_graph::NodeKind::CameraLookAt(_))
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
                shape_changed |=
                    crate::scene_panel::panel(ui, &mut document.graph, id, state.node_tab);
            }
            if let Some(id) = id
                && document
                    .graph
                    .node(id)
                    .is_some_and(|node| crate::node_extra_panel::owns(&node.kind))
            {
                shape_changed |= crate::node_extra_panel::panel(
                    ui,
                    &mut document.graph,
                    id,
                    state.node_tab,
                    &mut state.look,
                );
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::ParticleEmitter(_))
                )
            {
                shape_changed |=
                    crate::particle_panel::panel(ui, &mut document.graph, id, state.node_tab);
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::Burst(_))
                )
            {
                shape_changed |=
                    crate::burst_panel::burst_panel(ui, &mut document.graph, id, state.node_tab);
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::ExportParticles(_))
                )
            {
                shape_changed |=
                    crate::burst_panel::export_panel(ui, &mut document.graph, id, state.node_tab);
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::Import(_))
                )
            {
                shape_changed |=
                    crate::import_panel::panel(ui, &mut document.graph, id, state.node_tab);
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
                    state.node_tab,
                );
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(kind) if crate::shape_nodes_panel::owns(kind)
                )
            {
                shape_changed |=
                    crate::shape_nodes_panel::panel(ui, &mut document.graph, id, state.node_tab);
            }
            if let Some(id) = id
                && matches!(
                    document.graph.node(id).map(|node| &node.kind),
                    Some(openember_graph::NodeKind::Shape(_))
                )
            {
                if state.node_tab == 0 {
                    mesh_changed |= crate::mesh_panel::mesh_panel(ui, &mut document.graph, id);
                }
                if state.node_tab == 1 {
                    shape_changed |= crate::keyed_params::shape_key_rows(
                        ui,
                        &mut document.timeline,
                        state.frame as u32,
                        &mut document.graph,
                        id,
                    );
                }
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
                    state.node_tab,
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
    // A node kind can change under the same selection (a switch from one
    // kind to another), so the active tab is kept inside the strip.
    if let Some(id) = *selected
        && let Some(node) = document.graph.node(id)
    {
        let count = node_tabs(&node.kind).len().max(1);
        if state.node_tab >= count {
            state.node_tab = 0;
        }
    }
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

/// The EmberGen parameter tabs of a node kind, in EmberGen 0.5 order.
fn node_tabs(kind: &openember_graph::NodeKind) -> &'static [&'static str] {
    use openember_graph::NodeKind;
    match kind {
        NodeKind::Simulation(_) => &["Simulation", "Grids", "Output"],
        NodeKind::Emitter(_) => &["Emitter", "Shapes", "Output"],
        NodeKind::ParticleEmitter(_) => &["Particles", "Shading", "Output"],
        NodeKind::Burst(_) => &["Burst", "Output"],
        NodeKind::ExportParticles(_) => &["Export", "Controls"],
        NodeKind::Modulator(_) => &["Modulator", "Output"],
        NodeKind::ModConstant(_) => &["Constant", "Output"],
        NodeKind::ModCycle(_) => &["Cycle", "Output"],
        NodeKind::ModCombine(_) => &["Combine", "Output"],
        NodeKind::ModAdsr(_) => &["ADSR", "Output"],
        NodeKind::Oscillator(_) => &["Oscillator", "Output"],
        NodeKind::Import(_) => &["Import", "Output"],
        NodeKind::Shape(_) => &["Shape", "Transform", "Output"],
        NodeKind::ShapeTransform(_) => &["Transform", "Output"],
        NodeKind::ShapeBlend(_) => &["Blend", "Output"],
        NodeKind::ShapeModifier(_) => &["Modifier", "Output"],
        NodeKind::ShapeNoise(_) => &["Noise", "Output"],
        NodeKind::Force(_) => &["Force", "Shapes", "Output"],
        NodeKind::Collider(_) | NodeKind::CylinderCollider(_) => &["Collider", "Shapes", "Output"],
        NodeKind::VolumeMask(_) => &["Mask", "Shapes", "Output"],
        NodeKind::ColourRamp(_) => &["Ramp", "Output"],
        NodeKind::GradientMap(_) => &["Gradient", "Output"],
        NodeKind::ColourAdjust(_) => &["Adjust", "Color", "Output"],
        NodeKind::Colour(_) => &["Color", "Output"],
        NodeKind::ColourSelector(_) => &["Selector", "Output"],
        NodeKind::PointLight(_) => &["Light", "Shading"],
        NodeKind::SpotLight(_) => &["Light", "Shading"],
        NodeKind::DirectionalLight(_) => &["Light", "Shading"],
        NodeKind::Ambient(_) => &["Light", "Shading"],
        NodeKind::Camera(_) => &["Camera", "Lens"],
        NodeKind::CameraLookAt(_) => &["Camera", "Position", "Orientation"],
        NodeKind::ToneCurve(_) => &["Tone Curve", "Curve"],
        NodeKind::Skybox(_) => &["Skybox", "Stars"],
        NodeKind::Ground(_) => &["Ground", "Shading"],
        NodeKind::VolumeShade(_) => &["Shading", "Advanced"],
        NodeKind::Blur(_) => &["Blur", "Output"],
        NodeKind::Remap(_) => &["Remap", "Output"],
        NodeKind::Transform(_) => &["Transform", "Output"],
        NodeKind::Blend(_) => &["Blend", "Output"],
        NodeKind::MeshImport(_) => &["Import", "Output"],
        NodeKind::VdbImport(_) => &["Import", "Output"],
        NodeKind::CameraImport(_) => &["Import", "Output"],
        NodeKind::MidiImport(_) => &["Import", "Output"],
        NodeKind::Render(_) => &["Render", "Output", "Passes"],
    }
}

/// Draws the parameter tab strip above the rows. Returns the active tab, reset
/// to the first when the selected node changed shape or has no tabs.
fn node_tab_bar(
    ui: &mut Ui,
    document: &Document,
    selected: Option<NodeId>,
    current: usize,
) -> usize {
    let Some(kind) = selected
        .and_then(|id| document.graph.node(id))
        .map(|node| &node.kind)
    else {
        return 0;
    };
    let tabs = node_tabs(kind);
    if tabs.len() < 2 {
        return 0;
    }
    let mut active = current.min(tabs.len() - 1);
    ui.horizontal_wrapped(|ui| {
        for (index, label) in tabs.iter().enumerate() {
            let picked = active == index;
            let text = RichText::new(*label)
                .size(theme::FONT_SMALL)
                .color(if picked {
                    theme::text()
                } else {
                    theme::muted()
                });
            if ui.selectable_label(picked, text).clicked() {
                active = index;
            }
            let _ = &active;
        }
    });
    ui.separator();
    active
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

#[cfg(test)]
mod tests {
    use super::node_tabs;
    use openember_graph::NodeKind;

    #[test]
    fn the_modulator_nodes_have_their_own_tab_and_the_output_tab() {
        for (kind, main) in [
            (NodeKind::Modulator(Default::default()), "Modulator"),
            (NodeKind::ModConstant(Default::default()), "Constant"),
            (NodeKind::ModCycle(Default::default()), "Cycle"),
            (NodeKind::ModCombine(Default::default()), "Combine"),
            (NodeKind::ModAdsr(Default::default()), "ADSR"),
        ] {
            assert_eq!(node_tabs(&kind), &[main, "Output"], "{}", kind.label());
        }
    }

    #[test]
    fn every_node_kind_has_a_real_tab_strip() {
        assert!(
            !include_str!("graph_panel.rs").contains(concat!("No controls on this tab", " yet.")),
            "the flat-tab placeholder is gone"
        );
        for kind in NodeKind::catalogue() {
            let tabs = node_tabs(&kind);
            assert!(tabs.len() >= 2, "{} has only {tabs:?}", kind.label());
            for tab in tabs {
                assert!(!tab.is_empty(), "{} has an empty tab label", kind.label());
            }
        }
        assert_eq!(
            node_tabs(&NodeKind::SpotLight(Default::default())),
            &["Light", "Shading"]
        );
        assert_eq!(
            node_tabs(&NodeKind::ColourSelector(Default::default())),
            &["Selector", "Output"]
        );
        assert_eq!(
            node_tabs(&NodeKind::CameraLookAt(Default::default())),
            &["Camera", "Position", "Orientation"]
        );
    }
}
