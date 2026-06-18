use crate::core::ray::Ray;
use crate::core::vec3::Vec3;

/// A simple pinhole camera.
pub struct Camera {
    origin: Vec3,
    lower_left_corner: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    /// Create a camera.
    ///
    /// * `look_from`    – camera position
    /// * `look_at`      – point the camera looks toward
    /// * `vup`          – world-up vector (usually (0,1,0))
    /// * `vfov`         – vertical field of view in degrees
    /// * `aspect_ratio` – image width / image height
    pub fn new(
        look_from: Vec3,
        look_at: Vec3,
        vup: Vec3,
        vfov: f64,
        aspect_ratio: f64,
    ) -> Self {
        let theta = vfov.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h;
        let viewport_width = aspect_ratio * viewport_height;

        // Orthonormal basis for the camera frame.
        let w = (look_from - look_at).normalize(); // backward
        let u = vup.cross(w).normalize();           // right
        let v = w.cross(u);                         // up

        let horizontal = u * viewport_width;
        let vertical = v * viewport_height;
        let lower_left_corner = look_from - horizontal * 0.5 - vertical * 0.5 - w;

        Camera { origin: look_from, lower_left_corner, horizontal, vertical }
    }

    /// Return the ray through viewport coordinates (s, t), where (0,0) is
    /// lower-left and (1,1) is upper-right.
    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let direction =
            self.lower_left_corner + self.horizontal * s + self.vertical * t - self.origin;
        Ray::new(self.origin, direction)
    }
}
