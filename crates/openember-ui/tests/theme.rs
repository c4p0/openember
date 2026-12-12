//! The Basis tokens and the style built from them.

use egui::{CornerRadius, vec2};
use openember_ui::basis::{
    self, ACCENT, ACCENT_DEEP, ACCENT_STRONG, BLUE_500, BLUE_600, BORDER_STRONG, BORDER_SUBTLE,
    CONTROL_HEIGHT_SMALL, CORE, ELEVATED, FONT_BODY, FONT_LABEL, FONT_SECTION, FONT_SMALL,
    FONT_TITLE, LAYER_1, LAYER_2, NEUTRAL_0, NEUTRAL_400, NEUTRAL_800, NEUTRAL_900, NEUTRAL_1000,
    NEUTRAL_1100, NEUTRAL_1200, NOTICE, ORANGE_500, PASTEBOARD, RADIUS_CHIP, RADIUS_CONTROL,
    RADIUS_PANEL, SPACE_4, SPACE_8, SPACE_12, SPACE_16, SPACE_20, SPACE_24, SPACE_32, TEXT,
    TEXT_SUBDUED,
};
use openember_ui::theme::{self, Theme};
use openember_ui::theme_style::{basis_dark, legacy, spectrum_dark};

#[test]
fn the_scales_are_the_basis_values() {
    // The exact hex values are asserted inside `basis.rs`, next to the tokens.
    assert_eq!(CORE, 4.0);
    assert_eq!(basis::core(3), 12.0);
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
    assert_eq!((RADIUS_CONTROL, RADIUS_PANEL, RADIUS_CHIP), (6, 8, 20));
    assert_eq!(CONTROL_HEIGHT_SMALL, 24.0);
}

#[test]
fn the_semantic_colours_come_from_the_scales() {
    assert_eq!(PASTEBOARD, NEUTRAL_1200);
    assert_eq!(LAYER_1, NEUTRAL_1100);
    assert_eq!(LAYER_2, NEUTRAL_1000);
    assert_eq!(ELEVATED, NEUTRAL_900);
    assert_eq!(BORDER_SUBTLE, NEUTRAL_900);
    assert_eq!(BORDER_STRONG, NEUTRAL_800);
    assert_eq!(TEXT, NEUTRAL_0);
    assert_eq!(TEXT_SUBDUED, NEUTRAL_400);
    assert_eq!(ACCENT, BLUE_500);
    assert_eq!(ACCENT_STRONG, BLUE_600);
    assert_eq!(ACCENT_DEEP, basis::BLUE_700);
    assert_eq!(NOTICE, ORANGE_500);
    // The accent, the background and the text must be three different colours.
    assert_ne!(ACCENT, PASTEBOARD);
    assert_ne!(ACCENT, TEXT);
    assert_ne!(TEXT, PASTEBOARD);
}

#[test]
fn the_basis_style_uses_the_tokens() {
    let style = basis_dark();
    assert_eq!(style.visuals.panel_fill, LAYER_1);
    assert_eq!(style.visuals.window_fill, LAYER_1);
    assert_eq!(style.visuals.override_text_color, Some(TEXT));
    assert_eq!(
        style.visuals.window_corner_radius,
        CornerRadius::same(RADIUS_PANEL)
    );
    assert_eq!(style.visuals.widgets.active.bg_stroke.color, ACCENT);
    assert_eq!(style.visuals.widgets.active.bg_stroke.width, 2.0);
    assert_eq!(style.visuals.hyperlink_color, ACCENT);
    assert_eq!(style.visuals.warn_fg_color, NOTICE);
    assert_eq!(style.spacing.interact_size.y, CONTROL_HEIGHT_SMALL);
    assert_eq!(style.spacing.button_padding, vec2(SPACE_8, SPACE_4));
    assert_eq!(style.spacing.item_spacing.x, SPACE_8);
    assert_eq!(style.animation_time, basis::ANIM_SM);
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
    let basis = basis_dark();
    let spectrum = spectrum_dark();
    let legacy = legacy();
    assert_eq!(basis.visuals.panel_fill, LAYER_1);
    assert_ne!(basis.visuals.panel_fill, spectrum.visuals.panel_fill);
    assert_ne!(basis.visuals.panel_fill, legacy.visuals.panel_fill);
    assert_ne!(
        basis.visuals.override_text_color,
        legacy.visuals.override_text_color
    );
    assert_eq!(Theme::Basis.style().visuals.panel_fill, LAYER_1);
    assert_eq!(
        Theme::Legacy.style().visuals.panel_fill,
        legacy.visuals.panel_fill
    );
}

#[test]
fn a_node_is_layer_2_with_a_subtle_border_and_an_accent_when_selected() {
    let (fill, stroke) = theme::node_colors(false);
    assert_eq!(fill, LAYER_2);
    assert_eq!(stroke.color, BORDER_SUBTLE);
    assert_eq!(stroke.width, 1.0);
    let (fill, stroke) = theme::node_colors(true);
    assert_eq!(fill, LAYER_2);
    assert_eq!(stroke.color, ACCENT);
    assert_eq!(stroke.width, 2.0);
    assert_eq!(theme::link_color(false), TEXT_SUBDUED);
    assert_eq!(theme::link_color(true), ACCENT);
}

#[test]
fn the_theme_comes_from_the_environment() {
    // The test process shares one environment, so only the default is checked
    // here; the app reads the same function at startup.
    if std::env::var("OPENEMBER_THEME").is_err() {
        assert_eq!(Theme::from_env(), Theme::Basis);
    }
    assert!(Theme::Basis.is_basis());
    assert!(!Theme::Basis.is_spectrum());
    assert!(Theme::Spectrum.is_spectrum());
    assert!(Theme::Legacy.is_legacy());
}
