# Examples

Generate sample artwork from the repository root:

```bash
cargo run --release -- --shape circle --output circles.svg
cargo run --release -- --shape square --spacing 64 --fill '#90be6d' --output squares.svg
cargo run --release -- --shape diamond --stagger --output diamonds.svg
cargo run --release -- --shape hexagon --width 1200 --height 800 --output hexagons.svg
```

Generated SVG files are ignored by Git so that the repository stays focused on source code. Commit selected examples here only if you intentionally want to maintain them as reference assets.
