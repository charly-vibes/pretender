//! `check` coupling and import-cycle gate tests over real Rust fixtures.
//!
//! # Responsibilities
//! End-to-end regression for import resolution (pretender-psf5/7nq3): two
//! real .rs files importing each other via `use crate::…` must fail gate
//! mode with a cycle finding whose participants match; pin the documented
//! diff-only limitation (cycles wholly outside the diff stay invisible);
//! and pin the fail-closed policy for limits that cannot be evaluated
//! (pretender-7ykn).
//!
//! # Rationale
//! The pre-resolution checks fed file paths as imports, so they never
//! exercised real source text; these tests parse actual .rs files through
//! the built binary.

use crate::common::*;
use serde_json::Value;
use std::path::Path;

const CYCLE_CONFIG: &str = "[thresholds.coupling]\ncycle_detection = true\n";
const CAPTURE_CONFIG: &str = "[thresholds.coupling]\nce_max = 5\n";
const LIB_RS: &str = "mod a;\nmod b;\n";
const A_RS: &str = "use crate::b;\n\npub fn ping() -> u32 {\n    b::pong()\n}\n";
const B_RS: &str = "use crate::a;\n\npub fn pong() -> u32 {\n    a::ping()\n}\n";
const PLAIN_RS: &str = "pub fn plain() -> u32 {\n    1\n}\n";
const TOUCHED_RS: &str = "pub fn plain() -> u32 {\n    1 + 1\n}\n";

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

/// What one `check` run produced: stdout, stderr, and the exit code.
struct CheckRun {
    stdout: String,
    stderr: String,
    code: Option<i32>,
}

/// Run `check` in `dir` with `args`.
fn check_run(dir: &Path, args: &[&str]) -> CheckRun {
    let output = pretender_cmd()
        .args(["check"])
        .args(args)
        .arg(".")
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .output()
        .unwrap_or_else(|e| panic!("failed to execute process: {e:?}"));
    CheckRun {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        code: output.status.code(),
    }
}

/// Parse stdout as the check JSON envelope.
fn envelope(stdout: &str) -> Value {
    serde_json::from_str(stdout)
        .unwrap_or_else(|e| panic!("envelope parse: {e:?}; stdout: {stdout}"))
}

#[test]
fn test_gate_fails_on_real_rust_import_cycle() {
    let dir = tempdir();
    seed(
        &dir,
        &[
            ("pretender.toml", CYCLE_CONFIG),
            ("src/lib.rs", LIB_RS),
            ("src/a.rs", A_RS),
            ("src/b.rs", B_RS),
        ],
    );

    let run = check_run(&dir, &["--mode", "gate", "--format", "json"]);

    assert_eq!(
        run.code,
        Some(1),
        "two files importing each other must fail the gate; stderr: {}",
        run.stderr
    );
    let env = envelope(&run.stdout);
    let stdout = run.stdout.as_str();
    let cycles = env["data"]["cycles"]
        .as_array()
        .unwrap_or_else(|| panic!("cycles present in: {stdout}"));
    assert_eq!(cycles.len(), 1, "exactly one cycle: {stdout}");
    let participants: Vec<&str> = cycles[0]
        .as_array()
        .unwrap_or_else(|| panic!("cycle participants: {stdout}"))
        .iter()
        .map(|p| p.as_str().unwrap_or_else(|| panic!("participant path")))
        .collect();
    assert_eq!(participants, ["src/a.rs", "src/b.rs"], "cycle: {stdout}");
}

#[test]
fn test_diff_only_cycles_wholly_outside_the_diff_stay_invisible() {
    // Documented limitation (pretender-7nq3): diff-only scans only changed
    // files, so the import graph covers just those — a committed cycle in
    // unchanged files cannot be seen. Pinned here as behavior, noted in
    // README (check flags) and docs/src/getting-started.md.
    let dir = tempdir();
    git_init(&dir);
    seed(
        &dir,
        &[
            ("pretender.toml", CYCLE_CONFIG),
            ("src/lib.rs", LIB_RS),
            ("src/a.rs", A_RS),
            ("src/b.rs", B_RS),
            ("src/plain.rs", PLAIN_RS),
        ],
    );
    let sources: Vec<std::path::PathBuf> = ["src/lib.rs", "src/a.rs", "src/b.rs", "src/plain.rs"]
        .iter()
        .map(|rel| dir.join(rel))
        .collect();
    for source in &sources {
        git_add(&dir, source);
    }
    git_commit(&dir, "seed the cycle outside the diff");

    let changed = write_file(&dir.join("src/plain.rs"), TOUCHED_RS);
    git_add(&dir, &changed);

    let run = check_run(
        &dir,
        &[
            "--mode",
            "gate",
            "--format",
            "json",
            "--diff-only",
            "--diff-base",
            "HEAD",
        ],
    );

    assert_eq!(run.code, Some(0), "diff-only run passes; {}", run.stderr);
    let env = envelope(&run.stdout);
    let stdout = run.stdout.as_str();
    let cycles_empty = env["data"]["cycles"]
        .as_array()
        .map(|c| c.is_empty())
        .unwrap_or(true);
    assert!(
        cycles_empty,
        "cycles wholly outside the diff stay invisible: {stdout}"
    );
}

#[test]
fn test_coupling_limits_fail_closed_without_import_capture() {
    // pretender-7ykn: a configured coupling limit on a language with no
    // import capture must fail loudly — never a silent green pass.
    let dir = tempdir();
    seed(
        &dir,
        &[
            ("pretender.toml", CAPTURE_CONFIG),
            ("sample.py", "def ok():\n    return 1\n"),
        ],
    );

    let run = check_run(&dir, &["--mode", "gate", "--format", "json"]);
    assert_eq!(run.code, Some(1), "gate fails closed; {}", run.stderr);
    let env = envelope(&run.stdout);
    let stdout = run.stdout.as_str();
    let message = env["data"]["coupling_policy_gap"]
        .as_str()
        .unwrap_or_else(|| panic!("coupling_policy_gap present: {stdout}"));
    assert!(message.contains("NOT evaluated"), "message: {message}");
    assert!(message.contains("Python"), "names the language: {message}");
    assert_eq!(env["ok"], false, "envelope must not claim ok");
    assert!(
        !env["warnings"]
            .as_array()
            .unwrap_or_else(|| panic!("warnings present"))
            .is_empty(),
        "structured warning present: {stdout}"
    );

    let tiered = check_run(
        &dir,
        &["--mode", "tiered", "--advisory-until", "2099-12-31"],
    );
    assert_eq!(
        tiered.code,
        Some(1),
        "tiered must not green-light an unevaluated limit; {}",
        tiered.stderr
    );
}

#[test]
fn test_coupling_limits_evaluate_on_rust_sources() {
    // Negative control for the fail-closed policy: Rust has import capture,
    // so the same configuration evaluates instead of failing.
    let dir = tempdir();
    seed(
        &dir,
        &[
            ("pretender.toml", CAPTURE_CONFIG),
            ("src/plain.rs", PLAIN_RS),
            ("src/main.rs", "fn main() {}\n"),
        ],
    );

    let run = check_run(&dir, &["--mode", "gate"]);
    assert_eq!(
        run.code,
        Some(0),
        "Rust-only scan evaluates; {}",
        run.stderr
    );
    assert!(
        !run.stdout.contains("NOT evaluated"),
        "no policy failure for evaluable languages; stdout: {}",
        run.stdout
    );
}
