//! Presets that show the sky and the ground: a plume over a floor at dusk.

use crate::params::{
    AmbientParams, CameraNodeParams, DirectionalLightParams, EmitterParams, GroundParams,
    RenderParams, ShadeParams, ShapeParams, SimulationParams, SkyboxParams, ToneCurveParams,
    TonePreset,
};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// A plume over a floor, under a dusk sky, lit from the left.
pub fn dusk_plume_document() -> Document {
    let shape = ShapeParams::sphere(0.24, [0.0, -0.85, 0.0]).with_noise(0.07, 7.0, 19);
    let source = EmitterParams {
        fuel: 3.0,
        temperature: 0.4,
        velocity: [0.0, 2.2, 0.0],
        velocity_rate: 1.5,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        buoyancy: 2.0,
        vorticity_confinement: 2.0,
        turbulence: 0.50,
        smoke_dissipation: 0.03,
        pressure_iterations: 18,
        ..base_sim()
    };
    let look = RenderParams {
        // The sky node draws the background, so the Render ramp stays plain.
        ramp: "blackbody".to_string(),
        blackbody_ramp_position: 2.4,
        emission_strength: 0.0,
        exposure: 2.4,
        bloom_strength: 0.02,
        background: "gradient".to_string(),
        background_top: [0.007, 0.010, 0.016],
        background_bottom: [0.002, 0.003, 0.005],
        camera_yaw: 30.0,
        camera_pitch: 9.0,
        camera_radius: 5.0,
        camera_target: [0.0, -0.02, 0.0],
        rim_temperature: 7200.0,
        rim_azimuth: 155.0,
        rim_elevation: 22.0,
        rim_ratio: 0.38,
        ..RenderParams::default()
    };
    let sky = SkyboxParams {
        top: [0.007, 0.010, 0.016],
        horizon: [0.011, 0.014, 0.021],
        bottom: [0.002, 0.003, 0.005],
        strength: 1.0,
        noise: 0.0,
        stars: 0.0,
    };
    let ground = GroundParams {
        height: -1.2,
        color: [0.055, 0.054, 0.058],
        roughness: 0.84,
        receive_shadows: true,
        soft_edge: 0.6,
    };
    // Warm key from above and behind one shoulder; cool rim opposite it.
    let key = DirectionalLightParams {
        color: [1.0, 0.45, 0.18],
        intensity: 1.05,
        azimuth: -38.0,
        elevation: 46.0,
    };
    let ambient = AmbientParams {
        color: [0.72, 0.79, 1.0],
        intensity: 0.04,
    };
    let camera = CameraNodeParams {
        focal_length: 44.0,
        sensor: 36.0,
        aperture: 2.8,
        focus_distance: 3.0,
        exposure: 0.2,
        enabled: true,
    };
    let tone = ToneCurveParams {
        exposure: 0.4,
        contrast: 1.15,
        ..ToneCurveParams::from_preset(TonePreset::Filmic)
    };

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let primitive = graph
        .add_node(NodeKind::Shape(shape))
        .expect("a shape always fits");
    let emitter = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    link(&mut graph, primitive, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, simulation);

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    for node in [
        NodeKind::Skybox(sky),
        NodeKind::Ground(ground),
        NodeKind::DirectionalLight(key),
        NodeKind::Ambient(ambient),
        NodeKind::Camera(camera),
        NodeKind::ToneCurve(tone),
        NodeKind::VolumeShade(ShadeParams {
            albedo: [0.88, 0.92, 0.96],
            ..ShadeParams::default()
        }),
    ] {
        let id = graph.add_node(node).expect("a scene node always fits");
        link(&mut graph, id, PinKind::Scene, render);
    }

    ranged(Document::new("dusk_plume", graph), 0, 120)
}
