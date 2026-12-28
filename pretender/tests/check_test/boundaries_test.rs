//! `check` architecture-boundary gate tests over real fixtures.
//!
//! # Responsibilities
//! Pin the add-boundary-rule gate contract: `[[boundaries]]` findings fail
//! gate mode like cycles; a boundaries table on a language with no import
//! capture fails closed (D5) — never a silent green pass.
//!
//! # Rationale
//! End-to-end coverage through the built binary, mirroring the coupling
//! tests' fixture style, so the gate wiring (not just the checker) is
//! exercised.

use crate::common::*;
use serde_json::Value;
use std::path::Path;

const BOUNDARY_CONFIG: &str = "\
[[boundaries]]
from = \"src/plugins/*\"
may_use = [\"src/core/**\"]
";
/// A parseable lib root for the unknown-import fixtures (an unparseable
/// `mod` here would gate a full scan for the wrong reason).
const PARSEABLE_LIB_RS: &str = "mod core;\nmod plugins;\n";
const A_RS: &str = "use crate::core;\n\npub fn leak() -> u32 {\n    core::secret()\n}\n";
const CORE_RS: &str = "pub fn secret() -> u32 {\n    42\n}\n";

/// Write `content` to `dest`, creating parent directories.
fn write_file(dest: &Path, content: &str) -> std::path::PathBuf {
    std::fs::create_dir_all(
        dest.parent()
            .unwrap_or_else(|| panic!("parent of {dest:?}")),
    )
    .unwrap_or_else(|e| panic!("mkdir for {dest:?}: {e:?}"));
    std::fs::write(dest, content).unwrap_or_else(|e| panic!("write {dest:?}: {e:?}"));
    dest.to_path_buf()
}

/// Seed a project with `(path, content)` files, the `pretender.toml` config
/// among them.
fn seed(dir: &Path, files: &[(&str, &str)]) {
    for (rel, content) in files {
        write_file(&dir.join(rel), content);
    }
}

/// Run `check` in `dir` with `args` and return (stdout, exit code).
fn check_run(dir: &Path, args: &[&str]) -> (String, Option<i32>) {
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
        output.status.code(),
    )
}

/// Parse stdout as the check JSON envelope.
fn envelope(stdout: &str) -> Value {
    serde_json::from_str(stdout)
        .unwrap_or_else(|e| panic!("envelope parse: {e:?}; stdout: {stdout}"))
}

#[test]
fn test_gate_fails_on_boundary_violation() {
    // add-boundary-rule tasks 3.4/3.5: a governed file importing outside its
    // `may_use` union fails the gate like a cycle — independent of the
    // baseline (no baseline file exists here).
    let dir = tempdir();
    seed(
        &dir,
        &[
            ("pretender.toml", BOUNDARY_CONFIG),
            ("src/lib.rs", PARSEABLE_LIB_RS),
            ("src/core.rs", CORE_RS),
            ("src/plugins/leaky.rs", A_RS),
        ],
    );

    let (stdout, code) = check_run(&dir, &["--mode", "gate", "--format", "json"]);
    assert_eq!(
        code,
        Some(1),
        "boundary crossing must fail the gate; stdout: {stdout}"
    );
    let env = envelope(&stdout);
    let boundaries = env["data"]["boundaries"]
        .as_array()
        .unwrap_or_else(|| panic!("boundaries present in: {stdout}"));
    assert_eq!(boundaries.len(), 1, "exactly one finding: {stdout}");
    assert_eq!(
        boundaries[0]["from"].as_str(),
        Some("src/plugins/leaky.rs"),
        "finding names the governed file: {stdout}"
    );
    // Like cycles, boundary findings gate via the exit code; `ok` stays
    // true because there is no structured warning for a plain finding.
}

#[test]
fn test_boundary_violation_fails_even_when_in_baseline() {
    // Architecture rules are not debt you can file away: a boundary finding
    // whose key is adopted into pretender-baseline.json still fails.
    let dir = tempdir();
    seed(
        &dir,
        &[
            ("pretender.toml", BOUNDARY_CONFIG),
            ("src/lib.rs", PARSEABLE_LIB_RS),
            ("src/core.rs", CORE_RS),
            ("src/plugins/leaky.rs", A_RS),
        ],
    );

    let (stdout, _) = check_run(&dir, &["--adopt", "--mode", "gate", "--format", "json"]);
    let baseline = dir.join("pretender-baseline.json");
    assert!(
        baseline.exists(),
        "adopt writes the baseline next to pretender.toml; stdout: {stdout}"
    );

    let (stdout, code) = check_run(&dir, &["--mode", "gate", "--format", "json"]);
    assert_eq!(
        code,
        Some(1),
        "baselined boundary finding must still fail the gate; stdout: {stdout}"
    );
    let env = envelope(&stdout);
    let boundaries = env["data"]["boundaries"]
        .as_array()
        .unwrap_or_else(|| panic!("boundaries present in: {stdout}"));
    assert_eq!(boundaries.len(), 1, "finding still reported: {stdout}");
}

#[test]
fn test_boundaries_fail_closed_without_import_capture() {
    // add-boundary-rule D5: a [[boundaries]] table governing a language with
    // no import capture must fail loudly — never a silent green pass.
    let dir = tempdir();
    seed(
        &dir,
        &[
            ("pretender.toml", BOUNDARY_CONFIG),
            (
                "plugins/leaky.py",
                "import core\n\ndef leak():\n    return core.secret()\n",
            ),
            ("core.py", "def secret():\n    return 42\n"),
        ],
    );

    let (stdout, code) = check_run(&dir, &["--mode", "gate", "--format", "json"]);
    assert_eq!(code, Some(1), "gate fails closed; stdout: {stdout}");
    let env = envelope(&stdout);
    let message = env["data"]["boundaries_policy_gap"]
        .as_str()
        .unwrap_or_else(|| panic!("boundaries_policy_gap present: {stdout}"));
    assert!(message.contains("NOT evaluated"), "message: {message}");
    assert!(
        message.contains("boundaries"),
        "names the policy: {message}"
    );
    assert!(message.contains("Python"), "names the language: {message}");
    assert_eq!(env["ok"], false, "envelope must not claim ok");
    assert!(
        !env["warnings"]
            .as_array()
            .unwrap_or_else(|| panic!("warnings present"))
            .is_empty(),
        "structured warning present: {stdout}"
    );

    let (stdout, code) = check_run(
        &dir,
        &["--mode", "tiered", "--advisory-until", "2099-12-31"],
    );
    assert_eq!(
        code,
        Some(1),
        "a current lease must not green-light an unevaluated boundary policy; stdout: {stdout}"
    );
}

#[test]
fn test_boundaries_evaluate_on_rust_sources() {
    // Negative control: Rust has import capture, so the same configuration
    // evaluates instead of failing closed.
    let dir = tempdir();
    seed(
        &dir,
        &[
            ("pretender.toml", BOUNDARY_CONFIG),
            ("src/core.rs", CORE_RS),
            (
                "src/plugins/clean.rs",
                "pub fn clean() -> u32 {\n    1\n}\n",
            ),
        ],
    );

    let (stdout, code) = check_run(&dir, &["--mode", "gate", "--format", "json"]);
    assert_eq!(code, Some(0), "clean Rust scan passes; stdout: {stdout}");
    let env = envelope(&stdout);
    let boundaries_empty = env["data"]["boundaries"]
        .as_array()
        .map(|b| b.is_empty())
        .unwrap_or(true);
    assert!(boundaries_empty, "no findings: {stdout}");
    let gap_absent = env["data"]["boundaries_policy_gap"].is_null();
    assert!(gap_absent, "no policy gap: {stdout}");
}

mod boundaries_unknown_import_test;
