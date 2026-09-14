use std::{
    fs::{create_dir_all, read_dir, read_to_string, write},
    path::{Path, PathBuf},
    process::{Command, Output},
};
use tempfile::TempDir;

/// Spawns the real binary. `current_dir` isolates the config search
/// (CWD + indir) to the temp dir.
fn run_build(base: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_swcrypts"))
        .args(args)
        .current_dir(base)
        .output()
        .expect("failed to spawn swcrypts")
}

fn setup_fixture(base: &Path) -> (PathBuf, PathBuf) {
    let input = base.join("in");
    let output = base.join("out");
    create_dir_all(&input).unwrap();
    write(input.join("index.html"), "<h1>Hello</h1>").unwrap();
    write(input.join("style.css"), "body { color: red; }").unwrap();
    write(input.join("app.js"), "console.log('hi');").unwrap();
    (input, output)
}

fn enc_file_count(dir: &Path) -> usize {
    read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().ends_with(".swcrypts.enc"))
        .count()
}

#[test]
fn encrypts_a_static_site() {
    let base = TempDir::new().unwrap();
    let (input, output) = setup_fixture(base.path());

    let out = run_build(
        base.path(),
        &[
            "build",
            "-i",
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "-p",
            "test-password",
            "-s",
            "0123456789abcdef0123456789abcdef",
        ],
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // Entry point replaced with wrapper, original content gone
    let index = read_to_string(output.join("index.html")).unwrap();
    assert!(index.contains("This page is encrypted!"));
    assert!(!index.contains("<h1>Hello</h1>"));

    assert!(output.join("__swcrypts_sw.js").exists());
    assert_eq!(enc_file_count(&output), 3);
}

#[test]
fn refuses_invalid_salt() {
    let base = TempDir::new().unwrap();
    let (input, output) = setup_fixture(base.path());

    let out = run_build(
        base.path(),
        &[
            "build",
            "-i",
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "-p",
            "pw",
            "-s",
            "not-a-valid-salt",
        ],
    );
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Salt must be a valid hex string"));
}
