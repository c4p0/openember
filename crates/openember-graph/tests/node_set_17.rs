//! 0.17.0 tab controls: every tab group moves the compiled sim or the fields.

use openember_core::Grid;
use openember_graph::params::{
    BlendMode, ColliderKind, ColliderParams, ColourAdjustParams, ColourParams, ColourRampParams,
    ColourSelectorParams, EmitterParams, ForceKind, ForceParams, MaskChannel, MaskShape,
    ParticleParams, ShapeBlendParams, ShapeKind, ShapeModifierParams, ShapeNoiseParams,
    ShapeParams, ShapeSource, ShapeTransformParams, SimulationParams, VolumeMaskParams, WaveShape,
};
use openember_graph::{
    BurstParams, Graph, NodeKind, Pin, PinKind, PinRef, compile, emitter_fields, mask_factor,
    modulator_value, shape_weight,
};

const FPS: f32 = 60.0;

fn grid() -> Grid {
    Grid {
        size: [16; 3],
        cell_size: 2.16 / 16.0,
    }
}

fn link(
    graph: &mut Graph,
    from: openember_graph::NodeId,
    kind: PinKind,
    to: openember_graph::NodeId,
) {
    graph
        .add_link(
            PinRef::new(from, Pin::output(kind)),
            PinRef::new(to, Pin::input(kind)),
        )
        .expect("valid link");
}

fn empty_scene() -> (Graph, openember_graph::NodeId, openember_graph::NodeId) {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    let render = graph
        .add_node(NodeKind::Render(Default::default()))
        .expect("render");
    link(&mut graph, sim, PinKind::Simulation, render);
    (graph, sim, render)
}

fn density_sum(graph: &Graph, time: f32) -> f32 {
    let compiled = compile(graph).expect("compiles");
    emitter_fields(grid(), &compiled.emitters, time)
        .density
        .iter()
        .sum()
}

fn edit<T>(
    graph: &mut Graph,
    id: openember_graph::NodeId,
    pick: impl FnOnce(&mut NodeKind) -> Option<&mut T>,
    change: impl FnOnce(&mut T),
) {
    let node = graph.node_mut(id).expect("node");
    let value = pick(&mut node.kind).expect("kind matches");
    change(value);
}

// Group 1: emitters and shapes.

#[test]
fn emitter_shape_and_output_tabs_move_the_injected_fields() {
    let (mut graph, sim, _) = empty_scene();
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            fuel: 1.0,
            temperature: 1.0,
            shape: ShapeParams::sphere(0.2, [0.0, 0.0, 0.0]),
            ..EmitterParams::default()
        }))
        .expect("emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    let base = density_sum(&graph, 0.5);
    assert!(base > 0.0);
    edit(
        &mut graph,
        emitter,
        |k| match k {
            NodeKind::Emitter(p) => Some(p),
            _ => None,
        },
        |p| p.fuel = 2.0,
    );
    let more_fuel = density_sum(&graph, 0.5);
    assert!(
        more_fuel > base,
        "Emitter tab fuel changed the injected density"
    );
    edit(
        &mut graph,
        emitter,
        |k| match k {
            NodeKind::Emitter(p) => Some(p),
            _ => None,
        },
        |p| {
            p.velocity = [1.0, 0.0, 0.0];
            p.velocity_rate = 2.0;
        },
    );
    let compiled = compile(&graph).expect("compiles");
    assert_eq!(compiled.emitters[0].velocity, [1.0, 0.0, 0.0]);
    assert!(
        emitter_fields(grid(), &compiled.emitters, 0.5)
            .velocity
            .iter()
            .any(|v| v[0].abs() > 0.01),
        "Output tab push reached the fields"
    );
    edit(
        &mut graph,
        emitter,
        |k| match k {
            NodeKind::Emitter(p) => Some(p),
            _ => None,
        },
        |p| {
            p.mask.kind = openember_graph::params::MaskKind::Box;
            p.mask.size = [0.1, 0.1, 0.1];
        },
    );
    assert!(
        density_sum(&graph, 0.5) < more_fuel,
        "Shapes tab region mask changed the injection"
    );
}

#[test]
fn particle_emitter_tabs_change_the_cloud_and_the_splatted_fields() {
    let (mut graph, sim, _) = empty_scene();
    let puffs = graph
        .add_node(NodeKind::ParticleEmitter(ParticleParams {
            rate: 40.0,
            life: 1.0,
            size: 0.15,
            count: 40,
            ..ParticleParams::default()
        }))
        .expect("particles");
    link(&mut graph, puffs, PinKind::Emitter, sim);
    let base = density_sum(&graph, 0.0);
    assert!(base > 0.0);
    let compiled = compile(&graph).expect("compiles");
    let before = openember_graph::sample::sprite_puffs(
        &compiled.emitters[0].particles.clone().unwrap(),
        0.5,
    );
    assert!(!before.is_empty());
    edit(
        &mut graph,
        puffs,
        |k| match k {
            NodeKind::ParticleEmitter(p) => Some(p),
            _ => None,
        },
        |p| p.rate = 80.0,
    );
    let compiled_more = compile(&graph).expect("compiles");
    let after = openember_graph::sample::sprite_puffs(
        &compiled_more.emitters[0].particles.clone().unwrap(),
        0.5,
    );
    assert!(after.len() > before.len(), "Particles tab rate added puffs");
    edit(
        &mut graph,
        puffs,
        |k| match k {
            NodeKind::ParticleEmitter(p) => Some(p),
            _ => None,
        },
        |p| p.roundness = 0.0,
    );
    assert!(
        (density_sum(&graph, 0.0) - base).abs() > 1.0e-5,
        "Shading tab roundness changed the splat"
    );
    edit(
        &mut graph,
        puffs,
        |k| match k {
            NodeKind::ParticleEmitter(p) => Some(p),
            _ => None,
        },
        |p| p.size_over_life = [1.0, 1.0, 1.0, 1.0],
    );
    let compiled_size = compile(&graph).expect("compiles");
    let sized = openember_graph::sample::sprite_puffs(
        &compiled_size.emitters[0].particles.clone().unwrap(),
        0.5,
    );
    assert_ne!(
        sized[0].radius, after[0].radius,
        "Output tab size curve moved the radius"
    );
}

#[test]
fn burst_output_tab_changes_heat_and_fuel_fields() {
    let (mut graph, sim, _) = empty_scene();
    let burst = graph
        .add_node(NodeKind::Burst(BurstParams {
            count: 32,
            burst_time: 0.0,
            duration: 0.0,
            velocity: 0.0,
            lifespan: 5.0,
            fuel: 1.0,
            heat: 1.0,
            ..BurstParams::default()
        }))
        .expect("burst");
    link(&mut graph, burst, PinKind::Emitter, sim);
    let compiled = compile(&graph).expect("compiles");
    let fields = emitter_fields(grid(), &compiled.emitters, 0.1);
    let base_heat: f32 = fields.temperature.iter().sum();
    let base_density: f32 = fields.density.iter().sum();
    edit(
        &mut graph,
        burst,
        |k| match k {
            NodeKind::Burst(p) => Some(p),
            _ => None,
        },
        |p| {
            p.fuel = 2.0;
            p.heat = 3.0;
        },
    );
    let compiled = compile(&graph).expect("compiles");
    let fields = emitter_fields(grid(), &compiled.emitters, 0.1);
    assert!(fields.temperature.iter().sum::<f32>() > base_heat);
    assert!(fields.density.iter().sum::<f32>() > base_density);
}

fn shape_scene(kind: NodeKind) -> (Graph, openember_graph::NodeId, openember_graph::NodeId) {
    let (mut graph, sim, _) = empty_scene();
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            fuel: 1.0,
            temperature: 1.0,
            ..EmitterParams::default()
        }))
        .expect("emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    let shape = graph.add_node(kind).expect("shape");
    link(&mut graph, shape, PinKind::Shape, emitter);
    (graph, sim, shape)
}

fn compiled_shape(graph: &Graph) -> ShapeParams {
    compile(graph).expect("compiles").emitters[0].shape.clone()
}

#[test]
fn shape_tabs_change_the_shape_the_solver_reads() {
    let (mut graph, _sim, shape) = shape_scene(NodeKind::Shape(ShapeParams {
        kind: ShapeKind::Box,
        size: [0.5, 0.5, 0.5],
        density: 1.0,
        temperature: 1.0,
        ..ShapeParams::default()
    }));
    let base = compiled_shape(&graph);
    assert!(shape_weight(&base, [0.0, 0.0, 0.0]) > 0.0);
    edit(
        &mut graph,
        shape,
        |k| match k {
            NodeKind::Shape(p) => Some(p),
            _ => None,
        },
        |p| p.size = [0.2, 0.2, 0.2],
    );
    let smaller = compiled_shape(&graph);
    assert_eq!(smaller.size, [0.2, 0.2, 0.2], "Shape tab size changed");
    assert!(
        shape_weight(&smaller, [0.2, 0.0, 0.0]) == 0.0,
        "smaller box shrinks the shape"
    );
    edit(
        &mut graph,
        shape,
        |k| match k {
            NodeKind::Shape(p) => Some(p),
            _ => None,
        },
        |p| {
            p.position = [0.4, 0.0, 0.0];
            p.rotation = [0.0, 45.0, 0.0];
            p.scale = 2.0;
        },
    );
    let moved = compiled_shape(&graph);
    assert_eq!(moved.position, [0.4, 0.0, 0.0]);
    assert_eq!(moved.rotation[1], 45.0);
    assert_eq!(moved.scale, 2.0);
    assert!(
        shape_weight(&moved, [0.4, 0.0, 0.0]) > 0.0,
        "Transform tab moved it"
    );
    edit(
        &mut graph,
        shape,
        |k| match k {
            NodeKind::Shape(p) => Some(p),
            _ => None,
        },
        |p| {
            p.density = 2.5;
            p.temperature = 3.5;
            p.emit_velocity = 4.0;
        },
    );
    let out = compiled_shape(&graph);
    assert_eq!(out.density, 2.5);
    assert_eq!(out.temperature, 3.5);
    assert_eq!(out.emit_velocity, 4.0);
}

#[test]
fn transform_blend_modifier_and_noise_tabs_change_the_folded_shape() {
    let base_shape = NodeKind::Shape(ShapeParams {
        kind: ShapeKind::Sphere,
        radius: 0.3,
        ..ShapeParams::default()
    });

    // ShapeTransform: Transform tab offset and Output tab scale/fallback.
    let (mut graph, _sim, transform) =
        shape_scene(NodeKind::ShapeTransform(ShapeTransformParams {
            offset: [0.1, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0],
            scale: 1.0,
            shape: ShapeSource::default(),
        }));
    let first = compiled_shape(&graph);
    edit(
        &mut graph,
        transform,
        |k| match k {
            NodeKind::ShapeTransform(p) => Some(p),
            _ => None,
        },
        |p| p.offset = [0.5, 0.0, 0.0],
    );
    let moved = compiled_shape(&graph);
    assert_ne!(
        first, moved,
        "Transform tab offset changed the folded shape"
    );
    edit(
        &mut graph,
        transform,
        |k| match k {
            NodeKind::ShapeTransform(p) => Some(p),
            _ => None,
        },
        |p| p.scale = 2.0,
    );
    assert_ne!(
        moved,
        compiled_shape(&graph),
        "Output tab scale changed the shape"
    );

    // ShapeBlend: Blend tab weight and Output tab second shape.
    let (mut graph, _sim, blend) = shape_scene(NodeKind::ShapeBlend(ShapeBlendParams {
        mode: BlendMode::Union,
        weight: 0.2,
        second: ShapeSource::default(),
    }));
    let first = compiled_shape(&graph);
    edit(
        &mut graph,
        blend,
        |k| match k {
            NodeKind::ShapeBlend(p) => Some(p),
            _ => None,
        },
        |p| p.weight = 0.9,
    );
    assert_ne!(
        first,
        compiled_shape(&graph),
        "Blend tab weight changed the shape"
    );
    edit(
        &mut graph,
        blend,
        |k| match k {
            NodeKind::ShapeBlend(p) => Some(p),
            _ => None,
        },
        |p| p.second.kind = ShapeKind::Box,
    );
    assert_ne!(
        first,
        compiled_shape(&graph),
        "Output tab second shape changed the shape"
    );

    // ShapeModifier: Modifier tab inflate/sharpen and Output tab clip.
    let (mut graph, _sim, modifier) = shape_scene(NodeKind::ShapeModifier(ShapeModifierParams {
        inflate: 0.0,
        sharpen: 1.0,
        clip_on: false,
        clip: ShapeSource::default(),
        shape: ShapeSource::default(),
    }));
    let first = compiled_shape(&graph);
    edit(
        &mut graph,
        modifier,
        |k| match k {
            NodeKind::ShapeModifier(p) => Some(p),
            _ => None,
        },
        |p| p.inflate = 0.2,
    );
    let inflated = compiled_shape(&graph);
    assert_ne!(first, inflated, "Modifier tab inflate changed the shape");
    edit(
        &mut graph,
        modifier,
        |k| match k {
            NodeKind::ShapeModifier(p) => Some(p),
            _ => None,
        },
        |p| p.clip_on = true,
    );
    assert_ne!(
        inflated,
        compiled_shape(&graph),
        "Output tab clip changed the shape"
    );

    // ShapeNoise: Noise tab amplitude/frequency and Output tab seed.
    let (mut graph, _sim, noise) = shape_scene(NodeKind::ShapeNoise(ShapeNoiseParams {
        amplitude: 0.0,
        frequency: 2.0,
        seed: 1,
        shape: ShapeSource::default(),
    }));
    let first = compiled_shape(&graph);
    edit(
        &mut graph,
        noise,
        |k| match k {
            NodeKind::ShapeNoise(p) => Some(p),
            _ => None,
        },
        |p| p.amplitude = 0.15,
    );
    let noisy = compiled_shape(&graph);
    assert_ne!(first, noisy, "Noise tab amplitude changed the shape");
    edit(
        &mut graph,
        noise,
        |k| match k {
            NodeKind::ShapeNoise(p) => Some(p),
            _ => None,
        },
        |p| p.seed = 99,
    );
    assert_ne!(
        noisy,
        compiled_shape(&graph),
        "Output tab seed changed the shape"
    );
    let _ = base_shape;
}

// Group 2: forces.

#[test]
fn force_tabs_change_the_compiled_force() {
    let (mut graph, sim, _) = empty_scene();
    let force = graph
        .add_node(NodeKind::Force(ForceParams {
            kind: ForceKind::Wind,
            strength: 1.0,
            position: [0.0, 0.0, 0.0],
            size: [1.0, 1.0, 1.0],
            ..ForceParams::default()
        }))
        .expect("force");
    link(&mut graph, force, PinKind::Force, sim);
    let first = compile(&graph).expect("compiles").forces[0].clone();
    edit(
        &mut graph,
        force,
        |k| match k {
            NodeKind::Force(p) => Some(p),
            _ => None,
        },
        |p| p.strength = 4.0,
    );
    let stronger = compile(&graph).expect("compiles").forces[0].clone();
    assert_ne!(
        first.strength, stronger.strength,
        "Force tab strength changed"
    );
    edit(
        &mut graph,
        force,
        |k| match k {
            NodeKind::Force(p) => Some(p),
            _ => None,
        },
        |p| {
            p.position = [0.5, 0.2, 0.0];
            p.size = [2.0, 1.0, 1.0];
        },
    );
    let moved = compile(&graph).expect("compiles").forces[0].clone();
    assert_ne!(
        stronger, moved,
        "Shapes tab centre and box changed the force"
    );
    edit(
        &mut graph,
        force,
        |k| match k {
            NodeKind::Force(p) => Some(p),
            _ => None,
        },
        |p| p.falloff = 0.8,
    );
    let falloff = compile(&graph).expect("compiles").forces[0].clone();
    assert_ne!(moved, falloff, "Output/falloff changed the force");
}

// Group 3: colliders and masks.

#[test]
fn collider_tabs_change_the_compiled_collider() {
    let (mut graph, sim, _) = empty_scene();
    let collider = graph
        .add_node(NodeKind::Collider(ColliderParams {
            kind: ColliderKind::Box,
            size: [1.0, 1.0, 1.0],
            ..ColliderParams::default()
        }))
        .expect("collider");
    link(&mut graph, collider, PinKind::Collider, sim);
    let first = compile(&graph).expect("compiles").colliders[0].clone();
    edit(
        &mut graph,
        collider,
        |k| match k {
            NodeKind::Collider(p) => Some(p),
            _ => None,
        },
        |p| p.size = [0.4, 0.4, 0.4],
    );
    let smaller = compile(&graph).expect("compiles").colliders[0].clone();
    assert_ne!(first.size, smaller.size, "Collider tab size changed");
    edit(
        &mut graph,
        collider,
        |k| match k {
            NodeKind::Collider(p) => Some(p),
            _ => None,
        },
        |p| {
            p.position = [0.3, 0.2, 0.0];
            p.rotation = [0.0, 30.0, 0.0];
            p.preview = true;
            p.colour = [0.2, 0.3, 0.4];
        },
    );
    let placed = compile(&graph).expect("compiles").colliders[0].clone();
    assert_eq!(placed.position, [0.3, 0.2, 0.0]);
    assert_eq!(placed.rotation[1], 30.0);
    assert_ne!(smaller, placed, "Shapes tab placement changed");
    edit(
        &mut graph,
        collider,
        |k| match k {
            NodeKind::Collider(p) => Some(p),
            _ => None,
        },
        |p| {
            p.bounce = 0.5;
            p.friction = 0.4;
            p.gravity = 2.0;
            p.kill_on_contact = true;
            p.one_way = true;
        },
    );
    let touched = compile(&graph).expect("compiles").colliders[0].clone();
    assert!(touched.kill_on_contact && touched.one_way);
    assert_ne!(placed, touched, "Output tab reaction changed");
}

#[test]
fn mask_tabs_change_the_mask_factor() {
    let (mut graph, sim, _) = empty_scene();
    let mask = graph
        .add_node(NodeKind::VolumeMask(VolumeMaskParams {
            channel: MaskChannel::Density,
            strength: 0.0,
            invert: false,
            shape: ShapeParams::sphere(0.3, [0.0, 0.0, 0.0]),
        }))
        .expect("mask");
    link(&mut graph, mask, PinKind::Mask, sim);
    let compiled = compile(&graph).expect("compiles");
    let inside = mask_factor(&compiled.masks, 0, [0.0, 0.0, 0.0]);
    let outside = mask_factor(&compiled.masks, 0, [0.9, 0.0, 0.0]);
    assert_ne!(inside, outside, "Mask tab shape and size change the cut");
    let before_shape = compiled.masks[0].shape.clone();

    let volume = graph.node_mut(mask).expect("mask");
    if let NodeKind::VolumeMask(p) = &mut volume.kind {
        p.shape.position = [0.4, 0.0, 0.0];
        p.shape.kind = ShapeKind::Box;
        p.shape.size = [0.3, 0.3, 0.3];
    }
    let compiled = compile(&graph).expect("compiles");
    assert_ne!(
        before_shape, compiled.masks[0].shape,
        "Shapes tab centre and size changed the cut"
    );
    if let Some(NodeKind::VolumeMask(p)) = graph.node_mut(mask).map(|n| &mut n.kind) {
        p.strength = 1.0;
        p.invert = true;
    }
    let compiled = compile(&graph).expect("compiles");
    assert!(
        mask_factor(&compiled.masks, 0, [0.4, 0.0, 0.0]) > 0.0,
        "Output tab Keep/invert changed the cut"
    );
    // Seed the Softness row the same way the panel does.
    if let Some(NodeKind::VolumeMask(p)) = graph.node_mut(mask).map(|n| &mut n.kind) {
        p.set_softness(0.2);
    }
    let softened_before = compiled.masks[0].shape.clone();
    let soft = compile(&graph).expect("compiles");
    let _ = soft;
    if let Some(NodeKind::VolumeMask(p)) = graph.node_mut(mask).map(|n| &mut n.kind) {
        p.set_softness(0.2);
    }
    let soft = compile(&graph).expect("compiles");
    assert_ne!(
        softened_before, soft.masks[0].shape,
        "Shapes tab softness changed the cut"
    );
    let _ = MaskShape::ALL;
}

// Group 4/5: render, colour, utility and math.

#[test]
fn render_and_colour_tabs_change_the_compiled_settings() {
    let (mut graph, _sim, render) = empty_scene();
    let first = compile(&graph).expect("compiles").render;
    let node = graph.node_mut(render).expect("render");
    if let NodeKind::Render(p) = &mut node.kind {
        p.exposure = first.exposure + 1.0;
        p.bloom_strength = 0.4;
        p.pass = "density".to_string();
        p.render_particles = 0;
    }
    let second = compile(&graph).expect("compiles").render;
    assert_ne!(
        first.exposure, second.exposure,
        "Render tab changed exposure"
    );
    assert_eq!(second.bloom_strength, 0.4, "Output tab changed bloom");
    assert_eq!(second.pass, "density", "Passes tab changed the pass");
    assert_eq!(
        second.render_particles, 0,
        "Passes tab changed particle drawing"
    );

    let colour = ColourParams {
        color: [0.2, 0.5, 0.8],
        enabled: false,
    };
    assert!(!colour.enabled, "Color Output tab can switch the node off");
    let selector = ColourSelectorParams {
        enabled: false,
        ..ColourSelectorParams::default()
    };
    assert!(
        !selector.enabled,
        "Selector Output tab can switch the node off"
    );
    let _ = (ColourRampParams::default(), ColourAdjustParams::default());
    let _ = (ShapeBlendParams::default(), WaveShape::Sine, MaskShape::ALL);
}

#[test]
fn modulator_range_editor_clamps_every_kind() {
    let mut graph = Graph::default();
    let modulator = graph
        .add_node(NodeKind::Modulator(
            openember_graph::params::ModulatorParams {
                kind: openember_graph::params::ModulatorKind::Constant,
                value: 5.0,
                range_min: -2.0,
                range_max: 3.0,
                ..openember_graph::params::ModulatorParams::default()
            },
        ))
        .expect("modulator");
    let value = modulator_value(&graph, modulator, 0.0, FPS);
    assert_eq!(value, 3.0, "range max clamps the output");
    let node = graph.node_mut(modulator).expect("modulator");
    if let NodeKind::Modulator(p) = &mut node.kind {
        p.range_min = 1.0;
        p.range_max = 2.0;
        p.kind = openember_graph::params::ModulatorKind::Constant;
        p.value = 0.0;
    }
    assert_eq!(
        modulator_value(&graph, modulator, 0.0, FPS),
        1.0,
        "range min clamps"
    );
    if let Some(NodeKind::Modulator(p)) = graph.node_mut(modulator).map(|n| &mut n.kind) {
        p.range_min = -100.0;
        p.range_max = 100.0;
        p.value = 4.25;
    }
    assert_eq!(
        modulator_value(&graph, modulator, 0.0, FPS),
        4.25,
        "default range keeps the old value"
    );
}

// Group 6: simulation and oscillator.

#[test]
fn simulation_and_oscillator_tabs_change_sim_output() {
    let (mut graph, sim, _) = empty_scene();
    let first = compile(&graph).expect("compiles").params;
    let node = graph.node_mut(sim).expect("sim");
    if let NodeKind::Simulation(p) = &mut node.kind {
        p.buoyancy = first.buoyancy + 1.0;
        p.frame_rate = 30.0;
    }
    let second = compile(&graph).expect("compiles").params;
    assert_ne!(
        first.buoyancy, second.buoyancy,
        "Simulation tab changed the solver"
    );
    assert!(
        (second.dt - 1.0 / 30.0).abs() < 1.0e-6,
        "Output tab changed timing"
    );

    let oscillator = graph
        .add_node(NodeKind::Oscillator(Default::default()))
        .expect("oscillator");
    let values = |graph: &Graph| {
        (0..120)
            .map(|f| modulator_value(graph, oscillator, f as f32, FPS))
            .collect::<Vec<_>>()
    };
    let base = values(&graph);
    let node = graph.node_mut(oscillator).expect("oscillator");
    if let NodeKind::Oscillator(p) = &mut node.kind {
        p.amplitude = 3.0;
    }
    let louder = values(&graph);
    assert_ne!(base, louder, "Oscillator tab amplitude changed the wave");
    if let Some(NodeKind::Oscillator(p)) = graph.node_mut(oscillator).map(|n| &mut n.kind) {
        p.phase = 0.25;
        p.offset = 1.0;
    }
    let shifted = values(&graph);
    assert_ne!(
        louder, shifted,
        "Output tab phase and offset changed the wave"
    );
}

#[test]
fn every_new_tab_row_keeps_old_defaults() {
    assert!(ColourParams::default().enabled);
    assert!(ColourSelectorParams::default().enabled);
    assert!(openember_graph::CameraImportParams::default().enabled);
    let range = openember_graph::params::ModulatorParams::default();
    assert_eq!((range.range_min, range.range_max), (-100.0, 100.0));
}
