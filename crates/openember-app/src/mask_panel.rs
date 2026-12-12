//! Rows for the selected Mask node: the shape, the cut and the keys.
//!
//! The mask cuts density only, so its rows say so. Every numeric row carries a
//! diamond and uses the timeline keys of every other animated value.

use egui::{RichText, Ui};
use openember_graph::{Graph, MaskShape, NodeId, NodeKind, Timeline};
use openember_ui::theme;

/// Rows for one Mask node. True when the document or its keys changed.
pub fn mask_panel(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    graph: &mut Graph,
    id: NodeId,
) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::VolumeMask(mask) = &mut node.kind else {
        return false;
    };
    ui.separator();
    ui.label(
        RichText::new("Mask")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::TEXT_SUBDUED),
    );
    ui.label(
        RichText::new("cuts density only · ◇ keys the cut on the timeline")
            .size(theme::FONT_SMALL)
            .color(theme::TEXT_SUBDUED),
    );
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Shape")
                .size(theme::FONT_SMALL)
                .color(theme::TEXT_SUBDUED),
        );
        for shape in MaskShape::ALL {
            if ui
                .selectable_label(mask.mask_shape() == shape, shape.label())
                .clicked()
            {
                mask.set_mask_shape(shape);
                changed = true;
            }
        }
    });
    for (path, label) in openember_graph::mask_keys::MASK {
        if let Some(field) = openember_graph::mask_keys::field(mask, path) {
            changed |= crate::keyed_params::row(ui, timeline, frame, path, label, field);
        }
    }
    let inside = !mask.invert;
    let mut now_inside = inside;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Keeps")
                .size(theme::FONT_SMALL)
                .color(theme::TEXT_SUBDUED),
        );
        ui.selectable_value(&mut now_inside, true, "inside");
        ui.selectable_value(&mut now_inside, false, "outside");
    });
    if now_inside != inside {
        mask.invert = !now_inside;
        changed = true;
    }
    // A softness typed into the row above needs the radial falloff switched on.
    mask.set_softness(mask.softness());
    changed
}
