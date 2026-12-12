//! The Meridian 1.1 tokens and the style built from them.

use egui::{CornerRadius, vec2};
use openember_ui::meridian::{
    self, ACCENT, ACCENT_DEEP, BG, BUTTON_PAD, CONTROL_HEIGHT_SMALL, CORE, FAINT, FONT_BODY,
    FONT_LABEL, FONT_SECTION, FONT_SMALL, FONT_TITLE, INFO, INPUT_PAD, LINE, LINE_STRONG, MUTED,
    NOTICE, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PANEL, SPACE_4, SPACE_8, SPACE_12, SPACE_16,
    SPACE_20, SPACE_24, SPACE_32, SUCCESS, SURFACE, SURFACE_2, SURFACE_3, TEXT,
};
use openember_ui::theme::{self, Theme};
use openember_ui::theme_style::{legacy, meridian_dark, spectrum_dark};

#[test]
fn the_scales_are_the_meridian_values() {
    // The exact hex values are asserted inside `meridian.rs`, next to the tokens.
    assert_eq!(CORE, 4.0);
    assert_eq!(meridian::core(3), 12.0);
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
    assert_eq!((RADIUS_CONTROL, RADIUS_PANEL), (8, 12));
    assert_eq!(RADIUS_CHIP, 20);
    assert_eq!(BUTTON_PAD, (16.0, 9.0));
    assert_eq!(INPUT_PAD, (12.0, 10.0));
    assert_eq!(CONTROL_HEIGHT_SMALL, 24.0);
}

#[test]
fn the_semantic_colours_come_from_the_ink_scale() {
    assert_eq!(BG, meridian::INK_950);
    assert_eq!(SURFACE, meridian::INK_900);
    assert_eq!(SURFACE_2, meridian::INK_850);
    assert_eq!(SURFACE_3, meridian::INK_800);
    assert_eq!(LINE, egui::Color32::from_rgb(0x26, 0x26, 0x2A));
    assert_eq!(LINE_STRONG, egui::Color32::from_rgb(0x3A, 0x3A, 0x40));
    assert_eq!(TEXT, egui::Color32::from_rgb(0xF4, 0xF4, 0xF5));
    assert_eq!(MUTED, egui::Color32::from_rgb(0xA1, 0xA1, 0xA9));
    assert_eq!(FAINT, egui::Color32::from_rgb(0x76, 0x76, 0x7E));
    assert_eq!(ACCENT, INFO);
    assert_eq!(NOTICE, meridian::WARNING);
    assert_eq!(meridian::POSITIVE, SUCCESS);
    // The accent, the background and the text must be three different colours.
    assert_ne!(ACCENT, BG);
    assert_ne!(ACCENT, TEXT);
    assert_ne!(TEXT, BG);
    assert_eq!(ACCENT_DEEP, SURFACE_3);
}

#[test]
fn the_meridian_style_uses_the_tokens() {
    let style = meridian_dark();
    assert_eq!(style.visuals.panel_fill, SURFACE);
    assert_eq!(style.visuals.window_fill, SURFACE);
    assert_eq!(style.visuals.override_text_color, Some(TEXT));
    assert_eq!(
        style.visuals.window_corner_radius,
        CornerRadius::same(RADIUS_PANEL)
    );
    assert_eq!(style.visuals.widgets.active.bg_stroke.color, ACCENT);
    assert_eq!(style.visuals.widgets.active.bg_stroke.width, 2.0);
    assert_eq!(style.visuals.widgets.hovered.bg_fill, SURFACE_3);
    assert_eq!(style.visuals.widgets.inactive.bg_fill, SURFACE_2);
    assert_eq!(style.visuals.widgets.inactive.bg_stroke.color, LINE_STRONG);
    assert_eq!(style.visuals.hyperlink_color, ACCENT);
    assert_eq!(style.visuals.warn_fg_color, NOTICE);
    assert_eq!(style.spacing.interact_size.y, CONTROL_HEIGHT_SMALL);
    // Meridian buttons pad 9 x 16 and set a 14 px label.
    assert_eq!(
        style.spacing.button_padding,
        vec2(BUTTON_PAD.0, BUTTON_PAD.1)
    );
    assert_eq!(style.text_styles[&egui::TextStyle::Button].size, FONT_LABEL);
    assert_eq!(style.spacing.item_spacing.x, SPACE_8);
    assert_eq!(style.animation_time, meridian::ANIM_SM);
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
fn the_three_themes_differ_in_background_and_text() {
    let meridian = meridian_dark();
    let spectrum = spectrum_dark();
    let legacy = legacy();
    assert_eq!(meridian.visuals.panel_fill, SURFACE);
    assert_ne!(meridian.visuals.panel_fill, spectrum.visuals.panel_fill);
    assert_ne!(meridian.visuals.panel_fill, legacy.visuals.panel_fill);
    assert_ne!(
        meridian.visuals.override_text_color,
        legacy.visuals.override_text_color
    );
    assert_eq!(Theme::Meridian.style().visuals.panel_fill, SURFACE);
    assert_eq!(
        Theme::Legacy.style().visuals.panel_fill,
        legacy.visuals.panel_fill
    );
}

#[test]
fn a_node_is_surface_2_with_a_hairline_and_an_accent_when_selected() {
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
fn the_theme_comes_from_the_environment() {
    // The test process shares one environment, so only the default is checked
    // here; the app reads the same function at startup.
    if std::env::var("OPENEMBER_THEME").is_err() {
        assert_eq!(Theme::from_env(), Theme::Meridian);
    }
    assert!(Theme::Meridian.is_meridian());
    assert!(!Theme::Meridian.is_spectrum());
    assert!(Theme::Spectrum.is_spectrum());
    assert!(Theme::Legacy.is_legacy());
}
