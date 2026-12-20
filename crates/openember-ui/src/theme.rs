//! The window theme: GitHub Primer by default, with the old Meridian dark
//! look, the retired Spectrum 2 dark look and the plain egui look still
//! selectable through `OPENEMBER_THEME`.
//!
//! Colour roles come from [`crate::primer`]. The palette is dark when the app
//! starts; [`set_light_mode`] switches every role accessor and the egui style
//! to the Primer light (day) roles.

use egui::{Color32, Id, RichText, Stroke, Ui, vec2};

use crate::theme_style::{legacy, meridian_dark, primer_dark, primer_light, spectrum_dark};

pub use crate::primer::*;

/// Which look the window draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// GitHub Primer, light or dark, the design system the window uses.
    #[default]
    Primer,
    /// The old Meridian 1.1 dark look.
    Meridian,
    /// The retired Spectrum 2 dark look.
    Spectrum,
    /// The egui look the window had before.
    Legacy,
}

impl Theme {
    /// The theme named by `OPENEMBER_THEME`, Primer when it is unset.
    pub fn from_env() -> Self {
        match std::env::var("OPENEMBER_THEME").as_deref() {
            Ok("meridian") | Ok("basis") => Self::Meridian,
            Ok("spectrum") => Self::Spectrum,
            Ok("legacy") => Self::Legacy,
            _ => Self::Primer,
        }
    }

    /// True for the Primer theme.
    pub fn is_primer(self) -> bool {
        self == Self::Primer
    }

    /// True for the old Meridian theme.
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

    /// The egui style for this theme (the dark palette for Primer).
    pub fn style(self) -> egui::Style {
        match self {
            Self::Primer => primer_dark(),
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

/// True when the window draws the light Primer palette.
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

// --- Primer colour roles, dark and light ----------------------------------

/// Page background: `canvas.inset`.
pub fn bg() -> Color32 {
    pick(BG, crate::primer::light::CANVAS_INSET)
}

/// A panel surface: `canvas.default`.
pub fn surface() -> Color32 {
    pick(SURFACE, crate::primer::light::CANVAS_DEFAULT)
}

/// A raised surface and field fill: `canvas.subtle`.
pub fn surface_2() -> Color32 {
    pick(SURFACE_2, crate::primer::light::CANVAS_SUBTLE)
}

/// A sunken surface: `neutral.subtle`.
pub fn surface_3() -> Color32 {
    pick(SURFACE_3, crate::primer::light::NEUTRAL_SUBTLE)
}

/// A hairline: `border.default`.
pub fn line() -> Color32 {
    pick(LINE, crate::primer::light::BORDER_DEFAULT)
}

/// A quiet hairline: `border.muted`.
pub fn line_muted() -> Color32 {
    pick(
        crate::primer::dark::BORDER_MUTED,
        crate::primer::light::BORDER_MUTED,
    )
}

/// A strong border: `border.emphasis`.
pub fn line_strong() -> Color32 {
    pick(LINE_STRONG, crate::primer::light::BORDER_EMPHASIS)
}

/// Body text: `fg.default`.
pub fn text() -> Color32 {
    pick(TEXT, crate::primer::light::FG_DEFAULT)
}

/// Secondary text: `fg.muted`.
pub fn muted() -> Color32 {
    pick(MUTED, crate::primer::light::FG_MUTED)
}

/// Quiet text and marks: `fg.subtle`.
pub fn faint() -> Color32 {
    pick(FAINT, crate::primer::light::FG_SUBTLE)
}

/// Accent marks: `accent.fg`.
pub fn accent() -> Color32 {
    pick(ACCENT, crate::primer::light::ACCENT_FG)
}

/// A deep accent mark: `accent.muted`.
pub fn accent_deep() -> Color32 {
    pick(ACCENT_DEEP, crate::primer::light::ACCENT_MUTED)
}

/// The primary button fill: `accent.emphasis`.
pub fn brand() -> Color32 {
    pick(BRAND, crate::primer::light::ACCENT_EMPHASIS)
}

/// The primary button hover fill: `accent.emphasisHover`.
pub fn brand_hover() -> Color32 {
    pick(BRAND_HOVER, crate::primer::light::ACCENT_EMPHASIS_HOVER)
}

/// Text on the primary button: `fg.onEmphasis`.
pub fn on_brand() -> Color32 {
    pick(ON_BRAND, crate::primer::light::FG_ON_EMPHASIS)
}

/// A notice mark: `attention.fg`.
pub fn notice() -> Color32 {
    pick(NOTICE, crate::primer::light::ATTENTION_FG)
}

/// A positive mark: `success.fg`.
pub fn positive() -> Color32 {
    pick(POSITIVE, crate::primer::light::SUCCESS_FG)
}

/// A negative mark: `danger.fg`.
pub fn negative() -> Color32 {
    pick(NEGATIVE, crate::primer::light::DANGER_FG)
}

/// A danger mark: `danger.fg`.
pub fn danger() -> Color32 {
    pick(DANGER, crate::primer::light::DANGER_FG)
}

/// The danger button fill: `danger.emphasis`.
pub fn danger_fill() -> Color32 {
    pick(
        crate::primer::dark::DANGER_EMPHASIS,
        crate::primer::light::DANGER_EMPHASIS,
    )
}

/// A card edge: `border.default`.
pub fn card_edge() -> Color32 {
    pick(CARD_EDGE, crate::primer::light::BORDER_DEFAULT)
}

/// The hover fill of a secondary button or an icon button: `neutral.subtle`.
pub fn hover_fill() -> Color32 {
    pick(
        crate::primer::dark::NEUTRAL_SUBTLE,
        crate::primer::light::NEUTRAL_MUTED,
    )
}

/// The pressed fill of a control: `neutral.muted`.
pub fn active_fill() -> Color32 {
    pick(
        crate::primer::dark::NEUTRAL_MUTED,
        crate::primer::light::BORDER_DEFAULT,
    )
}

/// A dim overlay.
pub fn overlay() -> Color32 {
    pick(OVERLAY, crate::primer::light::CANVAS_OVERLAY)
}

/// An idle wire.
pub fn wire() -> Color32 {
    pick(WIRE, crate::primer::light::NEUTRAL_EMPHASIS)
}

/// A live wire.
pub fn wire_active() -> Color32 {
    pick(WIRE_ACTIVE, crate::primer::light::ACCENT_FG)
}

/// The timeline track.
pub fn track() -> Color32 {
    pick(TRACK, crate::primer::light::BORDER_DEFAULT)
}

/// The filled part of a track.
pub fn track_fill() -> Color32 {
    pick(TRACK_FILL, crate::primer::light::FG_SUBTLE)
}

/// The playhead.
pub fn playhead() -> Color32 {
    pick(PLAYHEAD, crate::primer::light::ACCENT_FG)
}

/// A drop shadow.
pub fn shadow_color() -> Color32 {
    pick(SHADOW_COLOR, SHADOW_COLOR)
}

/// A muted accent wash: `accent.muted`.
pub fn accent_muted() -> Color32 {
    pick(ACCENT_DEEP, crate::primer::light::ACCENT_MUTED)
}

/// A success wash: `success.muted`.
pub fn success_muted() -> Color32 {
    pick(
        crate::primer::dark::SUCCESS_MUTED,
        crate::primer::light::SUCCESS_MUTED,
    )
}

/// A warning wash: `attention.muted`.
pub fn attention_muted() -> Color32 {
    pick(
        crate::primer::dark::ATTENTION_MUTED,
        crate::primer::light::ATTENTION_MUTED,
    )
}

/// A danger wash: `danger.muted`.
pub fn danger_muted() -> Color32 {
    pick(
        crate::primer::dark::DANGER_MUTED,
        crate::primer::light::DANGER_MUTED,
    )
}

/// Fill and border of one node card in the graph panel.
pub fn node_colors(selected: bool) -> (egui::Color32, Stroke) {
    if selected {
        (surface_2(), Stroke::new(FOCUS_WIDTH, accent()))
    } else {
        (surface_2(), Stroke::new(1.0, line()))
    }
}

/// Colour of a link line in the graph panel.
pub fn link_color(active: bool) -> egui::Color32 {
    if active { accent() } else { muted() }
}

/// One inspector row: muted label on the left, control on the right, an 8 px
/// gap.
pub fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    // The node details filters hide a row before it draws anything.
    if !crate::details::row_visible(ui, label) {
        return;
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(FONT_LABEL).color(muted()));
        ui.add_space(SPACE_8);
        add(ui);
        crate::details::chip(ui, label);
        crate::details::arrived(ui, label);
    });
}

/// The primary button: the Primer accent fill with the inverted label, and
/// the emphasis-hover fill on hover. Primer allows one primary action per view.
pub fn primary_button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(on_brand());
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = brand();
        widgets.inactive.weak_bg_fill = brand();
        widgets.inactive.bg_stroke = Stroke::new(1.0, brand());
        widgets.inactive.fg_stroke = Stroke::new(1.0, on_brand());
        widgets.hovered.bg_fill = brand_hover();
        widgets.hovered.weak_bg_fill = brand_hover();
        widgets.hovered.bg_stroke = Stroke::new(1.0, brand_hover());
        widgets.hovered.fg_stroke = Stroke::new(1.0, on_brand());
        widgets.active.bg_fill = brand_hover();
        widgets.active.weak_bg_fill = brand_hover();
        widgets.active.fg_stroke = Stroke::new(1.0, on_brand());
        ui.add(
            egui::Button::new(RichText::new(text).size(FONT_LABEL))
                .min_size(vec2(0.0, CONTROL_HEIGHT_SMALL)),
        )
    })
    .inner
}

/// The danger button: `danger.emphasis` fill with white text.
pub fn danger_button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(Color32::WHITE);
        let fill = danger_fill();
        let hover = pick(
            crate::primer::dark::DANGER_EMPHASIS_HOVER,
            crate::primer::light::DANGER_EMPHASIS_HOVER,
        );
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = fill;
        widgets.inactive.weak_bg_fill = fill;
        widgets.inactive.bg_stroke = Stroke::new(1.0, fill);
        widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        widgets.hovered.bg_fill = hover;
        widgets.hovered.weak_bg_fill = hover;
        widgets.hovered.bg_stroke = Stroke::new(1.0, hover);
        widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        widgets.active.bg_fill = hover;
        widgets.active.weak_bg_fill = hover;
        widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        ui.add(
            egui::Button::new(RichText::new(text).size(FONT_LABEL))
                .min_size(vec2(0.0, CONTROL_HEIGHT_SMALL)),
        )
    })
    .inner
}

/// A default (secondary) Primer button: `canvas.subtle` fill, `border.default`
/// edge, 6 px radius and a 28 px control height.
pub fn button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(FONT_LABEL))
            .min_size(vec2(0.0, CONTROL_HEIGHT_SMALL)),
    )
}

/// A small status badge: a role wash with role text, like a Primer Counter
/// or Label pill.
pub fn badge(ui: &mut Ui, text: &str, fill: Color32, text_color: Color32) -> egui::Response {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(egui::CornerRadius::same(RADIUS_SMALL))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(text).size(FONT_SMALL).color(text_color))
                    .selectable(false),
            )
        })
        .inner
}

/// A Primer Label pill using the accent wash.
pub fn accent_badge(ui: &mut Ui, text: &str) -> egui::Response {
    badge(ui, text, accent_muted(), accent())
}

/// A section header: 12 px semibold, muted, with a 1 px rule under it.
pub fn section_header(ui: &mut Ui, title: &str) {
    if current(ui.ctx()).is_legacy() {
        ui.strong(title);
    } else {
        ui.label(
            RichText::new(title.to_uppercase())
                .size(FONT_SMALL)
                .strong()
                .color(muted()),
        );
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(width, 1.0), egui::Sense::hover());
        ui.painter()
            .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, line()));
    }
}

/// The Primer style with the light palette.
pub fn light_style() -> egui::Style {
    primer_light()
}

/// The Primer style with the dark palette (the default).
pub fn dark_style() -> egui::Style {
    primer_dark()
}
