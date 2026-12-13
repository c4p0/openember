//! The slab split: a grid cut into slabs gives the same field as one buffer.
//!
//! Both tests ask for a headless device. When none is present they print `SKIP`
//! and return, the same rule as `tests/inject.rs`.

mod common;

use common::{SIZE, grid, has_gpu};
use openember_gpu::{FieldSource, GpuSolver, headless};

/// Copies the density buffer of the current parity to the host.
fn read_density(
    solver: &GpuSolver,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    cells: u64,
) -> Vec<f32> {
    let bytes = cells * 4;
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("density readback"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("density copy"),
    });
    encoder.copy_buffer_to_buffer(solver.density_buffer(), 0, &staging, 0, bytes);
    let index = queue.submit(Some(encoder.finish()));
    let slice = staging.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: Some(index),
            timeout: None,
        })
        .expect("poll");
    receiver.recv().expect("map result").expect("map");
    let view = slice.get_mapped_range().expect("mapped range");
    let out: Vec<f32> = view
        .as_chunks::<4>()
        .0
        .iter()
        .map(|four| f32::from_ne_bytes(*four))
        .collect();
    drop(view);
    staging.unmap();
    out
}

/// A box of cells that fills the whole grid, with density rising by cell.
fn fill(solver: &mut GpuSolver, cells: usize) {
    let density: Vec<f32> = (0..cells).map(|index| (index % 97) as f32 / 97.0).collect();
    let temperature = vec![0.4f32; cells];
    let velocity = vec![[0.0f32; 3]; cells];
    let weight = vec![1.0f32; cells];
    let size = solver.grid().size;
    solver
        .inject_fields(&FieldSource {
            min: [0, 0, 0],
            size,
            density: &density,
            temperature: &temperature,
            velocity: &velocity,
            weight: &weight,
        })
        .expect("inject");
}

#[test]
fn a_slab_boundary_gives_the_same_density() {
    if !has_gpu() {
        println!("openember: GPU tests skipped, no Vulkan adapter found");
        return;
    }
    let cells = (SIZE * SIZE * SIZE) as u64;
    let gpu = headless().expect("adapter");
    // Two cells a slab, so every plane past the second crosses a boundary.
    let small = (SIZE as u64) * (SIZE as u64) * 2 * 24;
    let mut whole =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid()).expect("one slab solver");
    let mut split =
        GpuSolver::with_limit(gpu.device.clone(), gpu.queue.clone(), grid(), Some(small))
            .expect("split solver");
    assert!(split.inject_plan().count > 1, "the small limit must split");
    fill(&mut whole, cells as usize);
    fill(&mut split, cells as usize);
    let a = read_density(&whole, &gpu.device, &gpu.queue, cells);
    let b = read_density(&split, &gpu.device, &gpu.queue, cells);
    let mut worst = 0.0f32;
    for (x, y) in a.iter().zip(&b) {
        worst = worst.max((x - y).abs());
    }
    assert!(worst < 1.0e-3, "the slabs differ by {worst}");
}

#[test]
fn the_whole_grid_stays_the_same_cell_for_cell() {
    if !has_gpu() {
        println!("openember: GPU tests skipped, no Vulkan adapter found");
        return;
    }
    // The 128³ grid the artist can pick is one slab under the device limit, so
    // this compares the plain path against the same grid cut into many slabs.
    let grid = openember_core::Grid {
        size: [128, 128, 128],
        cell_size: 0.02,
    };
    let cells = 128u64 * 128 * 128;
    let gpu = headless().expect("adapter");
    let small = 128 * 128 * 4 * 24;
    let mut whole =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("one slab solver");
    let mut split = GpuSolver::with_limit(gpu.device.clone(), gpu.queue.clone(), grid, Some(small))
        .expect("split solver");
    assert!(split.inject_plan().count > 1, "the small limit must split");
    fill(&mut whole, cells as usize);
    fill(&mut split, cells as usize);
    let a = read_density(&whole, &gpu.device, &gpu.queue, cells);
    let b = read_density(&split, &gpu.device, &gpu.queue, cells);
    assert_eq!(a.len(), b.len());
    for (index, (x, y)) in a.iter().zip(&b).enumerate() {
        assert_eq!(x.to_bits(), y.to_bits(), "cell {index}: {x} against {y}");
    }
}
