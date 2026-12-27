//! `check` parse-failure gate tests (pretender-dybt).
//!
//! # Responsibilities
//! Pin that a file which fails to parse produces an explicit per-file Error
//! diagnostic naming the file and reason — never a silent clean pass — and
//! that gate mode fails on it.
//!
//! # Rationale
//! Parse errors were severity Warning, so an unparseable file contributed no
//! facts while gate mode exited 0; unknown was silently treated as OK.

use crate::common::*;
use serde_json::Value;

const BROKEN_RS: &str = "fn broken( {\n    let x = ;\n}\n";

/// Run gate-mode check over the broken fixture, human format.
fn check_gate_human(dir: &std::path::Path, file: &std::path::Path) -> std::process::Output {
    pretender_cmd()
        .args(["check", "--mode", "gate"])
        .arg(file)
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .output()
        .unwrap_or_else(|e| panic!("failed to execute process: {e:?}"))
}

/// Run gate-mode check over the broken fixture, JSON format.
fn check_gate_json(dir: &std::path::Path, file: &std::path::Path) -> std::process::Output {
    pretender_cmd()
        .args(["check", "--mode", "gate", "--format", "json"])
        .arg(file)
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .output()
        .unwrap_or_else(|e| panic!("failed to execute process: {e:?}"))
}

#[test]
fn test_gate_fails_when_rust_file_fails_to_parse() {
    let (dir, staged) = write_temp_file("src/broken.rs", BROKEN_RS);

    let human = check_gate_human(&dir, &staged);
    assert_eq!(
        human.status.code(),
        Some(1),
        "unparseable file must fail the gate; stdout: {}, stderr: {}",
        String::from_utf8_lossy(&human.stdout),
        String::from_utf8_lossy(&human.stderr),
    );
    let stderr = String::from_utf8_lossy(&human.stderr);
    assert!(
        stderr.contains("Failed to parse") && stderr.contains("broken.rs"),
        "the report names the file and reason; stderr: {stderr}"
    );

    let json = check_gate_json(&dir, &staged);
    assert_eq!(json.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&json.stdout);
    let env: Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("envelope parse: {e:?}; stdout: {stdout}"));
    let diagnostic = &env["data"]["files"][0]["diagnostics"][0];
    assert_eq!(diagnostic["severity"], "Error", "diagnostic: {stdout}");
    let message = diagnostic["message"]
        .as_str()
        .unwrap_or_else(|| panic!("diagnostic message present: {stdout}"));
    assert!(message.contains("Failed to parse"), "message: {message}");
    assert!(message.contains("broken.rs"), "names the file: {message}");
    let names_reason = message.contains("at line") || message.contains("syntax error");
    assert!(names_reason, "names the error reason: {message}");
}

#[test]
fn test_tiered_mode_still_reports_parse_failures_visibly() {
    // Advisory modes exit 0 by design, but the finding must be explicit —
    // not a clean pass.
    let (dir, staged) = write_temp_file("src/broken.rs", BROKEN_RS);
    let output = pretender_cmd()
        .args([
            "check",
            "--mode",
            "tiered",
            "--advisory-until",
            "2099-12-31",
        ])
        .arg(&staged)
        .current_dir(&dir)
        .env("NO_COLOR", "1")
        .output()
        .unwrap_or_else(|e| panic!("failed to execute process: {e:?}"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Failed to parse"),
        "advisory runs still surface the parse failure; stderr: {stderr}"
    );
}
