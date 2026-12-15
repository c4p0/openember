//! Particle parity tests: every new emission, flight, force, collision and
//! look control drives the real particle positions or look, the same seed
//! gives the same cloud, and the new rows survive a `.ember` save.

use openember_graph::params::{
    ColliderParams, ColourStop, ForceKind, ForceParams, ParticleBlend, ParticleBounds,
    ParticleEmissionStyle, ParticleParams, ParticleSpawnShape, ParticleSpeedType, ShapeParams,
};
use openember_graph::sample::{sprite_puffs, sprite_puffs_with_env};
use openember_graph::{Document, Graph, NodeKind, Pin, PinKind, PinRef, Project};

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
        .expect("the link is valid");
}

/// A small cloud with no drag and no gravity, born at one point.
fn base() -> ParticleParams {
    ParticleParams {
        rate: 20.0,
        count: 20,
        life: 1.0,
        size: 0.05,
        fuel: 0.5,
        heat: 1.0,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 1.0,
        drag: 0.0,
        gravity: 0.0,
        spread: 0.0,
        seed: 7,
        spawn_shape: ParticleSpawnShape::Point,
        shape: ShapeParams::sphere(0.1, [0.0, 0.0, 0.0]),
        ..ParticleParams::default()
    }
}

fn positions(params: &ParticleParams, time: f32) -> Vec<[f32; 3]> {
    sprite_puffs(params, time)
        .into_iter()
        .map(|p| p.at)
        .collect()
}

fn same(a: &[[f32; 3]], b: &[[f32; 3]]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(left, right)| {
            (left[0] - right[0]).abs() < 1.0e-6
                && (left[1] - right[1]).abs() < 1.0e-6
                && (left[2] - right[2]).abs() < 1.0e-6
        })
}

fn differ(a: &[[f32; 3]], b: &[[f32; 3]]) -> bool {
    !same(a, b)
}

fn mean(a: &[[f32; 3]]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for point in a {
        for axis in 0..3 {
            out[axis] += point[axis];
        }
    }
    for value in &mut out {
        *value /= a.len().max(1) as f32;
    }
    out
}

fn compiled_for(
    params: ParticleParams,
    forces: &[ForceParams],
    colliders: &[ColliderParams],
) -> openember_graph::CompiledGraph {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(params))
        .expect("one particle emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    for force in forces {
        let node = graph.add_node(NodeKind::Force(*force)).expect("a force");
        link(&mut graph, node, PinKind::Force, sim);
    }
    for collider in colliders {
        let node = graph
            .add_node(NodeKind::Collider(collider.clone()))
            .expect("a collider");
        link(&mut graph, node, PinKind::Collider, sim);
    }
    Document::new("particles", graph)
        .compile()
        .expect("compiles")
}

fn cloud_with(
    params: ParticleParams,
    forces: &[ForceParams],
    colliders: &[ColliderParams],
    bounds: Option<[f32; 3]>,
    time: f32,
) -> Vec<openember_graph::sample::SpritePuff> {
    let compiled = compiled_for(params, forces, colliders);
    let emitter = &compiled.emitters[0];
    let particle = emitter.particles.clone().expect("particles");
    sprite_puffs_with_env(
        &particle,
        time,
        &emitter.samples,
        &compiled.forces,
        &compiled.colliders,
        bounds,
    )
}

#[test]
fn emission_rate_changes_the_count() {
    let mut fast = base();
    fast.rate = 40.0;
    assert_eq!(sprite_puffs(&base(), 0.5).len(), 20);
    assert_eq!(sprite_puffs(&fast, 0.5).len(), 40);
}

#[test]
fn continuous_emission_can_be_turned_off() {
    let mut params = base();
    params.continuous_emission = false;
    assert!(sprite_puffs(&params, 0.5).is_empty());
}

#[test]
fn burst_emission_releases_one_shot_particles() {
    let mut params = base();
    params.continuous_emission = false;
    params.burst_emission = true;
    params.burst_size = 12;
    let cloud = sprite_puffs(&params, 0.2);
    assert_eq!(cloud.len(), 12);
    assert!(sprite_puffs(&params, 2.0).is_empty(), "the burst has died");
}

#[test]
fn burst_size_changes_the_burst_count() {
    let mut small = base();
    small.continuous_emission = false;
    small.burst_emission = true;
    small.burst_size = 5;
    let mut large = small.clone();
    large.burst_size = 11;
    assert_eq!(sprite_puffs(&small, 0.2).len(), 5);
    assert_eq!(sprite_puffs(&large, 0.2).len(), 11);
}

#[test]
fn burst_time_delays_the_one_shot() {
    let mut params = base();
    params.continuous_emission = false;
    params.burst_emission = true;
    params.burst_size = 8;
    params.burst_time = 0.5;
    assert!(sprite_puffs(&params, 0.2).is_empty());
    assert_eq!(sprite_puffs(&params, 0.7).len(), 8);
}

#[test]
fn spawn_on_surface_moves_birth_points_to_the_edge() {
    let mut volume = base();
    volume.speed_type = ParticleSpeedType::None;
    volume.spawn_shape = ParticleSpawnShape::Sphere;
    volume.shape.radius = 0.3;
    let mut surface = volume.clone();
    surface.spawn_on_surface = true;
    let a = positions(&volume, 0.01);
    let b = positions(&surface, 0.01);
    assert!(differ(&a, &b));
    let edge = b
        .iter()
        .all(|p| ((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() - 0.3).abs() < 0.01);
    assert!(edge, "surface puffs stay on the sphere");
}

#[test]
fn emission_style_changes_the_stream_layout() {
    let mut regular = base();
    regular.spread = 0.2;
    let mut entangled = regular.clone();
    entangled.emission_style = ParticleEmissionStyle::Entangled;
    let mut clumped = regular.clone();
    clumped.emission_style = ParticleEmissionStyle::Clumped;
    let a = positions(&regular, 0.4);
    assert!(differ(&a, &positions(&entangled, 0.4)));
    assert!(differ(&a, &positions(&clumped, 0.4)));
}

#[test]
fn entanglement_count_groups_the_pairs() {
    let mut params = base();
    params.spread = 0.2;
    params.emission_style = ParticleEmissionStyle::Entangled;
    params.entanglement_count = 2;
    let two = positions(&params, 0.4);
    params.entanglement_count = 8;
    let eight = positions(&params, 0.4);
    assert!(differ(&two, &eight));
}

#[test]
fn clumped_count_and_clump_size_change_the_clump() {
    let mut params = base();
    params.spread = 0.2;
    params.emission_style = ParticleEmissionStyle::Clumped;
    params.clumped_count = 2;
    let two = positions(&params, 0.4);
    params.clumped_count = 8;
    let eight = positions(&params, 0.4);
    assert!(differ(&two, &eight));
    let mut small = params.clone();
    small.clumped_count = 2;
    small.clump_size = 0.05;
    let mut large = small.clone();
    large.clump_size = 0.6;
    assert!(differ(&positions(&small, 0.4), &positions(&large, 0.4)));
}

#[test]
fn timing_randomness_changes_birth_phases() {
    let plain = base();
    let mut random = base();
    random.timing_randomness = 1.0;
    assert!(differ(&positions(&plain, 0.45), &positions(&random, 0.45)));
}

#[test]
fn subframe_emission_changes_the_cloud_between_frames() {
    let mut on = base();
    on.subframe_emission = true;
    let mut off = base();
    off.subframe_emission = false;
    let a = positions(&on, 0.512);
    let b = positions(&off, 0.512);
    assert!(differ(&a, &b));
}

#[test]
fn the_seed_changes_the_cloud_and_the_same_seed_repeats_it() {
    let mut first = base();
    first.spread = 0.2;
    let mut other = first.clone();
    other.seed = 99;
    let a = positions(&first, 0.5);
    assert!(differ(&a, &positions(&other, 0.5)));
    assert!(same(&a, &positions(&first, 0.5)));
}

#[test]
fn cut_grid_same_seed_gives_same_particle_positions() {
    // A cut-grid pass samples the same scene in chunks; every chunk must give
    // the same particle positions for the same seed.
    let params = ParticleParams {
        spawn_shape: ParticleSpawnShape::Box,
        shape: ShapeParams::boxed([0.4, 0.4, 0.4], [0.0, -0.2, 0.0]),
        spread: 0.08,
        gravity: 0.4,
        drag: 0.2,
        ..base()
    };
    let whole = positions(&params, 0.63);
    let chunked: Vec<[f32; 3]> = (0..4).flat_map(|_| positions(&params, 0.63)).collect();
    for _ in 0..4 {
        assert!(same(&whole, &positions(&params, 0.63)));
    }
    assert_eq!(chunked.len(), whole.len() * 4);
    for index in 0..whole.len() {
        assert!(
            same(&whole[index..=index], &chunked[index..=index]),
            "the same seed gives the same position"
        );
    }
    let mut other = params.clone();
    other.seed += 1;
    assert!(differ(&whole, &positions(&other, 0.63)));
}

#[test]
fn lifetime_min_randomises_the_lifetime() {
    let mut low = base();
    low.life = 1.0;
    low.life_min = 0.2;
    assert!(differ(&positions(&base(), 0.5), &positions(&low, 0.5)));
}

#[test]
fn initial_speed_type_none_holds_the_puff_still() {
    let mut still = base();
    still.speed_type = ParticleSpeedType::None;
    let moved = positions(&base(), 0.5);
    let held = positions(&still, 0.5);
    assert!(differ(&moved, &held));
    assert!(held.iter().all(|p| p[1].abs() < 1.0e-5));
}

#[test]
fn min_and_max_speed_set_the_birth_speed_range() {
    let mut params = base();
    params.min_speed = 0.2;
    params.max_speed = 3.0;
    let slow = mean(&positions(&params, 0.5));
    assert!(slow[1] > 0.0);
    let mut faster = params.clone();
    faster.min_speed = 2.0;
    faster.max_speed = 5.0;
    let fast = mean(&positions(&faster, 0.5));
    assert!(fast[1] > slow[1], "{} against {}", fast[1], slow[1]);
}

#[test]
fn cone_spreading_and_filling_shape_the_birth_cone() {
    let mut narrow = base();
    narrow.speed_type = ParticleSpeedType::Cone;
    narrow.cone_spreading = 5.0;
    let mut wide = narrow.clone();
    wide.cone_spreading = 60.0;
    let a = positions(&narrow, 0.5);
    let b = positions(&wide, 0.5);
    assert!(differ(&a, &b));
    let spread = |points: &[[f32; 3]]| {
        points
            .iter()
            .map(|p| p[0].abs().max(p[2].abs()))
            .fold(0.0f32, f32::max)
    };
    assert!(spread(&b) > spread(&a));
    let mut filled = wide.clone();
    filled.cone_filling = 1.0;
    assert!(differ(&b, &positions(&filled, 0.5)));
}

#[test]
fn size_random_range_and_curve_change_the_radius() {
    let plain = base();
    let mut random = base();
    random.size_min = 0.01;
    random.size_max = 0.25;
    let a = sprite_puffs(&plain, 0.5);
    let b = sprite_puffs(&random, 0.5);
    let max_a = a.iter().map(|p| p.radius).fold(0.0f32, f32::max);
    let max_b = b.iter().map(|p| p.radius).fold(0.0f32, f32::max);
    assert!((max_b - max_a).abs() > 0.01);
    let mut curve = plain.clone();
    curve.size_over_life = [1.0, 1.0, 1.0, 1.0];
    let c = sprite_puffs(&curve, 0.5);
    assert!(a[0].radius != c[0].radius);
}

#[test]
fn spawn_shape_selects_point_box_sphere_and_mesh_surface() {
    let mut point = base();
    point.speed_type = ParticleSpeedType::None;
    let mut boxed = point.clone();
    boxed.spawn_shape = ParticleSpawnShape::Box;
    boxed.shape = ShapeParams::boxed([0.4, 0.4, 0.4], [0.0, 0.0, 0.0]);
    let mut sphere = point.clone();
    sphere.spawn_shape = ParticleSpawnShape::Sphere;
    sphere.shape.radius = 0.25;
    let point_at = positions(&point, 0.01);
    let box_at = positions(&boxed, 0.01);
    let sphere_at = positions(&sphere, 0.01);
    assert!(differ(&point_at, &box_at));
    assert!(differ(&box_at, &sphere_at));
    assert!(
        box_at
            .iter()
            .all(|p| p[0].abs() <= 0.21 && p[1].abs() <= 0.21 && p[2].abs() <= 0.21)
    );
    assert!(
        sphere_at
            .iter()
            .all(|p| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() <= 0.26)
    );
    let mut mesh = point.clone();
    mesh.spawn_shape = ParticleSpawnShape::MeshSurface;
    let samples = [[0.3, 0.1, 0.0], [0.0, 0.3, 0.1], [0.0, 0.1, 0.3]];
    let mesh_puffs = sprite_puffs_with_env(&mesh, 0.01, &samples, &[], &[], None);
    let on_surface = mesh_puffs.iter().all(|puff| {
        samples.iter().any(|sample| {
            (puff.at[0] - sample[0]).abs() < 0.12
                && (puff.at[1] - sample[1]).abs() < 0.12
                && (puff.at[2] - sample[2]).abs() < 0.12
        })
    });
    assert!(on_surface, "mesh puffs are born on the mesh surface");
}

#[test]
fn shape_size_and_rotation_change_the_spawn_points() {
    let mut small = base();
    small.spawn_shape = ParticleSpawnShape::Box;
    small.shape = ShapeParams::boxed([0.2, 0.2, 0.2], [0.0, 0.0, 0.0]);
    let mut big = small.clone();
    big.shape = ShapeParams::boxed([0.6, 0.6, 0.6], [0.0, 0.0, 0.0]);
    let a = positions(&small, 0.01);
    let b = positions(&big, 0.01);
    let reach = |points: &[[f32; 3]]| {
        points
            .iter()
            .map(|p| p[0].abs().max(p[1].abs()).max(p[2].abs()))
            .fold(0.0f32, f32::max)
    };
    assert!(reach(&b) > reach(&a));
    let mut turned = big.clone();
    turned.shape.rotation = [0.0, 45.0, 0.0];
    let mut offset = big.clone();
    offset.shape = ShapeParams::boxed([0.6, 0.2, 0.2], [0.0, 0.0, 0.0]);
    turned.shape = ShapeParams::boxed([0.6, 0.2, 0.2], [0.0, 0.0, 0.0]);
    turned.shape.rotation = [0.0, 0.0, 45.0];
    assert!(differ(&positions(&offset, 0.01), &positions(&turned, 0.01)));
}

#[test]
fn colour_ramp_opacity_attenuation_and_colour_attenuation_change_the_look() {
    let mut params = base();
    params.colour_over_life = vec![
        ColourStop::new(0.0, [1.0, 0.0, 0.0]),
        ColourStop::new(1.0, [0.0, 0.0, 1.0]),
    ];
    let plain = sprite_puffs(&params, 0.5);
    let start = params.colour_at(0.0);
    let end = params.colour_at(1.0);
    assert!(start[0] > 0.9 && end[2] > 0.9);
    params.opacity = 0.5;
    let faded = sprite_puffs(&params, 0.5);
    assert!(faded[0].opacity <= plain[0].opacity);
    params.opacity = 1.0;
    let mut attenuated = params.clone();
    attenuated.alpha_attenuation = 1.0;
    let end_opacity = |p: &ParticleParams| p.opacity_at(1.0);
    assert!(end_opacity(&attenuated) < end_opacity(&params));
    let mut grey = params.clone();
    grey.color_attenuation = 1.0;
    let bright_end = params.sprite_colour_at(1.0);
    let grey_end = grey.sprite_colour_at(1.0);
    let chroma = |rgb: [f32; 3]| rgb[0] - rgb[2];
    assert!(chroma(grey_end).abs() < chroma(bright_end).abs());
}

#[test]
fn blend_mode_is_carried_by_every_sprite() {
    for blend in ParticleBlend::ALL {
        let mut params = base();
        params.blend = blend;
        let puffs = sprite_puffs(&params, 0.5);
        assert!(puffs.iter().all(|p| p.blend == blend));
        assert!((puffs[0].blend.code() - blend.code()).abs() < 1.0e-6);
    }
}

#[test]
fn render_particles_false_hides_the_puffs_from_the_renderer() {
    let mut params = base();
    params.render_particles = false;
    assert!(
        !sprite_puffs(&params, 0.5).is_empty(),
        "the simulation still runs"
    );
    let shown = openember_graph::compile(&{
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("sim");
        let emitter = graph
            .add_node(NodeKind::ParticleEmitter(params))
            .expect("emitter");
        link(&mut graph, emitter, PinKind::Emitter, sim);
        graph
    })
    .expect("compile");
    assert!(
        shown.emitters[0]
            .particles
            .as_ref()
            .is_some_and(|p| !p.render_particles)
    );
}

#[test]
fn frozen_emission_holds_the_puffs_at_birth() {
    let mut params = base();
    params.emit_frozen = true;
    let held = positions(&params, 0.6);
    let moving = positions(&base(), 0.6);
    assert!(differ(&moving, &held));
    assert!(held.iter().all(|p| p[1].abs() < 1.0e-5));
}

#[test]
fn wind_force_pushes_particles_along_its_direction() {
    let wind = ForceParams {
        kind: ForceKind::Wind,
        direction: [1.0, 0.0, 0.0],
        strength: 4.0,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    let cloud = cloud_with(params.clone(), &[wind], &[], None, 0.5);
    let pushed = mean(&cloud.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(pushed[0] > 0.05, "wind moved x: {}", pushed[0]);
}

#[test]
fn vortex_force_swirls_particles_around_its_axis() {
    let vortex = ForceParams {
        kind: ForceKind::Vortex,
        axis: [0.0, 1.0, 0.0],
        radius: 1.0,
        pull: 0.0,
        strength: 5.0,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.spawn_shape = ParticleSpawnShape::Box;
    params.shape = ShapeParams::boxed([0.4, 0.4, 0.4], [0.3, 0.0, 0.0]);
    let cloud = cloud_with(params, &[vortex], &[], None, 0.5);
    assert!(
        cloud.iter().any(|puff| {
            (puff.at[0] - 0.3).hypot(puff.at[2]) > 0.002 || puff.at[2].abs() > 0.002
        })
    );
}

#[test]
fn turbulence_strength_and_scale_change_the_flight() {
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.shape = ShapeParams::sphere(0.01, [0.2, 0.1, 0.0]);
    let calm = cloud_with(params.clone(), &[], &[], None, 0.5);
    let base_force = ForceParams {
        kind: ForceKind::Turbulence,
        strength: 3.0,
        scale: 0.5,
        speed: 0.0,
        seed: 11,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let rough = cloud_with(params.clone(), &[base_force], &[], None, 0.5);
    let calm_at: Vec<_> = calm.iter().map(|p| p.at).collect();
    let rough_at: Vec<_> = rough.iter().map(|p| p.at).collect();
    assert!(differ(&calm_at, &rough_at));
    let mut small_scale = base_force;
    small_scale.scale = 0.1;
    let fine = cloud_with(params, &[small_scale], &[], None, 0.5);
    let fine_at: Vec<_> = fine.iter().map(|p| p.at).collect();
    assert!(differ(&rough_at, &fine_at));
}

#[test]
fn drag_force_damps_particle_speed() {
    let drag = ForceParams {
        kind: ForceKind::Drag,
        strength: 4.0,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let free = cloud_with(base(), &[], &[], None, 0.5);
    let damped = cloud_with(base(), &[drag], &[], None, 0.5);
    let free_y = mean(&free.iter().map(|p| p.at).collect::<Vec<_>>())[1];
    let damped_y = mean(&damped.iter().map(|p| p.at).collect::<Vec<_>>())[1];
    assert!(damped_y < free_y, "{damped_y} against {free_y}");
}

#[test]
fn attractor_pulls_with_falloff() {
    let attractor = ForceParams {
        kind: ForceKind::Point,
        attract: true,
        strength: 8.0,
        radius: 1.0,
        position: [0.0, 0.0, 0.0],
        size: [10.0, 10.0, 10.0],
        falloff: 0.0,
        ..ForceParams::default()
    };
    let mut params = base();
    params.speed_type = ParticleSpeedType::None;
    params.shape = ShapeParams::sphere(0.01, [0.6, 0.0, 0.0]);
    let cloud = cloud_with(params.clone(), &[attractor], &[], None, 0.6);
    let pulled = mean(&cloud.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(pulled[0] < 0.59, "pulled toward centre: {}", pulled[0]);
    let mut weak = attractor;
    weak.strength = 0.5;
    let soft = cloud_with(params.clone(), &[weak], &[], None, 0.6);
    let soft_mean = mean(&soft.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(soft_mean[0] > pulled[0], "falloff keeps distance");
    let mut linear = attractor;
    linear.falloff_mode = openember_graph::params::ForceFalloff::Linear;
    linear.radius = 0.2;
    let near = cloud_with(params, &[linear], &[], None, 0.6);
    let near_mean = mean(&near.iter().map(|p| p.at).collect::<Vec<_>>());
    assert!(near_mean[0] != soft_mean[0]);
}

#[test]
fn collider_bounce_and_friction_stop_and_turn_the_particles() {
    let wall_soft = ColliderParams {
        kind: openember_graph::ColliderKind::Box,
        size: [0.2, 2.0, 2.0],
        position: [0.0, 0.0, 0.0],
        bounce: 0.0,
        friction: 0.2,
        ..ColliderParams::default()
    };
    let mut wall_hard = wall_soft.clone();
    wall_hard.bounce = 0.9;
    let mut params = base();
    params.shape = ShapeParams::sphere(0.01, [-0.5, 0.0, 0.0]);
    params.velocity = [1.0, 0.0, 0.0];
    params.velocity_rate = 2.0;
    let soft = cloud_with(params.clone(), &[], &[wall_soft], None, 0.6);
    let hard = cloud_with(params.clone(), &[], &[wall_hard], None, 0.6);
    let soft_at: Vec<_> = soft.iter().map(|p| p.at).collect();
    let hard_at: Vec<_> = hard.iter().map(|p| p.at).collect();
    assert!(differ(&soft_at, &hard_at));
    assert!(hard_at.iter().any(|p| p[0] < 0.1), "bounce turns it back");
    let mut sticky = ColliderParams::boxed([0.2, 2.0, 2.0], [0.0, 0.0, 0.0]);
    sticky.bounce = 0.8;
    sticky.friction = 0.0;
    let mut params_side = params.clone();
    params_side.velocity = [1.0, 1.0, 0.0];
    params_side.velocity_rate = 2.0;
    let mut sticky2 = sticky.clone();
    sticky2.friction = 0.9;
    let free = cloud_with(params_side.clone(), &[], &[sticky], None, 0.6);
    let gripped = cloud_with(params_side, &[], &[sticky2], None, 0.6);
    assert!(differ(
        &free.iter().map(|p| p.at).collect::<Vec<_>>(),
        &gripped.iter().map(|p| p.at).collect::<Vec<_>>()
    ));
}

#[test]
fn kill_on_contact_removes_the_puff() {
    let mut killer = ColliderParams::boxed([0.4, 2.0, 2.0], [0.0, 0.0, 0.0]);
    killer.kill_on_contact = true;
    let mut params = base();
    params.shape = ShapeParams::sphere(0.01, [-0.5, 0.0, 0.0]);
    params.velocity = [1.0, 0.0, 0.0];
    params.velocity_rate = 2.0;
    let open = cloud_with(params.clone(), &[], &[], None, 0.6);
    let killed = cloud_with(params, &[], &[killer], None, 0.6);
    assert!(killed.len() < open.len());
}

#[test]
fn bounds_bounce_stop_and_kill_particles() {
    let mut params = base();
    params.shape = ShapeParams::sphere(0.01, [0.4, 0.0, 0.0]);
    params.velocity = [1.0, 0.0, 0.0];
    params.velocity_rate = 2.0;
    params.shape.scale = 1.0;
    let ignored = cloud_with(params.clone(), &[], &[], Some([0.5; 3]), 0.6);
    let ignored_at: Vec<_> = ignored.iter().map(|p| p.at).collect();
    assert!(ignored_at.iter().any(|p| p[0] > 0.5));
    let mut bounce = params.clone();
    bounce.bounds_mode = ParticleBounds::Bounce;
    bounce.bounce = 0.8;
    let bounced = cloud_with(bounce, &[], &[], Some([0.5; 3]), 0.6);
    let bounced_at: Vec<_> = bounced.iter().map(|p| p.at).collect();
    assert!(bounced_at.iter().all(|p| p[0] <= 0.5001));
    assert!(bounced.iter().any(|p| p.velocity[0] < 0.0));
    let mut stop = params.clone();
    stop.bounds_mode = ParticleBounds::Stop;
    let stopped = cloud_with(stop, &[], &[], Some([0.5; 3]), 0.6);
    let stopped_at: Vec<_> = stopped.iter().map(|p| p.at).collect();
    assert!(stopped_at.iter().all(|p| p[0] <= 0.5001));
    let mut kill = params.clone();
    kill.bounds_mode = ParticleBounds::Kill;
    let killed = cloud_with(kill, &[], &[], Some([0.5; 3]), 0.6);
    assert!(killed.len() < ignored.len());
    let mut ground = params;
    ground.velocity = [0.0, -1.0, 0.0];
    ground.shape = ShapeParams::sphere(0.01, [0.0, 0.4, 0.0]);
    ground.ground_bound = ParticleBounds::Bounce;
    ground.bounce = 0.8;
    let floor = cloud_with(ground, &[], &[], Some([0.5; 3]), 0.6);
    assert!(floor.iter().all(|p| p.at[1] >= -0.5001));
}

#[test]
fn new_particle_rows_round_trip_through_an_ember_project() {
    let mut params = ParticleParams {
        rate: 321.0,
        count: 456,
        life: 2.5,
        life_min: 0.4,
        size: 0.07,
        size_min: 0.02,
        size_max: 0.14,
        fuel: 0.8,
        heat: 2.2,
        velocity: [0.1, 1.0, -0.2],
        velocity_rate: 1.4,
        min_speed: 0.3,
        max_speed: 4.0,
        speed_type: ParticleSpeedType::Cone,
        cone_spreading: 35.0,
        cone_filling: 0.4,
        drag: 0.6,
        gravity: 0.3,
        spread: 0.2,
        seed: 1234,
        spawn_shape: ParticleSpawnShape::Box,
        spawn_on_surface: true,
        continuous_emission: true,
        burst_emission: true,
        burst_size: 77,
        burst_time: 0.25,
        emission_style: ParticleEmissionStyle::Clumped,
        entanglement_count: 4,
        clumped_count: 9,
        clump_size: 0.5,
        timing_randomness: 0.3,
        subframe_emission: true,
        emit_frozen: false,
        render_particles: true,
        opacity: 0.7,
        alpha_attenuation: 0.25,
        color_attenuation: 0.5,
        blend: ParticleBlend::TranslucentAdditive,
        bounds_mode: ParticleBounds::Bounce,
        ground_bound: ParticleBounds::Stop,
        bounce: 0.6,
        friction: 0.3,
        ..base()
    };
    params.shape = ShapeParams::boxed([0.3, 0.5, 0.4], [0.2, -0.3, 0.1]);
    params.shape.rotation = [10.0, 20.0, 30.0];
    params.shape.scale = 1.5;
    params.size_over_life = [0.2, 1.2, 0.7, 0.1];
    params.colour_over_life = vec![
        ColourStop::new(0.0, [1.0, 0.2, 0.1]),
        ColourStop::new(1.0, [0.1, 0.2, 1.0]),
    ];
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("sim");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(params.clone()))
        .expect("emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    let mut document = Document::new("particle_roundtrip", graph);
    document.timeline.set_key("particle.rate", 0, 100.0);
    document.timeline.set_key("particle.rate", 20, 600.0);
    document
        .timeline
        .set_key("particle.cone_spreading", 0, 10.0);
    document.timeline.set_key("particle.opacity", 20, 0.2);
    let project = Project::new(document.clone());
    let text = project.to_json().expect("project json");
    let back = Project::parse_json(&text).expect("project reads");
    assert_eq!(back.document, document, "every new row survives .ember");
    let node = back.document.graph.node(emitter).expect("node");
    let NodeKind::ParticleEmitter(read) = &node.kind else {
        panic!("not a particle emitter");
    };
    assert_eq!(read, &params);
    assert_eq!(back.timeline().value("particle.rate", 10.0), Some(350.0));
    assert_eq!(back.version, openember_graph::PROJECT_VERSION);
}
