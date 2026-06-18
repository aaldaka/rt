use crate::camera::Camera;
use crate::core::ray::Ray;
use crate::scene::Scene;
use crate::core::vec3::Vec3;

const MAX_DEPTH: u32 = 6;
const BIAS: f64 = 1e-4;

fn ray_color(ray: &Ray, scene: &Scene, depth: u32) -> Vec3 {
    if depth == 0 { return Vec3::zero(); }

    if let Some(hit) = scene.hit(ray, BIAS, f64::INFINITY) {
        let mat = hit.material;
        let view_dir = (-ray.direction).normalize();
        let mut color = mat.color * (mat.ambient * scene.ambient_intensity);

        for light in &scene.lights {
            let to_light = light.position - hit.point;
            let light_dist = to_light.length();
            let light_dir = to_light / light_dist;

            let shadow_ray = Ray::new(hit.point + hit.normal * BIAS, light_dir);
            if scene.hit(&shadow_ray, BIAS, light_dist).is_some() { continue; }

            let effective = light.intensity;

            let n_dot_l = hit.normal.dot(light_dir).max(0.0);
            let diffuse = mat.color.mul_elem(light.color) * (mat.diffuse * n_dot_l * effective);
            color += diffuse;

            let reflect_dir = light_dir.reflect(hit.normal);
            let r_dot_v = reflect_dir.dot(view_dir).max(0.0);
            let spec = r_dot_v.powf(mat.shininess);
            let specular = light.color * (mat.specular * spec * effective);
            color += specular;
        }

        if mat.reflectivity > 0.0 {
            let reflect_dir = ray.direction.normalize().reflect(hit.normal);
            let reflect_ray = Ray::new(hit.point + hit.normal * BIAS, reflect_dir);
            let reflect_color = ray_color(&reflect_ray, scene, depth - 1);
            color = color * (1.0 - mat.reflectivity) + reflect_color * mat.reflectivity;
        }

        color
    } else {
        let unit = ray.direction.normalize();
        let t = 0.5 * (unit.y + 1.0);
        Vec3::new(0.75, 0.9, 1.0) * (1.0 - t) + Vec3::new(0.15, 0.5, 1.0) * t
    }
}

/// Render the scene to stdout in PPM P3 format.
/// Pipe output to a file: `cargo run --release -- <1|2|3|4> > scene.ppm`
pub fn render(camera: &Camera, scene: &Scene, width: usize, height: usize) {
    println!("P3");
    println!("{} {}", width, height);
    println!("255");

    for j in (0..height).rev() {
        eprintln!("Lines remaining: {:>4}", j);
        for i in 0..width {
            let s = i as f64 / (width - 1).max(1) as f64;
            let t = j as f64 / (height - 1).max(1) as f64;
            let ray = camera.get_ray(s, t);
            let color = ray_color(&ray, scene, MAX_DEPTH);

            let color = color.clamp(0.0, 1.0).sqrt();
            let ir = (color.x * 255.999) as u8;
            let ig = (color.y * 255.999) as u8;
            let ib = (color.z * 255.999) as u8;
            println!("{} {} {}", ir, ig, ib);
        }
    }
    eprintln!("Done.");
}
