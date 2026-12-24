# Architecture

`RUST-METAL` is a four-crate workspace. Downstream hosts (`IDEA` and later office apps) depend on these crates; they do not live in this repository.

## Dependency arrows

```
                    ┌─────────────┐
                    │  app-shell  │  winit event loop, run_app, logging
                    └──────┬──────┘
           ┌───────────────┼───────────────┐
           ▼               ▼               ▼
     ┌──────────┐   ┌────────────┐   ┌───────────┐
     │  app-ui  │   │ app-render │   │ app-core  │
     └────┬─────┘   └─────┬──────┘   └───────────┘
          │               │                ▲
          │               │                │
          └───────────────┴────────────────┘
                    app-ui → app-core
                    app-render → wgpu, egui-wgpu  (no app-core)
                    app-core → (no UI / GPU / windowing)
```

- `app-core` is the only crate allowed in headless domain tests.
- `app-ui` may read `app-core` action ids and draw egui chrome. It does not open windows or talk to wgpu.
- `app-render` owns the GPU surface and egui overlay. Host 3D code enters through `ViewportPass`.
- `app-shell` is the integration crate. Hosts implement `HostApp` and call `run_app`.

## Frame flow

1. `winit` delivers a `RedrawRequested` event.
2. `egui-winit` converts window input into `RawInput`.
3. `app-ui::draw_shell` paints the dedicated titlebar, tab bar, launcher or host viewport, and floating glass islands, then the host `HostApp::ui` fills a document viewport.
4. Chrome and host actions are routed: theme, tab, and drawer-pin actions stay in the shell; other actions go to `AppCore::dispatch` (modules, then command handlers, then undo history).
5. `app-render::Renderer` clears the swapchain, optionally runs `ViewportPass` when the active tab is `ViewportMode::Custom3D`, then draws the egui overlay and presents.

## Extension hooks for host apps

| Hook | Crate | Purpose |
| --- | --- | --- |
| `AppModule` | `app-core` | Register commands and observe actions without UI |
| `CommandDispatcher` | `app-core` | Named action → state mutation + optional history entry |
| `History` / `UndoStack` | `app-core` | Undo/redo boundary |
| `ShellChrome` | `app-ui` | Replace menus, toolbar, shortcuts, panel titles |
| `ViewportPass` | `app-render` | Record 3D/custom GPU work before the egui overlay |
| `HostApp` | `app-shell` | `on_start`, `ui`, `on_action`, optional `viewport_pass` |
| `ShellConfig` | `app-shell` | Title, size, vsync, log filter |

`IDEA` should keep document crates (`CUBE`, `sheet-core`, …) in its own workspace and implement `HostApp` + `AppModule` + `ViewportPass`.

## Cross-platform backends

| OS | Windowing | GPU backends requested |
| --- | --- | --- |
| macOS | winit | Metal |
| Windows | winit | DX12 and Vulkan |
| Linux | winit (X11/Wayland) | Vulkan |

`native_backends()` in `app-render` encodes this table. Adapter selection still requires a surface-compatible GPU. Presentation prefers FIFO when vsync is enabled.

wgpu 30 presents with `Queue::present` after `Surface::get_current_texture`. Surface configuration includes `color_space` (left at `Auto` via `get_default_config`).

## What this repo does not contain

Office document engines and product crates stay out of `RUST-METAL` so the foundation can version independently and be consumed as a Cargo git dependency.
