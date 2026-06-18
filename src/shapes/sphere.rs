use crate::core::hittable::{HitRecord, Hittable};
use crate::core::material::Material;
use crate::core::ray::Ray;
use crate::core::vec3::Vec3;

pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    pub material: Material,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f64, material: Material) -> Self {
        Sphere { center, radius, material }
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let oc = ray.origin - self.center;
        let a = ray.direction.length_squared();
        let half_b = oc.dot(ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;

        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 { return None; }

        let sqrt_d = discriminant.sqrt();
        let mut t = (-half_b - sqrt_d) / a;
        if t < t_min || t > t_max {
            t = (-half_b + sqrt_d) / a;
            if t < t_min || t > t_max { return None; }
        }

        let point = ray.at(t);
        let outward_normal = (point - self.center) / self.radius;
        let normal = if ray.direction.dot(outward_normal) < 0.0 {
            outward_normal
        } else {
            -outward_normal
        };

        Some(HitRecord { t, point, normal, material: self.material })
    }
}
