use crate::core::hittable::{HitRecord, Hittable};
use crate::core::material::Material;
use crate::core::ray::Ray;
use crate::core::vec3::Vec3;

pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
}

impl Plane {
    pub fn new(point: Vec3, normal: Vec3, material: Material) -> Self {
        Plane { point, normal: normal.normalize(), material }
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.direction);
        if denom.abs() < 1e-8 { return None; }
        let t = (self.point - ray.origin).dot(self.normal) / denom;
        if t < t_min || t > t_max { return None; }
        let point = ray.at(t);
        let normal = if ray.direction.dot(self.normal) < 0.0 { self.normal } else { -self.normal };
        Some(HitRecord { t, point, normal, material: self.material })
    }
}
