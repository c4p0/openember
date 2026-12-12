//! Basis design tokens, copied from <https://design.basis.com/get-started/tokens>.
//!
//! Every colour, size, radius and duration in the window comes from here. No
//! other module may write a raw colour: the `basis` theme is built from these
//! values, and the retired `spectrum` theme keeps its own values in
//! [`spectrum`] so both can be compared.

use egui::Color32;

/// The base spacing unit: 4 px.
pub const CORE: f32 = 4.0;

/// A multiple of [`CORE`].
pub const fn core(steps: u8) -> f32 {
    CORE * steps as f32
}

// --- Neutral scale -------------------------------------------------------

pub const NEUTRAL_0: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const NEUTRAL_50: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
pub const NEUTRAL_100: Color32 = Color32::from_rgb(0xEA, 0xEA, 0xEA);
pub const NEUTRAL_200: Color32 = Color32::from_rgb(0xE0, 0xE0, 0xE0);
pub const NEUTRAL_300: Color32 = Color32::from_rgb(0xD5, 0xD5, 0xD5);
pub const NEUTRAL_400: Color32 = Color32::from_rgb(0xCC, 0xCC, 0xCC);
pub const NEUTRAL_500: Color32 = Color32::from_rgb(0xAB, 0xAB, 0xAB);
pub const NEUTRAL_600: Color32 = Color32::from_rgb(0x96, 0x96, 0x96);
pub const NEUTRAL_700: Color32 = Color32::from_rgb(0x73, 0x73, 0x73);
pub const NEUTRAL_800: Color32 = Color32::from_rgb(0x5B, 0x5B, 0x5B);
pub const NEUTRAL_900: Color32 = Color32::from_rgb(0x3D, 0x3D, 0x3D);
pub const NEUTRAL_1000: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x2E);
pub const NEUTRAL_1100: Color32 = Color32::from_rgb(0x22, 0x22, 0x22);
pub const NEUTRAL_1200: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x1B);

// --- Blue scale ----------------------------------------------------------

pub const BLUE_50: Color32 = Color32::from_rgb(0xEF, 0xF4, 0xFE);
pub const BLUE_100: Color32 = Color32::from_rgb(0xCD, 0xE3, 0xFC);
pub const BLUE_200: Color32 = Color32::from_rgb(0xB7, 0xD5, 0xF7);
pub const BLUE_300: Color32 = Color32::from_rgb(0x9F, 0xC6, 0xF4);
pub const BLUE_400: Color32 = Color32::from_rgb(0x6F, 0xAA, 0xEF);
pub const BLUE_500: Color32 = Color32::from_rgb(0x3F, 0x8E, 0xEA);
pub const BLUE_600: Color32 = Color32::from_rgb(0x00, 0x6A, 0xE5);
pub const BLUE_700: Color32 = Color32::from_rgb(0x00, 0x5A, 0xC3);
pub const BLUE_800: Color32 = Color32::from_rgb(0x00, 0x43, 0x92);

// --- Orange scale --------------------------------------------------------

pub const ORANGE_50: Color32 = Color32::from_rgb(0xFF, 0xF7, 0xE6);
pub const ORANGE_100: Color32 = Color32::from_rgb(0xFF, 0xE7, 0xBA);
pub const ORANGE_200: Color32 = Color32::from_rgb(0xFF, 0xD5, 0x91);
pub const ORANGE_300: Color32 = Color32::from_rgb(0xFF, 0xC0, 0x69);
pub const ORANGE_400: Color32 = Color32::from_rgb(0xFF, 0xA9, 0x40);
pub const ORANGE_500: Color32 = Color32::from_rgb(0xFA, 0x8C, 0x16);
pub const ORANGE_600: Color32 = Color32::from_rgb(0xD4, 0x6B, 0x08);
pub const ORANGE_700: Color32 = Color32::from_rgb(0xAD, 0x4E, 0x00);
pub const ORANGE_800: Color32 = Color32::from_rgb(0x87, 0x38, 0x00);

// --- Red and green, for errors and success only --------------------------

pub const RED_600: Color32 = Color32::from_rgb(0xF6, 0x28, 0x00);
pub const GREEN_600: Color32 = Color32::from_rgb(0x28, 0xA9, 0x60);

// --- Semantic aliases, dark UI ------------------------------------------

/// Window background.
pub const PASTEBOARD: Color32 = NEUTRAL_1200;
/// Panel fill.
pub const LAYER_1: Color32 = NEUTRAL_1100;
/// Node body, input and field fill.
pub const LAYER_2: Color32 = NEUTRAL_1000;
/// Raised surface: menus, cards, tooltips.
pub const ELEVATED: Color32 = NEUTRAL_900;
/// Hairline border.
pub const BORDER_SUBTLE: Color32 = NEUTRAL_900;
/// Border on hover and on raised surfaces.
pub const BORDER_STRONG: Color32 = NEUTRAL_800;
/// Default text.
pub const TEXT: Color32 = NEUTRAL_0;
/// Labels and secondary text.
pub const TEXT_SUBDUED: Color32 = NEUTRAL_400;
/// Disabled text.
pub const TEXT_DISABLED: Color32 = NEUTRAL_600;
/// The one accent: active tab, focus ring, links, primary button.
pub const ACCENT: Color32 = BLUE_500;
/// Accent on hover and on a filled primary button.
pub const ACCENT_STRONG: Color32 = BLUE_600;
/// Accent fill behind a selected chip or tab.
pub const ACCENT_DEEP: Color32 = BLUE_700;
/// Warning only.
pub const NOTICE: Color32 = ORANGE_500;
/// Error only.
pub const NEGATIVE: Color32 = RED_600;
/// Success only.
pub const POSITIVE: Color32 = GREEN_600;

// --- Timeline scrub rail ------------------------------------------------
//
// The rail sits on `LAYER_1`, so it must clear 4.5:1 against it. The values
// are checked by `tests/theme.rs`, not by eye.

/// The empty part of the scrub rail.
pub const TRACK: Color32 = NEUTRAL_600;
/// The part of the rail before the playhead.
pub const TRACK_FILL: Color32 = NEUTRAL_400;
/// The playhead: dark on the light rail so it clears 4.5:1 too.
pub const PLAYHEAD: Color32 = PASTEBOARD;
/// Link wire in the node graph.
pub const WIRE: Color32 = NEUTRAL_600;
/// Link wire when it or one of its nodes is picked.
pub const WIRE_ACTIVE: Color32 = ACCENT;
/// Opaque overlay surface: the pass bar and other floating strips.
pub const OVERLAY: Color32 = NEUTRAL_1100;
/// Edge line between panels.
pub const PANEL_EDGE: Color32 = NEUTRAL_900;
/// Edge line on a card or a thumbnail.
pub const CARD_EDGE: Color32 = NEUTRAL_900;
/// Ink of every shadow, `#0A0D10` in the Basis shadow tokens.
pub const SHADOW_INK: Color32 = Color32::from_rgb(0x0A, 0x0D, 0x10);

// --- Spacing, type, radius, motion --------------------------------------

pub const SPACE_2: f32 = core(0) + 2.0;
pub const SPACE_4: f32 = core(1);
pub const SPACE_8: f32 = core(2);
pub const SPACE_12: f32 = core(3);
pub const SPACE_16: f32 = core(4);
pub const SPACE_20: f32 = core(5);
pub const SPACE_24: f32 = core(6);
pub const SPACE_28: f32 = core(7);
pub const SPACE_32: f32 = core(8);
pub const SPACE_36: f32 = core(9);
pub const SPACE_40: f32 = core(10);

pub const FONT_SMALL: f32 = 12.0;
pub const FONT_LABEL: f32 = 14.0;
pub const FONT_BODY: f32 = 14.0;
pub const FONT_SECTION: f32 = 16.0;
pub const FONT_TITLE: f32 = 20.0;
pub const FONT_DISPLAY: f32 = 24.0;

pub const LINE_16: f32 = 16.0;
pub const LINE_20: f32 = 20.0;
pub const LINE_24: f32 = 24.0;
pub const LINE_32: f32 = 32.0;
pub const LINE_36: f32 = 36.0;

pub const WEIGHT_LIGHT: u16 = 300;
pub const WEIGHT_REGULAR: u16 = 400;
pub const WEIGHT_SEMIBOLD: u16 = 600;

pub const RADIUS_0: u8 = 0;
pub const RADIUS_1: u8 = 4;
pub const RADIUS_1_5: u8 = 6;
pub const RADIUS_2: u8 = 8;
pub const RADIUS_2_5: u8 = 10;
pub const RADIUS_3: u8 = 12;
pub const RADIUS_4: u8 = 16;
pub const RADIUS_5: u8 = 20;
/// Controls and inputs.
pub const RADIUS_CONTROL: u8 = RADIUS_1_5;
/// Windows, cards and panels.
pub const RADIUS_PANEL: u8 = RADIUS_2;
/// Chips.
pub const RADIUS_CHIP: u8 = RADIUS_5;

/// Width of a number box.
pub const CONTROL_WIDTH: f32 = 56.0;
/// Radius of a node port dot.
pub const PORT_R: f32 = 5.5;
/// Height of the timeline bar.
pub const TIMELINE_BAR_HEIGHT: f32 = 72.0;
/// Height of the scrub track.
pub const TRACK_HEIGHT: f32 = core(3);
/// Width of the playhead.
pub const PLAYHEAD_WIDTH: f32 = 2.0;
/// Width of a link wire.
pub const WIRE_WIDTH: f32 = 2.5;
/// Height of one row of tag chips.
pub const CHIP_ROW_HEIGHT: f32 = 24.0;
/// Rows of tag chips shown before the list scrolls.
pub const CHIP_ROWS: f32 = 2.0;
pub const CONTROL_HEIGHT_SMALL: f32 = 24.0;
pub const CONTROL_HEIGHT_MEDIUM: f32 = 32.0;
pub const FOCUS_WIDTH: f32 = 2.0;

/// Shadow 1 to 4 as (y offset, blur, alpha of `#0A0D10`). egui cannot blur, so
/// the style draws the offset and the alpha only.
pub const SHADOW_1: (f32, f32, u8) = (1.0, 2.0, 23);
pub const SHADOW_2: (f32, f32, u8) = (2.0, 4.0, 26);
pub const SHADOW_3: (f32, f32, u8) = (3.0, 6.0, 28);
pub const SHADOW_4: (f32, f32, u8) = (4.0, 8.0, 31);

/// WCAG relative luminance of a colour, 0 (black) to 1 (white).
pub fn luminance(color: Color32) -> f32 {
    let channel = |value: u8| {
        let c = value as f32 / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// WCAG contrast ratio of two colours, 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (high, low) = if la > lb { (la, lb) } else { (lb, la) };
    (high + 0.05) / (low + 0.05)
}

pub const ANIM_SM: f32 = 0.1;
pub const ANIM_MD: f32 = 0.3;
pub const ANIM_LG: f32 = 0.5;

/// Basis names Inter as the UI font. No Inter file ships with this repository,
/// so the window uses egui's default proportional font until one is added at
/// `assets/fonts/Inter-Regular.ttf`.
pub const FONT_INTER: &str = "Inter";

/// The retired Spectrum 2 dark palette, kept only for `OPENEMBER_THEME=spectrum`.
pub mod spectrum {
    use egui::Color32;

    pub const PASTEBOARD: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1A);
    pub const LAYER_1: Color32 = Color32::from_rgb(0x25, 0x25, 0x25);
    pub const LAYER_2: Color32 = Color32::from_rgb(0x2C, 0x2C, 0x2C);
    pub const ELEVATED: Color32 = Color32::from_rgb(0x32, 0x32, 0x32);
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x4A, 0x4A, 0x4A);
    pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x5C, 0x5C, 0x5C);
    pub const TEXT: Color32 = Color32::from_rgb(0xEF, 0xEF, 0xEF);
    pub const TEXT_SUBDUED: Color32 = Color32::from_rgb(0xB3, 0xB3, 0xB3);
    pub const TEXT_DISABLED: Color32 = Color32::from_rgb(0x6E, 0x6E, 0x6E);
    pub const ACCENT: Color32 = Color32::from_rgb(0x69, 0x95, 0xFE);
    pub const NEGATIVE: Color32 = Color32::from_rgb(0xE3, 0x48, 0x50);
    pub const NOTICE: Color32 = Color32::from_rgb(0xDA, 0x7B, 0x11);
    pub const POSITIVE: Color32 = Color32::from_rgb(0x26, 0x8E, 0x6C);
}

#[cfg(test)]
mod hex_tests {
    use super::*;

    #[test]
    fn the_scale_hex_values_are_the_basis_tokens() {
        assert_eq!(NEUTRAL_0, Color32::from_rgb(0xFF, 0xFF, 0xFF));
        assert_eq!(NEUTRAL_400, Color32::from_rgb(0xCC, 0xCC, 0xCC));
        assert_eq!(NEUTRAL_900, Color32::from_rgb(0x3D, 0x3D, 0x3D));
        assert_eq!(NEUTRAL_1100, Color32::from_rgb(0x22, 0x22, 0x22));
        assert_eq!(NEUTRAL_1200, Color32::from_rgb(0x1B, 0x1B, 0x1B));
        assert_eq!(BLUE_500, Color32::from_rgb(0x3F, 0x8E, 0xEA));
        assert_eq!(BLUE_600, Color32::from_rgb(0x00, 0x6A, 0xE5));
        assert_eq!(ORANGE_500, Color32::from_rgb(0xFA, 0x8C, 0x16));
    }

    #[test]
    fn the_scrub_rail_and_the_playhead_clear_contrast() {
        let rail = contrast(TRACK, LAYER_1);
        let head = contrast(PLAYHEAD, TRACK);
        let fill = contrast(TRACK_FILL, TRACK);
        assert!(rail >= 4.5, "rail on bar is {rail:.2}:1");
        assert!(head >= 4.5, "playhead on rail is {head:.2}:1");
        assert!(fill >= 1.5, "elapsed on rail is {fill:.2}:1");
    }
}
