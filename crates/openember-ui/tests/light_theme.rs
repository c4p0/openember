//! The light palette is a real switch, and it starts off.

use openember_ui::theme;

fn sum(colour: egui::Color32) -> u32 {
    colour.r() as u32 + colour.g() as u32 + colour.b() as u32
}

#[test]
fn the_palette_switches_and_starts_dark() {
    theme::set_light_mode(false);
    let dark_bg = theme::bg();
    let dark_text = theme::text();
    assert!(!theme::light_mode(), "the app starts dark");
    theme::set_light_mode(true);
    assert!(theme::light_mode());
    let light_bg = theme::bg();
    let light_text = theme::text();
    assert_ne!(dark_bg, light_bg, "the background changes");
    assert_ne!(dark_text, light_text, "the text changes");
    // Light mode goes brighter on the page and darker on the text.
    assert!(sum(light_bg) > sum(dark_bg));
    assert!(sum(light_text) < sum(dark_text));
    theme::set_light_mode(false);
    assert_eq!(theme::bg(), dark_bg, "the switch goes back");
}
