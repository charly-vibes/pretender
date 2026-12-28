//! Unknown-import fail rule for `[[boundaries]]` (add-boundary-rule 3.3 /
//! 4.3, design D3): merge-base presence decides finding vs. observation.
//!
//! Split verbatim from `boundaries_test.rs` so both stay within the gate's
//! file-lines cap; scenarios (a)-(e) and every assertion are unchanged.
//! Fixture helpers (config consts, `write_file`, `seed`, `check_run`,
//! `envelope`) come from the sibling module via `super::*`.

use super::*;
use std::path::Path;

// ---------------------------------------------------------------------------
// Unknown-import fail rule (add-boundary-rule 3.3 / 4.3, design D3)
// ---------------------------------------------------------------------------

const GHOST_IMPORT: &str = "use crate::ghost;\n";

/// A governed file without the import under test (a clean merge base).
const CLEAN_LEAKY: &str = "pub fn leak() -> u32 {\n    1\n}\n";

/// Like `check_run`, but also returns stderr (the degrade warning lands
/// there).
fn check_run_full(dir: &Path, args: &[&str]) -> (String, String, Option<i32>) {
    let output = pretender_cmd()
        .args(["check"])
        .args(args)
        .arg(".")
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .output()
        .unwrap_or_else(|e| panic!("failed to execute process: {e:?}"));
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
        output.status.code(),
    )
}

/// Seed the boundary project, commit everything, and return the base
/// commit SHA for `--diff-base`.
fn committed_project(dir: &Path, leaky: &str) -> String {
    git_init(dir);
    seed(
        dir,
        &[
            ("pretender.toml", BOUNDARY_CONFIG),
            ("src/lib.rs", PARSEABLE_LIB_RS),
            ("src/core.rs", CORE_RS),
            ("src/plugins/leaky.rs", leaky),
        ],
    );
    git_add(dir, dir);
    git_commit(dir, "base");
    let output = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("git rev-parse HEAD: {e:?}"));
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

#[test]
fn test_new_unresolved_import_fails_the_gate() {
    // (a) A newly added unresolvable import in a boundary-scoped file is a
    // failing boundary finding.
    let dir = tempdir();
    let base = committed_project(&dir, CLEAN_LEAKY);
    write_file(
        &dir.join("src/plugins/leaky.rs"),
        &format!("{CLEAN_LEAKY}\n{GHOST_IMPORT}"),
    );

    let (stdout, _stderr, code) = check_run_full(
        &dir,
        &["--mode", "gate", "--format", "json", "--diff-base", &base],
    );
    assert_eq!(
        code,
        Some(1),
        "new unresolved import must fail the gate; stdout: {stdout}"
    );
    let env = envelope(&stdout);
    let boundaries = env["data"]["boundaries"].as_array().unwrap();
    assert_eq!(boundaries.len(), 1, "one finding: {stdout}");
    assert_eq!(boundaries[0]["target"].as_str(), Some("use crate::ghost;"));
    let observations = env["data"]["boundary_observations"].as_array();
    assert!(
        observations.map(|o| o.is_empty()).unwrap_or(true),
        "no observations: {stdout}"
    );
}

#[test]
fn test_preexisting_unresolved_import_is_observation_only() {
    // (b) The same unresolved import text at the merge base, file otherwise
    // changed: observation only, the gate passes.
    let dir = tempdir();
    let base = committed_project(&dir, &format!("{GHOST_IMPORT}{CLEAN_LEAKY}"));
    write_file(
        &dir.join("src/plugins/leaky.rs"),
        &format!("{GHOST_IMPORT}{CLEAN_LEAKY}\npub fn extra() -> u32 {{\n    2\n}}\n"),
    );

    let (stdout, _stderr, code) = check_run_full(
        &dir,
        &["--mode", "gate", "--format", "json", "--diff-base", &base],
    );
    assert_eq!(
        code,
        Some(0),
        "gate passes on pre-existing debt; stdout: {stdout}"
    );
    let env = envelope(&stdout);
    let boundaries_empty = env["data"]["boundaries"]
        .as_array()
        .map(|b| b.is_empty())
        .unwrap_or(true);
    assert!(boundaries_empty, "no findings: {stdout}");
    let observations = env["data"]["boundary_observations"]
        .as_array()
        .unwrap_or_else(|| panic!("boundary_observations present: {stdout}"));
    assert_eq!(observations.len(), 1, "one observation: {stdout}");
    assert_eq!(
        observations[0]["target"].as_str(),
        Some("use crate::ghost;")
    );
}

#[test]
fn test_rewritten_unresolved_import_fails_as_new() {
    // (c) `use crate::a;` -> `use crate::a::b;` (both unresolvable): the
    // rewrite is new text and fails.
    let dir = tempdir();
    let base = committed_project(&dir, "use crate::a;\n\npub fn leak() -> u32 {\n    1\n}\n");
    write_file(
        &dir.join("src/plugins/leaky.rs"),
        "use crate::a::b;\n\npub fn leak() -> u32 {\n    1\n}\n",
    );

    let (stdout, _stderr, code) = check_run_full(
        &dir,
        &["--mode", "gate", "--format", "json", "--diff-base", &base],
    );
    assert_eq!(
        code,
        Some(1),
        "rewritten unresolved import fails; stdout: {stdout}"
    );
    let env = envelope(&stdout);
    let boundaries = env["data"]["boundaries"].as_array().unwrap();
    assert_eq!(boundaries.len(), 1, "one finding: {stdout}");
    assert_eq!(boundaries[0]["target"].as_str(), Some("use crate::a::b;"));
}

#[test]
fn test_formatting_only_reflow_keeps_base_presence() {
    // (d) Reflowing `use crate::{ghost, phantom};` across lines (same
    // symbols) keeps merge-base presence: observation, not a re-failure.
    let dir = tempdir();
    let base = committed_project(
        &dir,
        "use crate::{ghost, phantom};\n\npub fn leak() -> u32 {\n    1\n}\n",
    );
    write_file(
        &dir.join("src/plugins/leaky.rs"),
        "use crate::{\n    ghost,\n    phantom,\n};\n\npub fn leak() -> u32 {\n    1\n}\n",
    );

    let (stdout, _stderr, code) = check_run_full(
        &dir,
        &["--mode", "gate", "--format", "json", "--diff-base", &base],
    );
    assert_eq!(code, Some(0), "reflow must not re-fail; stdout: {stdout}");
    let env = envelope(&stdout);
    let boundaries_empty = env["data"]["boundaries"]
        .as_array()
        .map(|b| b.is_empty())
        .unwrap_or(true);
    assert!(boundaries_empty, "no findings: {stdout}");
    let observations = env["data"]["boundary_observations"]
        .as_array()
        .unwrap_or_else(|| panic!("boundary_observations present: {stdout}"));
    assert_eq!(observations.len(), 1, "one observation: {stdout}");
}

#[test]
fn test_no_merge_base_degrades_to_report_only_with_warning() {
    // (e) A full scan has no merge base: unresolved imports are
    // observations with an explicit warning; the gate passes.
    let dir = tempdir();
    git_init(&dir);
    seed(
        &dir,
        &[
            ("pretender.toml", BOUNDARY_CONFIG),
            ("src/lib.rs", PARSEABLE_LIB_RS),
            ("src/core.rs", CORE_RS),
            (
                "src/plugins/leaky.rs",
                &format!("{GHOST_IMPORT}{CLEAN_LEAKY}"),
            ),
        ],
    );

    let (stdout, stderr, code) = check_run_full(&dir, &["--mode", "gate", "--format", "json"]);
    assert_eq!(
        code,
        Some(0),
        "report-only degrade passes; stdout: {stdout}"
    );
    let env = envelope(&stdout);
    let boundaries_empty = env["data"]["boundaries"]
        .as_array()
        .map(|b| b.is_empty())
        .unwrap_or(true);
    assert!(boundaries_empty, "no findings: {stdout}");
    let observations = env["data"]["boundary_observations"]
        .as_array()
        .unwrap_or_else(|| panic!("boundary_observations present: {stdout}"));
    assert_eq!(observations.len(), 1, "one observation: {stdout}");
    assert!(
        stderr.contains("boundary unknown-import comparison unavailable"),
        "explicit degrade warning on stderr: {stderr}"
    );
}
