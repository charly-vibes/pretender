//! Tests for the coupling metrics: ce/ca counts and cycle detection.

use super::*;

#[test]
fn no_thresholds_no_analysis() {
    let modules = vec![make_module(
        "src/lib.rs",
        (Language::Rust, vec!["use std::collections::HashMap;"]),
    )];
    let result = analyzed(modules, &make_thresholds((0, 0, 0, 0), false));
    assert!(result.modules.is_empty());
    assert!(result.cycles.is_empty());
}

#[test]
fn ce_counts_resolved_files() {
    let modules = abc_crate(vec!["use crate::b;", "use crate::c;"]);
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));

    let a_report = report_for(&result, "src/a.rs");
    assert_eq!(a_report.violations.len(), 1);
    assert_eq!(a_report.violations[0].metric, "ce");
    assert_eq!(a_report.violations[0].actual, 2.0);
}

#[test]
fn ca_counts_resolved_files() {
    let modules = with_crate_root(vec![
        make_module("src/a.rs", (Language::Rust, vec!["use crate::b;"])),
        make_module("src/b.rs", (Language::Rust, vec![])),
        make_module("src/c.rs", (Language::Rust, vec!["use crate::b;"])),
    ]);
    let result = analyzed(modules, &make_thresholds((0, 1, 0, 0), false));

    let b_report = report_for(&result, "src/b.rs");
    assert_eq!(b_report.violations.len(), 1);
    assert_eq!(b_report.violations[0].metric, "ca");
    assert_eq!(b_report.violations[0].actual, 2.0);
}

#[test]
fn two_file_cycle_detected_from_real_import_text() {
    let modules = with_crate_root(vec![
        make_module("src/a.rs", (Language::Rust, vec!["use crate::b;"])),
        make_module("src/b.rs", (Language::Rust, vec!["use crate::a;"])),
    ]);
    let result = analyzed(modules, &make_thresholds((0, 0, 0, 0), true));
    assert_eq!(result.cycles.len(), 1, "exactly one cycle");
    assert_eq!(
        result.cycles[0].participants,
        vec!["src/a.rs".to_string(), "src/b.rs".to_string()]
    );
}

#[test]
fn no_cycle_in_acyclic_resolved_graph() {
    let modules = with_crate_root(vec![
        make_module("src/a.rs", (Language::Rust, vec!["use crate::b;"])),
        make_module("src/b.rs", (Language::Rust, vec!["use crate::c;"])),
        make_module("src/c.rs", (Language::Rust, vec![])),
    ]);
    let result = analyzed(modules, &make_thresholds((0, 0, 0, 0), true));
    assert!(result.cycles.is_empty());
}
