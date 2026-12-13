//! The second solver, for a graph with two Simulation nodes.
//!
//! The first Simulation node keeps the solver the app has always had. A second
//! Simulation node gets a solver of its own, with only the emitters that link
//! into it, so a Blend node can put two separate plumes side by side.

use openember_gpu::GpuSolver;
use openember_graph::{EmitterSource, Graph, NodeId, NodeKind, Pin, PinKind, PinRef};

/// The emitters that feed a second Simulation node, compiled on their own.
/// The graph's compiled list only walks the first Simulation node.
fn compiled_emitters(state: &State, sim: NodeId) -> Vec<EmitterSource> {
    openember_graph::emitters_for(&state.document.graph, sim, state.document_path.as_deref())
}

use crate::app::{AppError, State};
use crate::graph_scene;

/// The second Simulation node, when the graph has two. The first one in the
/// node order keeps the main solver.
pub(crate) fn second_simulation(graph: &Graph) -> Option<NodeId> {
    graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .nth(1)
        .map(|node| node.id)
}

/// The first Simulation node, when the graph has one.
pub(crate) fn first_simulation(graph: &Graph) -> Option<NodeId> {
    graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id)
}

/// The emitters that link into `sim`, from the whole compiled list.
pub(crate) fn emitters_for(
    graph: &Graph,
    sim: NodeId,
    all: &[EmitterSource],
) -> Vec<EmitterSource> {
    let feeds = PinRef {
        node: sim,
        pin: Pin::input(PinKind::Emitter),
    };
    let wired: Vec<NodeId> = graph
        .links_into(feeds)
        .into_iter()
        .map(|link| link.from.node)
        .collect();
    all.iter()
        .filter(|source| wired.contains(&source.node))
        .cloned()
        .collect()
}

impl State {
    /// Builds or drops the second solver to match the graph, and seeds it.
    pub(crate) fn rebuild_second(&mut self) -> Result<(), AppError> {
        let Some(sim) = second_simulation(&self.document.graph) else {
            self.second = None;
            return Ok(());
        };
        let emitters = compiled_emitters(self, sim);
        self.second = Some(
            GpuSolver::new(self.device.clone(), self.queue.clone(), self.grid)
                .map_err(|error| AppError::Simulation(error.to_string()))?,
        );
        if emitters.is_empty() {
            return Ok(());
        }
        let scene = graph_scene::GraphScene {
            emitters: &emitters,
            timeline: &self.document.timeline,
            forces: &self.graph_forces,
            masks: &self.graph_mask_grids,
            force_scale: self.graph_force_scale,
            colliders: &self.graph_colliders,
        };
        let seeded = self.second.as_mut().map(|solver| {
            graph_scene::seed(
                solver,
                self.grid,
                &scene,
                &self.ui.sim,
                graph_scene::SEED_FRAMES,
            )
        });
        match seeded {
            Some(Err(error)) => Err(AppError::Simulation(error)),
            _ => Ok(()),
        }
    }

    /// Steps the second solver by one frame with the same clock and forces.
    pub(crate) fn step_second(&mut self) -> Result<(), AppError> {
        let Some(sim) = second_simulation(&self.document.graph) else {
            self.second = None;
            return Ok(());
        };
        if self.second.is_none() {
            return Ok(());
        }
        let emitters = compiled_emitters(self, sim);
        if emitters.is_empty() {
            return Ok(());
        }
        let time = self.ui.elapsed as f32;
        let frame = self.ui.frame as f32;
        let scene = graph_scene::GraphScene {
            emitters: &emitters,
            timeline: &self.document.timeline,
            forces: &self.graph_forces,
            masks: &self.graph_mask_grids,
            force_scale: self.graph_force_scale,
            colliders: &self.graph_colliders,
        };
        let stepped = self
            .second
            .as_mut()
            .map(|solver| graph_scene::step(solver, self.grid, &scene, &self.ui.sim, time, frame));
        match stepped {
            Some(Err(error)) => Err(AppError::Simulation(error)),
            _ => Ok(()),
        }
    }
}
