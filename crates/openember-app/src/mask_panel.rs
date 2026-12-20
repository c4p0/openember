//! Rows for the selected Mask node: the shape, the cut and the keys.
//!
//! `Keep` is the factor that survives inside the shape: keep 0 removes
//! everything inside, keep 1 cuts nothing. Every row carries a diamond and uses
//! the timeline keys of every other animated value.

use egui::{RichText, Ui};
use openember_graph::{Graph, MaskChannel, MaskShape, NodeId, NodeKind, Timeline};
use openember_ui::theme;

/// Rows for one Mask node. True when the document or its keys changed.
pub fn mask_panel(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    graph: &mut Graph,
    id: NodeId,
    tab: usize,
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
            .color(theme::muted()),
    );
    ui.label(
        RichText::new(format!(
            "cuts {} · Mask intensity 0 removes it inside, 1 cuts nothing · the key button keys the cut",
            mask.channel.label()
        ))
        .size(theme::FONT_SMALL)
        .color(theme::muted()),
    );
    let mut changed = false;
    if tab == 0 {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Mask shape")
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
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
        changed |= cuts_row(ui, timeline, frame, &mut mask.channel);
        for (path, label) in openember_graph::mask_keys::MASK {
            if label == "Mask intensity" {
                continue;
            }
            if let Some(field) = openember_graph::mask_keys::field(mask, path) {
                changed |= crate::keyed_params::row(ui, timeline, frame, path, label, field);
            }
        }
    } else {
        for (path, label) in openember_graph::mask_keys::MASK {
            if label != "Mask intensity" {
                continue;
            }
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
                    .color(theme::muted()),
            );
            ui.selectable_value(&mut now_inside, true, "inside");
            ui.selectable_value(&mut now_inside, false, "outside");
        });
        if now_inside != inside {
            mask.invert = !now_inside;
            changed = true;
        }
    }
    // A softness typed into the row above needs the radial falloff switched on.
    mask.set_softness(mask.softness());
    changed
}

/// The `Cuts` row: four choices and a diamond that keys the choice.
///
/// The timeline holds numbers, so the channel is keyed as a code (0 density,
/// 1 heat, 2 both, 3 velocity) and read back with the same mapping.
fn cuts_row(ui: &mut Ui, timeline: &mut Timeline, frame: u32, channel: &mut MaskChannel) -> bool {
    let path = openember_graph::mask_keys::CUTS;
    let keyed = !timeline.keys_of(path).is_empty();
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Cuts")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        let shown = timeline
            .value(path, frame as f32)
            .map(MaskChannel::from_cuts_code)
            .unwrap_or(*channel);
        for choice in MaskChannel::CUTS {
            if ui
                .add_enabled(
                    !keyed,
                    egui::Button::selectable(shown == choice, choice.label()),
                )
                .clicked()
            {
                *channel = choice;
                changed = true;
            }
        }
        let here = timeline.has_key_at(path, frame);
        let icon = if here { "diamond" } else { "circle" };
        let colour = if here {
            theme::accent()
        } else {
            theme::faint()
        };
        let button = openember_ui::icons::small_icon_button(
            ui,
            icon,
            12.0,
            colour,
            if here {
                "remove the key on this frame"
            } else {
                "key this cut on this frame"
            },
        );
        if button.clicked() {
            if here {
                timeline.remove_key(path, frame);
            } else {
                timeline.set_key(path, frame, shown.cuts_code());
            }
            changed = true;
        }
    });
    changed
}
