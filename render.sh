#!/usr/bin/env bash
# Renders all 4 scenes to output/ as PPM and BMP files.
set -e

mkdir -p output

echo "Building..."
cargo build --release

for i in 1 2 3 4 5; do
    echo "Rendering scene $i..."
    cargo run --release --bin rt -- $i > output/scene$i.ppm
    cargo run --release --bin ppm2bmp -- output/scene$i.ppm output/scene$i.bmp
    echo "  -> output/scene$i.ppm  output/scene$i.bmp"
done

echo "Done. Files in output/"
