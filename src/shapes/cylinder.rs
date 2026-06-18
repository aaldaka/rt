use crate::core::hittable::{HitRecord, Hittable};
use crate::core::material::Material;
use crate::core::ray::Ray;
use crate::core::vec3::Vec3;

/// Y-axis-aligned finite cylinder. `center` is the bottom cap centre.
pub struct Cylinder {
    pub center: Vec3,
    pub radius: f64,
    pub height: f64,
    pub material: Material,
}

impl Cylinder {
    pub fn new(center: Vec3, radius: f64, height: f64, material: Material) -> Self {
        Cylinder { center, radius, height, material }
    }
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let y_min = self.center.y;
        let y_max = self.center.y + self.height;
        let cx = self.center.x;
        let cz = self.center.z;

        let ocx = ray.origin.x - cx;
        let ocz = ray.origin.z - cz;

        let a = ray.direction.x * ray.direction.x + ray.direction.z * ray.direction.z;
        let half_b = ocx * ray.direction.x + ocz * ray.direction.z;
        let c = ocx * ocx + ocz * ocz - self.radius * self.radius;

        let mut best_t = t_max;
        let mut best_hit: Option<HitRecord> = None;

        if a > 1e-10 {
            let disc = half_b * half_b - a * c;
            if disc >= 0.0 {
                let sqrt_d = disc.sqrt();
                for &t in &[(-half_b - sqrt_d) / a, (-half_b + sqrt_d) / a] {
                    if t < t_min || t >= best_t { continue; }
                    let y = ray.origin.y + t * ray.direction.y;
                    if y < y_min || y > y_max { continue; }
                    let point = ray.at(t);
                    let normal = Vec3::new(
                        (point.x - cx) / self.radius,
                        0.0,
                        (point.z - cz) / self.radius,
                    );
                    best_t = t;
                    best_hit = Some(HitRecord { t, point, normal, material: self.material });
                }
            }
        }

        if ray.direction.y.abs() > 1e-10 {
            for &(cap_y, ny) in &[(y_min, -1.0_f64), (y_max, 1.0_f64)] {
                let t = (cap_y - ray.origin.y) / ray.direction.y;
                if t < t_min || t >= best_t { continue; }
                let point = ray.at(t);
                let dx = point.x - cx;
                let dz = point.z - cz;
                if dx * dx + dz * dz > self.radius * self.radius { continue; }
                best_t = t;
                best_hit = Some(HitRecord {
                    t,
                    point,
                    normal: Vec3::new(0.0, ny, 0.0),
                    material: self.material,
                });
            }
        }

        best_hit
    }
}
