// Input state.

use winit::event::{ElementState, MouseButton};

/// Tracks pressed mouse buttons and cursor position.
#[derive(Clone, Copy, Debug, Default)]
pub struct InputState {
    /// Whether the left mouse button is currently pressed.
    pub left_pressed: bool,
    /// Whether the right mouse button is currently pressed.
    pub right_pressed: bool,
    /// Last known cursor position in window pixels.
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
            _ => {}
        }
    }
}
