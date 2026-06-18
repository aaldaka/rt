use crate::core::vec3::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct Material {
    pub color: Vec3,
    pub ambient: f64,
    pub diffuse: f64,
    pub specular: f64,
    pub shininess: f64,
    pub reflectivity: f64,
}

impl Material {
    pub fn new(
        color: Vec3,
        ambient: f64,
        diffuse: f64,
        specular: f64,
        shininess: f64,
        reflectivity: f64,
    ) -> Self {
        Material { color, ambient, diffuse, specular, shininess, reflectivity }
    }
}
