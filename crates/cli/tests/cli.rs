//! End-to-end checks with the real OCR engine on the synthetic corpus.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/synthetic")
        .join(name)
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_snipcensor"))
        .args(args)
        .output()
        .expect("run")
}

#[test]
fn redact_writes_a_new_file_and_leaves_the_source_alone() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("clean.png");
    let src = fixture("terminal-env.png");
    let before = std::fs::read(&src).unwrap();
    let r = run(&[
        "redact",
        src.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "-p",
        "developer",
        "--no-review",
    ]);
    let text =
        String::from_utf8_lossy(&r.stdout).into_owned() + &String::from_utf8_lossy(&r.stderr);
    assert!(r.status.success(), "{text}");
    assert_eq!(std::fs::read(&src).unwrap(), before);
    assert_ne!(std::fs::read(&out).unwrap(), before);
    assert!(
        text.contains("re-scan of the result: no configured matches"),
        "{text}"
    );
    for secret in ["correct-horse", "dana", "10.24", "AKIA"] {
        assert!(
            !text.contains(secret),
            "recognised text leaked to the terminal"
        );
    }

    // Running again must not overwrite.
    let again = run(&[
        "redact",
        src.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--no-review",
    ]);
    assert_eq!(again.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&again.stderr).contains("never overwrites"));
}

#[test]
fn redact_needs_an_explicit_no_review() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("x.png");
    let r = run(&[
        "redact",
        fixture("tiny-text.png").to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
    ]);
    assert_eq!(r.status.code(), Some(1));
    assert!(!out.exists());
}

#[test]
fn uncertain_results_are_not_written() {
    let dir = tempfile::tempdir().unwrap();
    let blank = dir.path().join("blank.png");
    image::RgbImage::from_pixel(400, 200, image::Rgb([240, 240, 240]))
        .save(&blank)
        .unwrap();
    let out = dir.path().join("out.png");
    let r = run(&[
        "redact",
        blank.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--no-review",
    ]);
    assert_eq!(r.status.code(), Some(2));
    assert!(!out.exists());
}

#[test]
fn scan_can_gate_ci() {
    let hit = run(&[
        "scan",
        "--fail-on-match",
        fixture("chat-dark.png").to_str().unwrap(),
    ]);
    assert_eq!(hit.status.code(), Some(3));
    let clean = run(&[
        "scan",
        "--fail-on-match",
        fixture("lookalikes.png").to_str().unwrap(),
    ]);
    assert_eq!(clean.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&clean.stdout).contains("no configured matches detected"));
}
