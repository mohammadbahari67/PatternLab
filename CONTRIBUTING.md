# Contributing

Thanks for your interest in PatternLab!

## Before opening an issue
- Check whether a similar issue already exists.
- Include your Rust version and operating system.
- For bugs, provide the command used, expected behavior, actual behavior, and a small reproducible example.

## Pull requests
1. Keep changes focused and explain the motivation.
2. Add or update tests for behavior changes.
3. Run `cargo fmt --all`, `cargo test`, and `cargo clippy --all-targets --all-features -- -D warnings`.
4. Update documentation when command-line behavior or public APIs change.

Please avoid adding dependencies unless they provide a clear benefit.
