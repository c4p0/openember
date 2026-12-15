//! Stepping the solver, seeking, and applying keyframes to the live values.

use openember_core::Solver;

use crate::app::{AppError, State};
use crate::graph_scene;
use crate::preset_source;

impl State {
    pub(crate) fn step_once(&mut self) -> Result<(), AppError> {
        let started = std::time::Instant::now();
        if self.graph_emitters.is_empty() {
            preset_source::inject(
                &mut self.solver,
                self.ui.preset,
                self.ui.frame,
                self.grid,
                &self.ui.sim,
            );
            self.solver
                .step_device(&self.ui.sim)
                .map_err(|err| AppError::Simulation(err.to_string()))?;
        } else {
            let time = self.ui.elapsed as f32;
            // With two Simulation nodes each solver keeps only its own emitters.
            let split = crate::second_solver::second_simulation(&self.document.graph)
                .and_then(|_| crate::second_solver::first_simulation(&self.document.graph));
            let mine: Vec<openember_graph::EmitterSource> = match split {
                Some(sim) => crate::second_solver::emitters_for(
                    &self.document.graph,
                    sim,
                    &self.graph_emitters,
                ),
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
            graph_scene::step(
                &mut self.solver,
                self.grid,
                &scene,
                &self.ui.sim,
                time,
                self.ui.frame as f32,
            )
            .map_err(AppError::Simulation)?;
        }
        // The extra grids of the Simulation node step after the main grid, each
        // with its own cell size and time step.
        self.step_grids(self.ui.elapsed as f32, self.ui.frame as f32)
            .map_err(AppError::Simulation)?;
        // A second Simulation node runs on its own solver, one frame behind the
        // same clock: it is stepped after the first so both read the same time.
        self.step_second()?;
        self.ui.substeps = self.solver.last_substeps();
        self.ui.frame += 1;
        if self.ui.auto_orbit {
            self.ui.yaw = crate::camera::orbit_yaw(self.ui.frame);
        }
        self.ui.elapsed += self.ui.sim.dt as f64;
        // The sim work is submitted here, so wait for it before the clock stops.
        // Without this the sim showed as zero and its time fell into the render.
        let _ = self.device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        });
        self.timing
            .record_step(started.elapsed().as_secs_f32() * 1000.0);
        Ok(())
    }

    /// Writes every keyed value into the live values for the current frame.
    pub(crate) fn apply_keys(&mut self) {
        let timeline = self.document.timeline.clone();
        // The override state of a row decides what the timeline may write.
        self.tracker.set_states(&self.row_overrides);
        let mut tracker = std::mem::take(&mut self.tracker);
        crate::keyed_params::apply_tracked(
            &timeline,
            self.ui.frame as u32,
            &mut tracker,
            &mut self.ui.sim,
            &mut self.ui.render,
            &mut self.ui.look,
        );
        self.tracker = tracker;
        self.apply_collider_keys(&timeline);
        if crate::keyed_params::apply_force_keys(
            &timeline,
            self.ui.frame as u32,
            &mut self.document.graph,
        ) {
            self.refresh_forces();
        }
        // A modulator writes its value into the compiled copies, so the
        // document keeps the typed value and nothing drifts.
        crate::modulate::apply(
            &self.document.graph,
            self.ui.frame as f32,
            &mut self.graph_forces,
            &mut self.graph_emitters,
        );
        // Shape keys reach the solver through the compiled emitters, which read
        // the timeline again at every substep.
        openember_graph::shape_keys::apply(
            &mut self.document.graph,
            &timeline,
            self.ui.frame as f32,
        );
        // Particle keys write the node before the compiled copies are updated.
        crate::keyed_params::apply_particle_keys(
            &timeline,
            self.ui.frame as u32,
            &mut self.document.graph,
        );
        // Fuel, rate and temperature keys write the compiled emitters, so the
        // source changes without rebuilding the scene.
        crate::keyed_params::apply_emitter_keys(
            &timeline,
            self.ui.frame as u32,
            &self.document.graph,
            &mut self.graph_emitters,
        );
        // The blur radius and a light's strength are node values, so the key
        // writes the node and every reader sees the value of this frame.
        crate::keyed_params::apply_graph_keys(
            &timeline,
            self.ui.frame as u32,
            &mut self.document.graph,
        );
        // A routed MIDI channel writes its value last, so a drum hit is not
        // overwritten by a key on the same frame.
        let fps = self.document.timeline.fps;
        if crate::midi_route::apply(
            &mut self.document,
            self.ui.frame as u32,
            fps,
            &mut self.ui.sim,
            &mut self.graph_emitters,
        ) {
            self.refresh_forces();
        }
    }

    /// Recompiles the forces so a keyed force reaches the solver.
    fn refresh_forces(&mut self) {
        if let Ok(compiled) =
            crate::mesh_root::compile(&mut self.document, self.document_path.as_deref())
        {
            self.graph_forces = compiled.forces;
        }
        // The second Simulation node keeps its own force list, so a keyed force
        // wired to it reaches that solver and not the first one.
        self.refresh_second_physics();
    }

    /// Writes keyed collider values into the document and re-voxelises when any
    /// collider path has a key.
    fn apply_collider_keys(&mut self, timeline: &openember_graph::Timeline) {
        let at = self.ui.frame as f32;
        let mut touched = false;
        let ids: Vec<_> = crate::collider_gizmo::shapes(&self.document.graph)
            .into_iter()
            .map(|(node, _)| node)
            .collect();
        for id in ids {
            let Some(node) = self.document.graph.node_mut(id) else {
                continue;
            };
            let openember_graph::NodeKind::Collider(collider) = &mut node.kind else {
                continue;
            };
            for (path, _) in crate::keyed_params::COLLIDER {
                if let Some(value) = timeline.value(path, at)
                    && let Some(field) = crate::keyed_params::collider_field(collider, path)
                {
                    *field = value;
                    touched = true;
                }
            }
        }
        if touched {
            self.refresh_colliders();
        }
    }

    /// Moves to a frame, solving forward or from zero.
    pub(crate) fn seek(&mut self, target: u32) {
        let target = self.document.timeline.clamp(target as f32);
        self.ui.playing = false;
        self.timeline_ui.scrubbing = Some(target);
        let started = std::time::Instant::now();
        let result = match crate::timeline_seek::forward_steps(self.ui.frame, target) {
            Some(_) => self.step_to(target),
            None => self.reset_scene().and_then(|()| self.step_to(target)),
        };
        let seconds = started.elapsed().as_secs_f32();
        self.timeline_ui.scrubbing = None;
        self.timeline_ui.last_seek = (seconds > 1.0).then_some(seconds);
        if seconds > 1.0 {
            eprintln!("openember: scrub to frame {target} took {seconds:.2}s");
        }
        if let Err(error) = result {
            self.menu.message = Some(error.to_string());
        }
    }

    pub(crate) fn step_to(&mut self, target: u32) -> Result<(), AppError> {
        while self.ui.frame < u64::from(target) {
            self.step_once()?;
        }
        Ok(())
    }

    /// Rebuilds the scene from the document, so a backwards scrub starts at 0.
    pub(crate) fn reset_scene(&mut self) -> Result<(), AppError> {
        self.apply_graph().map_err(AppError::Simulation)?;
        let steps = self.seed()?;
        self.ui.frame = steps;
        self.ui.elapsed = steps as f64 * self.ui.sim.dt as f64;
        Ok(())
    }
}
