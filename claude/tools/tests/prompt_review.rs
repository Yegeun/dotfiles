//! The binary's output on a made-up history must match what the Python original printed for
//! it (`tests/fixtures/expected-*.txt`, generated with `TZ=UTC` before the original was removed).

use std::process::Command;

fn output(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_prompt-review"))
        .args(["--history", "tests/fixtures/history.jsonl"])
        .args(args)
        .env("TZ", "UTC")
        .output()
        .expect("prompt-review runs");
    assert!(out.status.success());
    String::from_utf8(out.stdout).expect("UTF-8 output")
}

#[test]
fn everything_matches_the_original() {
    assert_eq!(output(&[]), include_str!("fixtures/expected-all.txt"));
}

#[test]
fn one_project_matches_the_original() {
    assert_eq!(
        output(&["--project", "/p"]),
        include_str!("fixtures/expected-project.txt")
    );
}

#[test]
fn one_sample_per_habit_matches_the_original() {
    assert_eq!(
        output(&["--samples", "1"]),
        include_str!("fixtures/expected-samples.txt")
    );
}

#[test]
fn a_window_of_days_drops_everything_older() {
    // The made-up history is from early 2026, so the last day holds none of it.
    assert!(output(&["--days", "1"]).starts_with("Prompts: 0 total, 0 typed, 0 slash commands\n"));
}

#[test]
fn a_missing_history_file_is_an_error_not_a_panic() {
    let out = Command::new(env!("CARGO_BIN_EXE_prompt-review"))
        .args(["--history", "tests/fixtures/none.jsonl"])
        .output()
        .expect("prompt-review runs");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("cannot read"));
}
