//! PatternLab is a small, dependency-free SVG pattern generator.
//!
//! The library exposes validated configuration and deterministic SVG rendering
//! so it can be reused by command-line tools or other Rust applications.

use std::fmt;

/// Supported geometric primitives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Circle,
    Square,
    Diamond,
    Hexagon,
}

impl Shape {
    pub fn parse(value: &str) -> Result<Self, PatternError> {
        match value.to_ascii_lowercase().as_str() {
            "circle" | "circles" => Ok(Self::Circle),
            "square" | "squares" => Ok(Self::Square),
            "diamond" | "diamonds" => Ok(Self::Diamond),
            "hexagon" | "hexagons" => Ok(Self::Hexagon),
            _ => Err(PatternError(format!("unsupported shape '{value}'. Use circle, square, diamond, or hexagon."))),
        }
    }
}

/// Configuration for one SVG pattern document.
#[derive(Debug, Clone)]
pub struct PatternConfig {
    pub width: u32,
    pub height: u32,
    pub spacing: f64,
    pub size: f64,
    pub stroke_width: f64,
    pub shape: Shape,
    pub stroke: String,
    pub fill: String,
    pub background: Option<String>,
    pub stagger: bool,
}

impl Default for PatternConfig {
    fn default() -> Self {
        Self {
            width: 800,
            height: 600,
            spacing: 48.0,
            size: 14.0,
            stroke_width: 2.0,
            shape: Shape::Circle,
            stroke: "#243b53".into(),
            fill: "#8ecae6".into(),
            background: Some("#ffffff".into()),
            stagger: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternError(pub String);

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for PatternError {}

impl PatternConfig {
    /// Validate numeric dimensions and SVG color values before rendering.
    pub fn validate(&self) -> Result<(), PatternError> {
        if self.width == 0 || self.height == 0 || self.width > 20_000 || self.height > 20_000 {
            return Err(PatternError("width and height must be between 1 and 20000 pixels".into()));
        }
        for (name, value) in [("spacing", self.spacing), ("size", self.size), ("stroke width", self.stroke_width)] {
            if !value.is_finite() || value <= 0.0 || value > 10_000.0 {
                return Err(PatternError(format!("{name} must be a finite number greater than 0 and no greater than 10000")));
            }
        }
        validate_color(&self.stroke)?;
        validate_color(&self.fill)?;
        if let Some(color) = &self.background { validate_color(color)?; }
        Ok(())
    }
}

fn validate_color(value: &str) -> Result<(), PatternError> {
    let valid_hex = value.strip_prefix('#').map(|h| matches!(h.len(), 3 | 6 | 8) && h.chars().all(|c| c.is_ascii_hexdigit())).unwrap_or(false);
    let valid_name = !value.is_empty() && value.len() <= 32 && value.chars().all(|c| c.is_ascii_alphabetic());
    if valid_hex || valid_name { Ok(()) } else { Err(PatternError(format!("invalid SVG color '{value}'. Use a hex color such as #336699 or a simple color name."))) }
}

/// Render a complete, deterministic SVG document from a validated configuration.
pub fn render_svg(config: &PatternConfig) -> Result<String, PatternError> {
    config.validate()?;
    let mut svg = String::with_capacity(16_384);
    svg.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n", config.width, config.height, config.width, config.height));
    svg.push_str("  <title>PatternLab geometric pattern</title>\n");
    if let Some(bg) = &config.background {
        svg.push_str(&format!("  <rect width=\"100%\" height=\"100%\" fill=\"{bg}\" />\n"));
    }
    let cols = (config.width as f64 / config.spacing).ceil() as usize + 1;
    let rows = (config.height as f64 / config.spacing).ceil() as usize + 1;
    let half = config.size / 2.0;
    for row in 0..rows {
        let y = row as f64 * config.spacing + config.spacing / 2.0;
        let offset = if config.stagger && row % 2 == 1 { config.spacing / 2.0 } else { 0.0 };
        for col in 0..cols {
            let x = col as f64 * config.spacing + config.spacing / 2.0 + offset;
            if x > config.width as f64 + config.size || y > config.height as f64 + config.size { continue; }
            let common = format!("fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\"", config.fill, config.stroke, config.stroke_width);
            match config.shape {
                Shape::Circle => svg.push_str(&format!("  <circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{half:.2}\" {common} />\n")),
                Shape::Square => svg.push_str(&format!("  <rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" {common} />\n", x-half, y-half, config.size, config.size)),
                Shape::Diamond => svg.push_str(&format!("  <polygon points=\"{x:.2},{:.2} {:.2},{y:.2} {x:.2},{:.2} {:.2},{y:.2}\" {common} />\n", y-half, x+half, y+half, x-half)),
                Shape::Hexagon => {
                    let h = config.size * 0.4330127019;
                    let points = format!("{:.2},{:.2} {:.2},{:.2} {:.2},{y:.2} {:.2},{:.2} {:.2},{:.2} {:.2},{y:.2}", x-half, y-h, x, y-config.size*0.8660254038, x+half, x+half, y+h, x, y+config.size*0.8660254038, x-half);
                    svg.push_str(&format!("  <polygon points=\"{points}\" {common} />\n"));
                }
            }
        }
    }
    svg.push_str("</svg>\n");
    Ok(svg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_renders_svg_document() {
        let svg = render_svg(&PatternConfig::default()).unwrap();
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("<circle"));
        assert!(svg.ends_with("</svg>\n"));
    }

    #[test]
    fn each_shape_has_expected_svg_primitive() {
        for (shape, tag) in [(Shape::Circle, "<circle"), (Shape::Square, "<rect"), (Shape::Diamond, "<polygon"), (Shape::Hexagon, "<polygon")] {
            let config = PatternConfig { shape, ..PatternConfig::default() };
            assert!(render_svg(&config).unwrap().contains(tag));
        }
    }

    #[test]
    fn rejects_invalid_dimensions_and_colors() {
        let invalid_dimensions = PatternConfig { width: 0, ..PatternConfig::default() };
        assert!(invalid_dimensions.validate().is_err());
        let invalid_color = PatternConfig { fill: "red\" onload=\"alert(1)".into(), ..PatternConfig::default() };
        assert!(invalid_color.validate().is_err());
    }

    #[test]
    fn parses_shape_names_case_insensitively() {
        assert_eq!(Shape::parse("HEXAGON").unwrap(), Shape::Hexagon);
        assert!(Shape::parse("star").is_err());
    }
}
