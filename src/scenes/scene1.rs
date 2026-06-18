use crate::camera::Camera;
use crate::core::light::PointLight;
use crate::core::material::Material;
use crate::core::vec3::Vec3;
use crate::renderer::render;
use crate::scene::Scene;
use crate::shapes::plane::Plane;
use crate::shapes::sphere::Sphere;
use crate::{WIDTH, HEIGHT, aspect};

pub fn run() {
    let mut scene = Scene::new(0.3);

    scene.add(Plane::new(
        Vec3::new(0.0, -1.2, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Material::new(Vec3::new(0.72, 0.75, 0.80), 0.1, 0.6, 0.2, 16.0, 0.3),
    ));

    scene.add(Sphere::new(
        Vec3::new(0.0, 0.0, -3.0),
        1.2,
        Material::new(Vec3::new(0.95, 0.72, 0.78), 0.1, 0.8, 0.6, 64.0, 0.2),
    ));

    scene.add_light(PointLight::new(
        Vec3::new(4.0, 6.0, 2.0),
        Vec3::new(1.0, 1.0, 1.0),
        1.0,
    ));

    let camera = Camera::new(
        Vec3::new(0.0, 1.0, 3.0),
        Vec3::new(0.0, 0.0, -3.0),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect(),
    );

    render(&camera, &scene, WIDTH, HEIGHT);
}
