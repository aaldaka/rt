use crate::core::material::Material;
use crate::core::ray::Ray;
use crate::core::vec3::Vec3;

#[derive(Debug, Clone)]
pub struct HitRecord {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
}

pub trait Hittable {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
}
