# Architecture notes

PatternLab is intentionally split into a reusable library and a thin command-line frontend.

- `src/lib.rs` owns the public `PatternConfig` and `Shape` types, input validation, SVG generation, and unit tests.
- `src/main.rs` parses command-line arguments, calls the library, and writes the resulting SVG file.
- The renderer is deterministic: identical validated configuration values produce identical SVG text.
- The current implementation uses Rust's standard library only. It does not include a GUI, GPU renderer, or external graphics engine.

This separation keeps the rendering logic testable and makes it possible to add other frontends later without coupling them to command-line parsing.
