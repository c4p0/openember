//! The node details panel: the two filters, the override state of a row and
//! the rows that hold a key.
//!
//! The model lives in [`openember_ui::details`], so the panel, the shared row
//! helpers and the tests all use one copy. This module adds the app-side
//! storage, the map from keyed paths to row labels, the reset and randomize
//! values of a row, and the tracker that keeps a pinned row put while the
//! timeline plays.

use std::collections::BTreeMap;

use openember_core::SimParams;
use openember_graph::{Document, NodeKind};
use openember_ui::RenderKnobs;

pub use openember_ui::details::{Filter, Override, RowAction, States};

/// The state of a row, or `None` when the row was never touched.
pub fn state(states: &States, key: &str) -> Override {
    states.get(key).copied().unwrap_or_default()
}

/// One click on a row: the state moves on, and the new state comes back.
pub fn cycle(states: &mut States, key: &str) -> Override {
    let next = state(states, key).next();
    if next == Override::None {
        states.remove(key);
    } else {
        states.insert(key.to_string(), next);
    }
    next
}

/// The row labels of the paths the timeline holds a key on.
pub fn keyed_labels(labels: &[(&'static str, &'static str)], keyed: &[String]) -> Vec<String> {
    labels
        .iter()
        .filter(|(path, _)| keyed.iter().any(|keyed| keyed == path))
        .map(|(_, label)| label.to_string())
        .collect()
}

/// The default of a row and the range it lives in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    /// The value a reset writes.
    pub default: f32,
    /// The low end of the range.
    pub min: f32,
    /// The high end of the range.
    pub max: f32,
}

impl Spec {
    const fn new(default: f32, min: f32, max: f32) -> Self {
        Self { default, min, max }
    }
}

/// The rows the panel knows how to reset and randomize, by label. The values
/// follow the controls the rows draw.
pub fn spec(label: &str) -> Option<Spec> {
    Some(match label {
        // Simulation
        "Buoyancy" => Spec::new(0.5, 0.0, 4.0),
        "Vorticity" => Spec::new(0.5, 0.0, 4.0),
        "Gravity x" | "Gravity y" | "Gravity z" => Spec::new(0.0, -20.0, 20.0),
        "dt (s)" => Spec::new(0.016, 0.001, 0.1),
        "Cooling" => Spec::new(0.1, 0.0, 4.0),
        "Turbulence" => Spec::new(0.0, 0.0, 4.0),
        // Render
        "Exposure" => Spec::new(1.0, 0.0, 4.0),
        "Bloom" => Spec::new(0.1, 0.0, 0.6),
        "Bloom threshold" => Spec::new(1.0, 0.0, 4.0),
        "Smoke sigma" => Spec::new(1.0, 0.0, 8.0),
        "Emission" => Spec::new(1.0, 0.0, 8.0),
        "Fire threshold" => Spec::new(0.5, 0.0, 2.0),
        // Emitter
        "Fuel" => Spec::new(3.0, 0.0, 10.0),
        "Rate (m/s)" => Spec::new(3.0, 0.0, 10.0),
        "Rate ×" => Spec::new(1.0, 0.0, 4.0),
        "Temperature" => Spec::new(3.0, 0.0, 10.0),
        // Force
        "Force strength" => Spec::new(1.0, 0.0, 10.0),
        "Force size x" | "Force size y" | "Force size z" => Spec::new(1.0, 0.0, 10.0),
        "Force falloff" => Spec::new(1.0, 0.0, 4.0),
        // Shape
        "Shape x" | "Shape y" | "Shape z" => Spec::new(0.0, -4.0, 4.0),
        "Shape scale" => Spec::new(1.0, 0.05, 4.0),
        "Shape pitch" | "Shape yaw" | "Shape roll" => Spec::new(0.0, -180.0, 180.0),
        "Shape density" => Spec::new(1.0, 0.0, 4.0),
        "Shape temperature" => Spec::new(1.0, 0.0, 4.0),
        "Shape velocity" => Spec::new(0.0, -4.0, 4.0),
        "Gain" => Spec::new(1.0, 0.0, 4.0),
        // Colliders
        "Collider x" | "Collider y" | "Collider z" => Spec::new(0.0, -4.0, 4.0),
        "Collider size x" | "Collider size y" | "Collider size z" => Spec::new(1.0, 0.05, 4.0),
        "Collider pitch" | "Collider yaw" | "Collider roll" => Spec::new(0.0, -180.0, 180.0),
        "Bounce" => Spec::new(0.0, 0.0, 1.0),
        "Friction" => Spec::new(0.5, 0.0, 1.0),
        // Particles
        "Rate (puffs/s)" => Spec::new(250.0, 0.0, 5000.0),
        "Life (s)" => Spec::new(1.6, 0.05, 20.0),
        "Size (m)" => Spec::new(0.05, 0.001, 1.0),
        "Drag" => Spec::new(0.4, 0.0, 10.0),
        "Gravity (m/s²)" => Spec::new(0.15, -20.0, 20.0),
        "Count" => Spec::new(400.0, 1.0, 20_000.0),
        "Size scale" => Spec::new(1.0, 0.0, 4.0),
        "Brightness" => Spec::new(1.0, 0.0, 8.0),
        "Roundness" => Spec::new(0.8, 0.0, 1.0),
        "Sharpness" => Spec::new(0.5, 0.0, 1.0),
        "Spread (m)" => Spec::new(0.12, 0.0, 2.0),
        "Heat" => Spec::new(1.0, 0.0, 10.0),
        // Oscillator and modulator
        "Oscillator rate" => Spec::new(0.5, 0.0, 20.0),
        "Oscillator amplitude" => Spec::new(1.0, -100.0, 100.0),
        "Oscillator phase" => Spec::new(0.0, 0.0, 1.0),
        "Oscillator offset" => Spec::new(0.0, -100.0, 100.0),
        "Modulator amount" => Spec::new(1.0, -10.0, 10.0),
        "Rate (Hz)" => Spec::new(0.5, 0.0, 20.0),
        "Value" => Spec::new(1.0, -100.0, 100.0),
        // Import
        "Import scale" => Spec::new(1.0, 0.01, 20.0),
        "Import samples" => Spec::new(2000.0, 0.0, 200_000.0),
        "Volume scale" => Spec::new(1.0, 0.01, 8.0),
        "Volume threshold" => Spec::new(0.0, 0.0, 1.0),
        // Others
        "Blur radius" => Spec::new(1.0, 0.0, 20.0),
        "Light intensity" => Spec::new(1.0, 0.0, 10.0),
        _ => return None,
    })
}

/// The value a click on a row's menu asks for. `roll` is a number in 0..1,
/// which the caller makes; the model stays pure, so a test can pass any roll.
pub fn pick(action: RowAction, label: &str, roll: f32) -> Option<f32> {
    let spec = spec(label)?;
    Some(match action {
        RowAction::Cycle => return None,
        RowAction::Reset => spec.default,
        RowAction::Randomize => spec.min + roll.clamp(0.0, 1.0) * (spec.max - spec.min),
    })
}

/// Writes one row value into the document and the view state. True when a row
/// of that label was found.
pub fn write(
    label: &str,
    value: f32,
    document: &mut Document,
    sim: &mut SimParams,
    render: &mut RenderKnobs,
) -> bool {
    use crate::keyed_params;
    let mut written = false;
    for (path, name) in keyed_params::SIM {
        if name == label
            && let Some(field) = keyed_params::sim_field(sim, path)
        {
            *field = value;
            written = true;
        }
    }
    for (path, name) in keyed_params::RENDER {
        if name == label
            && let Some(field) = keyed_params::render_field(render, path)
        {
            *field = value;
            written = true;
        }
    }
    let ids: Vec<_> = document.graph.nodes().iter().map(|node| node.id).collect();
    for id in ids {
        let Some(node) = document.graph.node_mut(id) else {
            continue;
        };
        match &mut node.kind {
            NodeKind::Emitter(params) => {
                for (path, name) in keyed_params::EMITTER {
                    if name == label
                        && let Some(field) = keyed_params::emitter_field(params, path)
                    {
                        *field = value;
                        written = true;
                    }
                }
            }
            NodeKind::Force(params) => {
                for (path, name) in keyed_params::FORCE {
                    if name == label
                        && let Some(field) = keyed_params::force_field(params, path)
                    {
                        *field = value;
                        written = true;
                    }
                }
            }
            NodeKind::Collider(params) => {
                for (path, name) in keyed_params::COLLIDER {
                    if name == label
                        && let Some(field) = keyed_params::collider_field(params, path)
                    {
                        *field = value;
                        written = true;
                    }
                }
            }
            NodeKind::Shape(shape) => {
                for (path, name) in openember_graph::shape_keys::SHAPE {
                    if name == label
                        && let Some(field) = openember_graph::shape_keys::field(shape, path)
                    {
                        *field = value;
                        written = true;
                    }
                }
            }
            NodeKind::ParticleEmitter(params) => {
                written |= write_particle(label, value, params);
            }
            NodeKind::Oscillator(params) => {
                written |= write_oscillator(label, value, params);
            }
            NodeKind::Modulator(params) => {
                if label == "Modulator amount" {
                    params.amount = value;
                    written = true;
                } else if label == "Value" {
                    params.value = value;
                    written = true;
                } else if label == "Rate (Hz)" {
                    params.rate = value;
                    written = true;
                }
            }
            NodeKind::Import(params) => {
                written |= write_import(label, value, params);
            }
            NodeKind::Blur(params) => {
                if label == "Blur radius" {
                    params.radius = value;
                    written = true;
                }
            }
            NodeKind::PointLight(params) if label == "Light intensity" => {
                params.intensity = value;
                written = true;
            }
            NodeKind::DirectionalLight(params) if label == "Light intensity" => {
                params.intensity = value;
                written = true;
            }
            _ => {}
        }
    }
    written
}

/// Writes one particle row. True when the label belongs to the node.
fn write_particle(
    label: &str,
    value: f32,
    params: &mut openember_graph::params::ParticleParams,
) -> bool {
    match label {
        "Rate (puffs/s)" => params.rate = value.max(0.0),
        "Life (s)" => params.life = value.max(0.05),
        "Size (m)" => params.size = value.max(0.0),
        "Drag" => params.drag = value.max(0.0),
        "Gravity (m/s²)" => params.gravity = value,
        "Spread (m)" => params.spread = value.max(0.0),
        "Count" => params.count = value.max(1.0) as u32,
        "Size scale" => params.size_scale = value.max(0.0),
        "Brightness" => params.brightness = value.max(0.0),
        "Roundness" => params.roundness = value.clamp(0.0, 1.0),
        "Sharpness" => params.sharpness = value.clamp(0.0, 1.0),
        "Fuel" => params.fuel = value.max(0.0),
        "Heat" => params.heat = value.max(0.0),
        "Rate (m/s)" => params.velocity_rate = value.max(0.0),
        _ => return false,
    }
    true
}

/// Writes one oscillator row.
fn write_oscillator(
    label: &str,
    value: f32,
    params: &mut openember_graph::OscillatorParams,
) -> bool {
    match label {
        "Oscillator rate" => params.rate = value.max(0.0),
        "Oscillator amplitude" => params.amplitude = value,
        "Oscillator phase" => params.phase = value.clamp(0.0, 1.0),
        "Oscillator offset" => params.offset = value,
        _ => return false,
    }
    true
}

/// Writes one import row.
fn write_import(label: &str, value: f32, params: &mut openember_graph::ImportParams) -> bool {
    match label {
        "Import scale" => params.mesh.scale = value.max(0.01),
        "Import samples" => params.mesh.samples = value.max(0.0) as u32,
        "Volume scale" => params.volume.scale = value.max(0.01),
        "Volume threshold" => params.volume.threshold = value.max(0.0),
        _ => return false,
    }
    true
}

/// The override states with the value every row had before the timeline
/// touched it.
///
/// The three states read like this: a pinned row keeps the value it has, a
/// timeline row takes the keyed value, and a row with no state goes back to
/// the untracked value it had first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tracker {
    base: BTreeMap<String, f32>,
    states: States,
}

impl Tracker {
    /// Takes the states the panel shows.
    pub fn set_states(&mut self, states: &States) {
        self.states = states.clone();
    }

    /// Remembers the value of a row the first time it is seen.
    pub fn see(&mut self, label: &str, live: f32) {
        self.base.entry(label.to_string()).or_insert(live);
    }

    /// The untracked value of a row, when it was seen.
    pub fn base(&self, label: &str) -> Option<f32> {
        self.base.get(label).copied()
    }

    /// The value a row shows for this frame.
    ///
    /// `timed` is the keyed value of the frame, when the timeline has a key,
    /// and `live` is the value the field holds now.
    pub fn value(&self, label: &str, timed: Option<f32>, live: f32) -> f32 {
        match state(&self.states, label) {
            Override::Pinned => live,
            Override::Timeline => timed.unwrap_or(live),
            Override::None => self.base(label).unwrap_or(live),
        }
    }

    /// True when the timeline may write this row.
    #[cfg(test)]
    pub fn writable(&self, label: &str) -> bool {
        state(&self.states, label) != Override::Pinned
    }
}

/// The row labels of every keyed table, for the tracker.
#[cfg(test)]
pub fn all_labels() -> Vec<&'static str> {
    let mut labels: Vec<&'static str> = crate::keyed_params::SIM
        .iter()
        .chain(crate::keyed_params::RENDER.iter())
        .chain(crate::keyed_params::EMITTER.iter())
        .chain(crate::keyed_params::FORCE.iter())
        .chain(crate::keyed_params::COLLIDER.iter())
        .chain(openember_graph::shape_keys::SHAPE.iter())
        .map(|(_, label)| *label)
        .collect();
    labels.push("Blur radius");
    labels.push("Light intensity");
    labels.sort_unstable();
    labels.dedup();
    labels
}

/// A number in 0..1 for one row on one frame, the same every time it is asked.
pub fn roll(label: &str, frame: u32) -> f32 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64 ^ u64::from(frame);
    for byte in label.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    ((hash >> 40) as f32) / 16_777_216.0
}

/// Does what a click on a row asked for: the next state, the default value, or
/// a value inside the range.
pub fn apply_row(
    action: RowAction,
    label: &str,
    states: &mut States,
    document: &mut Document,
    state: &mut openember_ui::UiState,
) -> bool {
    match action {
        RowAction::Cycle => {
            cycle(states, label);
            false
        }
        RowAction::Reset | RowAction::Randomize => {
            let Some(value) = pick(action, label, roll(label, state.frame as u32)) else {
                return false;
            };
            write(label, value, document, &mut state.sim, &mut state.render)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::presets;

    #[test]
    fn the_override_state_cycles_through_the_three_states() {
        let mut states = States::new();
        assert_eq!(state(&states, "render.exposure"), Override::None);
        assert_eq!(cycle(&mut states, "render.exposure"), Override::Timeline);
        assert_eq!(cycle(&mut states, "render.exposure"), Override::Pinned);
        assert_eq!(cycle(&mut states, "render.exposure"), Override::None);
        // A row back at none leaves no entry behind.
        assert!(states.is_empty());
        // Two rows keep their own state.
        cycle(&mut states, "a");
        cycle(&mut states, "b");
        cycle(&mut states, "b");
        assert_eq!(state(&states, "a"), Override::Timeline);
        assert_eq!(state(&states, "b"), Override::Pinned);
    }

    #[test]
    fn the_three_states_are_easy_to_tell_apart() {
        let labels: Vec<&str> = Override::ALL.iter().map(|state| state.label()).collect();
        assert_eq!(labels, ["None", "Timeline", "Pinned"]);
        let glyphs: Vec<&str> = Override::ALL.iter().map(|state| state.glyph()).collect();
        for (index, glyph) in glyphs.iter().enumerate() {
            assert!(!glyph.is_empty());
            assert!(!glyphs[..index].contains(glyph), "{glyph} is used twice");
        }
        for state in Override::ALL {
            assert_eq!(Override::from_index(state.index()), state);
        }
        assert!(Override::Timeline.reads_timeline());
        assert!(!Override::Pinned.reads_timeline());
    }

    #[test]
    fn the_search_box_filters_rows_by_part_of_a_name() {
        let filter = Filter::default();
        assert!(!filter.active());
        assert!(filter.visible("Exposure", false));
        let filter = Filter {
            query: "expo".into(),
            keys_only: false,
        };
        assert!(filter.active());
        assert!(filter.visible("Exposure", false));
        assert!(!filter.visible("Bloom", false));
        let filter = Filter {
            query: "  BLOOM ".into(),
            keys_only: false,
        };
        assert!(filter.visible("Bloom threshold", false));
        assert!(!filter.visible("Exposure", false));
    }

    #[test]
    fn the_key_filter_shows_only_rows_with_a_key() {
        let filter = Filter {
            query: String::new(),
            keys_only: true,
        };
        assert!(filter.visible("Exposure", true));
        assert!(!filter.visible("Exposure", false));
        let filter = Filter {
            query: "bloom".into(),
            keys_only: true,
        };
        assert!(filter.visible("Bloom", true));
        assert!(!filter.visible("Bloom", false));
        assert!(!filter.visible("Exposure", true));
    }

    #[test]
    fn the_keyed_labels_are_the_labels_of_the_keyed_paths() {
        let labels = [
            ("sim.buoyancy", "Buoyancy"),
            ("sim.vorticity", "Vorticity"),
            ("sim.dt", "dt (s)"),
        ];
        let keyed = vec!["sim.dt".to_string(), "sim.buoyancy".to_string()];
        assert_eq!(
            keyed_labels(&labels, &keyed),
            vec!["Buoyancy".to_string(), "dt (s)".to_string()]
        );
        assert!(keyed_labels(&labels, &[]).is_empty());
    }

    #[test]
    fn a_pinned_row_keeps_its_value_when_the_timeline_plays() {
        let mut tracker = Tracker::default();
        tracker.see("Bloom", 0.2);
        tracker.set_states(&States::from([("Bloom".to_string(), Override::Pinned)]));
        // The timeline holds a key on another value, and the row does not move.
        assert_eq!(tracker.value("Bloom", Some(0.5), 0.2), 0.2);
        assert_eq!(tracker.value("Bloom", Some(0.9), 0.2), 0.2);
        assert!(!tracker.writable("Bloom"));
    }

    #[test]
    fn a_timeline_row_follows_its_keys() {
        let mut tracker = Tracker::default();
        tracker.see("Bloom", 0.2);
        tracker.set_states(&States::from([("Bloom".to_string(), Override::Timeline)]));
        assert_eq!(tracker.value("Bloom", Some(0.5), 0.2), 0.5);
        assert_eq!(tracker.value("Bloom", Some(0.0), 0.2), 0.0);
        // A row with no key falls back to the live value.
        assert_eq!(tracker.value("Bloom", None, 0.2), 0.2);
        assert!(tracker.writable("Bloom"));
    }

    #[test]
    fn a_row_with_no_override_goes_back_to_the_untracked_value() {
        let mut tracker = Tracker::default();
        tracker.see("Bloom", 0.2);
        tracker.set_states(&States::from([("Bloom".to_string(), Override::None)]));
        // Even when the timeline holds a key, the row shows the old value.
        assert_eq!(tracker.value("Bloom", Some(0.6), 0.6), 0.2);
        assert_eq!(tracker.base("Bloom"), Some(0.2));
        // The first value a row had is the one it comes back to.
        tracker.see("Bloom", 0.9);
        assert_eq!(tracker.base("Bloom"), Some(0.2));
        // A row that was never seen keeps what it holds.
        assert_eq!(tracker.value("Exposure", Some(2.0), 1.5), 1.5);
    }

    #[test]
    fn the_states_move_a_row_between_the_three_cases() {
        let mut tracker = Tracker::default();
        tracker.see("Exposure", 1.0);
        let mut states = States::new();

        // One click: timeline, so the row follows the key.
        cycle(&mut states, "Exposure");
        tracker.set_states(&states);
        assert_eq!(tracker.value("Exposure", Some(3.0), 1.0), 3.0);

        // Two clicks: pinned, so the keyed value is ignored.
        cycle(&mut states, "Exposure");
        tracker.set_states(&states);
        assert_eq!(tracker.value("Exposure", Some(3.0), 1.0), 1.0);

        // Three clicks: no state, so the row is back on the untracked value.
        cycle(&mut states, "Exposure");
        tracker.set_states(&states);
        assert_eq!(tracker.value("Exposure", Some(3.0), 3.0), 1.0);
    }

    #[test]
    fn a_reset_writes_the_default_and_a_randomize_stays_in_range() {
        let spec = spec("Bloom").expect("a bloom row");
        assert_eq!(pick(RowAction::Reset, "Bloom", 0.5), Some(spec.default));
        for roll in [0.0, 0.25, 0.5, 0.99, 1.0] {
            let value = pick(RowAction::Randomize, "Bloom", roll).expect("a value");
            assert!(value >= spec.min && value <= spec.max, "{value}");
        }
        assert_eq!(pick(RowAction::Randomize, "Bloom", 0.0), Some(spec.min));
        assert_eq!(pick(RowAction::Randomize, "Bloom", 1.0), Some(spec.max));
        assert_eq!(pick(RowAction::Cycle, "Bloom", 0.5), None);
        assert_eq!(pick(RowAction::Reset, "Not a row", 0.5), None);
    }

    #[test]
    fn a_reset_writes_the_row_of_the_document() {
        let mut document = presets::vortex_plume_document();
        let mut sim = SimParams::default();
        let mut render = RenderKnobs::default();
        let before = sim.buoyancy;
        render.bloom = 0.5;
        assert!(write(
            "Bloom",
            spec("Bloom").unwrap().default,
            &mut document,
            &mut sim,
            &mut render
        ));
        assert!((render.bloom - spec("Bloom").unwrap().default).abs() < 1.0e-6);
        assert_eq!(sim.buoyancy, before);
        // A row that is not in the document is not written.
        assert!(!write(
            "Not a row",
            1.0,
            &mut document,
            &mut sim,
            &mut render
        ));
    }

    #[test]
    fn the_new_node_rows_have_a_spec_and_write_their_node() {
        use openember_graph::params::{OscillatorParams, ParticleParams};
        for label in [
            "Rate (puffs/s)",
            "Life (s)",
            "Size (m)",
            "Drag",
            "Gravity (m/s²)",
            "Count",
            "Oscillator rate",
            "Oscillator amplitude",
            "Oscillator phase",
            "Oscillator offset",
            "Modulator amount",
            "Import scale",
            "Import samples",
            "Volume scale",
            "Volume threshold",
        ] {
            assert!(spec(label).is_some(), "{label} has no reset value");
        }
        // The rows of the particles node write the node itself.
        let mut graph = openember_graph::Graph::default();
        let puffs = graph
            .add_node(NodeKind::ParticleEmitter(ParticleParams::default()))
            .expect("a particle emitter always fits");
        let oscillator = graph
            .add_node(NodeKind::Oscillator(OscillatorParams::default()))
            .expect("an oscillator always fits");
        let mut document = openember_graph::Document::new("new rows", graph);
        let mut sim = SimParams::default();
        let mut render = RenderKnobs::default();
        let drag = spec("Drag").expect("a drag row");
        assert!(write(
            "Drag",
            drag.max,
            &mut document,
            &mut sim,
            &mut render
        ));
        let NodeKind::ParticleEmitter(params) = &document.graph.node(puffs).unwrap().kind else {
            panic!("the node is a particle emitter");
        };
        assert!((params.drag - drag.max).abs() < 1.0e-4);
        let amplitude = spec("Oscillator amplitude").expect("an amplitude row");
        assert!(write(
            "Oscillator amplitude",
            amplitude.default,
            &mut document,
            &mut sim,
            &mut render
        ));
        let NodeKind::Oscillator(params) = &document.graph.node(oscillator).unwrap().kind else {
            panic!("the node is an oscillator");
        };
        assert!((params.amplitude - amplitude.default).abs() < 1.0e-4);
    }

    #[test]
    fn every_row_of_the_keyed_tables_has_a_spec() {
        for label in all_labels() {
            assert!(spec(label).is_some(), "{label} has no reset value");
        }
    }
}
