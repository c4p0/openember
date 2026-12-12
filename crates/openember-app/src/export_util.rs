//! Small pure helpers of the headless exporter.

use openember_core::Grid;
use openember_graph::Document;
use openember_render::Pass;
use openember_ui::Resolution;

/// The same scene with every simulation node set to another grid resolution.
///
/// The document is patched as JSON so the graph keeps its own type and no
/// crate outside the exporter needs a new setter.
pub fn with_grid_resolution(document: &Document, resolution: u32) -> Option<Document> {
    let json = document.to_json().ok()?;
    let key = "\"grid_resolution\"";
    let mut out = String::with_capacity(json.len() + 4);
    let mut rest: &str = &json;
    let mut found = false;
    while let Some(at) = rest.find(key) {
        out.push_str(&rest[..at + key.len()]);
        // Keep the colon and any spacing, then replace the number.
        let tail = &rest[at + key.len()..];
        let colon = tail.find(':').map_or(0, |index| index + 1);
        out.push_str(&tail[..colon]);
        let after_colon = &tail[colon..];
        let space = after_colon.find(|c: char| !c.is_whitespace()).unwrap_or(0);
        out.push_str(&after_colon[..space]);
        let number = &after_colon[space..];
        let digits = number
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(number.len());
        out.push_str(&resolution.to_string());
        rest = &number[digits..];
        found = true;
    }
    out.push_str(rest);
    if !found {
        return None;
    }
    Document::parse_json(&out).ok()
}

/// Samples per frame from the quality name.
pub fn samples_for(quality: &str) -> u32 {
    if quality == "low" { 8 } else { 24 }
}

/// The pass a name means, or beauty.
pub fn pass_for(name: &str) -> Pass {
    Pass::from_name(name).unwrap_or_default()
}

/// The grid the document asks for, with the viewport's cell size.
pub fn resolution_grid(resolution: u32) -> Grid {
    match resolution {
        32 => Resolution::Draft.grid(),
        64 => Resolution::Preview.grid(),
        _ => Resolution::Final.grid(),
    }
}
/// Linear radiance raised by the exposure the viewport shows.
///
/// No white point and no tone curve: a value of 4.0 stays 4.0, so an EXR keeps
/// the range the flame reached. Alpha is left alone.
pub fn exposed(mut values: Vec<f32>, exposure: f32) -> Vec<f32> {
    let gain = 2f32.powf(exposure.clamp(-20.0, 20.0));
    for (slot, value) in values.iter_mut().enumerate() {
        if slot % 4 != 3 {
            *value *= gain;
        }
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_follows_the_document() {
        assert_eq!(resolution_grid(32).size, [32; 3]);
        assert_eq!(resolution_grid(64).size, [64; 3]);
        assert_eq!(resolution_grid(128).size, [128; 3]);
    }

    #[test]
    fn the_quality_and_pass_names_map_both_ways() {
        assert_eq!(samples_for("low"), 8);
        assert_eq!(samples_for("high"), 24);
        assert_eq!(pass_for("density"), Pass::Density);
        assert_eq!(pass_for("hologram"), Pass::Beauty);
    }

    #[test]
    fn a_resolution_override_reaches_the_simulation_node() {
        let document = openember_graph::presets::plume_document();
        let small = with_grid_resolution(&document, 32).expect("patched");
        assert_ne!(small, document);
        assert_eq!(
            small.compile().expect("compile").resolution,
            32,
            "the compiled scene uses the override"
        );
        assert!(
            with_grid_resolution(&small, 128)
                .expect("patched")
                .compile()
                .expect("compile")
                .resolution
                == 128
        );
    }

    #[test]
    fn the_exposure_scales_the_colour_and_not_the_alpha() {
        let values = exposed(vec![0.5, 0.25, 0.125, 1.0], 2.0);
        assert!((values[0] - 2.0).abs() < 1.0e-6, "two stops: {values:?}");
        assert!((values[1] - 1.0).abs() < 1.0e-6);
        assert!((values[3] - 1.0).abs() < 1.0e-6, "alpha stays");
        assert!(values.iter().any(|value| *value > 1.0), "no clamp");
    }
}
