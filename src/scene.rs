use crate::core::hittable::{HitRecord, Hittable};
use crate::core::light::PointLight;
use crate::core::ray::Ray;

pub struct Scene {
    pub objects: Vec<Box<dyn Hittable>>,
    pub lights: Vec<PointLight>,
    pub ambient_intensity: f64,
}

impl Scene {
    pub fn new(ambient_intensity: f64) -> Self {
        Scene { objects: Vec::new(), lights: Vec::new(), ambient_intensity }
    }

    pub fn add<H: Hittable + 'static>(&mut self, obj: H) {
        self.objects.push(Box::new(obj));
    }

    pub fn add_light(&mut self, light: PointLight) {
        self.lights.push(light);
    }

    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest: Option<HitRecord> = None;
        let mut closest_t = t_max;
        for obj in &self.objects {
            if let Some(rec) = obj.hit(ray, t_min, closest_t) {
                closest_t = rec.t;
                closest = Some(rec);
            }
        }
        closest
    }
}
