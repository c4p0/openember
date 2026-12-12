//! The window theme: Basis by default, with the retired Spectrum 2 dark look
//! and the old egui look still selectable.
//!
//! The layout does not change: only colour, type, spacing, radius, control
//! shape and states. Every colour comes from [`crate::basis`].

use egui::{Id, RichText, Stroke, Ui, vec2};

use crate::theme_style::{basis_dark, legacy, spectrum_dark};

pub use crate::basis::*;

/// Which look the window draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// Basis, the design system every product uses.
    #[default]
    Basis,
    /// The retired Spectrum 2 dark look.
    Spectrum,
    /// The egui look the window had before.
    Legacy,
}

impl Theme {
    /// The theme named by `OPENEMBER_THEME`, Basis when it is unset.
    pub fn from_env() -> Self {
        match std::env::var("OPENEMBER_THEME").as_deref() {
            Ok("spectrum") => Self::Spectrum,
            Ok("legacy") => Self::Legacy,
            _ => Self::Basis,
        }
    }

    /// True for the Basis theme.
    pub fn is_basis(self) -> bool {
        self == Self::Basis
    }

    /// True for the retired Spectrum theme.
    pub fn is_spectrum(self) -> bool {
        self == Self::Spectrum
    }

    /// True for the plain egui look.
    pub fn is_legacy(self) -> bool {
        self == Self::Legacy
    }

    /// The egui style for this theme.
    pub fn style(self) -> egui::Style {
        match self {
            Self::Basis => basis_dark(),
            Self::Spectrum => spectrum_dark(),
            Self::Legacy => legacy(),
        }
    }

    /// Stores the theme so the panel helpers can read it back.
    pub fn set_current(self, context: &egui::Context) {
        context.data_mut(|data| data.insert_temp(Id::NULL, self));
    }
}

/// The theme stored by [`Theme::set_current`].
pub fn current(context: &egui::Context) -> Theme {
    context
        .data(|data| data.get_temp::<Theme>(Id::NULL))
        .unwrap_or_default()
}

/// Fill and border of one node card in the graph panel.
pub fn node_colors(selected: bool) -> (egui::Color32, Stroke) {
    if selected {
        (LAYER_2, Stroke::new(FOCUS_WIDTH, ACCENT))
    } else {
        (LAYER_2, Stroke::new(1.0, BORDER_SUBTLE))
    }
}

/// Colour of a link line in the graph panel.
pub fn link_color(active: bool) -> egui::Color32 {
    if active { ACCENT } else { TEXT_SUBDUED }
}

/// One inspector row: subdued label on the left, control on the right, an
/// 8 px gap. The legacy theme keeps the old row.
pub fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    if current(ui.ctx()).is_legacy() {
        ui.horizontal(|ui| {
            ui.label(label);
            add(ui);
        });
    } else {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(FONT_LABEL).color(TEXT_SUBDUED));
            ui.add_space(SPACE_8);
            add(ui);
        });
    }
}

/// The primary button: blue-600 fill with a white label, blue-700 on hover.
pub fn primary_button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.scope(|ui| {
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = ACCENT_STRONG;
        widgets.inactive.weak_bg_fill = ACCENT_STRONG;
        widgets.inactive.bg_stroke = Stroke::new(1.0, ACCENT_STRONG);
        widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        widgets.hovered.bg_fill = ACCENT_DEEP;
        widgets.hovered.weak_bg_fill = ACCENT_DEEP;
        widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
        ui.button(RichText::new(text).size(FONT_LABEL))
    })
    .inner
}

/// A section header: 12 px semibold, subdued, with a 1 px rule under it.
pub fn section_header(ui: &mut Ui, title: &str) {
    if current(ui.ctx()).is_legacy() {
        ui.strong(title);
    } else {
        ui.label(
            RichText::new(title.to_uppercase())
                .size(FONT_LABEL)
                .strong()
                .color(TEXT_SUBDUED),
        );
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(width, 1.0), egui::Sense::hover());
        ui.painter().hline(
            rect.x_range(),
            rect.center().y,
            Stroke::new(1.0, BORDER_SUBTLE),
        );
    }
}
