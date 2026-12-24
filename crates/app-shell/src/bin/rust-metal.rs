//! Standalone RUST-METAL demo shell.

use app_shell::{DemoApp, ShellConfig, run_app};

fn main() {
    let config = ShellConfig::with_title("RUST-METAL");
    if let Err(err) = run_app(config, DemoApp) {
        eprintln!("RUST-METAL failed: {err}");
        std::process::exit(1);
    }
}
