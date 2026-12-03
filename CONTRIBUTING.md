# Contributing

Open an issue for substantial changes before starting. Keep changes focused and include regression tests for engine and map changes.

## Local checks

Install stable Rust and the native dependencies listed in README.md. Run:

    cargo fmt --all
    cargo clippy --all-targets
    cargo test --all-targets
    cargo build --release

Commit Cargo.lock for reproducible application builds once generated. Keep gameplay simulation independent of rendering where practical. Test the editor and game manually when modifying input or graphics.

Only submit code and assets that you have permission to license under MIT. Do not copy proprietary sprites, maps, music, or code from the original games.
