//! The egui styles: Meridian 1.1 (default), the retired Spectrum 2 dark, and
//! legacy.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals, vec2};

use crate::meridian::{
    ACCENT, ACCENT_DEEP, ANIM_SM, BUTTON_PAD, CONTROL_HEIGHT_SMALL, CONTROL_WIDTH, FOCUS_WIDTH,
    FONT_BODY, FONT_LABEL, FONT_SECTION, FONT_SMALL, LINE, LINE_STRONG, NEGATIVE, NOTICE,
    RADIUS_CONTROL, RADIUS_PANEL, SHADOW_3, SHADOW_COLOR, SPACE_4, SPACE_8, SPACE_12, SURFACE,
    SURFACE_2, SURFACE_3, TEXT,
};

/// The Meridian 1.1 style: ink surfaces, hairlines, one accent for selection,
/// status colours for meaning, and the 4 / 8 / 12 / 20 radius scale.
pub fn meridian_dark() -> egui::Style {
    let mut style = egui::Style::default();
    style.spacing.item_spacing = vec2(SPACE_8, SPACE_4);
    style.spacing.button_padding = vec2(BUTTON_PAD.0, BUTTON_PAD.1);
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
    visuals.panel_fill = SURFACE;
    visuals.window_fill = SURFACE;
    visuals.faint_bg_color = SURFACE_2;
    visuals.extreme_bg_color = crate::meridian::BG;
    visuals.window_stroke = Stroke::new(1.0, LINE);
    // Elevation 3: `--shadow-3`.
    let (dy, blur, alpha) = SHADOW_3;
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, dy as i8],
        blur: blur as u8,
        spread: 0,
        color: SHADOW_COLOR.gamma_multiply(alpha as f32 / 255.0),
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
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.noninteractive.weak_bg_fill = SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.noninteractive.corner_radius = radius;
    // Inputs and fields sit on `--surface-2` with a strong border.
    visuals.widgets.inactive.bg_fill = SURFACE_2;
    visuals.widgets.inactive.weak_bg_fill = SURFACE_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE_STRONG);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.corner_radius = radius;
    // Hover fills with `--surface-3`.
    visuals.widgets.hovered.bg_fill = SURFACE_3;
    visuals.widgets.hovered.weak_bg_fill = SURFACE_3;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, LINE_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.active.bg_fill = SURFACE_3;
    visuals.widgets.active.weak_bg_fill = SURFACE_3;
    visuals.widgets.active.bg_stroke = Stroke::new(FOCUS_WIDTH, ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.open.bg_fill = SURFACE_3;
    visuals.widgets.open.weak_bg_fill = SURFACE_2;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, LINE_STRONG);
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

/// The Primer dark style: `canvas.default` panels, `canvas.subtle` fields,
/// `border.default` hairlines, one accent for selection, status colours for
/// meaning, 6 px controls and the 4 px spacing scale.
pub fn primer_dark() -> egui::Style {
    use crate::primer::dark as d;

    let mut style = egui::Style::default();
    style.spacing.item_spacing = vec2(crate::primer::SPACE_8, crate::primer::SPACE_4);
    style.spacing.button_padding = vec2(crate::primer::BUTTON_PAD.0, crate::primer::BUTTON_PAD.1);
    style.spacing.interact_size = vec2(40.0, crate::primer::CONTROL_HEIGHT_SMALL);
    style.spacing.slider_width = 110.0;
    style.spacing.indent = crate::primer::SPACE_12;
    style.spacing.menu_margin = egui::Margin::same(crate::primer::SPACE_4 as i8);
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.animation_time = crate::primer::ANIM_SM;
    primer_type(&mut style);

    let radius = CornerRadius::same(crate::primer::RADIUS_CONTROL);
    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;
    visuals.override_text_color = Some(d::FG_DEFAULT);
    visuals.panel_fill = d::CANVAS_DEFAULT;
    visuals.window_fill = d::CANVAS_OVERLAY;
    visuals.faint_bg_color = d::CANVAS_SUBTLE;
    visuals.extreme_bg_color = d::CANVAS_SUBTLE;
    visuals.window_stroke = Stroke::new(1.0, d::BORDER_DEFAULT);
    let (dy, blur, alpha) = crate::primer::SHADOW_LARGE;
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, dy as i8],
        blur: blur as u8,
        spread: 0,
        color: Color32::from_black_alpha(alpha),
    };
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(72),
    };
    visuals.window_corner_radius = CornerRadius::same(crate::primer::RADIUS_PANEL);
    visuals.menu_corner_radius = CornerRadius::same(crate::primer::RADIUS_PANEL);
    visuals.hyperlink_color = d::ACCENT_FG;
    visuals.warn_fg_color = d::ATTENTION_FG;
    visuals.error_fg_color = d::DANGER_FG;
    visuals.selection = egui::style::Selection {
        bg_fill: d::ACCENT_MUTED,
        stroke: Stroke::new(1.0, d::ACCENT_FG),
    };
    visuals.widgets.noninteractive.bg_fill = d::CANVAS_DEFAULT;
    visuals.widgets.noninteractive.weak_bg_fill = d::CANVAS_DEFAULT;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, d::BORDER_DEFAULT);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, d::FG_DEFAULT);
    visuals.widgets.noninteractive.corner_radius = radius;
    // Default (secondary) button: `neutral.subtle` fill, `border.default`.
    visuals.widgets.inactive.bg_fill = d::NEUTRAL_SUBTLE;
    visuals.widgets.inactive.weak_bg_fill = d::NEUTRAL_SUBTLE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, d::BORDER_DEFAULT);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, d::FG_DEFAULT);
    visuals.widgets.inactive.corner_radius = radius;
    // Hover: `neutral.muted` and a stronger border.
    visuals.widgets.hovered.bg_fill = d::NEUTRAL_MUTED;
    visuals.widgets.hovered.weak_bg_fill = d::NEUTRAL_MUTED;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, d::BORDER_EMPHASIS);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, d::FG_DEFAULT);
    visuals.widgets.hovered.corner_radius = radius;
    // Pressed and selected: the accent border.
    visuals.widgets.active.bg_fill = d::NEUTRAL_MUTED;
    visuals.widgets.active.weak_bg_fill = d::NEUTRAL_MUTED;
    visuals.widgets.active.bg_stroke = Stroke::new(crate::primer::FOCUS_WIDTH, d::ACCENT_FG);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, d::FG_DEFAULT);
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.open.bg_fill = d::NEUTRAL_SUBTLE;
    visuals.widgets.open.weak_bg_fill = d::NEUTRAL_SUBTLE;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, d::BORDER_DEFAULT);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, d::FG_DEFAULT);
    visuals.widgets.open.corner_radius = radius;
    style.visuals = visuals;
    style
}

/// The Primer light style, the day palette of the same roles.
pub fn primer_light() -> egui::Style {
    use crate::primer::light as l;

    let mut style = egui::Style::default();
    style.spacing.item_spacing = vec2(crate::primer::SPACE_8, crate::primer::SPACE_4);
    style.spacing.button_padding = vec2(crate::primer::BUTTON_PAD.0, crate::primer::BUTTON_PAD.1);
    style.spacing.interact_size = vec2(40.0, crate::primer::CONTROL_HEIGHT_SMALL);
    style.spacing.slider_width = 110.0;
    style.spacing.indent = crate::primer::SPACE_12;
    style.spacing.menu_margin = egui::Margin::same(crate::primer::SPACE_4 as i8);
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.animation_time = crate::primer::ANIM_SM;
    primer_type(&mut style);

    let radius = CornerRadius::same(crate::primer::RADIUS_CONTROL);
    let mut visuals = Visuals::light();
    visuals.dark_mode = false;
    visuals.override_text_color = Some(l::FG_DEFAULT);
    visuals.panel_fill = l::CANVAS_DEFAULT;
    visuals.window_fill = l::CANVAS_OVERLAY;
    visuals.faint_bg_color = l::CANVAS_SUBTLE;
    visuals.extreme_bg_color = l::CANVAS_SUBTLE;
    visuals.window_stroke = Stroke::new(1.0, l::BORDER_DEFAULT);
    let (dy, blur, alpha) = crate::primer::SHADOW_MEDIUM;
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, dy as i8],
        blur: blur as u8,
        spread: 0,
        color: Color32::from_black_alpha(alpha),
    };
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(40),
    };
    visuals.window_corner_radius = CornerRadius::same(crate::primer::RADIUS_PANEL);
    visuals.menu_corner_radius = CornerRadius::same(crate::primer::RADIUS_PANEL);
    visuals.hyperlink_color = l::ACCENT_FG;
    visuals.warn_fg_color = l::ATTENTION_FG;
    visuals.error_fg_color = l::DANGER_FG;
    visuals.selection = egui::style::Selection {
        bg_fill: l::ACCENT_MUTED,
        stroke: Stroke::new(1.0, l::ACCENT_FG),
    };
    visuals.widgets.noninteractive.bg_fill = l::CANVAS_DEFAULT;
    visuals.widgets.noninteractive.weak_bg_fill = l::CANVAS_DEFAULT;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, l::BORDER_DEFAULT);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, l::FG_DEFAULT);
    visuals.widgets.noninteractive.corner_radius = radius;
    visuals.widgets.inactive.bg_fill = l::NEUTRAL_SUBTLE;
    visuals.widgets.inactive.weak_bg_fill = l::NEUTRAL_SUBTLE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, l::BORDER_DEFAULT);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, l::FG_DEFAULT);
    visuals.widgets.inactive.corner_radius = radius;
    visuals.widgets.hovered.bg_fill = l::NEUTRAL_MUTED;
    visuals.widgets.hovered.weak_bg_fill = l::NEUTRAL_MUTED;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, l::BORDER_EMPHASIS);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, l::FG_DEFAULT);
    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.active.bg_fill = l::NEUTRAL_MUTED;
    visuals.widgets.active.weak_bg_fill = l::NEUTRAL_MUTED;
    visuals.widgets.active.bg_stroke = Stroke::new(crate::primer::FOCUS_WIDTH, l::ACCENT_FG);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, l::FG_DEFAULT);
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.open.bg_fill = l::CANVAS_SUBTLE;
    visuals.widgets.open.weak_bg_fill = l::CANVAS_SUBTLE;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, l::BORDER_DEFAULT);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, l::FG_DEFAULT);
    visuals.widgets.open.corner_radius = radius;
    style.visuals = visuals;
    style
}

fn primer_type(style: &mut egui::Style) {
    let family = FontFamily::Proportional;
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(crate::primer::FONT_SMALL, family.clone()),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(crate::primer::FONT_BODY, family.clone()),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(crate::primer::FONT_LABEL, family.clone()),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(crate::primer::FONT_SECTION, family),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(crate::primer::FONT_LABEL, FontFamily::Monospace),
    );
}

/// The retired Spectrum 2 dark style, kept for `OPENEMBER_THEME=spectrum`.
pub fn spectrum_dark() -> egui::Style {
    use crate::meridian::spectrum as s;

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
    visuals.panel_fill = s::SURFACE;
    visuals.window_fill = s::SURFACE;
    visuals.faint_bg_color = s::SURFACE_2;
    visuals.extreme_bg_color = s::BG;
    visuals.window_stroke = Stroke::new(1.0, s::LINE);
    visuals.window_corner_radius = CornerRadius::same(RADIUS_PANEL);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_PANEL);
    visuals.hyperlink_color = s::ACCENT;
    visuals.warn_fg_color = s::NOTICE;
    visuals.error_fg_color = s::NEGATIVE;
    visuals.selection = egui::style::Selection {
        bg_fill: s::ACCENT.gamma_multiply(0.35),
        stroke: Stroke::new(1.0, s::ACCENT),
    };
    visuals.widgets.noninteractive.bg_fill = s::SURFACE;
    visuals.widgets.noninteractive.weak_bg_fill = s::SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, s::LINE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, s::TEXT);
    visuals.widgets.noninteractive.corner_radius = radius;
    visuals.widgets.inactive.bg_fill = s::SURFACE_3;
    visuals.widgets.inactive.weak_bg_fill = s::SURFACE_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, s::LINE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, s::TEXT);
    visuals.widgets.inactive.corner_radius = radius;
    visuals.widgets.hovered.bg_fill = s::LINE;
    visuals.widgets.hovered.weak_bg_fill = s::SURFACE_3;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, s::LINE_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, s::TEXT);
    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.active.bg_fill = s::ACCENT.gamma_multiply(0.45);
    visuals.widgets.active.weak_bg_fill = s::ACCENT.gamma_multiply(0.30);
    visuals.widgets.active.bg_stroke = Stroke::new(FOCUS_WIDTH, s::ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, s::TEXT);
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.open.bg_fill = s::SURFACE_3;
    visuals.widgets.open.weak_bg_fill = s::SURFACE_2;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, s::LINE_STRONG);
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
