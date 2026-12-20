//! GitHub Primer design tokens, ported from `@primer/primitives`.
//!
//! The values below follow the Primer Primitives scale (v9/v10): the
//! `canvas`, `fg`, `border`, `neutral`, `accent`, `success`, `attention`,
//! `danger`, `done` and `open` colour roles for the light (day) and dark
//! (night) themes, the 4 px spacing scale, the type scale, the border radii
//! and the control heights. Colour roles are named as Primer names them and
//! the semantic roles the window uses (`BG`, `SURFACE`, ...) are aliases of
//! those tokens for the dark theme; [`crate::theme`] picks the light or dark
//! role at runtime.
//!
//! Every colour in the window comes from here. Primer keeps colour for
//! meaning: one accent for selection and links, four status colours for their
//! own meanings, and the foreground and canvas scales for everything else.

use egui::Color32;

// --- Primitives: light (day) roles ---------------------------------------

/// Primer light colour roles.
pub mod light {
    use egui::Color32;

    pub const CANVAS_DEFAULT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
    pub const CANVAS_SUBTLE: Color32 = Color32::from_rgb(0xF6, 0xF8, 0xFA);
    pub const CANVAS_INSET: Color32 = Color32::from_rgb(0xF6, 0xF8, 0xFA);
    pub const CANVAS_OVERLAY: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);

    pub const FG_DEFAULT: Color32 = Color32::from_rgb(0x1F, 0x23, 0x28);
    pub const FG_MUTED: Color32 = Color32::from_rgb(0x65, 0x6D, 0x76);
    pub const FG_SUBTLE: Color32 = Color32::from_rgb(0x6E, 0x77, 0x81);
    pub const FG_ON_EMPHASIS: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);

    pub const BORDER_DEFAULT: Color32 = Color32::from_rgb(0xD0, 0xD7, 0xDE);
    pub const BORDER_MUTED: Color32 = Color32::from_rgb(0xD8, 0xDE, 0xE4);
    pub const BORDER_EMPHASIS: Color32 = Color32::from_rgb(0x8C, 0x95, 0x9F);

    pub const NEUTRAL_SUBTLE: Color32 = Color32::from_rgb(0xF6, 0xF8, 0xFA);
    pub const NEUTRAL_MUTED: Color32 = Color32::from_rgb(0xEA, 0xEE, 0xF2);
    pub const NEUTRAL_EMPHASIS: Color32 = Color32::from_rgb(0x8C, 0x95, 0x9F);

    pub const ACCENT_FG: Color32 = Color32::from_rgb(0x09, 0x69, 0xDA);
    pub const ACCENT_EMPHASIS: Color32 = Color32::from_rgb(0x09, 0x69, 0xDA);
    pub const ACCENT_EMPHASIS_HOVER: Color32 = Color32::from_rgb(0x05, 0x50, 0xAE);
    pub const ACCENT_MUTED: Color32 = Color32::from_rgb(0xDD, 0xF4, 0xFF);

    pub const SUCCESS_FG: Color32 = Color32::from_rgb(0x1A, 0x7F, 0x37);
    pub const SUCCESS_EMPHASIS: Color32 = Color32::from_rgb(0x1F, 0x88, 0x3D);
    pub const SUCCESS_MUTED: Color32 = Color32::from_rgb(0xDA, 0xF5, 0xE1);

    pub const ATTENTION_FG: Color32 = Color32::from_rgb(0x9A, 0x67, 0x00);
    pub const ATTENTION_EMPHASIS: Color32 = Color32::from_rgb(0xBF, 0x87, 0x00);
    pub const ATTENTION_MUTED: Color32 = Color32::from_rgb(0xFF, 0xF8, 0xC5);

    pub const DANGER_FG: Color32 = Color32::from_rgb(0xCF, 0x22, 0x2E);
    pub const DANGER_EMPHASIS: Color32 = Color32::from_rgb(0xCF, 0x22, 0x2E);
    pub const DANGER_EMPHASIS_HOVER: Color32 = Color32::from_rgb(0xA4, 0x0E, 0x26);
    pub const DANGER_MUTED: Color32 = Color32::from_rgb(0xFF, 0xEB, 0xE9);

    pub const DONE_FG: Color32 = Color32::from_rgb(0x82, 0x50, 0xDF);
    pub const DONE_EMPHASIS: Color32 = Color32::from_rgb(0x82, 0x50, 0xDF);

    pub const OPEN_FG: Color32 = Color32::from_rgb(0x1A, 0x7F, 0x37);
}

// --- Primitives: dark (night) roles --------------------------------------

/// Primer dark colour roles.
pub mod dark {
    use egui::Color32;

    pub const CANVAS_DEFAULT: Color32 = Color32::from_rgb(0x0D, 0x11, 0x17);
    pub const CANVAS_SUBTLE: Color32 = Color32::from_rgb(0x16, 0x1B, 0x22);
    pub const CANVAS_INSET: Color32 = Color32::from_rgb(0x01, 0x04, 0x09);
    pub const CANVAS_OVERLAY: Color32 = Color32::from_rgb(0x16, 0x1B, 0x22);

    pub const FG_DEFAULT: Color32 = Color32::from_rgb(0xE6, 0xED, 0xF3);
    pub const FG_MUTED: Color32 = Color32::from_rgb(0x8B, 0x94, 0x9E);
    pub const FG_SUBTLE: Color32 = Color32::from_rgb(0x6E, 0x76, 0x81);
    pub const FG_ON_EMPHASIS: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);

    pub const BORDER_DEFAULT: Color32 = Color32::from_rgb(0x30, 0x36, 0x3D);
    pub const BORDER_MUTED: Color32 = Color32::from_rgb(0x21, 0x26, 0x2D);
    pub const BORDER_EMPHASIS: Color32 = Color32::from_rgb(0x6E, 0x76, 0x81);

    pub const NEUTRAL_SUBTLE: Color32 = Color32::from_rgb(0x21, 0x26, 0x2D);
    pub const NEUTRAL_MUTED: Color32 = Color32::from_rgb(0x30, 0x36, 0x3D);
    pub const NEUTRAL_EMPHASIS: Color32 = Color32::from_rgb(0x6E, 0x76, 0x81);

    pub const ACCENT_FG: Color32 = Color32::from_rgb(0x2F, 0x81, 0xF7);
    pub const ACCENT_EMPHASIS: Color32 = Color32::from_rgb(0x1F, 0x6F, 0xEB);
    pub const ACCENT_EMPHASIS_HOVER: Color32 = Color32::from_rgb(0x38, 0x8B, 0xFD);
    pub const ACCENT_MUTED: Color32 = Color32::from_rgb(0x17, 0x2C, 0x4F);

    pub const SUCCESS_FG: Color32 = Color32::from_rgb(0x3F, 0xB9, 0x50);
    pub const SUCCESS_EMPHASIS: Color32 = Color32::from_rgb(0x23, 0x86, 0x36);
    pub const SUCCESS_MUTED: Color32 = Color32::from_rgb(0x12, 0x2C, 0x1F);

    pub const ATTENTION_FG: Color32 = Color32::from_rgb(0xD2, 0x99, 0x22);
    pub const ATTENTION_EMPHASIS: Color32 = Color32::from_rgb(0x9E, 0x6A, 0x03);
    pub const ATTENTION_MUTED: Color32 = Color32::from_rgb(0x3B, 0x2A, 0x09);

    pub const DANGER_FG: Color32 = Color32::from_rgb(0xF8, 0x51, 0x49);
    pub const DANGER_EMPHASIS: Color32 = Color32::from_rgb(0xDA, 0x36, 0x33);
    pub const DANGER_EMPHASIS_HOVER: Color32 = Color32::from_rgb(0xB6, 0x23, 0x24);
    pub const DANGER_MUTED: Color32 = Color32::from_rgb(0x3C, 0x16, 0x19);

    pub const DONE_FG: Color32 = Color32::from_rgb(0xA3, 0x71, 0xF7);
    pub const DONE_EMPHASIS: Color32 = Color32::from_rgb(0x89, 0x57, 0xE5);

    pub const OPEN_FG: Color32 = Color32::from_rgb(0x3F, 0xB9, 0x50);
}

// --- The 4 px spacing scale ----------------------------------------------

/// The base unit of the Primer spacing scale: 4 px.
pub const CORE: f32 = 4.0;

/// A multiple of [`CORE`].
pub const fn core(steps: u8) -> f32 {
    CORE * steps as f32
}

/// `--base-size-4` / space-1.
pub const SPACE_1: f32 = core(1);
/// `--base-size-8` / space-2.
pub const SPACE_2: f32 = 6.0;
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
pub const SPACE_48: f32 = core(12);

// --- Type scale ----------------------------------------------------------

/// Primer `text-body-size-small` / caption: 12 px.
pub const FONT_SMALL: f32 = 12.0;
/// Primer `text-body-size-medium`: 14 px.
pub const FONT_LABEL: f32 = 14.0;
/// Primer body text: 14 px.
pub const FONT_BODY: f32 = 14.0;
/// Primer `text-title-size-medium`: 16 px.
pub const FONT_SECTION: f32 = 16.0;
/// Primer `text-title-size-large`: 20 px.
pub const FONT_TITLE: f32 = 20.0;
/// Primer display: 24 px.
pub const FONT_DISPLAY: f32 = 24.0;

pub const LINE_16: f32 = 16.0;
pub const LINE_20: f32 = 20.0;
pub const LINE_24: f32 = 24.0;
pub const LINE_28: f32 = 28.0;
pub const LINE_32: f32 = 32.0;
pub const LINE_36: f32 = 36.0;

/// Primer font weight normal.
pub const WEIGHT_REGULAR: u16 = 400;
/// Primer font weight medium (half-bold labels).
pub const WEIGHT_MEDIUM: u16 = 500;
/// Primer font weight semibold (headings, strong text).
pub const WEIGHT_SEMIBOLD: u16 = 600;

// --- Radius scale: 4 / 6 / 8 / 12 / 16 / pill ----------------------------

/// `--borderRadius-small`: 4 px, tags and chips.
pub const RADIUS_SMALL: u8 = 4;
/// `--borderRadius-medium`: 6 px, buttons, inputs and fields.
pub const RADIUS_MEDIUM: u8 = 6;
/// `--borderRadius-large`: 8 px, cards and menus.
pub const RADIUS_LARGE: u8 = 8;
/// `--borderRadius-xlarge`: 12 px, dialogs and panels.
pub const RADIUS_XL: u8 = 12;
/// `--borderRadius-2xlarge`: 16 px, large surfaces.
pub const RADIUS_2XL: u8 = 16;

pub const RADIUS_0: u8 = 0;
pub const RADIUS_1: u8 = RADIUS_SMALL;
pub const RADIUS_2: u8 = RADIUS_MEDIUM;
pub const RADIUS_3: u8 = RADIUS_LARGE;
pub const RADIUS_4: u8 = RADIUS_XL;
pub const RADIUS_5: u8 = RADIUS_2XL;
/// Controls and inputs.
pub const RADIUS_CONTROL: u8 = RADIUS_MEDIUM;
/// Windows, cards and panels.
pub const RADIUS_PANEL: u8 = RADIUS_LARGE;
/// A dialog.
pub const RADIUS_DIALOG: u8 = RADIUS_XL;
/// Pills: chips and badges.
pub const RADIUS_CHIP: u8 = 255;

/// Padding inside a button: 12 px across, 5 px down (28 px tall with 14 px
/// text). Primer's `control-medium` is 32 px with 6 px across 16 px.
pub const BUTTON_PAD: (f32, f32) = (12.0, 5.0);
/// Padding inside an input: 12 px across, 5 px down.
pub const INPUT_PAD: (f32, f32) = (12.0, 5.0);
/// Primer control heights: small 28, medium 32, large 36.
pub const CONTROL_HEIGHT_SMALL: f32 = 28.0;
pub const CONTROL_HEIGHT_MEDIUM: f32 = 32.0;
pub const CONTROL_HEIGHT_LARGE: f32 = 36.0;
pub const CONTROL_HEIGHT: f32 = CONTROL_HEIGHT_SMALL;

/// Width of a number box.
pub const CONTROL_WIDTH: f32 = 56.0;
/// Radius of a node port dot.
pub const PORT_R: f32 = 5.0;
/// Height of the timeline bar.
pub const TIMELINE_BAR_HEIGHT: f32 = 72.0;
/// Height of the scrub track.
pub const TRACK_HEIGHT: f32 = 8.0;
/// Width of the playhead.
pub const PLAYHEAD_WIDTH: f32 = 2.0;
/// Width of a link wire.
pub const WIRE_WIDTH: f32 = 2.0;
/// Height of one row of tag chips.
pub const CHIP_ROW_HEIGHT: f32 = 24.0;
/// Rows of tag chips shown before the list scrolls.
pub const CHIP_ROWS: f32 = 2.0;

/// Primer focus ring: a 2 px accent outline plus a soft 3 px halo.
pub const FOCUS_WIDTH: f32 = 2.0;
/// Width of a hairline.
pub const BORDER_WIDTH: f32 = 1.0;
/// Width of a thick border.
pub const BORDER_WIDTH_THICK: f32 = 2.0;
/// The focus halo around an input or a selected control.
pub const RING_WIDTH: f32 = 3.0;
/// Accent halo colour, 30 % accent.
pub const RING: Color32 = Color32::from_rgba_premultiplied(0x0A, 0x1F, 0x3A, 0x4D);

/// Primer elevation shadows (offset y, blur, alpha of black).
pub const SHADOW_SMALL: (f32, f32, u8) = (1.0, 2.0, 40);
pub const SHADOW_MEDIUM: (f32, f32, u8) = (2.0, 8.0, 64);
pub const SHADOW_LARGE: (f32, f32, u8) = (8.0, 24.0, 102);

/// Elevation 1 to 4, kept for the style code.
pub const SHADOW_1: (f32, f32, u8) = SHADOW_SMALL;
pub const SHADOW_2: (f32, f32, u8) = SHADOW_MEDIUM;
pub const SHADOW_3: (f32, f32, u8) = SHADOW_LARGE;
pub const SHADOW_4: (f32, f32, u8) = SHADOW_LARGE;

/// Motion durations in seconds.
pub const ANIM_SM: f32 = 0.1;
pub const ANIM_MD: f32 = 0.18;
pub const ANIM_LG: f32 = 0.3;

/// Primer names Inter as the UI font.
pub const FONT_INTER: &str = "Inter";

// --- Semantic role aliases (dark theme) ----------------------------------
//
// The rest of the window reads these names. They are the Primer dark tokens.

/// Page and viewport surround: `canvas.inset`.
pub const BG: Color32 = dark::CANVAS_INSET;
/// A panel or window surface: `canvas.default`.
pub const SURFACE: Color32 = dark::CANVAS_DEFAULT;
/// Node body, input and field fill: `canvas.subtle`.
pub const SURFACE_2: Color32 = dark::CANVAS_SUBTLE;
/// Hover and pressed fill for secondary buttons: `neutral.subtle`.
pub const SURFACE_3: Color32 = dark::NEUTRAL_SUBTLE;
/// Hairline border: `border.default`.
pub const LINE: Color32 = dark::BORDER_DEFAULT;
/// Border on hover and on inputs: `border.emphasis`.
pub const LINE_STRONG: Color32 = dark::BORDER_EMPHASIS;
/// Default text: `fg.default`.
pub const TEXT: Color32 = dark::FG_DEFAULT;
/// Secondary text: `fg.muted`.
pub const MUTED: Color32 = dark::FG_MUTED;
/// Hint text and disabled text: `fg.subtle`.
pub const FAINT: Color32 = dark::FG_SUBTLE;
/// A filled primary button: `accent.emphasis`.
pub const BRAND: Color32 = dark::ACCENT_EMPHASIS;
/// Text on `BRAND`: `fg.onEmphasis`.
pub const ON_BRAND: Color32 = dark::FG_ON_EMPHASIS;
/// `BRAND` on hover: `accent.emphasisHover`.
pub const BRAND_HOVER: Color32 = dark::ACCENT_EMPHASIS_HOVER;
/// The one accent: selected tab, active wire, focus, links: `accent.fg`.
pub const ACCENT: Color32 = dark::ACCENT_FG;
/// Accent on a pressed control.
pub const ACCENT_STRONG: Color32 = dark::ACCENT_EMPHASIS;
/// Accent fill behind a selected chip or tab: `accent.muted`.
pub const ACCENT_DEEP: Color32 = dark::ACCENT_MUTED;
/// Warning only: `attention.fg`.
pub const NOTICE: Color32 = dark::ATTENTION_FG;
/// Error only: `danger.fg`.
pub const NEGATIVE: Color32 = dark::DANGER_FG;
/// Error only: `danger.fg`.
pub const DANGER: Color32 = dark::DANGER_FG;
/// Success only: `success.fg`.
pub const POSITIVE: Color32 = dark::SUCCESS_FG;
/// Success only: `success.fg`.
pub const SUCCESS: Color32 = dark::SUCCESS_FG;
/// Information only: `accent.fg`.
pub const INFO: Color32 = dark::ACCENT_FG;
/// Warning only: `attention.fg`.
pub const WARNING: Color32 = dark::ATTENTION_FG;
/// Done only: `done.fg`.
pub const DONE: Color32 = dark::DONE_FG;

/// The empty part of the scrub rail.
pub const TRACK: Color32 = dark::NEUTRAL_MUTED;
/// The part of the rail before the playhead.
pub const TRACK_FILL: Color32 = dark::FG_MUTED;
/// The playhead: the accent, readable on the rail.
pub const PLAYHEAD: Color32 = dark::ACCENT_FG;
/// Link wire in the node graph.
pub const WIRE: Color32 = dark::NEUTRAL_EMPHASIS;
/// Link wire when it or one of its nodes is picked.
pub const WIRE_ACTIVE: Color32 = dark::ACCENT_FG;
/// Opaque overlay surface: the pass bar and other floating strips.
pub const OVERLAY: Color32 = dark::CANVAS_OVERLAY;
/// Edge line between panels.
pub const PANEL_EDGE: Color32 = dark::BORDER_DEFAULT;
/// Edge line on a card or a thumbnail.
pub const CARD_EDGE: Color32 = dark::BORDER_DEFAULT;
/// Ink of every shadow.
pub const SHADOW_COLOR: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);

// --- WCAG helpers ---------------------------------------------------------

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

#[cfg(test)]
mod token_tests {
    use super::*;

    #[test]
    fn the_light_roles_are_the_primer_values() {
        assert_eq!(light::CANVAS_DEFAULT, Color32::from_rgb(0xFF, 0xFF, 0xFF));
        assert_eq!(light::CANVAS_SUBTLE, Color32::from_rgb(0xF6, 0xF8, 0xFA));
        assert_eq!(light::FG_DEFAULT, Color32::from_rgb(0x1F, 0x23, 0x28));
        assert_eq!(light::FG_MUTED, Color32::from_rgb(0x65, 0x6D, 0x76));
        assert_eq!(light::BORDER_DEFAULT, Color32::from_rgb(0xD0, 0xD7, 0xDE));
        assert_eq!(light::ACCENT_FG, Color32::from_rgb(0x09, 0x69, 0xDA));
        assert_eq!(light::ACCENT_EMPHASIS, Color32::from_rgb(0x09, 0x69, 0xDA));
        assert_eq!(light::SUCCESS_FG, Color32::from_rgb(0x1A, 0x7F, 0x37));
        assert_eq!(light::ATTENTION_FG, Color32::from_rgb(0x9A, 0x67, 0x00));
        assert_eq!(light::DANGER_FG, Color32::from_rgb(0xCF, 0x22, 0x2E));
        assert_eq!(light::DONE_FG, Color32::from_rgb(0x82, 0x50, 0xDF));
        assert_eq!(light::FG_ON_EMPHASIS, Color32::from_rgb(0xFF, 0xFF, 0xFF));
    }

    #[test]
    fn the_dark_roles_are_the_primer_values() {
        assert_eq!(dark::CANVAS_DEFAULT, Color32::from_rgb(0x0D, 0x11, 0x17));
        assert_eq!(dark::CANVAS_SUBTLE, Color32::from_rgb(0x16, 0x1B, 0x22));
        assert_eq!(dark::CANVAS_INSET, Color32::from_rgb(0x01, 0x04, 0x09));
        assert_eq!(dark::FG_DEFAULT, Color32::from_rgb(0xE6, 0xED, 0xF3));
        assert_eq!(dark::FG_MUTED, Color32::from_rgb(0x8B, 0x94, 0x9E));
        assert_eq!(dark::BORDER_DEFAULT, Color32::from_rgb(0x30, 0x36, 0x3D));
        assert_eq!(dark::ACCENT_FG, Color32::from_rgb(0x2F, 0x81, 0xF7));
        assert_eq!(dark::ACCENT_EMPHASIS, Color32::from_rgb(0x1F, 0x6F, 0xEB));
        assert_eq!(dark::SUCCESS_FG, Color32::from_rgb(0x3F, 0xB9, 0x50));
        assert_eq!(dark::ATTENTION_FG, Color32::from_rgb(0xD2, 0x99, 0x22));
        assert_eq!(dark::DANGER_FG, Color32::from_rgb(0xF8, 0x51, 0x49));
        assert_eq!(dark::DONE_FG, Color32::from_rgb(0xA3, 0x71, 0xF7));
    }

    #[test]
    fn the_scales_are_the_primer_values() {
        assert_eq!(CORE, 4.0);
        assert_eq!(core(3), 12.0);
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
        assert_eq!(
            [
                RADIUS_SMALL,
                RADIUS_MEDIUM,
                RADIUS_LARGE,
                RADIUS_XL,
                RADIUS_2XL
            ],
            [4, 6, 8, 12, 16]
        );
        assert_eq!((RADIUS_CONTROL, RADIUS_PANEL), (6, 8));
        assert_eq!(
            (
                CONTROL_HEIGHT_SMALL,
                CONTROL_HEIGHT_MEDIUM,
                CONTROL_HEIGHT_LARGE
            ),
            (28.0, 32.0, 36.0)
        );
    }

    #[test]
    fn the_dark_roles_clear_contrast() {
        for surface in [BG, SURFACE, SURFACE_2, SURFACE_3] {
            let ratio = contrast(TEXT, surface);
            assert!(ratio >= 4.5, "text on surface is {ratio:.2}:1");
        }
        assert!(contrast(ACCENT, SURFACE) >= 3.0);
        assert!(contrast(ON_BRAND, BRAND) >= 4.5);
        assert!(contrast(NOTICE, SURFACE) >= 3.0);
        assert!(contrast(NEGATIVE, SURFACE) >= 3.0);
        assert!(contrast(POSITIVE, SURFACE) >= 3.0);
    }

    #[test]
    fn the_light_roles_clear_contrast() {
        let surfaces = [
            light::CANVAS_DEFAULT,
            light::CANVAS_SUBTLE,
            light::CANVAS_INSET,
            light::NEUTRAL_SUBTLE,
        ];
        for surface in surfaces {
            let ratio = contrast(light::FG_DEFAULT, surface);
            assert!(ratio >= 4.5, "fg on canvas is {ratio:.2}:1");
            let ratio = contrast(light::ACCENT_FG, surface);
            assert!(ratio >= 3.0, "accent on canvas is {ratio:.2}:1");
        }
        assert!(contrast(light::FG_ON_EMPHASIS, light::ACCENT_EMPHASIS) >= 4.5);
    }
}
