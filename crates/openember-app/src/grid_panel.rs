//! The grid list of the Simulation node: a row per field, with its resolution,
//! its memory and the box toggle.
//!
//! The main grid carries every field at `grid_resolution`. A row set to half or
//! quarter gets a grid of its own at that fraction, so smoke, fire, embers and a
//! custom field can cost different amounts. The list shows what each grid costs
//! and lets the viewport draw it as a box.

use egui::{RichText, Ui};
use openember_core::{Grid, GridPlan, GridRole};
use openember_graph::{Graph, NodeId, NodeKind};
use openember_ui::theme;

/// Bytes one cell of a grid costs: six `f32` fields.
const BYTES_PER_CELL: u64 = 24;

/// The divisors the dropdown offers, with their words.
const SCALES: [(u32, &str); 3] = [(1, "1× main"), (2, "½ half"), (4, "¼ quarter")];

/// The same list, with the memory the device allows.
///
/// A `budget` of zero means the limit is not known, so nothing is called out as
/// too large. The panel calls this once the app passes the solver's limit; until
/// then `panel` draws the list with no budget.
#[allow(dead_code)]
pub(crate) fn panel_with_budget(
    ui: &mut Ui,
    graph: &mut Graph,
    id: NodeId,
    main: Grid,
    budget: u64,
) -> bool {
    draw(ui, graph, id, main, budget)
}

/// The warning under the total, when the grids need more than the device has.
pub(crate) fn warning(total: u64, budget: u64) -> Option<String> {
    if budget == 0 || total <= budget {
        return None;
    }
    Some(format!(
        "does not fit: needs {}, this device allows {}",
        openember_ui::memory_text(total),
        openember_ui::memory_text(budget)
    ))
}

fn draw(ui: &mut Ui, graph: &mut Graph, id: NodeId, main: Grid, budget: u64) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Simulation(params) = &mut node.kind else {
        return false;
    };
    let mut settings = params.grids;
    let mut changed = false;
    let plan = GridPlan::build(main, &settings.specs());
    ui.label(
        RichText::new("Grids")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.label(
        RichText::new(format!(
            "{} grid(s) · {} · {:.1} MB",
            plan.all().len(),
            plan.all()
                .iter()
                .map(|grid| format!("{}³", grid.size[0]))
                .collect::<Vec<_>>()
                .join(" + "),
            plan.memory_bytes() as f32 / (1024.0 * 1024.0),
        ))
        .size(theme::FONT_SMALL)
        .color(theme::muted()),
    );
    ui.add_space(2.0);
    for role in GridRole::ALL {
        let divisor = settings.divisor(role);
        let row = GridPlan::build(main, &[openember_core::GridSpec::new(role, divisor)]);
        let grid = row.all().last().copied().unwrap_or(main);
        let bytes = grid.cell_count() as u64 * BYTES_PER_CELL;
        ui.horizontal(|ui| {
            if ui
                .checkbox(&mut settings.shown[openember_graph::role_index(role)], "")
                .on_hover_text("draw this grid as a box in the viewport")
                .changed()
            {
                changed = true;
            }
            let text = format!("{}  {}³", role.label(), grid.size[0]);
            ui.label(
                RichText::new(text)
                    .size(theme::FONT_SMALL)
                    .color(theme::text()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let current = SCALES
                    .iter()
                    .find(|(value, _)| *value == divisor)
                    .map(|(_, label)| *label)
                    .unwrap_or("off");
                egui::ComboBox::from_id_salt(("openember_grid_scale", role.label()))
                    .selected_text(RichText::new(current).size(theme::FONT_SMALL))
                    .width(96.0)
                    .show_ui(ui, |ui| {
                        for (value, label) in SCALES {
                            if ui
                                .selectable_label(divisor == value, label)
                                .on_hover_text(memory_text_for(value, main))
                                .clicked()
                                && divisor != value
                            {
                                settings.set_divisor(role, value);
                                changed = true;
                            }
                        }
                    });
                ui.label(
                    RichText::new(format!("{:.1} MB", bytes as f32 / (1024.0 * 1024.0)))
                        .size(theme::FONT_SMALL)
                        .monospace()
                        .color(theme::muted()),
                );
            });
        });
    }
    // The total sits under the rows, so the cost of a choice reads at once.
    let total = GridPlan::build(main, &settings.specs()).memory_bytes();
    ui.label(
        RichText::new(format!(
            "all grids {:.1} MB · {} cells",
            total as f32 / (1024.0 * 1024.0),
            GridPlan::build(main, &settings.specs()).cells()
        ))
        .size(theme::FONT_SMALL)
        .color(theme::muted()),
    );
    if let Some(text) = warning(total, budget) {
        ui.label(
            RichText::new(text)
                .size(theme::FONT_SMALL)
                .color(theme::danger()),
        );
    }
    if changed {
        params.grids = settings;
    }
    changed
}

/// The memory of one scale, for the tooltip of a dropdown item.
fn memory_text_for(divisor: u32, main: Grid) -> String {
    let spec = openember_core::GridSpec::new(GridRole::Density, divisor);
    let grid = spec.grid(main);
    let bytes = grid.cell_count() as u64 * BYTES_PER_CELL;
    format!(
        "{}³ · {:.1} MB · step {}× the main step",
        grid.size[0],
        bytes as f32 / (1024.0 * 1024.0),
        divisor.max(1)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_total_over_the_limit_warns_with_both_figures() {
        let text = warning(3 * 1024 * 1024 * 1024, 512 * 1024 * 1024).expect("a warning");
        assert!(text.starts_with("does not fit: needs 3.0 GB"), "{text}");
        assert!(text.ends_with("this device allows 512.0 MB"), "{text}");
    }

    #[test]
    fn a_total_that_fits_or_an_unknown_limit_stays_quiet() {
        assert!(warning(1024, 2048).is_none());
        assert!(warning(1024, 0).is_none(), "an unknown limit says nothing");
    }
}
