use std::sync::Arc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;

use crate::buffer::Instance;
use crate::render::Renderer;
use crate::sim::{self, Grid, Material};

const TICK_DT: Duration = Duration::from_nanos(33_333_333);

pub struct App {
    renderer: Option<Renderer>,
    close_requested: bool,
    grid: Grid,
    last_tick: Instant,
    accumulator: Duration,
}

impl Default for App {
    fn default() -> Self {
        Self {
            renderer: None,
            close_requested: false,
            grid: Grid::new(),
            last_tick: Instant::now(),
            accumulator: Duration::ZERO,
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

        // Seed a small initial pile of sand so settling is visible.
        for x in 28..36 {
            for z in 28..36 {
                for y in 48..56 {
                    self.grid.set(x, y, z, Material::Sand);
                }
            }
        }

        self.rebuild_instances();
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
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick);
        self.last_tick = now;
        self.accumulator += elapsed;
        if self.accumulator > Duration::from_secs(1) {
            self.accumulator = Duration::from_secs(1);
        }

        while self.accumulator >= TICK_DT {
            let changed = self.grid.tick();
            if changed {
                self.rebuild_instances();
            }
            self.accumulator -= TICK_DT;
        }

        if let Some(renderer) = &self.renderer {
            renderer.window().request_redraw();
        }
    }
}

impl App {
    fn rebuild_instances(&mut self) {
        let mut instances = Vec::new();
        for x in 0..sim::GRID_SIZE {
            for y in 0..sim::GRID_SIZE {
                for z in 0..sim::GRID_SIZE {
                    let m = self.grid.get(x, y, z);
                    let color = match m {
                        Material::Sand => glam::Vec4::new(0.85, 0.75, 0.25, 1.0),
                        Material::Stone => glam::Vec4::new(0.5, 0.5, 0.55, 1.0),
                        Material::Air => continue,
                    };
                    instances.push(Instance::new(
                        glam::Vec3::new(x as f32, y as f32, z as f32),
                        color,
                    ));
                }
            }
        }
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.set_instances(instances);
        }
    }
}

pub fn run() {
    let event_loop = EventLoop::new().expect("event loop");
    let app = App::default();
    event_loop.run_app(Box::new(app)).expect("run app");
}
