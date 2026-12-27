use patternlab::{render_svg, PatternConfig, Shape};
use std::{env, fs, process};

const HELP: &str = r#"PatternLab 0.2.0
A lightweight, dependency-free geometric SVG pattern generator.

USAGE:
  patternlab [OPTIONS]

OPTIONS:
  -o, --output PATH       Output SVG file (default: pattern.svg)
      --width PIXELS      Canvas width (default: 800)
      --height PIXELS     Canvas height (default: 600)
      --shape NAME        circle | square | diamond | hexagon
      --spacing NUMBER    Distance between pattern centres (default: 48)
      --size NUMBER       Shape size (default: 14)
      --stroke COLOR      Outline color (default: #243b53)
      --fill COLOR        Shape fill color (default: #8ecae6)
      --background COLOR  Canvas color; use 'none' for transparent
      --stroke-width NUM  Outline width (default: 2)
      --stagger            Offset every other row
  -h, --help              Show this help
  -V, --version           Show version

EXAMPLE:
  patternlab --shape hexagon --width 1200 --height 800 --spacing 56 \
    --fill '#f4a261' --background '#202a44' --stagger -o hexagons.svg
"#;

fn main() {
    if let Err(message) = run() {
        eprintln!("Error: {message}\n\nRun 'patternlab --help' for usage.");
        process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let mut config = PatternConfig::default();
    let mut output = String::from("pattern.svg");
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = |args: &mut std::iter::Skip<std::env::Args>, name: &str| -> Result<String, String> {
            args.next().ok_or_else(|| format!("missing value for {name}"))
        };
        match arg.as_str() {
            "-h" | "--help" => { print!("{HELP}"); return Ok(()); }
            "-V" | "--version" => { println!("patternlab {}", env!("CARGO_PKG_VERSION")); return Ok(()); }
            "-o" | "--output" => output = value(&mut args, &arg)?,
            "--width" => config.width = parse_num(&value(&mut args, &arg)?, &arg)?,
            "--height" => config.height = parse_num(&value(&mut args, &arg)?, &arg)?,
            "--spacing" => config.spacing = parse_num(&value(&mut args, &arg)?, &arg)?,
            "--size" => config.size = parse_num(&value(&mut args, &arg)?, &arg)?,
            "--stroke-width" => config.stroke_width = parse_num(&value(&mut args, &arg)?, &arg)?,
            "--shape" => config.shape = Shape::parse(&value(&mut args, &arg)?).map_err(|e| e.to_string())?,
            "--stroke" => config.stroke = value(&mut args, &arg)?,
            "--fill" => config.fill = value(&mut args, &arg)?,
            "--background" => {
                let color = value(&mut args, &arg)?;
                config.background = if color.eq_ignore_ascii_case("none") { None } else { Some(color) };
            }
            "--stagger" => config.stagger = true,
            other => return Err(format!("unknown option '{other}'")),
        }
    }
    let svg = render_svg(&config).map_err(|e| e.to_string())?;
    fs::write(&output, svg).map_err(|e| format!("could not write '{output}': {e}"))?;
    println!("Created {output} ({} × {}, {:?})", config.width, config.height, config.shape);
    Ok(())
}

fn parse_num<T: std::str::FromStr>(value: &str, option: &str) -> Result<T, String> {
    value.parse().map_err(|_| format!("invalid numeric value '{value}' for {option}"))
}
