# Cross-platform CI plan

The workflow in `.github/workflows/ci.yml` runs on every push and pull request.

## Matrix

| Job | Runner | Checks |
| --- | --- | --- |
| linux | `ubuntu-latest` | `fmt`, `check`, `test`, `clippy` |
| macos | `macos-latest` | `fmt`, `check`, `test`, `clippy` |
| windows | `windows-latest` | `fmt`, `check`, `test`, `clippy` |

All jobs install the toolchain from `rust-toolchain.toml` (`1.100.1` with `rustfmt` and `clippy`).

Windows checkouts keep LF line endings (`.gitattributes` plus `core.autocrlf=false`) so `cargo fmt --check` matches `newline_style = "Unix"`.

## Linux packages

Headless compile/test needs the same development headers as a local Linux build:

- `pkg-config`, `clang`, `build-essential`
- X11/XCB/xkbcommon/Wayland development packages (`libxkbcommon-x11-0` at runtime)
- `libvulkan-dev`

A display server is not required for `cargo test --workspace` because unit tests are headless. Opening the `rust-metal` demo window is a manual or optional smoke step.

## What CI does not do

- It does not publish crates.
- It does not deploy a web app.
- It does not build `CUBE` or other `IDEA` crates.

## Optional GPU smoke

When a runner has a display and a Vulkan/Metal/DX12 adapter:

```bash
cargo run -p app-shell --bin rust-metal
```

The demo window title is `RUST-METAL`. On Linux, missing Vulkan or `DISPLAY`/`WAYLAND_DISPLAY` causes renderer initialization to fail; that is expected on headless machines.

## Local equivalent

```bash
cargo fmt --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets
```
