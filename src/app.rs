use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;

use crate::render::Renderer;

pub struct App {
    renderer: Option<Renderer>,
    close_requested: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            renderer: None,
            close_requested: false,
        }
    }
}

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        let window_box = event_loop
            .create_window(winit::window::WindowAttributes::default().with_title("voxel-sand"))
            .expect("create window");
        let window: Arc<dyn winit::window::Window> = Arc::from(window_box);

        let renderer = Renderer::new(window);
        self.renderer = Some(renderer);
    }

    fn window_event(
        &mut self,
        event_loop: &dyn ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                self.close_requested = true;
            }
            WindowEvent::SurfaceResized(size) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.render();
                }
            }
            _ => {}
        }

        if self.close_requested {
            event_loop.exit();
        }
    }

    fn about_to_wait(&mut self, _event_loop: &dyn ActiveEventLoop) {
        if let Some(renderer) = &self.renderer {
            renderer.window().request_redraw();
        }
    }
}

impl App {
    // helper accessor not strictly needed
}

pub fn run() {
    let event_loop = EventLoop::new().expect("event loop");
    let app = App::default();
    event_loop.run_app(Box::new(app)).expect("run app");
}
