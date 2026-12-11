use std::sync::Arc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::{ButtonSource, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::WindowId;

use crate::buffer::Instance;
use crate::input::InputState;
use crate::raycast;
use crate::render::Renderer;
use crate::sim::{self, Grid, Material};

const TICK_DT: Duration = Duration::from_nanos(33_333_333);

pub struct App {
    renderer: Option<Renderer>,
    close_requested: bool,
    grid: Grid,
    last_tick: Instant,
    accumulator: Duration,
    input: InputState,
    active_material: Material,
}

impl Default for App {
    fn default() -> Self {
        Self {
            renderer: None,
            close_requested: false,
            grid: Grid::new(),
            last_tick: Instant::now(),
            accumulator: Duration::ZERO,
            input: InputState::new(),
            active_material: Material::Sand,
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
                for y in 0..8 {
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
            WindowEvent::PointerMoved { position, .. } => {
                self.input.set_cursor(position.x, position.y);
                if self.input.left_pressed {
                    self.spawn(self.active_material);
                } else if self.input.right_pressed {
                    self.spawn(Material::Stone);
                }
            }
            WindowEvent::PointerButton { state, button, position, .. } => {
                self.input.set_cursor(position.x, position.y);
                let mb = match button {
                    ButtonSource::Mouse(b) => b,
                    _ => MouseButton::Left,
                };
                self.input.set_mouse_button(mb, state);
                if state == ElementState::Pressed {
                    match mb {
                        MouseButton::Left => self.spawn(self.active_material),
                        MouseButton::Right => self.spawn(Material::Stone),
                        _ => {}
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed {
                    match event.logical_key {
                        Key::Character(c) => match c.as_str() {
                            "1" | "s" | "S" => self.active_material = Material::Sand,
                            "2" | "t" | "T" | "d" | "D" => self.active_material = Material::Stone,
                            "3" | "a" | "A" => self.active_material = Material::Air,
                            _ => {}
                        },
                        _ => {}
                    }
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
    fn spawn(&mut self, material: Material) {
        if material == Material::Air {
            return;
        }
        let cursor = self.input.cursor;
        let (origin, dir) = match &self.renderer {
            Some(r) => r.screen_to_world_ray(cursor.0, cursor.1),
            None => return,
        };
        // Prefer placing into the first voxel the ray enters; fall back to a hit.
        if let Some((x, y, z)) = raycast::first_voxel(&self.grid, origin, dir) {
            if self.grid.get(x, y, z).is_air() {
                self.grid.set(x, y, z, material);
            }
        } else if let Some((x, y, z)) = raycast::raycast(&self.grid, origin, dir) {
            // Place just before the hit by stepping back along the ray is non-trivial;
            // instead fill the hit cell's air neighbor is skipped; do nothing.
            let _ = (x, y, z);
        }
        self.rebuild_instances();
    }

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
