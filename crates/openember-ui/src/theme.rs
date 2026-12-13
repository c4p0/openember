//! The window theme: Meridian 1.1 by default, with the retired Spectrum 2 dark
//! look and the old egui look still selectable.
//!
//! The layout does not change: only colour, type, spacing, radius, control
//! shape and states. Every colour comes from [`crate::meridian`].

use egui::{Color32, Id, RichText, Stroke, Ui, vec2};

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
    // The node details filters hide a row before it draws anything.
    if !crate::details::row_visible(ui, label) {
        return;
    }
    if current(ui.ctx()).is_legacy() {
        ui.horizontal(|ui| {
            ui.label(label);
            add(ui);
            crate::details::chip(ui, label);
            crate::details::arrived(ui, label);
            crate::details::arrived(ui, label);
        });
    } else {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(FONT_LABEL).color(MUTED));
            ui.add_space(SPACE_8);
            add(ui);
            crate::details::chip(ui, label);
            crate::details::arrived(ui, label);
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

/// True when the window draws the light Meridian palette.
static LIGHT_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// True when the light palette is on. The app starts dark.
pub fn light_mode() -> bool {
    LIGHT_MODE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Switches between the dark palette and the light one.
pub fn set_light_mode(on: bool) {
    LIGHT_MODE.store(on, std::sync::atomic::Ordering::Relaxed);
}

fn pick(dark: Color32, light: Color32) -> Color32 {
    if light_mode() { light } else { dark }
}

/// Page background.
pub fn bg() -> Color32 {
    pick(BG, Color32::from_rgb(0xF1, 0xF1, 0xF3))
}

/// A panel surface.
pub fn surface() -> Color32 {
    pick(SURFACE, Color32::from_rgb(0xFF, 0xFF, 0xFF))
}

/// A raised surface.
pub fn surface_2() -> Color32 {
    pick(SURFACE_2, Color32::from_rgb(0xF9, 0xF9, 0xFA))
}

/// A sunken surface.
pub fn surface_3() -> Color32 {
    pick(SURFACE_3, Color32::from_rgb(0xEC, 0xEC, 0xEF))
}

/// A hairline.
pub fn line() -> Color32 {
    pick(LINE, Color32::from_rgb(0xE0, 0xE0, 0xE5))
}

/// Body text.
pub fn text() -> Color32 {
    pick(TEXT, Color32::from_rgb(0x1A, 0x1A, 0x1C))
}

/// Secondary text.
pub fn muted() -> Color32 {
    pick(MUTED, Color32::from_rgb(0x5A, 0x5A, 0x62))
}

/// Quiet text and marks.
pub fn faint() -> Color32 {
    pick(FAINT, Color32::from_rgb(0x84, 0x84, 0x8C))
}

/// Accent marks. The ember red reads the same on both palettes.
pub fn accent() -> Color32 {
    ACCENT
}

/// A deep accent mark.
pub fn accent_deep() -> Color32 {
    ACCENT_DEEP
}

/// A notice mark.
pub fn notice() -> Color32 {
    NOTICE
}

/// A positive mark.
pub fn positive() -> Color32 {
    POSITIVE
}

/// A negative mark.
pub fn negative() -> Color32 {
    NEGATIVE
}

/// A danger mark.
pub fn danger() -> Color32 {
    DANGER
}

/// A card edge.
pub fn card_edge() -> Color32 {
    pick(CARD_EDGE, Color32::from_rgb(0xD6, 0xD6, 0xDC))
}

/// A dim overlay. It is dark on the dark palette and near white on the light
/// one, so the ink in front of it keeps its contrast either way.
pub fn overlay() -> Color32 {
    pick(
        OVERLAY,
        Color32::from_rgba_premultiplied(0xE6, 0xE6, 0xE6, 0xF2),
    )
}

/// An idle wire.
pub fn wire() -> Color32 {
    pick(WIRE, Color32::from_rgb(0xB4, 0xB4, 0xBC))
}

/// A live wire.
pub fn wire_active() -> Color32 {
    WIRE_ACTIVE
}

/// The timeline track.
pub fn track() -> Color32 {
    pick(TRACK, Color32::from_rgb(0xE6, 0xE6, 0xEA))
}

/// The filled part of a track.
pub fn track_fill() -> Color32 {
    TRACK_FILL
}

/// The playhead.
pub fn playhead() -> Color32 {
    PLAYHEAD
}

/// A drop shadow.
pub fn shadow_color() -> Color32 {
    pick(SHADOW_COLOR, Color32::from_rgb(0x9A, 0x9A, 0xA4))
}

/// The Meridian style with the light palette.
pub fn light_style() -> egui::Style {
    let mut style = meridian_dark();
    style.visuals = egui::Visuals::light();
    style.visuals.panel_fill = bg();
    style.visuals.window_fill = surface();
    style.visuals.extreme_bg_color = surface_2();
    style.visuals.faint_bg_color = surface_2();
    style.visuals.override_text_color = Some(text());
    style.visuals.window_stroke = Stroke::new(1.0, line());
    style.visuals.selection.bg_fill = accent().gamma_multiply(0.35);
    style
}
