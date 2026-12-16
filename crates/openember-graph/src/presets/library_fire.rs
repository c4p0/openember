//! The six flame presets of the library.

use crate::Document;
use crate::params::{Falloff, RenderParams, ShapeParams, SimulationParams};

use super::library::{base_sim, build, emitter, fire_look, soft_sphere};

/// A small steady flame on a wick.
pub fn candle_document() -> Document {
    let shape = soft_sphere(0.10, [0.0, -0.92, 0.0]);
    let source = emitter(&shape, 1.2, 3.0, [0.0, 2.5, 0.0], 1.2);
    let sim = SimulationParams {
        buoyancy: 6.0,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.05,
        temperature_dissipation: 0.25,
        pressure_iterations: 18,
        turbulence: 1.08,
        confinement: 0.5,
        ..base_sim()
    };
    build(
        "candle",
        vec![(shape, source)],
        sim,
        fire_look(3.0, 1.6, 0.7),
        (45, 135),
    )
}

/// A ring of flame with a cool middle.
pub fn campfire_ring_document() -> Document {
    let shape = ShapeParams::torus(0.34, 0.038, [0.0, -0.90, 0.0])
        .with_falloff(Falloff::radial(0.045))
        .with_noise(0.065, 5.0, 17);
    let source = emitter(&shape, 1.4, 2.0, [0.0, 0.85, 0.0], 1.1);
    let sim = SimulationParams {
        buoyancy: 1.6,
        vorticity_confinement: 2.2,
        smoke_dissipation: 0.12,
        temperature_dissipation: 0.55,
        pressure_iterations: 18,
        turbulence: 1.05,
        confinement: 1.0,
        ..base_sim()
    };
    build(
        "campfire_ring",
        vec![(shape, source)],
        sim,
        RenderParams {
            camera_radius: 2.8,
            camera_target: [0.0, -0.50, 0.0],
            ..fire_look(0.82, 0.095, 1.0)
        },
        (45, 135),
    )
}

/// A hot exhaust that shoots sideways and down.
pub fn jet_engine_document() -> Document {
    let shape = soft_sphere(0.18, [0.0, -0.20, 0.0]);
    let source = emitter(&shape, 2.6, 3.0, [0.7, -1.0, 0.0], 4.0);
    let sim = SimulationParams {
        buoyancy: 0.2,
        vorticity_confinement: 1.6,
        smoke_dissipation: 0.15,
        temperature_dissipation: 0.7,
        pressure_iterations: 20,
        turbulence: 0.04,
        confinement: 1.0,
        ..base_sim()
    };
    build(
        "jet_engine",
        vec![(shape, source)],
        sim,
        fire_look(2.2, 1.7, 0.8),
        (30, 120),
    )
}

/// A short blast from a sphere in the middle of the box.
pub fn explosion_box_document() -> Document {
    let shape = soft_sphere(0.35, [0.0, -0.10, 0.0]);
    let mut source = emitter(&shape, 3.0, 3.5, [0.0, 1.0, 0.0], 3.0);
    source.duration = Some(0.12);
    let sim = SimulationParams {
        buoyancy: 1.0,
        vorticity_confinement: 2.6,
        smoke_dissipation: 0.08,
        temperature_dissipation: 0.4,
        pressure_iterations: 20,
        turbulence: 0.60,
        confinement: 1.2,
        ..base_sim()
    };
    build(
        "explosion_box",
        vec![(shape, source)],
        sim,
        RenderParams {
            camera_radius: 4.0,
            camera_target: [0.0, 0.38, 0.0],
            ..fire_look(1.7, 0.55, 0.6)
        },
        (20, 110),
    )
}

/// A fast, flat flash that leaves a thin trail.
pub fn muzzle_flash_document() -> Document {
    let shape = soft_sphere(0.16, [0.0, -0.10, 0.0]);
    let mut source = emitter(&shape, 5.0, 5.0, [1.0, 0.2, 0.0], 6.0);
    source.duration = Some(0.10);
    let sim = SimulationParams {
        buoyancy: 0.2,
        vorticity_confinement: 1.5,
        smoke_dissipation: 0.5,
        temperature_dissipation: 1.2,
        pressure_iterations: 18,
        turbulence: 0.04,
        confinement: 0.6,
        ..base_sim()
    };
    build(
        "muzzle_flash",
        vec![(shape, source)],
        sim,
        RenderParams {
            bloom_strength: 0.30,
            ..fire_look(1.9, 1.2, 0.9)
        },
        (4, 94),
    )
}

/// A tall, narrow, spinning column of fire.
pub fn fire_tornado_document() -> Document {
    let shape = ShapeParams::cylinder(0.11, 0.35, true, [0.0, -0.78, 0.0])
        .with_falloff(Falloff::radial(0.04));
    let source = emitter(&shape, 9.0, 4.0, [0.0, 6.0, 0.0], 2.2);
    let sim = SimulationParams {
        buoyancy: 9.0,
        vorticity_confinement: 3.0,
        smoke_dissipation: 0.10,
        temperature_dissipation: 0.25,
        pressure_iterations: 20,
        turbulence: 1.62,
        confinement: 1.2,
        wind: [0.0, 0.0, 0.0],
        ..base_sim()
    };
    build(
        "fire_tornado",
        vec![(shape, source)],
        sim,
        fire_look(2.0, 0.7, 1.4),
        (50, 140),
    )
}
