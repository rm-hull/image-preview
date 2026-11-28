# Agent Instructions

- Keep changes focused and follow the existing Rust style.
- Keep image sizing, rendering, color conversion, and filter parsing in `src/lib.rs`.
- Keep argument parsing, image loading, and terminal output in `src/main.rs`.
- Keep CLI behavior aligned with `README.md`.
- Add dependencies only when needed, and keep `Cargo.lock` in sync.
- After Rust changes, run `cargo fmt --check` and `cargo test`.