//! The timeline bar's requests: play, step, seek, loop and the curve editor.

use crate::app::State;

impl State {
    /// Carries out what the timeline bar asked for this frame.
    pub(crate) fn apply_timeline_actions(&mut self, actions: Vec<crate::timeline_bar::Action>) {
        for action in actions {
            match action {
                crate::timeline_bar::Action::Play => {
                    self.ui.playing = true;
                    self.cancel_seek();
                }
                crate::timeline_bar::Action::Pause => self.ui.playing = false,
                crate::timeline_bar::Action::Step(delta) => {
                    let target = self.ui.frame as i64 + i64::from(delta);
                    self.seek(target.max(0) as u32);
                }
                crate::timeline_bar::Action::Start => self.seek(self.document.timeline.start),
                crate::timeline_bar::Action::End => self.seek(self.document.timeline.end),
                crate::timeline_bar::Action::Seek(frame) => self.seek(frame),
                crate::timeline_bar::Action::Loop(on) => self.document.timeline.looping = on,
                crate::timeline_bar::Action::Curve => {
                    self.timeline_ui.curve_open = !self.timeline_ui.curve_open;
                }
                // The window handles this one before the actions arrive.
                crate::timeline_bar::Action::Maximize => {}
            }
        }
    }
}
