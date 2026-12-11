use std::sync::Arc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::{ButtonSource, ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::WindowId;

use crate::buffer::Instance;
use crate::camera::Camera;
use glam::Vec3;
use crate::input::InputState;
use crate::raycast;
use crate::render::Renderer;
use crate::sim::{self, Grid, Material};

const TICK_DT: Duration = Duration::from_nanos(33_333_333);

pub struct App {
    renderer: Option<Renderer>,
    close_requested: bool,
    grid: Grid,
    camera: Camera,
    dirty: bool,
    instances: Vec<Instance>,
    last_tick: Instant,
    accumulator: Duration,
    input: InputState,
    active_material: Material,
}

impl Default for App {
    fn default() -> Self {
        let mut camera = Camera::default();
        camera.target = Vec3::new(32.0, 32.0, 32.0);
        camera.eye = camera.target + Vec3::new(80.0, 80.0, 80.0);
        camera.zfar = 500.0;
        camera.aspect = 16.0 / 9.0;
        Self {
            renderer: None,
            close_requested: false,
            grid: Grid::new(),
            camera,
            dirty: false,
            instances: Vec::new(),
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

        self.dirty = true;
        self.rebuild_instances();
        if let Some(r) = self.renderer.as_mut() { r.set_camera(&self.camera); }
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
                    if size.height > 0 {
                        self.camera.aspect = size.width as f32 / size.height as f32;
                    }
                    renderer.set_camera(&self.camera);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.set_camera(&self.camera);
                    renderer.render();
                }
            }
            WindowEvent::PointerMoved { position, .. } => {
                let prev = self.input.cursor;
                if self.input.middle_pressed {
                    let dx = (position.x - prev.0) as f32;
                    let dy = (position.y - prev.1) as f32;
                    self.camera.drag(dx, dy);
                }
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
                            _ => {}
                        },
                        _ => {}
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                    _ => 0.0,
                };
                self.camera.scroll(d * 5.0);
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
                self.dirty = true;
            }
            self.accumulator -= TICK_DT;
        }
        if self.dirty {
            self.rebuild_instances();
            self.dirty = false;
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
        let top_full = (0..sim::GRID_SIZE).all(|x| {
            (0..sim::GRID_SIZE).all(|z| !self.grid.get(x, sim::GRID_SIZE - 1, z).is_air())
        });
        if top_full {
            return;
        }
        let cursor = self.input.cursor;
        let (origin, dir) = match &self.renderer {
            Some(r) => r.screen_to_world_ray(cursor.0, cursor.1),
            None => return,
        };
        if let Some((x, y, z)) = raycast::last_empty(&self.grid, origin, dir) {
            self.grid.set(x, y, z, material);
            self.dirty = true;
        }
    }

    fn rebuild_instances(&mut self) {
        self.instances.clear();
        for x in 0..sim::GRID_SIZE {
            for y in 0..sim::GRID_SIZE {
                for z in 0..sim::GRID_SIZE {
                    let m = self.grid.get(x, y, z);
                    let color = match m {
                        Material::Sand => glam::Vec4::new(0.85, 0.75, 0.25, 1.0),
                        Material::Stone => glam::Vec4::new(0.5, 0.5, 0.55, 1.0),
                        Material::Air => continue,
                    };
                    self.instances.push(Instance::new(
                        glam::Vec3::new(x as f32, y as f32, z as f32),
                        color,
                    ));
                }
            }
        }
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.set_instances(&self.instances);
        }
    }
}

pub fn run() {
    use winit::event_loop::EventLoop;
    let event_loop = EventLoop::new().expect("event loop");
    let app = App::default();
    event_loop.run_app(Box::new(app)).expect("run app");
}
