use crate::camera::Camera;
use crate::core::light::PointLight;
use crate::core::material::Material;
use crate::core::vec3::Vec3;
use crate::renderer::render;
use crate::scene::Scene;
use crate::shapes::cube::Cube;
use crate::shapes::plane::Plane;
use crate::{WIDTH, HEIGHT, aspect};

pub fn run() {
    let mut scene = Scene::new(0.5);

    scene.add(Plane::new(
        Vec3::new(0.0, -1.5, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Material::new(Vec3::new(0.72, 0.75, 0.80), 0.1, 0.7, 0.1, 16.0, 0.0),
    ));

    scene.add(Cube::new(
        Vec3::new(0.0, -0.5, -3.5),
        2.0,
        Material::new(Vec3::new(0.1, 0.25, 0.9), 0.1, 0.7, 0.5, 32.0, 0.0),
    ));

    scene.add_light(PointLight::new(
        Vec3::new(3.0, 5.0, 2.0),
        Vec3::new(1.0, 1.0, 1.0),
        0.5,
    ));

    let camera = Camera::new(
        Vec3::new(0.0, 2.0, 4.0),
        Vec3::new(0.0, -0.5, -3.5),
        Vec3::new(0.0, 1.0, 0.0),
        55.0,
        aspect(),
    );

    render(&camera, &scene, WIDTH, HEIGHT);
}
