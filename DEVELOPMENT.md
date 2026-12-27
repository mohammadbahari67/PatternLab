# Development guide

## Local workflow

```bash
cargo fmt --all
cargo test --all-targets
cargo clippy --all-targets --all-features -- -D warnings
cargo run --release -- --help
```

## Design constraints

- Validate user-controlled values before writing SVG markup.
- Keep rendering deterministic and independent of filesystem access.
- Keep the library API separate from the CLI.
- Prefer small, dependency-free changes unless a dependency is justified.

## Current limitations

The current release generates regular grid-based patterns. It does not provide interactive editing, arbitrary vector path authoring, GPU acceleration, or a desktop interface.
