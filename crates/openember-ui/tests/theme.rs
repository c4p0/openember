//! The GitHub Primer tokens and the styles built from them.

use egui::{CornerRadius, vec2};
use openember_ui::primer::{
    self, ACCENT, ACCENT_DEEP, BG, BRAND, BRAND_HOVER, BUTTON_PAD, CONTROL_HEIGHT_SMALL, CORE,
    FAINT, FONT_BODY, FONT_LABEL, FONT_SECTION, FONT_SMALL, FONT_TITLE, INPUT_PAD, LINE,
    LINE_STRONG, MUTED, NOTICE, ON_BRAND, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PANEL, SPACE_4,
    SPACE_8, SPACE_12, SPACE_16, SPACE_20, SPACE_24, SPACE_32, SURFACE, SURFACE_2, SURFACE_3, TEXT,
};
use std::sync::Mutex;

use openember_ui::theme::{self, Theme};

/// The light switch is one process-wide flag, so the tests that flip it take
/// turns instead of racing each other.
static LIGHT_SWITCH: Mutex<()> = Mutex::new(());
use openember_ui::theme_style::{legacy, meridian_dark, primer_dark, primer_light, spectrum_dark};

#[test]
fn the_scales_are_the_primer_values() {
    assert_eq!(CORE, 4.0);
    assert_eq!(primer::core(3), 12.0);
    assert_eq!(
        [
            SPACE_4, SPACE_8, SPACE_12, SPACE_16, SPACE_20, SPACE_24, SPACE_32
        ],
        [4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 32.0]
    );
    assert_eq!(
        [FONT_SMALL, FONT_LABEL, FONT_BODY, FONT_SECTION, FONT_TITLE],
        [12.0, 14.0, 14.0, 16.0, 20.0]
    );
    assert_eq!((RADIUS_CONTROL, RADIUS_PANEL), (6, 8));
    assert_eq!(RADIUS_CHIP, 255);
    assert_eq!(BUTTON_PAD, (12.0, 5.0));
    assert_eq!(INPUT_PAD, (12.0, 5.0));
    assert_eq!(CONTROL_HEIGHT_SMALL, 28.0);
}

#[test]
fn the_semantic_colours_are_the_primer_roles() {
    assert_eq!(BG, primer::dark::CANVAS_INSET);
    assert_eq!(SURFACE, primer::dark::CANVAS_DEFAULT);
    assert_eq!(SURFACE_2, primer::dark::CANVAS_SUBTLE);
    assert_eq!(SURFACE_3, primer::dark::NEUTRAL_SUBTLE);
    assert_eq!(LINE, primer::dark::BORDER_DEFAULT);
    assert_eq!(LINE_STRONG, primer::dark::BORDER_EMPHASIS);
    assert_eq!(TEXT, primer::dark::FG_DEFAULT);
    assert_eq!(MUTED, primer::dark::FG_MUTED);
    assert_eq!(FAINT, primer::dark::FG_SUBTLE);
    assert_eq!(ACCENT, primer::dark::ACCENT_FG);
    assert_eq!(BRAND, primer::dark::ACCENT_EMPHASIS);
    assert_eq!(ON_BRAND, primer::dark::FG_ON_EMPHASIS);
    assert_eq!(BRAND_HOVER, primer::dark::ACCENT_EMPHASIS_HOVER);
    assert_eq!(ACCENT_DEEP, primer::dark::ACCENT_MUTED);
    assert_eq!(NOTICE, primer::dark::ATTENTION_FG);
    assert_eq!(primer::POSITIVE, primer::dark::SUCCESS_FG);
    assert_eq!(primer::NEGATIVE, primer::dark::DANGER_FG);
    assert_ne!(ACCENT, BG);
    assert_ne!(ACCENT, TEXT);
    assert_ne!(TEXT, BG);
}

#[test]
fn the_primer_dark_style_uses_the_tokens() {
    let style = primer_dark();
    assert_eq!(style.visuals.panel_fill, primer::dark::CANVAS_DEFAULT);
    assert_eq!(style.visuals.window_fill, primer::dark::CANVAS_OVERLAY);
    assert_eq!(style.visuals.override_text_color, Some(TEXT));
    assert_eq!(
        style.visuals.window_corner_radius,
        CornerRadius::same(RADIUS_PANEL)
    );
    assert_eq!(style.visuals.widgets.active.bg_stroke.color, ACCENT);
    assert_eq!(style.visuals.widgets.active.bg_stroke.width, 2.0);
    assert_eq!(
        style.visuals.widgets.hovered.bg_fill,
        primer::dark::NEUTRAL_MUTED
    );
    assert_eq!(
        style.visuals.widgets.inactive.bg_fill,
        primer::dark::NEUTRAL_SUBTLE
    );
    assert_eq!(
        style.visuals.widgets.inactive.bg_stroke.color,
        primer::dark::BORDER_DEFAULT
    );
    assert_eq!(style.visuals.hyperlink_color, ACCENT);
    assert_eq!(style.visuals.warn_fg_color, NOTICE);
    assert_eq!(style.spacing.interact_size.y, CONTROL_HEIGHT_SMALL);
    assert_eq!(
        style.spacing.button_padding,
        vec2(BUTTON_PAD.0, BUTTON_PAD.1)
    );
    assert_eq!(style.text_styles[&egui::TextStyle::Button].size, FONT_LABEL);
    assert_eq!(style.spacing.item_spacing.x, SPACE_8);
    assert_eq!(style.animation_time, primer::ANIM_SM);
    for widget in [
        &style.visuals.widgets.inactive,
        &style.visuals.widgets.hovered,
        &style.visuals.widgets.active,
        &style.visuals.widgets.noninteractive,
    ] {
        assert_eq!(widget.corner_radius, CornerRadius::same(RADIUS_CONTROL));
    }
}

#[test]
fn the_primer_light_style_is_fully_light() {
    let style = primer_light();
    assert!(!style.visuals.dark_mode);
    assert_eq!(style.visuals.panel_fill, primer::light::CANVAS_DEFAULT);
    assert_eq!(style.visuals.window_fill, primer::light::CANVAS_OVERLAY);
    assert_eq!(
        style.visuals.override_text_color,
        Some(primer::light::FG_DEFAULT)
    );
    assert_eq!(style.visuals.extreme_bg_color, primer::light::CANVAS_SUBTLE);
    assert_eq!(
        style.visuals.widgets.inactive.bg_fill,
        primer::light::NEUTRAL_SUBTLE
    );
    assert_eq!(
        style.visuals.widgets.hovered.bg_fill,
        primer::light::NEUTRAL_MUTED
    );
    assert_eq!(
        style.visuals.widgets.inactive.fg_stroke.color,
        primer::light::FG_DEFAULT
    );
    assert_eq!(style.visuals.hyperlink_color, primer::light::ACCENT_FG);
    assert_eq!(
        style.visuals.widgets.active.bg_stroke.color,
        primer::light::ACCENT_FG
    );
    assert_eq!(style.spacing.item_spacing.x, SPACE_8);
    assert_eq!(style.spacing.interact_size.y, CONTROL_HEIGHT_SMALL);
}

#[test]
fn the_four_themes_differ_in_background_and_text() {
    let primer_style = primer_dark();
    let meridian = meridian_dark();
    let spectrum = spectrum_dark();
    let legacy = legacy();
    assert_eq!(primer_style.visuals.panel_fill, SURFACE);
    assert_ne!(primer_style.visuals.panel_fill, meridian.visuals.panel_fill);
    assert_ne!(primer_style.visuals.panel_fill, spectrum.visuals.panel_fill);
    assert_ne!(primer_style.visuals.panel_fill, legacy.visuals.panel_fill);
    assert_ne!(
        primer_style.visuals.override_text_color,
        legacy.visuals.override_text_color
    );
    assert_eq!(Theme::Primer.style().visuals.panel_fill, SURFACE);
    assert_eq!(
        Theme::Legacy.style().visuals.panel_fill,
        legacy.visuals.panel_fill
    );
}

#[test]
fn a_node_is_surface_2_with_a_hairline_and_an_accent_when_selected() {
    let _guard = LIGHT_SWITCH.lock().unwrap_or_else(|e| e.into_inner());
    theme::set_light_mode(false);
    let (fill, stroke) = theme::node_colors(false);
    assert_eq!(fill, SURFACE_2);
    assert_eq!(stroke.color, LINE);
    assert_eq!(stroke.width, 1.0);
    let (fill, stroke) = theme::node_colors(true);
    assert_eq!(fill, SURFACE_2);
    assert_eq!(stroke.color, ACCENT);
    assert_eq!(stroke.width, 2.0);
    assert_eq!(theme::link_color(false), MUTED);
    assert_eq!(theme::link_color(true), ACCENT);
}

#[test]
fn the_light_and_dark_accessors_follow_the_switch() {
    let _guard = LIGHT_SWITCH.lock().unwrap_or_else(|e| e.into_inner());
    theme::set_light_mode(false);
    assert_eq!(theme::bg(), primer::dark::CANVAS_INSET);
    assert_eq!(theme::text(), primer::dark::FG_DEFAULT);
    assert_eq!(theme::accent(), primer::dark::ACCENT_FG);
    theme::set_light_mode(true);
    assert_eq!(theme::bg(), primer::light::CANVAS_INSET);
    assert_eq!(theme::text(), primer::light::FG_DEFAULT);
    assert_eq!(theme::surface(), primer::light::CANVAS_DEFAULT);
    assert_eq!(theme::accent(), primer::light::ACCENT_FG);
    assert_eq!(theme::hover_fill(), primer::light::NEUTRAL_MUTED);
    theme::set_light_mode(false);
}

#[test]
fn the_theme_comes_from_the_environment() {
    if std::env::var("OPENEMBER_THEME").is_err() {
        assert_eq!(Theme::from_env(), Theme::Primer);
    }
    assert!(Theme::Primer.is_primer());
    assert!(Theme::Meridian.is_meridian());
    assert!(!Theme::Primer.is_spectrum());
    assert!(Theme::Spectrum.is_spectrum());
    assert!(Theme::Legacy.is_legacy());
}
