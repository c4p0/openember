//! Frame statistics and the adaptive quality rule.
//!
//! Every number here is measured: the sim, the volume processing and the render
//! are timed around their own calls, and the worst frame is the slowest of the
//! last [`WORST_WINDOW`] frames. The formatter prints whole milliseconds.

use serde::{Deserialize, Serialize};

/// Frames the worst-frame figure covers.
pub(crate) const WORST_WINDOW: usize = 120;

/// A frame over this many milliseconds counts as slow.
pub(crate) const SLOW_MS: f32 = 20.0;

/// A frame under this many milliseconds counts as fast.
pub(crate) const FAST_MS: f32 = 8.0;

/// Balanced: seconds over the slow line before one notch comes off.
pub(crate) const BALANCED_SLOW_S: f32 = 1.0;

/// Balanced: seconds under the fast line before one notch goes back.
pub(crate) const BALANCED_FAST_S: f32 = 3.0;

/// Aggressive: seconds over the slow line before a notch comes off.
pub(crate) const AGGRESSIVE_SLOW_S: f32 = 0.5;

/// Aggressive: seconds under the fast line before a notch goes back.
pub(crate) const AGGRESSIVE_FAST_S: f32 = 1.5;

/// Notches the picked quality is worth. Three is the picked setting.
pub(crate) const TOP_NOTCH: u8 = 3;

/// The floor: the lowest notch the rule may drop to.
pub(crate) const FLOOR_NOTCH: u8 = 0;

/// How the adaptive rule treats the frame time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityMode {
    /// Never change a thing.
    #[default]
    Off,
    /// Slow for a second drops a notch, fast for three returns one.
    Balanced,
    /// The same with shorter windows.
    Aggressive,
}

impl QualityMode {
    /// Every mode, in the order the row shows them.
    #[allow(dead_code)]
    pub const ALL: [QualityMode; 3] = [Self::Off, Self::Balanced, Self::Aggressive];

    /// The label of the mode.
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Balanced => "Balanced",
            Self::Aggressive => "Aggressive",
        }
    }

    /// Seconds over the slow line before a notch comes off.
    fn slow_window(self) -> f32 {
        match self {
            Self::Off => f32::INFINITY,
            Self::Balanced => BALANCED_SLOW_S,
            Self::Aggressive => AGGRESSIVE_SLOW_S,
        }
    }

    /// Seconds under the fast line before a notch goes back.
    fn fast_window(self) -> f32 {
        match self {
            Self::Off => f32::INFINITY,
            Self::Balanced => BALANCED_FAST_S,
            Self::Aggressive => AGGRESSIVE_FAST_S,
        }
    }
}

/// One notch down, none, or one back up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adjust {
    /// Nothing changed.
    Hold,
    /// One notch came off.
    Down,
    /// One notch went back.
    Up,
}

/// The adaptive quality rule: a level between the floor and [`TOP_NOTCH`].
#[derive(Clone, Copy, Debug)]
pub struct Adaptive {
    mode: QualityMode,
    notch: u8,
    slow_s: f32,
    fast_s: f32,
}

impl Default for Adaptive {
    fn default() -> Self {
        Self {
            mode: QualityMode::default(),
            notch: TOP_NOTCH,
            slow_s: 0.0,
            fast_s: 0.0,
        }
    }
}

impl Adaptive {
    /// The current mode.
    pub fn mode(&self) -> QualityMode {
        self.mode
    }

    /// The notch the rule has settled on.
    pub fn notch(&self) -> u8 {
        self.notch
    }

    /// True when the rule took a notch off the picked setting.
    pub fn lowered(&self) -> bool {
        self.notch < TOP_NOTCH
    }

    /// Picks a mode; the notch goes back to the top so a new mode starts clean.
    #[allow(dead_code)]
    pub fn set_mode(&mut self, mode: QualityMode) {
        if mode != self.mode {
            self.mode = mode;
            self.notch = TOP_NOTCH;
            self.slow_s = 0.0;
            self.fast_s = 0.0;
        }
    }

    /// Feeds one frame time in milliseconds and returns what it changed.
    pub fn update(&mut self, frame_ms: f32) -> Adjust {
        if self.mode == QualityMode::Off || !frame_ms.is_finite() {
            return Adjust::Hold;
        }
        let dt = (frame_ms / 1000.0).max(0.0);
        if frame_ms > SLOW_MS {
            self.slow_s += dt;
            self.fast_s = 0.0;
        } else if frame_ms < FAST_MS {
            self.fast_s += dt;
            self.slow_s = 0.0;
        } else {
            self.slow_s = 0.0;
            self.fast_s = 0.0;
        }
        if self.slow_s >= self.mode.slow_window() && self.notch > FLOOR_NOTCH {
            self.notch -= 1;
            self.slow_s = 0.0;
            return Adjust::Down;
        }
        if self.fast_s >= self.mode.fast_window() && self.notch < TOP_NOTCH {
            self.notch += 1;
            self.fast_s = 0.0;
            return Adjust::Up;
        }
        Adjust::Hold
    }
}

/// How much of the picked march detail a notch keeps.
///
/// The detail multiplies the primary raymarch steps, so a lower notch walks the
/// volume less finely. The picked setting keeps all of it.
pub(crate) fn detail_scale(notch: u8) -> f32 {
    match notch {
        3 => 1.0,
        2 => 0.85,
        1 => 0.7,
        _ => 0.55,
    }
}

/// The measured frame figures.
#[derive(Debug)]
pub struct Stats {
    sim_ms: f32,
    volume_ms: f32,
    render_ms: f32,
    worst: [f32; WORST_WINDOW],
    next: usize,
    filled: usize,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            sim_ms: 0.0,
            volume_ms: 0.0,
            render_ms: 0.0,
            worst: [0.0; WORST_WINDOW],
            next: 0,
            filled: 0,
        }
    }
}

impl Stats {
    /// Records one frame, split into its three phases.
    pub fn record(&mut self, sim_ms: f32, volume_ms: f32, render_ms: f32) {
        if !sim_ms.is_finite() || !volume_ms.is_finite() || !render_ms.is_finite() {
            return;
        }
        self.sim_ms = sim_ms.max(0.0);
        self.volume_ms = volume_ms.max(0.0);
        self.render_ms = render_ms.max(0.0);
        let whole = self.sim_ms + self.volume_ms + self.render_ms;
        self.worst[self.next] = whole;
        self.next = (self.next + 1) % WORST_WINDOW;
        self.filled = (self.filled + 1).min(WORST_WINDOW);
    }

    /// Closes a frame with its whole wall time.
    ///
    /// The render figure takes what the sim and the volume did not use, so the
    /// row covers the encode, the submit and the wait for the GPU.
    pub fn finish_frame(&mut self, frame_ms: f32) {
        if !frame_ms.is_finite() {
            return;
        }
        let rest = (frame_ms - self.sim_ms - self.volume_ms).max(0.0);
        self.record(self.sim_ms, self.volume_ms, rest);
    }

    /// The sim time of the last frame.
    #[allow(dead_code)]
    pub fn sim_ms(&self) -> f32 {
        self.sim_ms
    }

    /// The volume processing time of the last frame.
    #[allow(dead_code)]
    pub fn volume_ms(&self) -> f32 {
        self.volume_ms
    }

    /// The render time of the last frame.
    #[allow(dead_code)]
    pub fn render_ms(&self) -> f32 {
        self.render_ms
    }

    /// The whole frame time of the last frame.
    pub fn frame_ms(&self) -> f32 {
        self.sim_ms + self.volume_ms + self.render_ms
    }

    /// Frames per second at the last frame time.
    pub fn fps(&self) -> f32 {
        let ms = self.frame_ms();
        if ms <= 0.0 {
            return 0.0;
        }
        1000.0 / ms
    }

    /// The slowest whole frame of the last [`WORST_WINDOW`].
    pub fn worst_ms(&self) -> f32 {
        self.worst[..self.filled]
            .iter()
            .copied()
            .fold(0.0_f32, f32::max)
    }

    /// The rows the overlay prints, one line each.
    pub fn lines(&self, grid: u32, particles: usize, gpu_bytes: u64, note: &str) -> Vec<String> {
        let mut lines = vec![
            format!(
                "{} fps  {} ms frame",
                self.fps().round() as u32,
                whole(self.frame_ms())
            ),
            format!(
                "Sim {} ms  Volume {} ms  Render {} ms",
                whole(self.sim_ms),
                whole(self.volume_ms),
                whole(self.render_ms)
            ),
            format!("Grid {grid}³  {particles} particles"),
            format!(
                "{} MB for the sim  worst {} ms",
                megs(gpu_bytes),
                whole(self.worst_ms())
            ),
        ];
        if !note.is_empty() {
            lines.push(note.to_string());
        }
        lines
    }
}

/// A time in whole milliseconds.
fn whole(ms: f32) -> String {
    format!("{}", ms.round().max(0.0) as u64)
}

/// Bytes as whole megabytes.
fn megs(bytes: u64) -> u64 {
    bytes / (1024 * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overlay_prints_whole_milliseconds() {
        let mut stats = Stats::default();
        stats.record(12.4, 3.6, 8.1);
        let lines = stats.lines(512, 40, 8 * 1024 * 1024, "");
        assert!(
            lines
                .iter()
                .any(|line| line == "Sim 12 ms  Volume 4 ms  Render 8 ms"),
            "{lines:?}"
        );
        assert!(lines[0].ends_with("24 ms frame"), "{lines:?}");
        assert!(!lines[1].contains('.'), "no fractions: {lines:?}");
    }

    #[test]
    fn balanced_drops_one_notch_after_a_second_of_slow_frames_and_recovers_after_three_fast_ones() {
        let mut rule = Adaptive::default();
        rule.set_mode(QualityMode::Balanced);
        // Frames of 25 ms: a second is forty of them.
        let mut dropped_at = None;
        for frame in 0..120 {
            if rule.update(25.0) == Adjust::Down {
                dropped_at = Some(frame);
                break;
            }
        }
        let dropped_at = dropped_at.expect("balanced drops after a second");
        assert!(
            (38..=41).contains(&dropped_at),
            "dropped at frame {dropped_at}"
        );
        assert_eq!(rule.notch(), TOP_NOTCH - 1);
        // Fast frames of 5 ms: three seconds is six hundred of them, so a
        // shorter spell holds the notch where it is.
        for _ in 0..500 {
            assert_eq!(rule.update(5.0), Adjust::Hold);
        }
        assert_eq!(rule.notch(), TOP_NOTCH - 1);
        let mut raised_at = None;
        for frame in 0..300 {
            if rule.update(5.0) == Adjust::Up {
                raised_at = Some(frame);
                break;
            }
        }
        let raised_at = raised_at.expect("balanced recovers after three seconds");
        assert!(
            (90..=101).contains(&raised_at),
            "raised at frame {raised_at}"
        );
        assert_eq!(rule.notch(), TOP_NOTCH);
    }

    #[test]
    fn the_rule_never_drops_below_the_floor() {
        let mut rule = Adaptive::default();
        rule.set_mode(QualityMode::Aggressive);
        for _ in 0..1000 {
            rule.update(200.0);
        }
        assert_eq!(rule.notch(), FLOOR_NOTCH, "no notch under the floor");
        assert!(rule.lowered());
    }

    #[test]
    fn off_never_changes_a_thing() {
        let mut rule = Adaptive::default();
        rule.set_mode(QualityMode::Off);
        for _ in 0..1000 {
            assert_eq!(rule.update(500.0), Adjust::Hold);
        }
        for _ in 0..1000 {
            assert_eq!(rule.update(1.0), Adjust::Hold);
        }
        assert_eq!(rule.notch(), TOP_NOTCH);
        assert!(!rule.lowered());
    }

    #[test]
    fn a_lower_notch_walks_less_finely() {
        assert_eq!(detail_scale(TOP_NOTCH), 1.0);
        let mut last = 1.0;
        for notch in (0..TOP_NOTCH).rev() {
            let scale = detail_scale(notch);
            assert!(scale < last, "notch {notch} keeps {scale}");
            last = scale;
        }
    }

    #[test]
    fn aggressive_drops_sooner_than_balanced() {
        let mut fast = Adaptive::default();
        fast.set_mode(QualityMode::Aggressive);
        let mut slow = Adaptive::default();
        slow.set_mode(QualityMode::Balanced);
        let mut aggressive_at = None;
        let mut balanced_at = None;
        for step in 0..120 {
            if fast.update(25.0) == Adjust::Down && aggressive_at.is_none() {
                aggressive_at = Some(step);
            }
            if slow.update(25.0) == Adjust::Down && balanced_at.is_none() {
                balanced_at = Some(step);
            }
        }
        let aggressive_at = aggressive_at.expect("aggressive drops");
        let balanced_at = balanced_at.expect("balanced drops");
        assert!(
            aggressive_at < balanced_at,
            "{aggressive_at} vs {balanced_at}"
        );
    }
}
