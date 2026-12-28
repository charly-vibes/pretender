//! Check-gate tests for `super`, split by concern into child modules.
//!
//! # Responsibilities
//! Host the shared gate fixtures (report builders, finding-ID aids) and
//! the lease-matrix tests; delegate the baseline/bypass, policy-gap, and
//! boundary gate tests to `baseline`, `policy_gap`, and `boundary`.
//!
//! # Rationale
//! The single-file test module (pretender-5zo.15.12, plus the boundary
//! gate tests) grew past the gate's file-lines cap; bodies moved verbatim
//! so every pinned assertion is unchanged.

use super::*;

#[test]
fn test_lease_fail_closed_matrix() {
    // advisory modes: missing or expired lease fails closed
    assert!(lease_fail_closed(Mode::Tiered, None));
    assert!(lease_fail_closed(Mode::Guidance, None));
    assert!(lease_fail_closed(Mode::Tiered, Some("2000-01-01")));
    assert!(lease_fail_closed(Mode::Guidance, Some("not-a-date")));
    // valid lease passes
    assert!(!lease_fail_closed(Mode::Tiered, Some("2099-12-31")));
    // gate never consults the lease (GH #35 regression guard)
    assert!(!lease_fail_closed(Mode::Gate, None));
    assert!(!lease_fail_closed(Mode::Gate, Some("2000-01-01")));
}

#[test]
fn test_lease_diagnostic_mentions_all_remediations() {
    let msg = lease_diagnostic(Mode::Tiered);
    assert!(msg.contains("tiered"), "names the mode: {msg}");
    assert!(msg.contains("advisory_until"), "config remediation: {msg}");
    assert!(msg.contains("--advisory-until"), "CLI remediation: {msg}");
    assert!(msg.contains("mode=gate"), "gate fallback: {msg}");
}

mod baseline;
mod boundary;
mod policy_gap;

use crate::report::{FileReport, MetricValues, UnitReport, ViolationReport};

fn metric_values() -> MetricValues {
    MetricValues {
        cyclomatic: 1,
        cognitive: 0,
        assertions: 1,
        function_lines: 0,
        params: 0,
        nesting_max: 0,
        abc: 1.0,
    }
}

fn unit_report(name: &str, violations: Vec<ViolationReport>) -> UnitReport {
    unit_report_at(name, 10, violations)
}

fn unit_report_at(name: &str, start_line: u32, violations: Vec<ViolationReport>) -> UnitReport {
    UnitReport {
        name: name.to_string(),
        kind: "function".to_string(),
        start_line,
        metrics: metric_values(),
        violations,
    }
}

fn unit_violation(metric: &str, actual: f64, limit: f64) -> ViolationReport {
    ViolationReport {
        metric: metric.to_string(),
        actual,
        limit,
        line: None,
    }
}

fn file_report(
    path: &str,
    file_violations: Vec<ViolationReport>,
    units: Vec<UnitReport>,
) -> FileReport {
    FileReport {
        path: path.to_string(),
        role: "app".to_string(),
        diagnostics: vec![],
        file_violations,
        units,
        external_findings: vec![],
        mock_findings: vec![],
    }
}

fn report(files: Vec<FileReport>) -> CheckReport {
    CheckReport {
        files,
        modules: vec![],
        cycles: vec![],
        unresolved_imports: vec![],
        boundary_findings: Default::default(),
        coupling_policy_gap: None,
        boundaries_gap: Default::default(),
        test_findings: vec![],
        history: None,
    }
}

fn baselined_ids(r: &CheckReport) -> HashSet<String> {
    violation_finding_ids(r).into_iter().collect()
}

/// Order-independent comparison aid: the finding IDs form a set, so the
/// assertion sorts both sides instead of mutating bindings in place.
fn sorted(mut ids: Vec<String>) -> Vec<String> {
    ids.sort();
    ids
}

/// A mechanical reformat shifted lines: same file, same function name,
/// same rule — only start_line differs (50 -> 77).
fn shifted_violation_report() -> CheckReport {
    report(vec![file_report(
        "src/a.rs",
        vec![unit_violation("file_lines", 420.0, 400.0)],
        vec![unit_report_at(
            "parse",
            77,
            vec![unit_violation("function_lines", 120.0, 100.0)],
        )],
    )])
}
