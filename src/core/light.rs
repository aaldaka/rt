use crate::core::vec3::Vec3;

pub struct PointLight {
    pub position: Vec3,
    pub color: Vec3,
    pub intensity: f64,
}

impl PointLight {
    pub fn new(position: Vec3, color: Vec3, intensity: f64) -> Self {
        PointLight { position, color, intensity }
    }
}
