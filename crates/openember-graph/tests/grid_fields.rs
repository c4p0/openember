//! The same mask node and the same collider on grids of three sizes.
//!
//! A mask is sampled at each grid's own cell centres and a collider is
//! voxelised at each grid's own cell size, so the region they cover is the same
//! in metres on the main grid, a half grid and a quarter grid. This test reads
//! that region back from the two fields the extra grids are handed.

use openember_core::Grid;
use openember_graph::colliders::voxelise;
use openember_graph::params::MaskChannel;
use openember_graph::{ColliderKind, ColliderParams, CompiledMask, ShapeParams, mask_fields};

/// The box the scenes live in, in metres, the same as the app uses.
const DOMAIN: f32 = 2.16;

fn grid(size: u32) -> Grid {
    Grid {
        size: [size; 3],
        cell_size: DOMAIN / size as f32,
    }
}

/// A sphere inside which density is multiplied by nothing.
fn a_ball_mask() -> Vec<CompiledMask> {
    vec![CompiledMask {
        channel: MaskChannel::Density,
        shape: ShapeParams::sphere(0.4, [0.0, 0.0, 0.0]),
        strength: 0.0,
        invert: false,
        upstream: None,
    }]
}

/// A flat box near the floor, the shelf a ball lands on.
fn a_box_collider() -> Vec<ColliderParams> {
    vec![ColliderParams {
        kind: ColliderKind::Box,
        size: [1.0, 0.2, 1.0],
        position: [0.0, -0.5, 0.0],
        ..ColliderParams::default()
    }]
}

/// Mean height of the cells a mask blocks, in metres, and their share of all
/// cells.
fn blocked(mask: &openember_graph::MaskGrid, size: u32) -> (f32, f32) {
    let cell = DOMAIN / size as f32;
    let centre = size as f32 * 0.5;
    let mut count = 0usize;
    let mut height = 0.0f32;
    let mut cells = 0usize;
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let index = (x + size * (y + size * z)) as usize;
                cells += 1;
                if mask.factor[index] < 0.5 {
                    count += 1;
                    height += (y as f32 + 0.5 - centre) * cell;
                }
            }
        }
    }
    let share = count as f32 / cells as f32;
    (height / count.max(1) as f32, share)
}

/// Mean height of the solid cells of the first collider, in metres, and their
/// share of all cells.
fn solid(grid: Grid) -> (f32, f32) {
    let masks = voxelise(grid, &a_box_collider(), None).expect("voxelise");
    let size = grid.size[0];
    let centre = size as f32 * 0.5;
    let mut count = 0usize;
    let mut height = 0.0f32;
    let mut cells = 0usize;
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let index = (x + size * (y + size * z)) as usize;
                cells += 1;
                if masks[0][index] > 0.5 {
                    count += 1;
                    height += (y as f32 + 0.5 - centre) * grid.cell_size;
                }
            }
        }
    }
    let share = count as f32 / cells as f32;
    (height / count.max(1) as f32, share)
}

#[test]
fn a_mask_blocks_the_same_region_on_every_grid() {
    let masks = a_ball_mask();
    let mut found = Vec::new();
    for size in [64u32, 32, 16] {
        let fields = mask_fields(grid(size), &masks);
        assert_eq!(fields.len(), 1, "one chain gives one field");
        let (height, share) = blocked(&fields[0], size);
        println!(
            "{size}³: mask blocks {:.1}% of the cells, mean height {height:.3} m",
            share * 100.0
        );
        found.push((height, share));
    }
    // The sphere sits on the middle, so its blocked cells average about nought
    // in height on every grid.
    for (height, _) in &found {
        assert!(height.abs() < 0.05, "mean blocked height moved: {height}");
    }
    // A sphere of radius 0.4 in a 2.16 box takes about 2.6% of the cells. A
    // 16³ grid has cells 0.135 m across, so the same sphere is three cells
    // wide there and its edge lands differently: the shares agree to one part
    // in a hundred, which is one cell of the coarsest grid.
    for (_, share) in &found {
        assert!(
            (share - 0.026).abs() < 0.010,
            "the blocked share moved: {share}"
        );
    }
}

#[test]
fn a_collider_solidifies_the_same_region_on_every_grid() {
    let mut found = Vec::new();
    for size in [64u32, 32, 16] {
        let (height, share) = solid(grid(size));
        println!(
            "{size}³: box is {:.1}% of the cells, mean height {height:.3} m",
            share * 100.0
        );
        found.push((size, height, share));
    }
    // A box of 1.0 by 0.2 by 1.0 in a 2.16 box is about 2% of the cells.
    for (size, height, share) in &found {
        assert!(
            (share - 0.0198).abs() < 0.006,
            "{size}³ solid share {share} is not the box"
        );
        // The box spans y from -0.6 to -0.4, so its cells average -0.5.
        assert!(
            (height + 0.5).abs() < 0.06,
            "{size}³ mean height {height} is not the shelf"
        );
    }
    // The coarsest grid lands on the same surface within one of its cells.
    let coarse = found[2].1;
    let fine = found[0].1;
    assert!(
        (coarse - fine).abs() < 0.07,
        "the shelf moved from {fine} to {coarse}"
    );
}
