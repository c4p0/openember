//! The particle step: drag, gravity, the live count from the rate, and the
//! cloud the viewport draws.

use openember_graph::params::ParticleParams;
use openember_graph::sample::sprite_puffs;
use openember_graph::{PARTICLE_COUNT_MAX, particle_step};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-4
}

#[test]
fn a_puff_with_no_drag_and_no_gravity_flies_straight() {
    let mut at = [0.0, 0.0, 0.0];
    let mut velocity = [0.0, 2.0, 0.0];
    for _ in 0..60 {
        particle_step(&mut at, &mut velocity, 0.0, 0.0, 1.0 / 60.0);
    }
    // One second at two metres per second.
    assert!(near(at[1], 2.0), "got {}", at[1]);
    assert!(near(at[0], 0.0) && near(at[2], 0.0));
    assert!(near(velocity[1], 2.0), "nothing slows it down");
}

#[test]
fn gravity_pulls_a_puff_down() {
    let mut at = [0.0, 0.0, 0.0];
    let mut velocity = [0.0, 0.0, 0.0];
    for _ in 0..60 {
        particle_step(&mut at, &mut velocity, 0.0, 9.81, 1.0 / 60.0);
    }
    assert!(at[1] < 0.0, "the puff falls, got {}", at[1]);
    assert!(
        near(velocity[1], -9.81),
        "the speed builds up, got {}",
        velocity[1]
    );
}

#[test]
fn drag_shortens_the_flight() {
    let fly = |drag: f32| {
        let mut at = [0.0, 0.0, 0.0];
        let mut velocity = [4.0, 0.0, 0.0];
        for _ in 0..60 {
            particle_step(&mut at, &mut velocity, drag, 0.0, 1.0 / 60.0);
        }
        at[0]
    };
    let free = fly(0.0);
    let dragged = fly(2.0);
    assert!(dragged > 0.0, "a dragged puff still moves");
    assert!(dragged < free, "{dragged} must be less than {free}");
    assert!(free < 4.0 + 1.0e-3, "no drag is plain speed, got {free}");
}

#[test]
fn the_same_step_twice_gives_the_same_place() {
    let mut first = ([0.0, 0.0, 0.0], [1.0, 3.0, -1.0]);
    let mut second = first;
    for _ in 0..30 {
        particle_step(&mut first.0, &mut first.1, 0.5, 0.2, 1.0 / 60.0);
        particle_step(&mut second.0, &mut second.1, 0.5, 0.2, 1.0 / 60.0);
    }
    assert_eq!(first, second);
}

#[test]
fn the_rate_sets_how_many_puffs_the_cloud_holds() {
    let params = ParticleParams {
        rate: 100.0,
        life: 2.0,
        ..ParticleParams::default()
    };
    assert_eq!(params.live_count(), 200);
    let puffs = sprite_puffs(&params, 0.5);
    assert_eq!(puffs.len(), 200);
    // The puffs are spread over their whole life, not all newborn.
    let youngest = puffs.iter().map(|puff| puff.life).fold(f32::MAX, f32::min);
    let oldest = puffs.iter().map(|puff| puff.life).fold(0.0f32, f32::max);
    assert!(youngest < 0.1, "some puffs are new, got {youngest}");
    assert!(oldest > 0.9, "some puffs are old, got {oldest}");
}

#[test]
fn a_dragged_and_heavy_cloud_rides_lower_than_a_free_one() {
    let free = ParticleParams {
        rate: 60.0,
        life: 2.0,
        drag: 0.0,
        gravity: 0.0,
        ..ParticleParams::default()
    };
    let heavy = ParticleParams {
        drag: 1.0,
        gravity: 2.0,
        ..free.clone()
    };
    let height = |params: &ParticleParams| {
        let puffs = sprite_puffs(params, 0.8);
        puffs.iter().map(|puff| puff.at[1]).sum::<f32>() / puffs.len() as f32
    };
    assert!(
        height(&heavy) < height(&free),
        "{} must be under {}",
        height(&heavy),
        height(&free)
    );
}

#[test]
fn the_count_is_capped_so_one_node_cannot_flood_the_grid() {
    let params = ParticleParams {
        rate: 1.0e6,
        life: 20.0,
        ..ParticleParams::default()
    };
    assert_eq!(params.live_count(), PARTICLE_COUNT_MAX);
}
