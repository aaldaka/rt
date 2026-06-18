//! Converts a PPM P3 file to a BMP file (natively viewable on Windows).
//! Usage: ppm2bmp input.ppm output.bmp

use std::fs;
use std::io::{BufRead, BufReader, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: ppm2bmp <input.ppm> <output.bmp>");
        std::process::exit(1);
    }

    let ppm_path = &args[1];
    let bmp_path = &args[2];

    let file = fs::File::open(ppm_path).expect("Cannot open PPM file");
    let reader = BufReader::new(file);

    let mut lines = reader.lines().map(|l| l.unwrap()).filter(|l| !l.starts_with('#'));

    let magic = lines.next().expect("Missing magic");
    assert_eq!(magic.trim(), "P3", "Only P3 PPM supported");

    let dims: Vec<usize> = lines.next().expect("Missing dimensions")
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    let (width, height) = (dims[0], dims[1]);

    let _maxval: u32 = lines.next().expect("Missing maxval").trim().parse().unwrap();

    let mut pixels: Vec<(u8, u8, u8)> = Vec::with_capacity(width * height);
    let mut values: Vec<u8> = Vec::new();

    for line in lines {
        for tok in line.split_whitespace() {
            if let Ok(v) = tok.parse::<u8>() {
                values.push(v);
            }
        }
    }

    for chunk in values.chunks(3) {
        if chunk.len() == 3 {
            pixels.push((chunk[0], chunk[1], chunk[2]));
        }
    }

    // BMP rows must be padded to a multiple of 4 bytes.
    let row_size = (width * 3 + 3) & !3;
    let pixel_data_size = row_size * height;
    let file_size = 54 + pixel_data_size;

    let mut bmp: Vec<u8> = Vec::with_capacity(file_size);

    // BMP file header (14 bytes)
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&(file_size as u32).to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes()); // reserved
    bmp.extend_from_slice(&54u32.to_le_bytes()); // pixel data offset

    // DIB header (40 bytes)
    bmp.extend_from_slice(&40u32.to_le_bytes());          // header size
    bmp.extend_from_slice(&(width as i32).to_le_bytes());
    bmp.extend_from_slice(&(height as i32).to_le_bytes()); // positive = bottom-up
    bmp.extend_from_slice(&1u16.to_le_bytes());            // color planes
    bmp.extend_from_slice(&24u16.to_le_bytes());           // bits per pixel
    bmp.extend_from_slice(&0u32.to_le_bytes());            // no compression
    bmp.extend_from_slice(&(pixel_data_size as u32).to_le_bytes());
    bmp.extend_from_slice(&2835i32.to_le_bytes());         // x pixels per metre
    bmp.extend_from_slice(&2835i32.to_le_bytes());         // y pixels per metre
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());

    // Pixel data — BMP is bottom-up and uses BGR order.
    for row in (0..height).rev() {
        let mut count = 0;
        for col in 0..width {
            let (r, g, b) = pixels[row * width + col];
            bmp.push(b);
            bmp.push(g);
            bmp.push(r);
            count += 3;
        }
        // Padding
        while count % 4 != 0 {
            bmp.push(0);
            count += 1;
        }
    }

    let mut out = fs::File::create(bmp_path).expect("Cannot create BMP file");
    out.write_all(&bmp).expect("Write failed");
    eprintln!("Saved {}", bmp_path);
}
