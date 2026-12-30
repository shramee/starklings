//! Runs the Rust STARK exercises and their solutions through the starklings CLI.
#![cfg(unix)]

use assert_cmd::prelude::*;
use serial_test::serial;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Exercise {
    name: String,
    path: String,
}

fn rust_exercises(wanted: fn(&str) -> bool) -> Vec<Exercise> {
    let info: toml::Value = toml::from_str(&fs::read_to_string("info.toml").unwrap()).unwrap();
    info["exercises"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| Exercise {
            name: e["name"].as_str().unwrap().into(),
            path: e["path"].as_str().unwrap().into(),
        })
        .filter(|e| e.path.ends_with(".rs") && wanted(&e.path))
        .collect()
}

// A starklings folder whose exercises are the solutions.
fn solutions_folder(name: &str, exercises: &[Exercise]) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    for part in ["solutions", "runner-stark", "runner-stwo"] {
        symlink(repo.join(part), folder.join(part)).unwrap();
    }
    let info: String = exercises
        .iter()
        .map(|e| {
            let path = e.path.replacen("exercises/", "solutions/", 1);
            format!(
                "[[exercises]]\nname = \"{}\"\npath = \"{path}\"\nmode = \"test\"\nhint = \"\"\n",
                e.name
            )
        })
        .collect();
    fs::write(folder.join("info.toml"), info).unwrap();
    folder
}

fn solutions_pass(name: &str, exercises: Vec<Exercise>) {
    assert!(!exercises.is_empty());
    Command::cargo_bin("starklings")
        .unwrap()
        .args(["verify", "--stark-pre"])
        .current_dir(solutions_folder(name, &exercises))
        .assert()
        .success();
}

// An exercise with a `todo!()` left in it compiles, and fails there.
fn unsolved_exercises_fail_on_the_missing_piece(exercises: Vec<Exercise>) {
    for exercise in exercises {
        if !fs::read_to_string(&exercise.path)
            .unwrap()
            .contains("todo!()")
        {
            continue;
        }
        let output = Command::cargo_bin("starklings")
            .unwrap()
            .args(["run", &exercise.name])
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            !output.status.success() && stdout.contains("not yet implemented"),
            "{}:\n{stdout}\n{}",
            exercise.name,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn is_stwo(path: &str) -> bool {
    path.contains("stark_stwo")
}

#[test]
fn the_maths_exercises_are_optional() {
    let first = |flag: &str| {
        let output = Command::cargo_bin("starklings")
            .unwrap()
            .args(["list", "--names", flag])
            .output()
            .unwrap();
        let names = String::from_utf8(output.stdout).unwrap();
        names.lines().next().unwrap().to_string()
    };
    assert_eq!(first("--stark-pre"), "field1");
    assert_eq!(first("--stark"), "trace1");
}

#[test]
#[serial]
fn stark_solutions_pass() {
    solutions_pass("stark", rust_exercises(|path| !is_stwo(path)));
}

#[test]
#[serial]
fn stark_exercises_need_solving() {
    unsolved_exercises_fail_on_the_missing_piece(rust_exercises(|path| !is_stwo(path)));
}

// Stwo needs its own nightly and takes a while to build: run these with `-- --ignored`.
#[test]
#[serial]
#[ignore]
fn stwo_solutions_pass() {
    solutions_pass("stwo", rust_exercises(is_stwo));
}

#[test]
#[serial]
#[ignore]
fn stwo_exercises_need_solving() {
    unsolved_exercises_fail_on_the_missing_piece(rust_exercises(is_stwo));
}
