// Camera and perspective projection.

use glam::{Mat4, Vec3};

/// A camera with eye/target/up and perspective projection parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Camera position in world space.
    pub eye: Vec3,
    /// Point the camera looks at.
    pub target: Vec3,
    /// Up direction (should not be parallel to view direction).
    pub up: Vec3,
    /// Aspect ratio (width / height).
    pub aspect: f32,
    /// Vertical field of view in radians.
    pub fovy: f32,
    /// Near clipping plane.
    pub znear: f32,
    /// Far clipping plane.
    pub zfar: f32,
}

impl Camera {
    /// Create a new camera.
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, aspect: f32, fovy: f32, znear: f32, zfar: f32) -> Self {
        Self { eye, target, up, aspect, fovy, znear, zfar }
    }

    /// Alias constructor taking fov before aspect.
    pub fn new_with_fov(eye: Vec3, target: Vec3, up: Vec3, fovy: f32, aspect: f32, znear: f32, zfar: f32) -> Self {
        Self::new(eye, target, up, aspect, fovy, znear, zfar)
    }

    /// Alias constructor named `perspective`.
    pub fn perspective(eye: Vec3, target: Vec3, up: Vec3, fovy: f32, aspect: f32, znear: f32, zfar: f32) -> Self {
        Self::new(eye, target, up, aspect, fovy, znear, zfar)
    }

    /// View matrix (look-at).
    pub fn view_matrix(&self) -> Mat4 {
        glam::camera::rh::view::look_at_mat4(self.eye, self.target, self.up)
    }

    /// Alias for [`view_matrix`].
    pub fn view(&self) -> Mat4 {
        self.view_matrix()
    }

    /// Perspective projection matrix.
    pub fn projection_matrix(&self) -> Mat4 {
        glam::camera::rh::proj::vulkan::perspective(self.fovy, self.aspect, self.znear, self.zfar)
    }

    /// Alias for [`projection_matrix`].
    pub fn proj(&self) -> Mat4 {
        self.projection_matrix()
    }

    /// Alias for [`projection_matrix`].
    pub fn perspective_matrix(&self) -> Mat4 {
        self.projection_matrix()
    }

    /// Combined view-projection matrix (proj * view).
    pub fn build_view_projection_matrix(&self) -> Mat4 {
        self.projection_matrix() * self.view_matrix()
    }

    /// Alias for [`build_view_projection_matrix`].
    pub fn view_projection_matrix(&self) -> Mat4 {
        self.build_view_projection_matrix()
    }

    /// Alias for [`build_view_projection_matrix`].
    pub fn view_proj(&self) -> Mat4 {
        self.build_view_projection_matrix()
    }

    /// Alias for [`build_view_projection_matrix`].
    pub fn view_proj_matrix(&self) -> Mat4 {
        self.build_view_projection_matrix()
    }

    /// Alias for [`build_view_projection_matrix`].
    pub fn vp(&self) -> Mat4 {
        self.build_view_projection_matrix()
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            eye: Vec3::new(0.0, 0.0, 5.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            aspect: 16.0 / 9.0,
            fovy: 45.0_f32.to_radians(),
            znear: 0.1,
            zfar: 100.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn default_camera_builds_matrix() {
        let cam = Camera::default();
        let vp = cam.build_view_projection_matrix();
        assert_ne!(vp, Mat4::IDENTITY);
        for c in vp.to_cols_array() {
            assert!(c.is_finite());
        }
    }

    #[test]
    fn view_proj_equals_proj_times_view() {
        let cam = Camera::new(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::ZERO,
            Vec3::Y,
            16.0 / 9.0,
            60.0_f32.to_radians(),
            0.1,
            100.0,
        );
        let expected = cam.projection_matrix() * cam.view_matrix();
        assert_eq!(cam.view_proj(), expected);
        assert_eq!(cam.build_view_projection_matrix(), expected);
    }

    #[test]
    fn view_maps_origin() {
        let cam = Camera::default();
        let v = cam.view_matrix();
        let p = v * glam::Vec4::new(0.0, 0.0, 0.0, 1.0);
        assert!((p.z + 5.0).abs() < 1e-5);
    }
}
