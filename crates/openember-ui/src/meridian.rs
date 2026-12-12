//! Meridian 1.1 design tokens, copied from `DESIGN.md` in the project notes.
//!
//! Every colour, size, radius and shadow in the window comes from here. No
//! other module may write a raw colour: the Meridian look is built from these
//! values, and the retired `spectrum` theme keeps its own values in
//! [`spectrum`] so both can be compared.
//!
//! Meridian keeps colour for meaning. The window uses one accent for selection
//! and links, the four status colours for their own meanings, and the ink scale
//! for everything else.

use egui::Color32;

/// The base spacing unit: 4 px.
pub const CORE: f32 = 4.0;

/// A multiple of [`CORE`].
pub const fn core(steps: u8) -> f32 {
    CORE * steps as f32
}

// --- Ink scale -----------------------------------------------------------

pub const INK_0: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const INK_50: Color32 = Color32::from_rgb(0xF7, 0xF7, 0xF8);
pub const INK_100: Color32 = Color32::from_rgb(0xEE, 0xEE, 0xF0);
pub const INK_200: Color32 = Color32::from_rgb(0xDE, 0xDE, 0xE2);
pub const INK_300: Color32 = Color32::from_rgb(0xBD, 0xBD, 0xC3);
pub const INK_400: Color32 = Color32::from_rgb(0x94, 0x94, 0x9C);
pub const INK_500: Color32 = Color32::from_rgb(0x6B, 0x6B, 0x73);
pub const INK_600: Color32 = Color32::from_rgb(0x45, 0x45, 0x4B);
pub const INK_700: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x32);
pub const INK_800: Color32 = Color32::from_rgb(0x23, 0x23, 0x26);
pub const INK_850: Color32 = Color32::from_rgb(0x1C, 0x1C, 0x1E);
pub const INK_900: Color32 = Color32::from_rgb(0x14, 0x14, 0x15);
pub const INK_950: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0C);

// --- Status, for meaning only --------------------------------------------

pub const SUCCESS: Color32 = Color32::from_rgb(0x1E, 0x9E, 0x6A);
pub const WARNING: Color32 = Color32::from_rgb(0xC9, 0x8A, 0x1B);
pub const DANGER: Color32 = Color32::from_rgb(0xD6, 0x45, 0x45);
pub const INFO: Color32 = Color32::from_rgb(0x4F, 0x7C, 0xFF);

// --- Semantic roles, dark UI ---------------------------------------------

/// Window background.
pub const BG: Color32 = INK_950;
/// Panel and window fill.
pub const SURFACE: Color32 = INK_900;
/// Node body, input and field fill.
pub const SURFACE_2: Color32 = INK_850;
/// Hover and pressed fill for ghost and secondary buttons, raised surface.
pub const SURFACE_3: Color32 = INK_800;
/// Hairline border.
pub const LINE: Color32 = Color32::from_rgb(0x26, 0x26, 0x2A);
/// Border on hover, on raised surfaces and on inputs.
pub const LINE_STRONG: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x40);
/// Default text.
pub const TEXT: Color32 = Color32::from_rgb(0xF4, 0xF4, 0xF5);
/// Labels and secondary text.
pub const MUTED: Color32 = Color32::from_rgb(0xA1, 0xA1, 0xA9);
/// Hint text, disabled text and resting borders.
pub const FAINT: Color32 = Color32::from_rgb(0x76, 0x76, 0x7E);
/// A filled primary button and the badge dot.
pub const BRAND: Color32 = Color32::from_rgb(0xF4, 0xF4, 0xF5);
/// Text on `BRAND`.
pub const ON_BRAND: Color32 = INK_950;
/// `BRAND` on hover.
pub const BRAND_HOVER: Color32 = INK_0;
/// The one accent: selected tab, active wire, focus, links.
pub const ACCENT: Color32 = INFO;
/// Accent on a pressed control.
pub const ACCENT_STRONG: Color32 = BRAND;
/// Accent fill behind a selected chip or tab.
pub const ACCENT_DEEP: Color32 = SURFACE_3;
/// Warning only.
pub const NOTICE: Color32 = WARNING;
/// Error only.
pub const NEGATIVE: Color32 = DANGER;
/// Success only.
pub const POSITIVE: Color32 = SUCCESS;

/// The focus ring: `0 0 0 3px rgba(244,244,245,.22)`. Drawn as a box shadow so
/// it never shifts layout.
pub const RING: Color32 = Color32::from_rgba_premultiplied(0x36, 0x36, 0x36, 0x38);
/// Width of the ring.
pub const RING_WIDTH: f32 = 3.0;
/// Width of a hairline.
pub const FOCUS_WIDTH: f32 = 2.0;

// --- Timeline scrub rail ------------------------------------------------
//
// The rail sits on `SURFACE`, so it must clear 4.5:1 against it. The values
// are checked by `tests/theme.rs`, not by eye.

/// The empty part of the scrub rail.
pub const TRACK: Color32 = INK_300;
/// The part of the rail before the playhead.
pub const TRACK_FILL: Color32 = INK_100;
/// The playhead: dark on the light rail so it clears 4.5:1 too.
pub const PLAYHEAD: Color32 = BG;
/// Link wire in the node graph.
pub const WIRE: Color32 = INK_500;
/// Link wire when it or one of its nodes is picked.
pub const WIRE_ACTIVE: Color32 = ACCENT;
/// Opaque overlay surface: the pass bar and other floating strips.
pub const OVERLAY: Color32 = SURFACE;
/// Edge line between panels.
pub const PANEL_EDGE: Color32 = LINE;
/// Edge line on a card or a thumbnail.
pub const CARD_EDGE: Color32 = LINE;
/// Ink of every shadow.
pub const SHADOW_COLOR: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);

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

// --- Radius: 4 / 8 / 12 / 20 --------------------------------------------

/// Tags and chips.
pub const RADIUS_SMALL: u8 = 4;
/// Buttons, inputs, alerts.
pub const RADIUS_MEDIUM: u8 = 8;
/// Cards and menus.
pub const RADIUS_LARGE: u8 = 12;
/// Panels and dialogs.
pub const RADIUS_XL: u8 = 20;

pub const RADIUS_0: u8 = 0;
pub const RADIUS_1: u8 = RADIUS_SMALL;
pub const RADIUS_2: u8 = RADIUS_MEDIUM;
pub const RADIUS_3: u8 = RADIUS_LARGE;
pub const RADIUS_4: u8 = RADIUS_XL;
pub const RADIUS_5: u8 = RADIUS_XL;
/// Controls and inputs.
pub const RADIUS_CONTROL: u8 = RADIUS_MEDIUM;
/// Windows, cards and panels.
pub const RADIUS_PANEL: u8 = RADIUS_LARGE;
/// A dialog.
pub const RADIUS_DIALOG: u8 = RADIUS_XL;
/// Pills: chips and badges.
pub const RADIUS_CHIP: u8 = RADIUS_XL;

/// Padding inside a button: 9 px down, 16 px across.
pub const BUTTON_PAD: (f32, f32) = (16.0, 9.0);
/// Padding inside an input: 10 px down, 12 px across.
pub const INPUT_PAD: (f32, f32) = (12.0, 10.0);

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

/// Elevation 1 to 3 as (y offset, blur, alpha of black). egui cannot blur, so
/// the style draws the offset and the alpha only.
pub const SHADOW_1: (f32, f32, u8) = (1.0, 2.0, 51);
pub const SHADOW_2: (f32, f32, u8) = (12.0, 32.0, 178);
pub const SHADOW_3: (f32, f32, u8) = (36.0, 80.0, 217);
pub const SHADOW_4: (f32, f32, u8) = SHADOW_3;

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
pub const ANIM_MD: f32 = 0.18;
pub const ANIM_LG: f32 = 0.3;

/// Meridian names Inter as the UI font. No Inter file ships with this
/// repository, so the window uses egui's default proportional font until one
/// is added at `assets/fonts/Inter-Regular.ttf`.
pub const FONT_INTER: &str = "Inter";

/// The retired Spectrum 2 dark palette, kept only for `OPENEMBER_THEME=spectrum`.
pub mod spectrum {
    use egui::Color32;

    pub const BG: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1A);
    pub const SURFACE: Color32 = Color32::from_rgb(0x25, 0x25, 0x25);
    pub const SURFACE_2: Color32 = Color32::from_rgb(0x2C, 0x2C, 0x2C);
    pub const SURFACE_3: Color32 = Color32::from_rgb(0x32, 0x32, 0x32);
    pub const LINE: Color32 = Color32::from_rgb(0x4A, 0x4A, 0x4A);
    pub const LINE_STRONG: Color32 = Color32::from_rgb(0x5C, 0x5C, 0x5C);
    pub const TEXT: Color32 = Color32::from_rgb(0xEF, 0xEF, 0xEF);
    pub const MUTED: Color32 = Color32::from_rgb(0xB3, 0xB3, 0xB3);
    pub const FAINT: Color32 = Color32::from_rgb(0x6E, 0x6E, 0x6E);
    pub const ACCENT: Color32 = Color32::from_rgb(0x69, 0x95, 0xFE);
    pub const NEGATIVE: Color32 = Color32::from_rgb(0xE3, 0x48, 0x50);
    pub const NOTICE: Color32 = Color32::from_rgb(0xDA, 0x7B, 0x11);
    pub const POSITIVE: Color32 = Color32::from_rgb(0x26, 0x8E, 0x6C);
}

#[cfg(test)]
mod hex_tests {
    use super::*;

    #[test]
    fn the_ink_scale_is_the_meridian_tokens() {
        assert_eq!(INK_0, Color32::from_rgb(0xFF, 0xFF, 0xFF));
        assert_eq!(INK_400, Color32::from_rgb(0x94, 0x94, 0x9C));
        assert_eq!(INK_800, Color32::from_rgb(0x23, 0x23, 0x26));
        assert_eq!(INK_850, Color32::from_rgb(0x1C, 0x1C, 0x1E));
        assert_eq!(INK_900, Color32::from_rgb(0x14, 0x14, 0x15));
        assert_eq!(INK_950, Color32::from_rgb(0x0B, 0x0B, 0x0C));
        assert_eq!(INFO, Color32::from_rgb(0x4F, 0x7C, 0xFF));
        assert_eq!(SUCCESS, Color32::from_rgb(0x1E, 0x9E, 0x6A));
    }

    #[test]
    fn the_roles_are_the_meridian_roles() {
        assert_eq!(BG, INK_950);
        assert_eq!(SURFACE, INK_900);
        assert_eq!(SURFACE_2, INK_850);
        assert_eq!(SURFACE_3, INK_800);
        assert_eq!(LINE, Color32::from_rgb(0x26, 0x26, 0x2A));
        assert_eq!(LINE_STRONG, Color32::from_rgb(0x3A, 0x3A, 0x40));
        assert_eq!(TEXT, Color32::from_rgb(0xF4, 0xF4, 0xF5));
        assert_eq!(MUTED, Color32::from_rgb(0xA1, 0xA1, 0xA9));
        assert_eq!(FAINT, Color32::from_rgb(0x76, 0x76, 0x7E));
    }

    #[test]
    fn the_radius_scale_is_four_eight_twelve_twenty() {
        assert_eq!(
            [RADIUS_SMALL, RADIUS_MEDIUM, RADIUS_LARGE, RADIUS_XL],
            [4, 8, 12, 20]
        );
        assert_eq!((RADIUS_CONTROL, RADIUS_PANEL), (8, 12));
        assert_eq!(BUTTON_PAD, (16.0, 9.0));
        assert_eq!(INPUT_PAD, (12.0, 10.0));
    }

    #[test]
    fn the_scrub_rail_and_the_playhead_clear_contrast() {
        let rail = contrast(TRACK, SURFACE);
        let head = contrast(PLAYHEAD, TRACK);
        let fill = contrast(TRACK_FILL, TRACK);
        assert!(rail >= 4.5, "rail on bar is {rail:.2}:1");
        assert!(head >= 4.5, "playhead on rail is {head:.2}:1");
        assert!(fill >= 1.5, "elapsed on rail is {fill:.2}:1");
    }

    #[test]
    fn body_text_clears_contrast_on_every_surface() {
        for surface in [BG, SURFACE, SURFACE_2, SURFACE_3] {
            let ratio = contrast(TEXT, surface);
            assert!(ratio >= 4.5, "text on surface is {ratio:.2}:1");
        }
        let hint = contrast(FAINT, SURFACE);
        assert!(hint >= 3.0, "hint text on surface is {hint:.2}:1");
    }
}
