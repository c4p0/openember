//! Solver step and frame timings, averaged over a short window.
//!
//! The numbers are measured, never estimated: a step is timed around the call
//! that runs the solver, and a frame is the wall time between two frames. The
//! mean covers the last [`WINDOW`] steps, so a single hitch does not change it.

use std::time::Instant;

/// Steps the mean and the maximum cover.
pub(crate) const WINDOW: usize = 30;

/// The rolling timing record.
#[derive(Debug)]
pub(crate) struct Timing {
    steps: [f32; WINDOW],
    next: usize,
    filled: usize,
    last_frame: Option<Instant>,
    frame_ms: f32,
    ui_ms: f32,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            steps: [0.0; WINDOW],
            next: 0,
            filled: 0,
            last_frame: None,
            frame_ms: 0.0,
            ui_ms: 0.0,
        }
    }
}

impl Timing {
    /// Adds one step time in milliseconds.
    pub(crate) fn record_step(&mut self, ms: f32) {
        if !ms.is_finite() || ms < 0.0 {
            return;
        }
        self.steps[self.next] = ms;
        self.next = (self.next + 1) % WINDOW;
        self.filled = (self.filled + 1).min(WINDOW);
    }

    /// Mean of the steps recorded so far, in milliseconds.
    pub(crate) fn mean_step_ms(&self) -> f32 {
        if self.filled == 0 {
            return 0.0;
        }
        let sum: f32 = self.steps[..self.filled].iter().sum();
        sum / self.filled as f32
    }

    /// Slowest of the steps recorded so far, in milliseconds.
    pub(crate) fn max_step_ms(&self) -> f32 {
        self.steps[..self.filled]
            .iter()
            .copied()
            .fold(0.0_f32, f32::max)
    }

    /// Steps recorded so far, at most [`WINDOW`]. The tests read it.
    #[allow(dead_code)]
    pub(crate) fn count(&self) -> usize {
        self.filled
    }

    /// Starts a new frame and returns the time since the previous one.
    pub(crate) fn tick_frame(&mut self) -> f32 {
        let now = Instant::now();
        if let Some(previous) = self.last_frame {
            let ms = now.duration_since(previous).as_secs_f32() * 1000.0;
            if ms.is_finite() {
                self.frame_ms = ms;
            }
        }
        self.last_frame = Some(now);
        self.frame_ms
    }

    /// Adds the time the panels took to draw this frame.
    pub(crate) fn record_ui(&mut self, ms: f32) {
        if ms.is_finite() && ms >= 0.0 {
            self.ui_ms = ms;
        }
    }

    /// Wall time of the last whole frame, in milliseconds.
    ///
    /// A frame holds at least the solver step and the panel draw, so the number
    /// never falls below either one; the measured period wins when it is
    /// larger, which is the case in a window.
    pub(crate) fn frame_ms(&self) -> f32 {
        self.frame_ms.max(self.mean_step_ms() + self.ui_ms)
    }

    /// Cells the solver visits per second at the current mean step time.
    pub(crate) fn cells_per_s(&self, cells: u64) -> f32 {
        let ms = self.mean_step_ms();
        if ms <= 0.0 {
            return 0.0;
        }
        cells as f32 * 1000.0 / ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mean_and_the_max_cover_the_last_thirty_steps() {
        let mut timing = Timing::default();
        assert_eq!(timing.mean_step_ms(), 0.0);
        for ms in 1..=40 {
            timing.record_step(ms as f32);
        }
        assert_eq!(timing.count(), WINDOW);
        // The window holds steps 11 to 40.
        assert!((timing.mean_step_ms() - 25.5).abs() < 0.01);
        assert_eq!(timing.max_step_ms(), 40.0);
    }

    #[test]
    fn cells_per_second_follows_the_step_time() {
        let mut timing = Timing::default();
        timing.record_step(10.0);
        // 64^3 cells in 10 ms is 26.2 million cells per second.
        let rate = timing.cells_per_s(64 * 64 * 64);
        assert!((rate - 26_214_400.0).abs() < 1.0);
        let mut slower = Timing::default();
        slower.record_step(40.0);
        assert!(slower.cells_per_s(64 * 64 * 64) < rate);
    }

    #[test]
    fn a_nonsense_time_is_ignored() {
        let mut timing = Timing::default();
        timing.record_step(f32::NAN);
        timing.record_step(-3.0);
        assert_eq!(timing.count(), 0);
    }
}
