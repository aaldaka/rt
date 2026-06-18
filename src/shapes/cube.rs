use crate::core::hittable::{HitRecord, Hittable};
use crate::core::material::Material;
use crate::core::ray::Ray;
use crate::core::vec3::Vec3;

pub struct Cube {
    pub center: Vec3,
    half: f64,
    pub material: Material,
}

impl Cube {
    pub fn new(center: Vec3, side: f64, material: Material) -> Self {
        Cube { center, half: side * 0.5, material }
    }
}

impl Hittable for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let min = self.center - Vec3::new(self.half, self.half, self.half);
        let max = self.center + Vec3::new(self.half, self.half, self.half);

        let inv_dx = 1.0 / ray.direction.x;
        let inv_dy = 1.0 / ray.direction.y;
        let inv_dz = 1.0 / ray.direction.z;

        let t1 = (min.x - ray.origin.x) * inv_dx;
        let t2 = (max.x - ray.origin.x) * inv_dx;
        let t3 = (min.y - ray.origin.y) * inv_dy;
        let t4 = (max.y - ray.origin.y) * inv_dy;
        let t5 = (min.z - ray.origin.z) * inv_dz;
        let t6 = (max.z - ray.origin.z) * inv_dz;

        let tenter = t1.min(t2).max(t3.min(t4)).max(t5.min(t6));
        let texit  = t1.max(t2).min(t3.max(t4)).min(t5.max(t6));

        if texit < 0.0 || tenter > texit { return None; }

        let t = if tenter < t_min { texit } else { tenter };
        if t < t_min || t > t_max { return None; }

        let point = ray.at(t);
        let local = point - self.center;
        let ax = local.x.abs();
        let ay = local.y.abs();
        let az = local.z.abs();
        let normal = if ax >= ay && ax >= az {
            Vec3::new(local.x.signum(), 0.0, 0.0)
        } else if ay >= az {
            Vec3::new(0.0, local.y.signum(), 0.0)
        } else {
            Vec3::new(0.0, 0.0, local.z.signum())
        };

        Some(HitRecord { t, point, normal, material: self.material })
    }
}
