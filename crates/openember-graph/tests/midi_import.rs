//! The MIDI import node: its file, its routing and its timing on frames.

use openember_graph::midi::MidiFile;
use openember_graph::presets::{GRAPH_PRESET_NAMES, graph_preset};
use openember_graph::{Document, MidiTarget, NodeKind, PinKind};

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn the_midi_node_is_in_the_add_list() {
    let catalogue = NodeKind::catalogue();
    let kind = catalogue
        .iter()
        .find(|kind| kind.label() == "MIDI Import")
        .expect("MIDI Import is in the add list");
    assert!(kind.inputs().is_empty());
    assert_eq!(kind.outputs(), &[PinKind::Scene]);
}

#[test]
fn a_real_mid_file_gives_its_tempo_tracks_and_notes() {
    let path = repo_root().join("assets/midi/pulse.mid");
    let file = MidiFile::load(&path).expect("reads the file");
    assert!((file.tempo - 120.0).abs() < 0.5, "tempo {}", file.tempo);
    assert_eq!(file.tracks, vec!["Drums".to_string()]);
    assert_eq!(file.notes.len(), 12);
    assert_eq!(file.channels(), vec![9]);
}

#[test]
fn a_note_at_one_and_a_half_seconds_lands_on_frame_thirty_six() {
    let path = repo_root().join("assets/midi/pulse.mid");
    let file = MidiFile::load(&path).expect("reads the file");
    // 24 fps: 1.5 s is frame 36, and the file has a hit there.
    let at = file.velocity_at_frame(9, 36, 24);
    assert!((at - 100.0 / 127.0).abs() < 1.0e-3, "frame 36 {at}");
    // Between notes the value is zero: frame 33 is 1.375 s, past the hit at
    // 1.25 s (which lasts 0.0625 s) and before the next one at 1.5 s.
    assert_eq!(file.velocity_at_frame(9, 33, 24), 0.0);
    // A channel with no notes gives nothing.
    assert_eq!(file.velocity_at_frame(1, 36, 24), 0.0);
}

#[test]
fn the_preset_routes_the_drum_channel_to_the_fuel() {
    assert!(GRAPH_PRESET_NAMES.contains(&"midi_pulse"));
    let document = graph_preset("midi_pulse").expect("the preset");
    let midi = document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::MidiImport(params) => Some(params.clone()),
            _ => None,
        })
        .expect("a MIDI node");
    assert_eq!(midi.path, "assets/midi/pulse.mid");
    let route = midi.route(9).expect("channel 9 drives something");
    assert_eq!(route.target, MidiTarget::Fuel);
    assert!(route.gain > 0.0);
}

#[test]
fn a_routed_value_carries_the_gain_and_the_offset() {
    let path = repo_root().join("assets/midi/pulse.mid");
    let file = MidiFile::load(&path).expect("reads the file");
    let mut params = openember_graph::MidiImportParams {
        path: "assets/midi/pulse.mid".to_string(),
        ..openember_graph::MidiImportParams::default()
    };
    params.notes = file.notes;
    // Default route: channel 9 to fuel, gain 3.0, offset 0.2.
    let value = params.value_at(9, 36, 24).expect("a routed value");
    let expected = 0.2 + (100.0 / 127.0) * 3.0;
    assert!((value - expected).abs() < 0.01, "{value} vs {expected}");
    // Off the note the value is the offset alone.
    let quiet = params.value_at(9, 33, 24).expect("a routed value");
    assert!((quiet - 0.2).abs() < 1.0e-6, "{quiet}");
}

#[test]
fn the_routing_saves_and_the_loaded_notes_do_not() {
    let document = graph_preset("midi_pulse").expect("the preset");
    let text = document.to_json().expect("json");
    assert!(text.contains("pulse.mid"), "the path is saved");
    assert!(text.contains("\"channel\": 9"), "the routing is saved");
    let read = Document::parse_json(&text).expect("reads back");
    let midi = read
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::MidiImport(params) => Some(params.clone()),
            _ => None,
        })
        .expect("a MIDI node");
    assert_eq!(midi.routes.len(), 1);
    assert!(midi.notes.is_empty(), "notes are read on load");
    assert!(midi.tempo == 0.0, "the tempo is read on load");
}

#[test]
fn a_scene_with_no_midi_is_unchanged() {
    let document = graph_preset("thin_haze").expect("the preset");
    assert!(
        !document
            .graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::MidiImport(_)))
    );
}
