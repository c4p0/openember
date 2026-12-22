//! The whole state of a solver, kept in main memory.
//!
//! Only seven fields and a few numbers carry over from one step to the next;
//! the pressure, the curl and the scratch fields are made again by every step.
//! A state put back gives the same steps as the run it was taken from, so a
//! timeline can go back to a frame without solving it again.

use std::sync::mpsc;

use openember_core::SimError;

use super::{FieldList, GpuError, GpuSolver};

/// Fields a step reads from the step before it.
const FIELDS: usize = 7;

/// One moment of a solver, as [`GpuSolver::save_state`] took it.
pub struct SolverState {
    size: [u32; 3],
    /// Every field of one slab after another. These are readback buffers, so
    /// they are main memory the device copies into; keeping them as they are
    /// saves a second copy, which would cost more than the first.
    slabs: Vec<[wgpu::Buffer; FIELDS]>,
    emit_noise: f32,
    emit_heat: f32,
    emit_radius: f32,
    emit_origin: [f32; 4],
    emit_phase: u32,
    time: f32,
    last_substeps: u32,
}

impl SolverState {
    /// Main memory this state takes.
    pub fn bytes(&self) -> u64 {
        self.slabs
            .iter()
            .flatten()
            .map(|buffer| buffer.size())
            .sum()
    }
}

impl GpuSolver {
    /// Main memory one state of this solver takes.
    pub fn state_bytes(&self) -> u64 {
        u64::from(self.cells) * 4 * FIELDS as u64
    }

    fn state_fields(&self) -> [&FieldList; FIELDS] {
        let velocity = &self.buffers.velocity;
        let scalars = &self.buffers.scalars;
        [
            &velocity.x,
            &velocity.y,
            &velocity.z,
            &scalars.density,
            &scalars.temperature,
            &scalars.fuel,
            &scalars.age,
        ]
    }

    /// Copies the state between two steps into main memory.
    pub fn save_state(&self) -> Result<SolverState, GpuError> {
        let live = self.state_fields();
        let plan = live[0].slabs();
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("state copy"),
            });
        let slabs = super::within_memory(&self.device, self.grid.size, || {
            (0..plan.count)
                .map(|index| {
                    let bytes = plan.range(index, u64::from(self.cells)).1 * 4;
                    live.map(|field| {
                        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                            label: Some("saved state"),
                            size: bytes,
                            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                            mapped_at_creation: false,
                        });
                        encoder.copy_buffer_to_buffer(field.slab(index), 0, &buffer, 0, bytes);
                        buffer
                    })
                })
                .collect()
        })?;
        let submission = self.queue.submit(Some(encoder.finish()));
        self.wait(submission)?;
        Ok(SolverState {
            size: self.grid.size,
            slabs,
            emit_noise: self.emit_noise,
            emit_heat: self.emit_heat,
            emit_radius: self.emit_radius,
            emit_origin: self.emit_origin,
            emit_phase: self.emit_phase,
            time: self.time,
            last_substeps: self.last_substeps,
        })
    }

    /// Goes back to a saved state, textures included. The state must come from
    /// this solver, or from one of the same grid on the same device.
    pub fn restore_state(&mut self, state: &SolverState) -> Result<(), SimError> {
        let live = self.state_fields();
        if state.size != self.grid.size || state.slabs.len() != live[0].slabs().count as usize {
            return Err(SimError::DimensionMismatch {
                expected: self.cells as usize,
                found: state.size.iter().map(|&side| side as usize).product(),
            });
        }
        let failed = |error: String| SimError::Backend(error);
        let (sender, receiver) = mpsc::channel();
        for buffer in state.slabs.iter().flatten() {
            let sender = sender.clone();
            buffer
                .slice(..)
                .map_async(wgpu::MapMode::Read, move |result| {
                    let _ = sender.send(result);
                });
        }
        drop(sender);
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|error| failed(error.to_string()))?;
        let mapped: Result<(), _> = receiver.iter().collect();
        let written = mapped
            .map_err(|error| failed(error.to_string()))
            .and_then(|()| {
                for (index, slab) in state.slabs.iter().enumerate() {
                    for (field, saved) in live.iter().zip(slab) {
                        let view = saved
                            .slice(..)
                            .get_mapped_range()
                            .map_err(|error| failed(error.to_string()))?;
                        self.queue.write_buffer(field.slab(index as u32), 0, &view);
                    }
                }
                Ok(())
            });
        for buffer in state.slabs.iter().flatten() {
            buffer.unmap();
        }
        written?;
        self.emit_noise = state.emit_noise;
        self.emit_heat = state.emit_heat;
        self.emit_radius = state.emit_radius;
        self.emit_origin = state.emit_origin;
        self.emit_phase = state.emit_phase;
        self.time = state.time;
        self.last_substeps = state.last_substeps;
        self.sanitized = false;
        self.show_fields()
    }
}
