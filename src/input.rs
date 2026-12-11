// Input state.

use winit::event::{ElementState, MouseButton};

/// Tracks pressed mouse buttons and cursor position.
#[derive(Clone, Copy, Debug, Default)]
pub struct InputState {
    pub left_pressed: bool,
    pub right_pressed: bool,
    pub middle_pressed: bool,
    pub cursor: (f64, f64),
}

impl InputState {
    /// Create a new empty input state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Update cursor position.
    pub fn set_cursor(&mut self, x: f64, y: f64) {
        self.cursor = (x, y);
    }

    /// Update a mouse button state.
    pub fn set_mouse_button(&mut self, button: MouseButton, state: ElementState) {
        let pressed = state == ElementState::Pressed;
        match button {
            MouseButton::Left => self.left_pressed = pressed,
            MouseButton::Right => self.right_pressed = pressed,
            MouseButton::Middle => self.middle_pressed = pressed,
            _ => {}
        }
    }
}
