//! The solver side of the state: seeding, rebuilding and resizing.

use openember_gpu::GpuSolver;
use openember_render::LookSettings;

use crate::app::{AppError, State};
use crate::graph_scene;
use crate::preset_source;

impl State {
    pub(crate) fn seed(&mut self) -> Result<u64, AppError> {
        if self.graph_emitters.is_empty() {
            return preset_source::seed(
                &mut self.solver,
                self.grid,
                self.ui.preset,
                &self.ui.sim,
                self.ui.resolution,
            );
        }
        let scene = graph_scene::GraphScene {
            emitters: &self.graph_emitters,
            timeline: &self.document.timeline,
            forces: &self.graph_forces,
            masks: &self.graph_mask_grids,
            force_scale: self.graph_force_scale,
            colliders: &self.graph_colliders,
        };
        graph_scene::seed(
            &mut self.solver,
            self.grid,
            &scene,
            &self.ui.sim,
            graph_scene::SEED_FRAMES,
        )
        .map_err(AppError::Simulation)?;
        Ok(graph_scene::SEED_FRAMES)
    }

    pub(crate) fn rebuild(&mut self) -> Result<(), AppError> {
        self.graph_emitters.clear();
        self.ui.sim = self.ui.preset.params();
        self.ui.render = self.ui.preset.render();
        self.ui.look = LookSettings::legacy();
        self.grid = self.ui.resolution.grid();
        self.solver = GpuSolver::new(self.device.clone(), self.queue.clone(), self.grid)
            .map_err(|err| AppError::Simulation(err.to_string()))?;
        let steps = self.seed()?;
        self.ui.frame = steps;
        self.ui.elapsed = steps as f64 * self.ui.sim.dt as f64;
        self.applied_resolution = self.ui.resolution;
        self.applied_preset = self.ui.preset;
        Ok(())
    }

    pub(crate) fn resize_grid(&mut self) -> Result<(), AppError> {
        self.grid = self.ui.resolution.grid();
        self.solver = GpuSolver::new(self.device.clone(), self.queue.clone(), self.grid)
            .map_err(|err| AppError::Simulation(err.to_string()))?;
        let steps = self.seed()?;
        self.ui.frame = steps;
        self.ui.elapsed = steps as f64 * self.ui.sim.dt as f64;
        self.applied_resolution = self.ui.resolution;
        self.applied_preset = self.ui.preset;
        Ok(())
    }
}
