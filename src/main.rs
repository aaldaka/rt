mod camera;
mod core;
mod renderer;
mod scene;
mod scenes;
mod shapes;

// Output resolution — change these for faster test renders.
pub const WIDTH: usize = 800;
pub const HEIGHT: usize = 600;
// pub const WIDTH: usize = 1600;
// pub const HEIGHT: usize = 1200;

pub fn aspect() -> f64 { WIDTH as f64 / HEIGHT as f64 }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scene_num = args.get(1).and_then(|s| s.parse::<u32>().ok()).unwrap_or(1);

    match scene_num {
        1 => scenes::scene1::run(),
        2 => scenes::scene2::run(),
        3 => scenes::scene3::run(),
        4 => scenes::scene4::run(),
        5 => scenes::scene5::run(),
        _ => {
            eprintln!("Usage: cargo run --release --bin rt -- <1|2|3|4|5> > output.ppm");
            std::process::exit(1);
        }
    }
}
