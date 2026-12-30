use anyhow::{bail, Context};
use std::{fs, path::Path, process::Command};

// A Rust exercise is tested inside a runner package: the package's
// `tests/exercise.rs` includes the file, next to the ready code in its library.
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
    let source = file_path
        .canonicalize()
        .with_context(|| format!("failed to find exercise: {}", file_path.display()))?;
    let tests = package.join("tests");
    fs::create_dir_all(&tests)?;
    // `include!` keeps compiler messages and panics pointing at the exercise itself.
    fs::write(
        tests.join("exercise.rs"),
        format!("include!({source:?});\n"),
    )?;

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
