# RUST-METAL

`RUST-METAL`은 `IDEA` 오피스 스위트(이후 `CUBE` 3D 스프레드시트 등)가 공유하는 **크로스플랫폼 네이티브 Rust 데스크톱 앱 파운데이션**입니다. macOS, Windows, Linux에서 동일한 창/렌더/셸 경계를 제공합니다.

이 저장소는 라이브러리/프레임워크 워크스페이스입니다. 웹 앱이 아니며, `CUBE` / `sheet-core` / `PAPER` / `PRESENT` 크레이트는 포함하지 않습니다.

## 역할

- 창, GPU 표면, egui 셸 크롬, 명령 디스패치, undo/redo, 모듈 경계를 한곳에서 제공합니다.
- 다운스트림 앱(`IDEA` 등)은 도메인 로직만 구현하고 `app-shell`의 `run_app`으로 데스크톱 창을 띄웁니다.
- 3D 뷰포트는 `app-render`의 `ViewportPass` 훅으로 나중에 연결합니다.

## 크레이트 맵

| 크레이트 | 종류 | 책임 |
| --- | --- | --- |
| `app-core` | lib | 앱 상태, 명령/액션 디스패치, undo/redo, `AppModule` 경계. UI/GPU/창 의존성 없음 |
| `app-ui` | lib | egui 메뉴바, 툴바, 도킹 패널 슬롯, 상태바, 테마/단축키 레지스트리 |
| `app-render` | lib | `wgpu` + `egui-wgpu` 표면, 리사이즈, 클리어 패스, egui 오버레이, `ViewportPass` |
| `app-shell` | lib + bin | `winit` 이벤트 루프, `run_app` / `ShellConfig` / 로깅. 데모 바이너리 `rust-metal` |

의존 방향: `app-shell` → `app-ui` + `app-render` + `app-core`. `app-ui` → `app-core`. `app-core`는 독립입니다.

검증된 스택 (`rustc 1.100.1`, edition `2024`, MSRV `1.95`):

- `wgpu = "30.0.2"` (`egui-wgpu` 0.38.1 요구. 31로 올리지 않음)
- `winit = "0.30.13"` (`0.31`은 beta)
- `egui` / `egui-wgpu` / `egui-winit` `0.38.1` (`default_fonts`)
- `pollster = "1.0.3"`, `tracing = "0.1.45"`, `tracing-subscriber = "0.3.24"`, `thiserror = "2.0.24"`

## IDEA 등 다운스트림에서 쓰는 방법

`IDEA` 저장소의 `Cargo.toml`에서 git 의존성으로 참조합니다. 워크스페이스 루트가 가상 매니페스트이므로 `package`를 명시합니다.

```toml
[dependencies]
app-core = { git = "https://github.com/ellystargram/RUST-METAL", package = "app-core", rev = "<COMMIT_SHA>" }
app-ui = { git = "https://github.com/ellystargram/RUST-METAL", package = "app-ui", rev = "<COMMIT_SHA>" }
app-render = { git = "https://github.com/ellystargram/RUST-METAL", package = "app-render", rev = "<COMMIT_SHA>" }
app-shell = { git = "https://github.com/ellystargram/RUST-METAL", package = "app-shell", rev = "<COMMIT_SHA>" }
```

로컬에서 `RUST-METAL`을 수정하며 `IDEA`를 빌드할 때는 `IDEA/.cargo/config.toml`에 `[patch]`를 둡니다.

```toml
[patch."https://github.com/ellystargram/RUST-METAL"]
app-core = { path = "../RUST-METAL/crates/app-core" }
app-ui = { path = "../RUST-METAL/crates/app-ui" }
app-render = { path = "../RUST-METAL/crates/app-render" }
app-shell = { path = "../RUST-METAL/crates/app-shell" }
```

최소 호스트 예시:

```rust
use app_shell::{run_app, HostApp, HostFrame, ShellConfig};

struct IdeaApp;

impl HostApp for IdeaApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut HostFrame<'_>) {
        ui.label("IDEA host viewport");
        let _ = frame;
    }
}

fn main() {
    run_app(ShellConfig::with_title("IDEA"), IdeaApp).unwrap();
}
```

`egui::Ui`를 쓰려면 호스트가 `egui`에 직접 의존하거나, 이후 `app-shell`이 re-export하는 경로를 사용하면 됩니다. 현재 데모는 `app-shell` 내부에서 egui를 사용합니다.

## OS 사전 요구 사항

공통: Rust `1.100.1` (또는 MSRV `1.95` 이상), `rustfmt`, `clippy`.

### Linux

X11 또는 Wayland 세션, Vulkan 로더/드라이버.

Debian/Ubuntu 예시:

```bash
sudo apt-get install -y \
  build-essential pkg-config clang \
  libx11-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev \
  libxrandr-dev libxcursor-dev libxi-dev libxinerama-dev \
  libvulkan-dev mesa-vulkan-drivers vulkan-tools
```

헤드리스 CI에서는 `fmt` / `check` / `test` / `clippy`만 수행하면 GPU 창이 없어도 됩니다. 창 스모크 테스트는 디스플레이와 Vulkan 어댑터가 필요합니다.

### macOS

Xcode Command Line Tools. 렌더러는 Metal 백엔드를 사용합니다.

### Windows

Visual Studio Build Tools (MSVC). 렌더러는 DX12를 우선하고 Vulkan을 함께 허용합니다.

## 빌드 / 테스트

```bash
cargo fmt --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets
```

데모 창 (제목 `RUST-METAL`):

```bash
cargo run -p app-shell --bin rust-metal
```

Linux 스모크 테스트에는 `DISPLAY` 또는 `WAYLAND_DISPLAY`, Vulkan 어댑터, 그리고 `libxkbcommon-x11-0` 런타임이 필요합니다. 이 클라우드 VM에서는 X11 `DISPLAY=:1`과 Mesa llvmpipe Vulkan 어댑터로 창이 기동되는 것을 확인했습니다. `vulkaninfo`는 이 환경의 X visual 때문에 `X_CreateWindow BadMatch`로 실패할 수 있지만, wgpu는 동일 세션에서 Vulkan 표면을 만들었습니다.

## 문서

- [ARCHITECTURE.md](ARCHITECTURE.md) — 크레이트 의존 화살표, 확장 훅, 백엔드
- [docs/adr/0001-two-repo-and-stack.md](docs/adr/0001-two-repo-and-stack.md) — 스택과 저장소 분리 이유
- [docs/ci.md](docs/ci.md) — CI 매트릭스 계획

라이선스: 코드는 [MIT](LICENSE)입니다. 번들 한글 글꼴 Pretendard v1.3.9는 SIL Open Font License 1.1이며, 자세한 내용은 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)를 참고합니다.
