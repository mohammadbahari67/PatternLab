# PatternLab
PatternLab
PatternLab is a lightweight, dependency-free command-line application written in Rust that generates repeating geometric artwork and exports it as an SVG file.
The project is a small, standalone demonstration of procedural vector graphics in Rust. It is separate from PATTERA and does not contain PATTERA's source code.
Preview
When you run PatternLab, it creates an 800 × 800 SVG pattern featuring a staggered grid of outlined circles and cross-shaped details.
The generated SVG uses editable vector elements, so you can open it in vector-design applications such as Inkscape, Illustrator, or compatible SVG editors.
Features
Generates a repeating geometric pattern.
Exports artwork as standard SVG.
Uses Rust's standard library only — no external dependencies.
Accepts an optional output-file path.
Produces scalable, editable vector artwork.
Requirements
Rust (stable toolchain)
Cargo
If Rust is not installed, install it using rustup.
Check your installation:
rustc --version
cargo --version
Getting Started
Clone the repository:
git clone https://github.com/YOUR_USERNAME/patternlab-rust.git
cd patternlab-rust
Run the application:
cargo run
By default, PatternLab writes the generated artwork to:
pattern.svg
Choose an output file
Pass a file path as the first argument:
cargo run -- my-pattern.svg
You can also specify a path in another directory (make sure the directory already exists):
cargo run -- output/my-pattern.svg
Build
Create an optimized release build:
cargo build --release
The executable will be placed in Cargo's target/release directory.
Project Structure
patternlab-rust/
├── Cargo.toml
├── README.md
├── LICENSE
├── .gitignore
└── src/
    └── main.rs
How It Works
PatternLab builds an SVG document as text, then writes it to the requested output path. A pair of nested loops places geometric elements across a fixed canvas, with alternating row offsets to create a staggered repeating layout.
The current version uses fixed canvas and pattern settings. Custom dimensions, colours, spacing, and pattern styles are possible future enhancements.
Roadmap
Potential future improvements include:
Command-line options for canvas size, spacing, radius, and colours.
Additional geometric pattern types.
Rotation, reflection, and symmetry controls.
Configurable repeat and tile modes.
Automated tests and example outputs.
Contributing
Suggestions, bug reports, and pull requests are welcome. For substantial changes, please open an issue first to discuss the proposed improvement.
License
This project is licensed under the MIT License. See LICENSE for details.
Made with Rust.