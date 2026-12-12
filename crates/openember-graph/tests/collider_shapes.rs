//! Collider shapes, rotation, and a keyed position that moves the solid.

use openember_core::Grid;
use openember_graph::colliders::voxelise;
use openember_graph::params::{ColliderKind, ColliderParams};
use openember_graph::presets;
use openember_graph::{Interpolation, Timeline};

/// Side of the simulation box the app uses, in metres.
const DOMAIN: f32 = 2.16;

fn grid(size: u32) -> Grid {
    Grid {
        size: [size; 3],
        cell_size: DOMAIN / size as f32,
    }
}

fn index(grid: Grid, cell: [u32; 3]) -> usize {
    cell[0] as usize
        + grid.size[0] as usize * (cell[1] as usize + grid.size[1] as usize * cell[2] as usize)
}

/// The cell whose centre is nearest a world point.
fn cell_of(grid: Grid, world: [f32; 3]) -> [u32; 3] {
    let half = grid.size[0] as f32 * 0.5;
    let mut out = [0u32; 3];
    for axis in 0..3 {
        let value = (world[axis] / grid.cell_size + half - 0.5).round();
        out[axis] = value.clamp(0.0, (grid.size[axis] - 1) as f32) as u32;
    }
    out
}

fn solid_count(mask: &[f32]) -> usize {
    mask.iter().filter(|value| **value > 0.5).count()
}

#[test]
fn a_cylinder_is_solid_inside_and_free_outside() {
    let grid = grid(64);
    let collider = ColliderParams::cylinder(0.2, 0.4, [0.0, 0.0, 0.0]);
    let mask = voxelise(grid, std::slice::from_ref(&collider), None)
        .expect("voxelise")
        .remove(0);
    assert!(solid_count(&mask) > 0, "the cylinder must own cells");
    let centre = index(grid, cell_of(grid, [0.0, 0.0, 0.0]));
    let far = index(grid, cell_of(grid, [0.9, 0.0, 0.0]));
    assert!(mask[centre] > 0.5, "the centre is inside the cylinder");
    assert!(mask[far] < 0.5, "the far side is free");
    assert_eq!(collider.kind, ColliderKind::Cylinder);
}

#[test]
fn rotation_moves_the_solid_cells_of_a_box() {
    let grid = grid(64);
    let straight = ColliderParams::boxed([0.5, 0.1, 0.1], [0.0, 0.0, 0.0]);
    let turned = straight.clone().with_rotation([0.0, 0.0, 45.0]);
    let a = voxelise(grid, &[straight], None)
        .expect("voxelise")
        .remove(0);
    let b = voxelise(grid, &[turned], None).expect("voxelise").remove(0);
    assert_ne!(a, b, "a turned box owns different cells");
    assert!(solid_count(&a) > 0 && solid_count(&b) > 0);
    let tip = index(grid, cell_of(grid, [0.15, 0.15, 0.0]));
    assert!(a[tip] < 0.5, "the corner is free while the box lies flat");
    assert!(b[tip] > 0.5, "the corner is solid once the box is turned");
}

#[test]
fn a_keyed_collider_position_changes_the_frame() {
    let grid = grid(64);
    let mut timeline = Timeline::default();
    let mut collider = ColliderParams::boxed([0.2, 0.2, 0.2], [0.0, -0.4, 0.0]);
    timeline.set_key("collider.position.1", 0, -0.4);
    timeline.set_key("collider.position.1", 30, 0.4);
    timeline.set_interpolation("collider.position.1", 0, Interpolation::Linear);

    let probe = index(grid, cell_of(grid, [0.0, -0.4, 0.0]));
    let mut solid_at = Vec::new();
    for frame in [0.0_f32, 30.0] {
        collider.position[1] = timeline
            .value("collider.position.1", frame)
            .expect("the position is keyed");
        let mask = voxelise(grid, std::slice::from_ref(&collider), None).expect("voxelise");
        solid_at.push(mask[0][probe] > 0.5);
    }
    assert!(solid_at[0], "the box owns the probe at frame 0");
    assert!(!solid_at[1], "the box has moved away by frame 30");
    assert!(timeline.has_key_at("collider.position.1", 30));
}

#[test]
fn the_collider_presets_compile_a_collider() {
    for name in ["smoke_floor_plane", "plume_around_box", "wind_past_sphere"] {
        let document = presets::graph_preset(name).expect("preset exists");
        let compiled = openember_graph::compile(&document.graph).expect("compiles");
        assert_eq!(compiled.colliders.len(), 1, "{name} holds one collider");
        let grid = grid(compiled.resolution);
        let masks = voxelise(grid, &compiled.colliders, None).expect("voxelise");
        assert!(solid_count(&masks[0]) > 0, "{name} owns solid cells");
        let collider = &compiled.colliders[0];
        assert!(collider.bounce <= 1.0 && collider.friction <= 1.0);
    }
}
