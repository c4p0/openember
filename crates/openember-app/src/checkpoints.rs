//! Frames of the running simulation kept in main memory.
//!
//! A frame can only be solved from the one before it, so without these a scrub
//! backwards starts again at the first frame. The app keeps the solver state
//! every so often while it steps, and a scrub goes on from the nearest one.
//!
//! The states only stand for the scene they were solved with. Any change to it
//! drops them all, and none is taken again until the scene starts over, because
//! a run that changed half way is not what the scene gives from its first frame.

use std::time::Instant;

use openember_core::{Grid, SimParams};
use openember_gpu::SolverState;
use openember_graph::{CompiledForce, EmitterSource, Graph, Timeline};
use openember_ui::ScenePreset;

use crate::app::{AppError, State};

/// Solver time between two saves, as a multiple of what the last one took. This
/// holds the cost of the saves near a twentieth of the run.
const SAVE_SPACING: f32 = 30.0;

/// Most main memory the states may take, whatever is free.
const MOST_BYTES: u64 = 8 << 30;

/// What they may take where the free memory cannot be read.
const FALLBACK_BYTES: u64 = 2 << 30;

/// One saved frame.
struct Saved<S> {
    frame: u64,
    elapsed: f64,
    bytes: u64,
    state: S,
}

/// The saved frames of one run, oldest first.
struct Track<S> {
    saved: Vec<Saved<S>>,
    budget: u64,
    /// Solver time to let pass before the next save, in milliseconds.
    spacing_ms: f32,
    /// Solver time since the last save.
    since_ms: f32,
    /// How much further apart the budget pushed the saves.
    thinned: f32,
}

impl<S> Track<S> {
    fn new(budget: u64) -> Self {
        Self {
            saved: Vec::new(),
            budget,
            spacing_ms: 0.0,
            since_ms: 0.0,
            thinned: 1.0,
        }
    }

    /// Counts a step that ended on `frame`. True when that frame is to be saved.
    fn stepped(&mut self, frame: u64, step_ms: f32, bytes: u64) -> bool {
        if self.saved.last().is_some_and(|last| frame <= last.frame) {
            return false;
        }
        self.since_ms += step_ms;
        // Two states must fit, or thinning them would leave none.
        self.since_ms >= self.spacing_ms && bytes.saturating_mul(2) <= self.budget
    }

    /// Keeps one frame. Over the budget every other one goes, and the next ones
    /// are taken twice as far apart, so the run stays covered from end to end.
    fn keep(&mut self, saved: Saved<S>, save_ms: f32) {
        self.spacing_ms = save_ms * SAVE_SPACING * self.thinned;
        self.since_ms = 0.0;
        self.saved.push(saved);
        while self.saved.len() > 1 && self.bytes() > self.budget {
            let mut index = 0;
            self.saved.retain(|_| {
                index += 1;
                index % 2 == 1
            });
            self.thinned *= 2.0;
            self.spacing_ms *= 2.0;
        }
    }

    fn bytes(&self) -> u64 {
        self.saved.iter().map(|saved| saved.bytes).sum()
    }

    /// The saved frame to go on from to reach `target`, when that is shorter
    /// than going on from `here`.
    fn nearest(&self, here: u64, target: u64) -> Option<&Saved<S>> {
        self.saved
            .iter()
            .rev()
            .find(|saved| saved.frame <= target)
            .filter(|saved| target < here || saved.frame > here)
    }
}

/// All that decides what a step gives, besides the state it starts from.
struct Inputs {
    preset: ScenePreset,
    grid: Grid,
    sim: SimParams,
    graph: Graph,
    timeline: Timeline,
    emitters: Vec<EmitterSource>,
    forces: Vec<CompiledForce>,
}

impl Inputs {
    fn of(app: &State) -> Self {
        Self {
            preset: app.ui.preset,
            grid: app.grid,
            sim: app.ui.sim,
            graph: app.document.graph.clone(),
            timeline: app.document.timeline.clone(),
            emitters: app.graph_emitters.clone(),
            forces: app.graph_forces.clone(),
        }
    }

    fn still_hold(&self, app: &State) -> bool {
        self.preset == app.ui.preset
            && self.grid == app.grid
            && self.sim == app.ui.sim
            && self.timeline == app.document.timeline
            && self.emitters == app.graph_emitters
            && self.forces == app.graph_forces
            && self.graph == app.document.graph
    }
}

/// The saved frames of the scene that is open.
#[derive(Default)]
pub(crate) enum Checkpoints {
    /// The scene has just started over; the next step begins a track.
    #[default]
    Fresh,
    /// The run so far has followed one scene.
    Tracking(Box<Run>),
    /// The scene changed during the run, so nothing is saved.
    Off,
}

/// A run and the scene it follows.
pub(crate) struct Run {
    inputs: Inputs,
    track: Track<SolverState>,
}

impl State {
    /// Drops the saved frames when the scene is not the one they were solved
    /// with, and begins a track on a scene that has just started.
    pub(crate) fn check_checkpoints(&mut self) {
        // The states hold one solver, and an extra grid keeps its own.
        if self.second.is_some() || !self.grids.extra.is_empty() {
            self.checkpoints = Checkpoints::Off;
            return;
        }
        match &self.checkpoints {
            Checkpoints::Fresh => {
                self.checkpoints = Checkpoints::Tracking(Box::new(Run {
                    inputs: Inputs::of(self),
                    track: Track::new(budget()),
                }));
                self.save_checkpoint(0.0);
            }
            Checkpoints::Tracking(run) if !run.inputs.still_hold(self) => {
                self.checkpoints = Checkpoints::Off;
            }
            _ => {}
        }
    }

    /// Saves the current frame when one is due after a step of `step_ms`.
    pub(crate) fn save_checkpoint(&mut self, step_ms: f32) {
        let bytes = self.solver.state_bytes();
        let (frame, elapsed) = (self.ui.frame, self.ui.elapsed);
        let Checkpoints::Tracking(run) = &mut self.checkpoints else {
            return;
        };
        if !run.track.stepped(frame, step_ms, bytes) {
            return;
        }
        let started = Instant::now();
        // A frame that cannot be read is not saved; a scrub then starts further
        // back, as it would without it.
        let Ok(state) = self.solver.save_state() else {
            return;
        };
        run.track.keep(
            Saved {
                frame,
                elapsed,
                bytes: state.bytes(),
                state,
            },
            started.elapsed().as_secs_f32() * 1000.0,
        );
    }

    /// Goes to the best frame to solve on from to reach `target`: a saved one,
    /// the current one, or the first when the target is behind them all.
    pub(crate) fn go_near(&mut self, target: u32) -> Result<(), AppError> {
        self.check_checkpoints();
        let target = u64::from(target);
        if let Checkpoints::Tracking(run) = &self.checkpoints
            && let Some(saved) = run.track.nearest(self.ui.frame, target)
        {
            self.solver
                .restore_state(&saved.state)
                .map_err(|error| AppError::Simulation(error.to_string()))?;
            self.ui.frame = saved.frame;
            self.ui.elapsed = saved.elapsed;
            self.ui.substeps = openember_core::Solver::last_substeps(&self.solver);
            if self.ui.auto_orbit {
                self.ui.yaw = crate::camera::orbit_yaw(self.ui.frame);
            }
            return Ok(());
        }
        if target < self.ui.frame {
            self.reset_scene()?;
        }
        Ok(())
    }
}

/// A quarter of the free main memory, up to [`MOST_BYTES`].
fn budget() -> u64 {
    std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|text| available(&text))
        .map_or(FALLBACK_BYTES, |bytes| (bytes / 4).min(MOST_BYTES))
}

/// Free memory in bytes, from the text of `/proc/meminfo`.
fn available(meminfo: &str) -> Option<u64> {
    let line = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemAvailable:"))?;
    let kilobytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kilobytes * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Steps a track to `last`, a step of 1 ms and a save of `save_ms` each.
    fn track(budget: u64, last: u64, save_ms: f32) -> Track<()> {
        let mut track = Track::new(budget);
        for frame in 1..=last {
            if track.stepped(frame, 1.0, 10) {
                track.keep(
                    Saved {
                        frame,
                        elapsed: 0.0,
                        bytes: 10,
                        state: (),
                    },
                    save_ms,
                );
            }
        }
        track
    }

    fn frames(track: &Track<()>) -> Vec<u64> {
        track.saved.iter().map(|saved| saved.frame).collect()
    }

    #[test]
    fn saves_stay_near_a_twentieth_of_the_run() {
        assert_eq!(frames(&track(1000, 100, 1.0)), vec![1, 31, 61, 91]);
    }

    #[test]
    fn a_full_track_is_thinned_and_still_covers_the_run() {
        let track = track(40, 400, 1.0);
        assert!(track.bytes() <= 40);
        let kept = frames(&track);
        assert_eq!(kept[0], 1);
        assert!(*kept.last().unwrap() > 200, "{kept:?}");
    }

    #[test]
    fn a_state_too_large_for_the_budget_is_never_saved() {
        assert!(frames(&track(19, 50, 1.0)).is_empty());
    }

    #[test]
    fn frames_solved_again_are_not_saved_again() {
        let mut track = track(1000, 100, 1.0);
        assert!(!track.stepped(50, 1000.0, 10));
        assert!(!track.stepped(91, 1000.0, 10));
        assert!(track.stepped(92, 1000.0, 10));
    }

    #[test]
    fn a_scrub_goes_on_from_the_nearest_frame() {
        let track = track(1000, 100, 1.0);
        let from = |here, target| track.nearest(here, target).map(|saved| saved.frame);
        // Backwards, and forwards past frames that were solved before.
        assert_eq!(from(100, 45), Some(31));
        assert_eq!(from(100, 31), Some(31));
        assert_eq!(from(5, 70), Some(61));
        // Nothing nearer than the current frame, or nothing at all.
        assert_eq!(from(95, 100), None);
        assert_eq!(from(38, 48), None);
        assert_eq!(from(100, 0), None);
    }

    #[test]
    fn the_free_memory_is_read() {
        let text = "MemTotal:  100 kB\nMemAvailable:     64 kB\n";
        assert_eq!(available(text), Some(65536));
        assert_eq!(available("MemTotal: 1 kB\n"), None);
    }
}

#[cfg(test)]
mod scrub_tests {
    use super::*;
    use crate::app::{Parts, ShotView};

    fn app() -> Option<State> {
        if std::env::var("OPENEMBER_GPU_TESTS").as_deref() != Ok("1") {
            eprintln!("skipped: set OPENEMBER_GPU_TESTS=1 to run on a device");
            return None;
        }
        let gpu = openember_gpu::headless().expect("a device");
        let parts = Parts {
            device: gpu.device,
            queue: gpu.queue,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            size: [320, 200],
            adapter_name: gpu.adapter_info.name,
            frame: None,
        };
        Some(State::new_headless(parts, ShotView::Viewport).expect("the app"))
    }

    fn density(app: &State) -> Vec<u32> {
        let volume = app.solver.read_volume().expect("a volume");
        volume.density.iter().map(|value| value.to_bits()).collect()
    }

    fn is_tracking(app: &State) -> bool {
        matches!(app.checkpoints, Checkpoints::Tracking(_))
    }

    /// A scene from the graph, so its emitters and forces run.
    fn open(app: &mut State) {
        let document = openember_graph::presets::graph_preset("vortex_plume").expect("the preset");
        app.open_document(document).expect("the scene");
    }

    #[test]
    fn a_scrub_back_shows_the_frame_that_was_played() {
        let Some(mut app) = app() else { return };
        open(&mut app);
        let start = app.document.timeline.start;
        app.step_to(start + 5).expect("the run");
        let played = density(&app);
        app.step_to(start + 30).expect("the run");
        app.seek(start + 5);
        assert_eq!(app.ui.frame, u64::from(start) + 5);
        assert!(density(&app) == played, "the frame is another picture");
        // The window spreads the same scrub over several frames.
        app.step_to(start + 30).expect("the run");
        app.seek_job = Some(crate::stepping::SeekJob::new(
            start + 5,
            app.ui.frame,
            Instant::now(),
        ));
        while app.advance_seek(crate::stepping::SEEK_FRAME_BUDGET) {}
        assert_eq!(app.ui.frame, u64::from(start) + 5);
        assert!(density(&app) == played, "the window shows another picture");
        assert!(is_tracking(&app));
    }

    #[test]
    fn a_scrub_after_a_change_starts_over() {
        let Some(mut app) = app() else { return };
        open(&mut app);
        let start = app.document.timeline.start;
        app.step_to(start + 5).expect("the run");
        app.ui.sim.buoyancy *= 2.0;
        app.step_to(start + 7).expect("the run");
        assert!(!is_tracking(&app));
        app.seek(start + 2);
        assert_eq!(app.ui.frame, u64::from(start) + 2);
        assert!(is_tracking(&app), "a new run is followed again");
    }

    #[test]
    fn a_scene_that_starts_over_keeps_its_emitters() {
        let Some(mut app) = app() else { return };
        open(&mut app);
        let emitters = app.graph_emitters.clone();
        let forces = app.graph_forces.clone();
        assert!(!emitters.is_empty() && !forces.is_empty());
        app.step_to(8).expect("the run");
        let played = density(&app);
        app.reset_scene().expect("a reset");
        assert!(app.graph_emitters == emitters);
        assert!(app.graph_forces == forces);
        app.step_to(8).expect("the run");
        assert!(density(&app) == played, "the reset gives another scene");
    }

    /// The cost of one scrub back, for `docs/PERFORMANCE.md`.
    #[test]
    #[ignore = "prints timings"]
    fn time_a_scrub_back() {
        let Some(mut app) = app() else { return };
        open(&mut app);
        let end = app.document.timeline.start + 200;
        app.document.timeline.end = app.document.timeline.end.max(end);
        for keep in [false, true] {
            app.reset_scene().expect("a reset");
            let started = Instant::now();
            for target in 1..=end {
                if !keep {
                    app.checkpoints = Checkpoints::Off;
                }
                app.step_to(target).expect("the run");
            }
            let played = started.elapsed().as_secs_f32() * 1000.0;
            if let Checkpoints::Tracking(run) = &app.checkpoints {
                let started = Instant::now();
                let _state = app.solver.save_state().expect("a state");
                println!(
                    "MiB one save takes {:.1} ms",
                    started.elapsed().as_secs_f32() * 1000.0
                );
                let started = Instant::now();
                let same = run.inputs.still_hold(&app);
                println!(
                    "MiB check {same} {:.4} ms",
                    started.elapsed().as_secs_f32() * 1000.0
                );
                let kept: Vec<u64> = run.track.saved.iter().map(|saved| saved.frame).collect();
                println!("{} MiB in {kept:?}", run.track.bytes() >> 20);
            }
            let mut total = 0.0;
            let mut worst = 0.0f32;
            let targets = [end - 1, end - 20, end - 60, end - 110, end - 160];
            for target in targets {
                app.step_to(end).expect("the run");
                if !keep {
                    app.checkpoints = Checkpoints::Off;
                }
                let started = Instant::now();
                app.seek(target);
                let took = started.elapsed().as_secs_f32() * 1000.0;
                total += took;
                worst = worst.max(took);
            }
            println!(
                "keep {keep}: {played:.0} ms to play {end} frames, back {:.0} ms, worst {worst:.0} ms",
                total / targets.len() as f32
            );
        }
    }
}
