//! The shipped sample scenes: complete `.ember` projects a new user opens to
//! see a finished effect with its camera, frame range and timeline keys.
//!
//! Each sample starts from a library preset and adds what a project needs to
//! be a useful starting point: a clear name, a looping playback range where it
//! suits the effect, and real keyed rows for the breakdown scenes.

use crate::Document;

/// One sample scene in `assets/samples/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SampleScene {
    /// File name inside `assets/samples/`.
    pub file: &'static str,
    /// Title on the sample card.
    pub title: &'static str,
    /// One line about what to look at.
    pub description: &'static str,
    /// Library preset the scene is built from.
    pub preset: &'static str,
    /// Frame the card and the docs recommend for a first look.
    pub frame: u32,
}

/// Every sample scene, in card order.
pub const SAMPLE_SCENES: [SampleScene; 8] = [
    SampleScene {
        file: "campfire-night.ember",
        title: "Campfire Night",
        description: "A ring of flame with a cool middle, on a raised 3/4 camera.",
        preset: "campfire_ring",
        frame: 90,
    },
    SampleScene {
        file: "dusk-smoke.ember",
        title: "Dusk Smoke",
        description: "Backlit smoke with a blue rim over a dark studio stage.",
        preset: "dusk_plume",
        frame: 70,
    },
    SampleScene {
        file: "explosion-breakdown.ember",
        title: "Explosion Breakdown",
        description: "A short blast with keyed buoyancy and turbulence so it breaks apart.",
        preset: "explosion_box",
        frame: 40,
    },
    SampleScene {
        file: "candle-study.ember",
        title: "Candle Study",
        description: "A small steady flame with keyed exposure and turbulence wobble.",
        preset: "candle",
        frame: 80,
    },
    SampleScene {
        file: "jet-afterburner.ember",
        title: "Jet Afterburner",
        description: "A hot exhaust that shoots sideways and down.",
        preset: "jet_engine",
        frame: 60,
    },
    SampleScene {
        file: "rolling-smoke.ember",
        title: "Rolling Smoke",
        description: "Slow, heavy smoke that folds over itself on a dark stage.",
        preset: "rolling_smoke",
        frame: 85,
    },
    SampleScene {
        file: "fireball.ember",
        title: "Fireball",
        description: "A short explosive fireball that tears open into a ragged smoke shell.",
        preset: "fireball",
        frame: 30,
    },
    SampleScene {
        file: "candle-flame.ember",
        title: "Candle Flame",
        description: "A small steady candle flame framed close against a dark backdrop.",
        preset: "candle_flame",
        frame: 55,
    },
];

/// The sample with this file name, or `None` when the name is unknown.
pub fn sample(file: &str) -> Option<&'static SampleScene> {
    SAMPLE_SCENES.iter().find(|sample| sample.file == file)
}

/// Builds the document for a sample scene: the preset's graph plus the name,
/// looping range and timeline keys that make it a complete starting point.
pub fn sample_document(sample: &SampleScene) -> Option<Document> {
    let mut document = super::graph_preset(sample.preset)?;
    document.name = sample
        .file
        .strip_suffix(".ember")
        .unwrap_or(sample.file)
        .to_string();
    match sample.preset {
        "campfire_ring" => {
            document.timeline.looping = true;
            document.camera.yaw = 35.0_f32.to_radians();
            document.camera.pitch = 26.0_f32.to_radians();
            document.camera.zoom = 0.80;
        }
        "dusk_plume" => {
            document.timeline.looping = true;
            document.camera.yaw = 30.0_f32.to_radians();
            document.camera.pitch = 9.0_f32.to_radians();
            document.camera.zoom = 1.30;
        }
        "jet_engine" => {
            document.camera.yaw = 0.55;
            document.camera.pitch = 0.22;
            document.camera.zoom = 1.05;
        }
        "explosion_box" => {
            document.camera.yaw = 0.70;
            document.camera.pitch = 0.30;
            document.camera.zoom = 0.95;
            // The blast starts hot and slows, while the turbulence keeps
            // tearing the shell apart after the initial push.
            document.timeline.set_key("sim.buoyancy", 20, 0.6);
            document.timeline.set_key("sim.buoyancy", 40, 1.4);
            document.timeline.set_key("sim.buoyancy", 75, 0.8);
            document.timeline.set_key("sim.turbulence", 20, 0.3);
            document.timeline.set_key("sim.turbulence", 45, 0.9);
            document.timeline.set_key("sim.turbulence", 90, 1.2);
            document.timeline.set_key("render.emission", 20, 0.45);
            document.timeline.set_key("render.emission", 40, 0.65);
            document.timeline.set_key("render.emission", 80, 0.35);
        }
        "candle" => {
            document.timeline.looping = true;
            document.camera.yaw = 0.45;
            document.camera.pitch = 0.25;
            document.camera.zoom = 1.15;
            document.timeline.set_key("render.exposure", 45, 2.6);
            document.timeline.set_key("render.exposure", 80, 3.0);
            document.timeline.set_key("render.exposure", 110, 2.7);
            document.timeline.set_key("sim.turbulence", 45, 0.9);
            document.timeline.set_key("sim.turbulence", 70, 1.3);
            document.timeline.set_key("sim.turbulence", 110, 1.0);
        }
        "rolling_smoke" => {
            document.timeline.looping = true;
            document.camera.yaw = 32.0_f32.to_radians();
            document.camera.pitch = 11.0_f32.to_radians();
            document.camera.zoom = 1.0;
        }
        "fireball" => {
            document.camera.yaw = 36.0_f32.to_radians();
            document.camera.pitch = 14.0_f32.to_radians();
            document.camera.zoom = 1.0;
        }
        "candle_flame" => {
            document.timeline.looping = true;
            document.camera.yaw = 26.0_f32.to_radians();
            document.camera.pitch = 8.0_f32.to_radians();
            document.camera.zoom = 1.15;
        }
        _ => {}
    }
    Some(document)
}
