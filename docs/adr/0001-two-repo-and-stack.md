# ADR 0001: Two-repo split and wgpu + winit + egui

- Status: accepted
- Date: 2026-12-24

## Context

`IDEA` is a native office suite. The first product surface is planned as `CUBE`, a 3D spreadsheet, with later document apps. Those products need a shared desktop shell: window lifecycle, GPU presentation, immediate-mode chrome, command dispatch, and undo/redo.

Putting the shell and the office engines in one repository would couple foundation releases to product crates and make reuse from other hosts harder.

## Decision

1. Keep the reusable desktop foundation in `ellystargram/RUST-METAL`.
2. Keep `IDEA` (and later `CUBE`, `sheet-core`, `PAPER`, `PRESENT`) in a separate repository that depends on `RUST-METAL` through Cargo git dependencies.
3. Use this stack, pinned to versions verified on `rustc 1.100.1`:
   - `wgpu 30.0.2` with `egui-wgpu 0.38.1` (do not jump to wgpu 31 while egui 0.38 requires wgpu 30)
   - `winit 0.30.13` (0.31 is still beta)
   - `egui` / `egui-winit` / `egui-wgpu` 0.38.1
   - edition 2024, MSRV 1.95

## Why wgpu + winit + egui

- **winit** is the de-facto cross-platform window and event loop for native Rust, with a stable 0.30 API on macOS, Windows, and Linux.
- **wgpu** presents through Metal on macOS, DX12/Vulkan on Windows, and Vulkan on Linux, which matches the required native backends without writing three renderers.
- **egui** provides immediate-mode menus, panels, and docking-style slots that an office shell can restyle, without committing `IDEA` to a retained widget toolkit.
- The combination is already used by many Rust desktop tools and keeps the foundation small enough to audit.

## Why two repositories

- `RUST-METAL` can stay a framework: four crates, no office document model.
- `IDEA` can iterate on `CUBE` and other apps without forcing foundation consumers to pull spreadsheet or presentation engines.
- Cargo git dependencies plus a local `[patch]` override let `IDEA` developers work against a checkout of `RUST-METAL` without publishing to crates.io.

## Consequences

- `IDEA` must pin a `RUST-METAL` git `rev` and the package names `app-core`, `app-ui`, `app-render`, and `app-shell`.
- Foundation CI covers Linux, macOS, and Windows for fmt/check/test/clippy. GPU window smoke tests stay optional because hosted runners may lack a display adapter.
- wgpu major upgrades wait until `egui-wgpu` supports them.
