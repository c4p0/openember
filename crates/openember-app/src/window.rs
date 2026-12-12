//! The winit window and its event loop.

use crate::app::{AppError, State};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

pub fn run() -> Result<(), AppError> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::default();
    event_loop.run_app(&mut app)?;
    match app.failure {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

#[derive(Default)]
struct App {
    state: Option<State>,
    failure: Option<AppError>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() || self.failure.is_some() {
            return;
        }
        match State::new(event_loop) {
            Ok(state) => {
                state.request_redraw();
                self.state = Some(state);
            }
            Err(err) => {
                self.failure = Some(err);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        let (Some(window), Some(winit)) = (state.window.clone(), state.egui_winit.as_mut()) else {
            return;
        };
        let response = winit.on_window_event(&window, &event);
        if response.repaint {
            state.request_redraw();
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gpu) = state.gpu.as_mut() {
                    gpu.resize(size.width, size.height);
                }
                state.size = [size.width.max(1), size.height.max(1)];
                state.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                if let Err(err) = state.render() {
                    self.failure = Some(err);
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }
}
