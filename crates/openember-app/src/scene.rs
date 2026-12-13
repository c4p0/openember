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
        let split = crate::second_solver::second_simulation(&self.document.graph)
            .and_then(|_| crate::second_solver::first_simulation(&self.document.graph));
        let mine: Vec<openember_graph::EmitterSource> = match split {
            Some(sim) => {
                crate::second_solver::emitters_for(&self.document.graph, sim, &self.graph_emitters)
            }
            None => self.graph_emitters.clone(),
        };
        let scene = graph_scene::GraphScene {
            emitters: &mine,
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
        self.upload_volume_import()?;
        let steps = self.seed()?;
        self.rebuild_second()?;
        self.ui.frame = steps;
        self.ui.elapsed = steps as f64 * self.ui.sim.dt as f64;
        self.applied_resolution = self.ui.resolution;
        self.applied_preset = self.ui.preset;
        Ok(())
    }

    /// Writes an imported volume file into the box before the first step.
    ///
    /// The file is placed by its own scale and offset, and cells below the
    /// node's threshold stay clear, so a thin floor of noise does not fill the
    /// box. A scene with no volume import does nothing here.
    fn upload_volume_import(&mut self) -> Result<(), AppError> {
        let root = crate::mesh_root::root_for(self.document_path.as_deref());
        let Some(seed) = crate::import_files::volume_seed(&self.document, &root) else {
            return Ok(());
        };
        let mut density = vec![0.0f32; self.grid.cell_count()];
        if !crate::import_files::seed_density(&seed, self.grid, &mut density) {
            return Ok(());
        }
        self.solver
            .upload_fuel(&density)
            .map_err(|error| AppError::Simulation(error.to_string()))
    }

    pub(crate) fn resize_grid(&mut self) -> Result<(), AppError> {
        self.grid = self.ui.resolution.grid();
        self.solver = GpuSolver::new(self.device.clone(), self.queue.clone(), self.grid)
            .map_err(|err| AppError::Simulation(err.to_string()))?;
        self.upload_volume_import()?;
        let steps = self.seed()?;
        self.rebuild_second()?;
        self.ui.frame = steps;
        self.ui.elapsed = steps as f64 * self.ui.sim.dt as f64;
        self.applied_resolution = self.ui.resolution;
        self.applied_preset = self.ui.preset;
        Ok(())
    }
}
