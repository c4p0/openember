//! The egui styles: Basis (default), the retired Spectrum 2 dark, and legacy.

use egui::{CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals, vec2};

use crate::basis::{
    ACCENT, ACCENT_DEEP, ANIM_SM, BORDER_STRONG, BORDER_SUBTLE, CONTROL_HEIGHT_SMALL,
    CONTROL_WIDTH, ELEVATED, FOCUS_WIDTH, FONT_BODY, FONT_LABEL, FONT_SECTION, FONT_SMALL, LAYER_1,
    LAYER_2, NEGATIVE, NOTICE, PASTEBOARD, RADIUS_CONTROL, RADIUS_PANEL, SHADOW_3, SHADOW_INK,
    SPACE_4, SPACE_8, SPACE_12, TEXT,
};

/// The Basis style: neutral surfaces, one blue accent, orange for warnings.
pub fn basis_dark() -> egui::Style {
    let mut style = egui::Style::default();
    style.spacing.item_spacing = vec2(SPACE_8, SPACE_4);
    style.spacing.button_padding = vec2(SPACE_8, SPACE_4);
    style.spacing.interact_size = vec2(CONTROL_WIDTH, CONTROL_HEIGHT_SMALL);
    style.spacing.slider_width = 110.0;
    style.spacing.indent = SPACE_12;
    style.spacing.menu_margin = egui::Margin::same(SPACE_4 as i8);
    style.animation_time = ANIM_SM;
    // A solid scroll bar with a visible track: a short window still reads.
    style.spacing.scroll = egui::style::ScrollStyle::solid();

    let radius = CornerRadius::same(RADIUS_CONTROL);
    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = LAYER_1;
    visuals.window_fill = LAYER_1;
    visuals.faint_bg_color = LAYER_2;
    visuals.extreme_bg_color = PASTEBOARD;
    visuals.window_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    let (dy, blur, alpha) = SHADOW_3;
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, dy as i8],
        blur: blur as u8,
        spread: 0,
        color: SHADOW_INK.gamma_multiply(alpha as f32 / 255.0),
    };
    visuals.popup_shadow = visuals.window_shadow;
    visuals.window_corner_radius = CornerRadius::same(RADIUS_PANEL);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_PANEL);
    visuals.hyperlink_color = ACCENT;
    visuals.warn_fg_color = NOTICE;
    visuals.error_fg_color = NEGATIVE;
    visuals.selection = egui::style::Selection {
        bg_fill: ACCENT_DEEP,
        stroke: Stroke::new(1.0, ACCENT),
    };
    visuals.widgets.noninteractive.bg_fill = LAYER_1;
    visuals.widgets.noninteractive.weak_bg_fill = LAYER_1;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.noninteractive.corner_radius = radius;
    visuals.widgets.inactive.bg_fill = LAYER_2;
    visuals.widgets.inactive.weak_bg_fill = LAYER_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.corner_radius = radius;
    visuals.widgets.hovered.bg_fill = ELEVATED;
    visuals.widgets.hovered.weak_bg_fill = ELEVATED;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.active.bg_fill = ACCENT_DEEP;
    visuals.widgets.active.weak_bg_fill = ACCENT_DEEP;
    visuals.widgets.active.bg_stroke = Stroke::new(FOCUS_WIDTH, ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.open.bg_fill = ELEVATED;
    visuals.widgets.open.weak_bg_fill = LAYER_2;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.open.corner_radius = radius;
    style.visuals = visuals;

    let proportional = FontFamily::Proportional;
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(FONT_SMALL, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(FONT_BODY, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(FONT_LABEL, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(FONT_SECTION, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(FONT_LABEL, FontFamily::Monospace),
    );
    style
}

/// The retired Spectrum 2 dark style, kept for `OPENEMBER_THEME=spectrum`.
pub fn spectrum_dark() -> egui::Style {
    use crate::basis::spectrum as s;

    let mut style = egui::Style::default();
    style.spacing.item_spacing = vec2(SPACE_8, SPACE_4);
    style.spacing.button_padding = vec2(SPACE_8, SPACE_4);
    style.spacing.interact_size = vec2(40.0, CONTROL_HEIGHT_SMALL);
    style.spacing.slider_width = 110.0;
    style.spacing.indent = SPACE_12;
    style.spacing.menu_margin = egui::Margin::same(SPACE_4 as i8);

    let radius = CornerRadius::same(RADIUS_CONTROL);
    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;
    visuals.override_text_color = Some(s::TEXT);
    visuals.panel_fill = s::LAYER_1;
    visuals.window_fill = s::LAYER_1;
    visuals.faint_bg_color = s::LAYER_2;
    visuals.extreme_bg_color = s::PASTEBOARD;
    visuals.window_stroke = Stroke::new(1.0, s::BORDER_SUBTLE);
    visuals.window_corner_radius = CornerRadius::same(RADIUS_PANEL);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_PANEL);
    visuals.hyperlink_color = s::ACCENT;
    visuals.warn_fg_color = s::NOTICE;
    visuals.error_fg_color = s::NEGATIVE;
    visuals.selection = egui::style::Selection {
        bg_fill: s::ACCENT.gamma_multiply(0.35),
        stroke: Stroke::new(1.0, s::ACCENT),
    };
    visuals.widgets.noninteractive.bg_fill = s::LAYER_1;
    visuals.widgets.noninteractive.weak_bg_fill = s::LAYER_1;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, s::BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, s::TEXT);
    visuals.widgets.noninteractive.corner_radius = radius;
    visuals.widgets.inactive.bg_fill = s::ELEVATED;
    visuals.widgets.inactive.weak_bg_fill = s::LAYER_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, s::BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, s::TEXT);
    visuals.widgets.inactive.corner_radius = radius;
    visuals.widgets.hovered.bg_fill = s::BORDER_SUBTLE;
    visuals.widgets.hovered.weak_bg_fill = s::ELEVATED;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, s::BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, s::TEXT);
    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.active.bg_fill = s::ACCENT.gamma_multiply(0.45);
    visuals.widgets.active.weak_bg_fill = s::ACCENT.gamma_multiply(0.30);
    visuals.widgets.active.bg_stroke = Stroke::new(FOCUS_WIDTH, s::ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, s::TEXT);
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.open.bg_fill = s::ELEVATED;
    visuals.widgets.open.weak_bg_fill = s::LAYER_2;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, s::BORDER_STRONG);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, s::TEXT);
    visuals.widgets.open.corner_radius = radius;
    style.visuals = visuals;

    let proportional = FontFamily::Proportional;
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(FONT_SMALL, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(FONT_BODY, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(FONT_LABEL, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(FONT_SECTION, proportional.clone()),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(FONT_LABEL, FontFamily::Monospace),
    );
    style
}

/// The egui look the window had before this piece.
pub fn legacy() -> egui::Style {
    egui::Style::default()
}
