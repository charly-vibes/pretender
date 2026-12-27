//! Coupling-analysis tests over real import text (pretender-psf5).
//!
//! # Responsibilities
//! Pin resolution-driven edges: `use crate::…`/`self::`/`super::`/braced
//! trees/globs/aliases resolve to scanned files, std/core stay excluded,
//! extern crates and missing targets are recorded as unresolved (not
//! dropped), and cycles/coupling counts derive from resolved files.
//!
//! # Rationale
//! The pre-resolution fixtures fed file paths as imports, which is not what
//! real source contains — the graph was always empty. These fixtures use
//! the text the Rust adapter actually captures.

use super::*;
use crate::model::{Import, Language, Module, Span};
use std::path::PathBuf;

fn make_module(path: &str, language: Language, imports: Vec<&str>) -> (PathBuf, Module) {
    let path = PathBuf::from(path);
    let module = Module {
        path: path.clone(),
        language,
        span: Span {
            start_line: 1,
            end_line: 10,
        },
        lines_total: 10,
        lines_code: 8,
        lines_comment: 2,
        units: vec![],
        type_definitions: Vec::new(),
        imports: imports.into_iter().map(make_import).collect(),
    };
    (path, module)
}

/// One default-span import capture holding the raw captured text.
fn make_import(module: &str) -> Import {
    Import {
        module: module.to_string(),
        name: None,
        alias: None,
        span: Span {
            start_line: 1,
            end_line: 1,
        },
    }
}

fn make_thresholds(counts: (u32, u32, u32, u32), cycles: bool) -> CouplingThresholds {
    let (ce, ca, cbo, lcom) = counts;
    CouplingThresholds {
        ce_max: ce,
        ca_max: ca,
        cbo_max: cbo,
        lcom_hs_max: lcom,
        cycle_detection: cycles,
    }
}

/// The crate-root module every `crate::`-relative fixture needs.
fn with_crate_root(modules: &mut Vec<(PathBuf, Module)>) {
    modules.push(make_module("src/lib.rs", Language::Rust, vec![]));
}

fn analyzed(modules: Vec<(PathBuf, Module)>, thresholds: &CouplingThresholds) -> CouplingAnalysis {
    let refs: Vec<(PathBuf, &Module)> = modules.iter().map(|(p, m)| (p.clone(), m)).collect();
    analyze(&refs, thresholds)
}

/// An a/b/c crate plus lib root; `src/a.rs` imports the given targets.
fn abc_crate(a_imports: Vec<&str>) -> Vec<(PathBuf, Module)> {
    let mut modules = vec![
        make_module("src/a.rs", Language::Rust, a_imports),
        make_module("src/b.rs", Language::Rust, vec![]),
        make_module("src/c.rs", Language::Rust, vec![]),
    ];
    with_crate_root(&mut modules);
    modules
}

/// The module report for `path`, panicking with a clear message when absent.
fn report_for<'a>(result: &'a CouplingAnalysis, path: &str) -> &'a ModuleReport {
    result
        .modules
        .iter()
        .find(|r| r.path == path)
        .unwrap_or_else(|| panic!("module report for {path}"))
}

#[test]
fn no_thresholds_no_analysis() {
    let modules = vec![make_module(
        "src/lib.rs",
        Language::Rust,
        vec!["use std::collections::HashMap;"],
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
    let mut modules = vec![
        make_module("src/a.rs", Language::Rust, vec!["use crate::b;"]),
        make_module("src/b.rs", Language::Rust, vec![]),
        make_module("src/c.rs", Language::Rust, vec!["use crate::b;"]),
    ];
    with_crate_root(&mut modules);
    let result = analyzed(modules, &make_thresholds((0, 1, 0, 0), false));

    let b_report = report_for(&result, "src/b.rs");
    assert_eq!(b_report.violations.len(), 1);
    assert_eq!(b_report.violations[0].metric, "ca");
    assert_eq!(b_report.violations[0].actual, 2.0);
}

#[test]
fn two_file_cycle_detected_from_real_import_text() {
    let mut modules = vec![
        make_module("src/a.rs", Language::Rust, vec!["use crate::b;"]),
        make_module("src/b.rs", Language::Rust, vec!["use crate::a;"]),
    ];
    with_crate_root(&mut modules);
    let result = analyzed(modules, &make_thresholds((0, 0, 0, 0), true));
    assert_eq!(result.cycles.len(), 1, "exactly one cycle");
    assert_eq!(
        result.cycles[0].participants,
        vec!["src/a.rs".to_string(), "src/b.rs".to_string()]
    );
}

#[test]
fn no_cycle_in_acyclic_resolved_graph() {
    let mut modules = vec![
        make_module("src/a.rs", Language::Rust, vec!["use crate::b;"]),
        make_module("src/b.rs", Language::Rust, vec!["use crate::c;"]),
        make_module("src/c.rs", Language::Rust, vec![]),
    ];
    with_crate_root(&mut modules);
    let result = analyzed(modules, &make_thresholds((0, 0, 0, 0), true));
    assert!(result.cycles.is_empty());
}

#[test]
fn self_and_super_resolve_to_files() {
    let mut modules = vec![
        make_module(
            "src/a.rs",
            Language::Rust,
            vec!["use self::inner;", "use super::outer;"],
        ),
        make_module("src/a/inner.rs", Language::Rust, vec![]),
        make_module("src/outer.rs", Language::Rust, vec![]),
    ];
    with_crate_root(&mut modules);
    let result = analyzed(modules, &make_thresholds((2, 0, 0, 0), false));

    let a_report = report_for(&result, "src/a.rs");
    assert!(a_report.violations.is_empty(), "self+super both resolve");
}

#[test]
fn braced_tree_resolves_each_child() {
    let mut modules = vec![make_module(
        "src/lib.rs",
        Language::Rust,
        vec!["use crate::{a, b};"],
    )];
    modules.push(make_module("src/a.rs", Language::Rust, vec![]));
    modules.push(make_module("src/b.rs", Language::Rust, vec![]));
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));

    let lib_report = report_for(&result, "src/lib.rs");
    assert_eq!(lib_report.violations.len(), 1);
    assert_eq!(lib_report.violations[0].actual, 2.0);
}

#[test]
fn glob_and_alias_resolve_to_their_module() {
    let modules = abc_crate(vec!["use crate::b::*;", "use crate::c as cee;"]);
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));

    let a_report = report_for(&result, "src/a.rs");
    assert_eq!(a_report.violations.len(), 1);
    assert_eq!(a_report.violations[0].metric, "ce");
    assert_eq!(a_report.violations[0].actual, 2.0);
}

#[test]
fn mod_rs_directory_layout_resolves() {
    let modules = vec![
        make_module("src/lib.rs", Language::Rust, vec!["use crate::w::x;"]),
        make_module("src/w/mod.rs", Language::Rust, vec![]),
        make_module("src/w/x.rs", Language::Rust, vec![]),
    ];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));

    let lib_report = report_for(&result, "src/lib.rs");
    assert!(lib_report.violations.is_empty(), "mod.rs layout resolves");
}

#[test]
fn std_imports_excluded_silently() {
    let modules = vec![make_module(
        "src/lib.rs",
        Language::Rust,
        vec!["use std::collections::HashMap;", "use core::fmt;"],
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));
    assert!(result.unresolved.is_empty(), "std/core stay excluded");
    assert!(result.modules.iter().all(|r| r.violations.is_empty()));
}

#[test]
fn extern_crates_recorded_unresolved() {
    let modules = vec![make_module(
        "src/lib.rs",
        Language::Rust,
        vec!["use serde_json;", "use std::fmt;"],
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));
    assert_eq!(result.unresolved.len(), 1, "std dropped, extern recorded");
    assert_eq!(result.unresolved[0].from, "src/lib.rs");
    assert_eq!(result.unresolved[0].target, "serde_json");
}

#[test]
fn missing_targets_recorded_unresolved() {
    let modules = vec![make_module(
        "src/lib.rs",
        Language::Rust,
        vec!["use crate::missing;"],
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));
    assert_eq!(result.unresolved.len(), 1);
    assert_eq!(result.unresolved[0].target, "crate::missing");
}

#[test]
fn unresolved_targets_do_not_count_as_coupling() {
    let modules = vec![make_module(
        "src/lib.rs",
        Language::Rust,
        vec!["use serde_json;", "use anyhow;"],
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));
    assert!(
        result.modules.iter().all(|r| r.violations.is_empty()),
        "extern imports must not create Ce"
    );
}

#[test]
fn non_rust_imports_recorded_unresolved() {
    let modules = vec![make_module(
        "pkg/mod.py",
        Language::Python,
        vec!["import os"],
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));
    assert_eq!(result.unresolved.len(), 1);
    assert_eq!(result.unresolved[0].target, "import os");
}
