use anyhow::{bail, Context};
use std::{fs, path::Path, process::Command};

// A Rust exercise is tested inside a runner package: the file becomes the
// package's `tests/exercise.rs`, next to the ready code in its library.
fn runner_package(file_path: &Path) -> &'static str {
    if file_path.iter().any(|part| part == "stark_stwo") {
        "runner-stwo"
    } else {
        "runner-stark"
    }
}

/// Runs `cargo test` on the exercise. With `build_only`, the tests are only compiled.
pub fn cargo_test(file_path: &Path, build_only: bool) -> anyhow::Result<String> {
    let package = Path::new(runner_package(file_path));
    let source = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read exercise: {}", file_path.display()))?;
    let tests = package.join("tests");
    fs::create_dir_all(&tests)?;
    // Writing (rather than copying) gives the file a new timestamp for cargo to notice.
    fs::write(tests.join("exercise.rs"), source)?;

    let mut cargo = Command::new("cargo");
    cargo
        .args(["test", "--quiet", "--test", "exercise"])
        .current_dir(package);
    if build_only {
        cargo.arg("--no-run");
    }
    // starklings runs under its own toolchain. A package that pins one gets the pinned one.
    if package.join("rust-toolchain.toml").exists() {
        cargo.env_remove("RUSTUP_TOOLCHAIN");
    }

    let status = cargo.status().context("failed to start cargo")?;
    if !status.success() {
        bail!("{} did not pass", file_path.display());
    }
    Ok(String::new())
}
