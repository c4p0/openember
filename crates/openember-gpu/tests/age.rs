//! The smoke age field: it grows with time and starts again at the emitter.
//!
//! The field lives on the device, so the test reads it back through a staging
//! buffer. When no adapter is present it prints `SKIP` and returns, the same
//! rule as `tests/inject.rs`.

mod common;

use common::{SIZE, grid, has_gpu, index, params};
use openember_gpu::{GpuSolver, headless};

/// Copies the age buffer of the current parity to the host.
fn read_age(solver: &GpuSolver, device: &wgpu::Device, queue: &wgpu::Queue) -> Vec<f32> {
    let cells = (SIZE * SIZE * SIZE) as u64;
    let bytes = cells * 4;
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("age readback"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("age copy"),
    });
    encoder.copy_buffer_to_buffer(solver.age_buffer(), 0, &staging, 0, bytes);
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
    receiver
        .recv()
        .expect("map result")
        .expect("mapped age buffer");
    let view = slice.get_mapped_range().expect("mapped range");
    let values: Vec<f32> = view
        .as_chunks::<4>()
        .0
        .iter()
        .map(|four| f32::from_ne_bytes(*four))
        .collect();
    drop(view);
    staging.unmap();
    values
}

#[test]
fn the_age_field_grows_and_starts_again_at_the_emitter() {
    if !has_gpu() {
        return;
    }
    let gpu = headless().expect("adapter");
    let device = gpu.device.clone();
    let queue = gpu.queue.clone();
    let mut solver = GpuSolver::new(gpu.device, gpu.queue, grid()).expect("solver");
    let mut p = params();
    // A warm, rising plume, so the smoke carries the field upward.
    p.buoyancy = 2.0;
    p.cooling = 0.0;

    solver.inject_plume(&p, 0.0);
    let at_emitter = index(SIZE / 2, 1, SIZE / 2);
    let above = index(SIZE / 2, 10, SIZE / 2);

    for _ in 0..120 {
        solver.step_device(&p).expect("step");
    }
    let first = read_age(&solver, &device, &queue);
    // The smoke at the top of the plume is older than the smoke at the base.
    assert!(
        first[above] > 0.05,
        "the field above the emitter should have grown, found {}",
        first[above]
    );
    assert!(
        first[at_emitter] < first[above],
        "the emitter cell {} should be younger than the plume above it {}",
        first[at_emitter],
        first[above]
    );

    for _ in 0..10 {
        solver.step_device(&p).expect("step");
    }
    let second = read_age(&solver, &device, &queue);
    assert!(
        second[above] > first[above],
        "the field should keep growing: {} then {}",
        first[above],
        second[above]
    );

    // New smoke resets the field where the emitter writes it.
    solver.inject_plume(&p, 0.0);
    let after_emit = read_age(&solver, &device, &queue);
    assert!(
        after_emit[at_emitter] < 1.0e-3,
        "the emitter cell should restart at zero, found {}",
        after_emit[at_emitter]
    );
    assert!(
        after_emit[above] > 0.05,
        "the plume above keeps its age, found {}",
        after_emit[above]
    );
}
