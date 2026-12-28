//! Baseline/bypass gate tests: adopt flow, finding-ID stability, and
//! gate-versus-baselined-violations behavior. Moved verbatim from the
//! single-file gate test module; assertions unchanged.

use super::*;
use crate::report::{CouplingViolationReport, ModuleReport};

#[test]
fn gate_fails_on_any_violation_without_baseline() {
    // No baseline file: fail-closed, gate fails on any violation.
    let r = shifted_violation_report();
    assert_eq!(
        decide_exit_code(&r, Mode::Gate, None, &HashSet::new()),
        ExitCode::FAILURE
    );
}

#[test]
fn gate_passes_when_only_baselined_violations_remain() {
    // gently-if4 acceptance: "0 fixed, 11 still open, 0 new" must exit 0.
    let r = shifted_violation_report();
    let baselined = baselined_ids(&r);
    assert_eq!(baselined.len(), 2, "file + unit finding");
    assert_eq!(
        decide_exit_code(&r, Mode::Gate, None, &baselined),
        ExitCode::SUCCESS
    );
}

#[test]
fn gate_fails_on_genuinely_new_violation_with_baseline() {
    let adopted = shifted_violation_report();
    let baselined = baselined_ids(&adopted);
    // A different function now violates too — genuinely new.
    let mut r = adopted;
    r.files[0].units.push(unit_report(
        "serialize",
        vec![unit_violation("cognitive", 30.0, 15.0)],
    ));
    assert_eq!(
        decide_exit_code(&r, Mode::Gate, None, &baselined),
        ExitCode::FAILURE
    );
}

#[test]
fn gate_fails_on_coupling_even_when_metric_violations_baselined() {
    // Fail-closed preserved: baseline covers metric violations only —
    // coupling violations, cycles and test-duration findings always gate.
    let mut r = shifted_violation_report();
    r.modules.push(ModuleReport {
        path: "src/a.rs".to_string(),
        coupling_violations: vec![CouplingViolationReport {
            metric: "affero".to_string(),
            actual: 9.0,
            limit: 5.0,
        }],
    });
    let baselined = baselined_ids(&r);
    assert_eq!(
        decide_exit_code(&r, Mode::Gate, None, &baselined),
        ExitCode::FAILURE
    );
}

#[test]
fn finding_ids_reuse_history_scheme_file_and_unit_scope() {
    // One ID scheme (u8a finding_id), not a second one: file scope uses
    // an empty unit name; no line numbers anywhere.
    let r = shifted_violation_report();
    let expected = vec![
        "src/a.rs::parse::function_lines_max".to_string(),
        "src/a.rs::::file_lines".to_string(),
    ];
    assert_eq!(sorted(violation_finding_ids(&r)), sorted(expected));
}

#[test]
fn finding_ids_stable_across_line_shifts() {
    let before = shifted_violation_report();
    let mut after = before.clone();
    after.files[0].units[0].start_line = 4096;
    assert_eq!(
        violation_finding_ids(&before),
        violation_finding_ids(&after),
        "a mechanical reformat must not change finding IDs"
    );
}

#[test]
fn adopt_writes_baseline_that_gate_accepts() {
    // The --adopt flow: persist the current scan's IDs, reload, and gate
    // mode passes on exactly those violations.
    let dir = tempfile::TempDir::new().expect("tempdir");
    let path = dir.path().join("pretender-baseline.json");
    let r = shifted_violation_report();
    let ids = violation_finding_ids(&r);
    history::persist_baseline(&path, &ids).expect("persist");
    let loaded = history::load_baseline(&path)
        .expect("load")
        .expect("exists");
    let baselined: HashSet<String> = loaded.finding_ids.into_iter().collect();
    assert_eq!(
        decide_exit_code(&r, Mode::Gate, None, &baselined),
        ExitCode::SUCCESS
    );
}
