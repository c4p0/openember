//! The window theme: Meridian 1.1 by default, with the retired Spectrum 2 dark
//! look and the old egui look still selectable.
//!
//! The layout does not change: only colour, type, spacing, radius, control
//! shape and states. Every colour comes from [`crate::meridian`].

use egui::{Id, RichText, Stroke, Ui, vec2};

use crate::theme_style::{legacy, meridian_dark, spectrum_dark};

pub use crate::meridian::*;

/// Which look the window draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// Meridian 1.1, the design system the window uses.
    #[default]
    Meridian,
    /// The retired Spectrum 2 dark look.
    Spectrum,
    /// The egui look the window had before.
    Legacy,
}

impl Theme {
    /// The theme named by `OPENEMBER_THEME`, Meridian when it is unset.
    /// `basis` is accepted as an old name for Meridian.
    pub fn from_env() -> Self {
        match std::env::var("OPENEMBER_THEME").as_deref() {
            Ok("spectrum") => Self::Spectrum,
            Ok("legacy") => Self::Legacy,
            _ => Self::Meridian,
        }
    }

    /// True for the Meridian theme.
    pub fn is_meridian(self) -> bool {
        self == Self::Meridian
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
            Self::Meridian => meridian_dark(),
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
        (SURFACE_2, Stroke::new(FOCUS_WIDTH, ACCENT))
    } else {
        (SURFACE_2, Stroke::new(1.0, LINE))
    }
}

/// Colour of a link line in the graph panel.
pub fn link_color(active: bool) -> egui::Color32 {
    if active { ACCENT } else { MUTED }
}

/// One inspector row: muted label on the left, control on the right, an 8 px
/// gap. The legacy theme keeps the old row.
pub fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    if current(ui.ctx()).is_legacy() {
        ui.horizontal(|ui| {
            ui.label(label);
            add(ui);
        });
    } else {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(FONT_LABEL).color(MUTED));
            ui.add_space(SPACE_8);
            add(ui);
        });
    }
}

/// The primary button: the brand fill with the inverted label, brand-hover on
/// hover. Meridian allows one per view.
pub fn primary_button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.scope(|ui| {
        // The style forces one text colour on every widget, so the inverted
        // label has to be set here as well as on the stroke.
        ui.visuals_mut().override_text_color = Some(ON_BRAND);
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = BRAND;
        widgets.inactive.weak_bg_fill = BRAND;
        widgets.inactive.bg_stroke = Stroke::new(1.0, BRAND);
        widgets.inactive.fg_stroke = Stroke::new(1.0, ON_BRAND);
        widgets.hovered.bg_fill = BRAND_HOVER;
        widgets.hovered.weak_bg_fill = BRAND_HOVER;
        widgets.hovered.bg_stroke = Stroke::new(1.0, BRAND_HOVER);
        widgets.hovered.fg_stroke = Stroke::new(1.0, ON_BRAND);
        widgets.active.bg_fill = BRAND_HOVER;
        widgets.active.weak_bg_fill = BRAND_HOVER;
        widgets.active.fg_stroke = Stroke::new(1.0, ON_BRAND);
        ui.button(RichText::new(text).size(FONT_LABEL))
    })
    .inner
}

/// A section header: 12 px semibold, muted, with a 1 px rule under it.
pub fn section_header(ui: &mut Ui, title: &str) {
    if current(ui.ctx()).is_legacy() {
        ui.strong(title);
    } else {
        ui.label(
            RichText::new(title.to_uppercase())
                .size(FONT_LABEL)
                .strong()
                .color(MUTED),
        );
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(width, 1.0), egui::Sense::hover());
        ui.painter()
            .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, LINE));
    }
}
