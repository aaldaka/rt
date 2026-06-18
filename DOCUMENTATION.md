# Ray Tracer — Documentation

## Overview

A CPU ray tracer written in Rust that renders scenes to PPM images via stdout.
It supports four primitive shapes, Phong shading, hard shadows, and mirror reflections.

---

## Project Structure

```
src/
├── core/           — foundational types (Vec3, Ray, Hittable, Material, Light)
├── shapes/         — geometric primitives (Sphere, Cube, Plane, Cylinder)
├── scenes/         — one file per scene (scene1.rs … scene5.rs)
├── camera.rs       — pinhole camera
├── scene.rs        — scene container (objects + lights)
├── renderer.rs     — Phong shading, shadows, reflections, PPM output
├── main.rs         — resolution constants + scene dispatcher
└── ppm2bmp.rs      — standalone PPM → BMP converter
output/             — rendered images go here
```

---

## Running

### Render all scenes at once
```bash
bash render.sh
```
Produces `output/scene1.ppm` … `output/scene5.ppm` and matching `.bmp` files.

### Render a single scene
```bash
# Render scene 3 to PPM, then convert to BMP for viewing
cargo run --release --bin rt -- 3 > output/scene3.ppm && cargo run --release --bin ppm2bmp -- output/scene3.ppm output/scene3.bmp
```
Replace `3` with any scene number (`1`–`5`). The `&&` ensures the BMP is only produced if the render succeeded.

### Change resolution
Edit the two constants at the top of `src/main.rs`:
```rust
pub const WIDTH: usize = 800;
pub const HEIGHT: usize = 600;
```
Use a smaller value (e.g. `200×150`) for fast test renders.

---

## Scenes

| Scene | Description |
|-------|-------------|
| `1` | Single pastel-pink sphere on a reflective floor |
| `2` | Flat plane + cobalt-blue cube, lower brightness |
| `3` | All four objects — front camera |
| `4` | Same objects — elevated side angle |
| `5` | **Bonus** — bird's-eye wide shot |

---

## Creating Objects

All objects are added to a `Scene` and take a `Material` as their last argument.

### Sphere
```rust
scene.add(Sphere::new(
    Vec3::new(0.0, 0.0, -3.0), // center (x, y, z)
    1.2,                        // radius
    material,
));
```

### Flat Plane
Defined by any point on the plane and a surface normal.
```rust
scene.add(Plane::new(
    Vec3::new(0.0, -1.5, 0.0), // a point on the plane
    Vec3::new(0.0, 1.0, 0.0),  // normal — (0,1,0) = horizontal floor
    material,
));
```

### Cube
Axis-aligned box. Provide the centre and side length.
```rust
scene.add(Cube::new(
    Vec3::new(0.0, 0.0, -4.0), // center
    2.0,                        // side length
    material,
));
```

### Cylinder
Y-axis-aligned finite cylinder. `center` is the **bottom cap** centre.
```rust
scene.add(Cylinder::new(
    Vec3::new(0.0, -1.5, -4.0), // bottom cap centre
    0.65,                        // radius
    2.5,                         // height
    material,
));
```

---

## Materials

```rust
Material::new(
    Vec3::new(r, g, b), // colour — values 0.0–1.0 per channel
    ambient,            // ambient coefficient   e.g. 0.1
    diffuse,            // diffuse coefficient   e.g. 0.8
    specular,           // specular coefficient  e.g. 0.5
    shininess,          // specular exponent — higher = tighter highlight (e.g. 64.0–128.0)
    reflectivity,       // mirror reflectivity   0.0 = matte, 1.0 = perfect mirror
)
```

**Presets to get started:**

| Look | ambient | diffuse | specular | shininess | reflectivity |
|------|---------|---------|----------|-----------|--------------|
| Matte | 0.1 | 0.9 | 0.1 | 16.0 | 0.0 |
| Shiny | 0.1 | 0.7 | 0.9 | 128.0 | 0.2 |
| Mirror | 0.05 | 0.1 | 0.8 | 64.0 | 0.8 |

---

## Changing Brightness

### Light intensity
```rust
scene.add_light(PointLight::new(
    Vec3::new(4.0, 6.0, 2.0), // position
    Vec3::new(1.0, 1.0, 1.0), // colour (white)
    0.5,                       // intensity — lower = dimmer
));
```

### Ambient (shadow darkness)
Passed when creating the scene. Controls how dark shadowed areas are.
```rust
let mut scene = Scene::new(0.3); // 0.0 = pitch-black shadows, 1.0 = no shadows visible
```

---

## Camera

```rust
let camera = Camera::new(
    Vec3::new(0.0, 2.0, 5.0),  // look_from — camera position
    Vec3::new(0.0, 0.0, -3.0), // look_at   — point the camera faces
    Vec3::new(0.0, 1.0, 0.0),  // vup       — world up vector
    55.0,                       // vfov      — vertical field of view in degrees
    aspect(),                   // aspect ratio (WIDTH / HEIGHT)
);
```

| Parameter | Effect |
|-----------|--------|
| `look_from` | Move camera position |
| `look_at` | Rotate camera to face a different point |
| `vfov` | Lower = zoom in, higher = zoom out / wider |

---

## Features

- Sphere, cube, flat plane, cylinder primitives
- Phong shading — ambient + diffuse + specular per light
- Hard shadows via shadow rays
- Mirror reflections (up to 6 bounces) via `reflectivity` on Material
- Multiple point lights with individual colour and intensity
- Gamma correction (sqrt) before output
- PPM P3 output — pipe to a file with `> output.ppm`
- Built-in PPM → BMP converter (`ppm2bmp`) for native Windows viewing
