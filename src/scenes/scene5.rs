use crate::camera::Camera;
use crate::core::light::PointLight;
use crate::core::material::Material;
use crate::core::vec3::Vec3;
use crate::renderer::render;
use crate::scene::Scene;
use crate::shapes::cube::Cube;
use crate::shapes::cylinder::Cylinder;
use crate::shapes::plane::Plane;
use crate::shapes::sphere::Sphere;
use crate::{WIDTH, HEIGHT, aspect};

/// Bonus scene — same objects, three dramatic alternate camera angles.
pub fn run() {
    // Shared objects & lights — same layout as scenes 3/4.
    let mut scene = Scene::new(0.3);

    scene.add(Plane::new(
        Vec3::new(0.0, -1.5, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Material::new(Vec3::new(0.72, 0.75, 0.80), 0.1, 0.8, 0.1, 16.0, 0.05),
    ));

    scene.add(Sphere::new(
        Vec3::new(-2.5, -0.3, -5.0),
        1.1,
        Material::new(Vec3::new(0.95, 0.72, 0.78), 0.1, 0.8, 0.6, 64.0, 0.15),
    ));

    scene.add(Cube::new(
        Vec3::new(2.3, -0.5, -5.5),
        2.0,
        Material::new(Vec3::new(0.1, 0.25, 0.9), 0.1, 0.8, 0.5, 32.0, 0.0),
    ));

    scene.add(Cylinder::new(
        Vec3::new(-0.2, -1.5, -4.2),
        0.65,
        2.5,
        Material::new(Vec3::new(0.88, 0.55, 0.05), 0.1, 0.7, 0.9, 128.0, 0.2),
    ));

    scene.add_light(PointLight::new(
        Vec3::new(5.0, 8.0, 3.0),
        Vec3::new(1.0, 1.0, 1.0),
        1.0,
    ));
    scene.add_light(PointLight::new(
        Vec3::new(-4.0, 4.0, 1.0),
        Vec3::new(0.6, 0.6, 0.8),
        0.4,
    ));

    // VIEW A (active): looking straight down, vfov 70°.
    // let camera = Camera::new(
    //     Vec3::new(0.0, 12.0, -4.5),
    //     Vec3::new(0.0, -1.5, -4.8),
    //     Vec3::new(0.0, 0.0, -1.0),
    //     70.0,
    //     aspect(),
    // );

    // VIEW B: left-corner low angle, tight vfov — looking slightly up at the objects.
    let camera = Camera::new(
        Vec3::new(-7.0, -1.0, 1.0),
        Vec3::new(0.0, 0.2, -4.8),
        Vec3::new(0.0, 1.0, 0.0),
        30.0,
        aspect(),
    );

    // VIEW C (far wide): pulled back and up, ultra-wide vfov 100° — lots of sky & floor visible.
    // let camera = Camera::new(
    //     Vec3::new(0.0, 18.0, 2.0),
    //     Vec3::new(0.0, -1.5, -4.8),
    //     Vec3::new(0.0, 0.0, -1.0),
    //     100.0,
    //     aspect(),
    // );

    render(&camera, &scene, WIDTH, HEIGHT);
}
