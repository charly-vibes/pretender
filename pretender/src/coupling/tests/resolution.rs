//! Tests for import resolution: which captured texts produce resolved
//! edges and which are recorded as unresolved.

use super::*;

#[test]
fn self_and_super_resolve_to_files() {
    let modules = with_crate_root(vec![
        make_module(
            "src/a.rs",
            (
                Language::Rust,
                vec!["use self::inner;", "use super::outer;"],
            ),
        ),
        make_module("src/a/inner.rs", (Language::Rust, vec![])),
        make_module("src/outer.rs", (Language::Rust, vec![])),
    ]);
    let result = analyzed(modules, &make_thresholds((2, 0, 0, 0), false));

    let a_report = report_for(&result, "src/a.rs");
    assert!(a_report.violations.is_empty(), "self+super both resolve");
}

#[test]
fn braced_tree_resolves_each_child() {
    let modules = vec![
        make_module("src/lib.rs", (Language::Rust, vec!["use crate::{a, b};"])),
        make_module("src/a.rs", (Language::Rust, vec![])),
        make_module("src/b.rs", (Language::Rust, vec![])),
    ];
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
        make_module("src/lib.rs", (Language::Rust, vec!["use crate::w::x;"])),
        make_module("src/w/mod.rs", (Language::Rust, vec![])),
        make_module("src/w/x.rs", (Language::Rust, vec![])),
    ];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));

    let lib_report = report_for(&result, "src/lib.rs");
    assert!(lib_report.violations.is_empty(), "mod.rs layout resolves");
}

#[test]
fn whole_path_import_resolves_to_file() {
    let modules = abc_crate(vec!["use crate::b;"]);
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));

    let a_report = report_for(&result, "src/a.rs");
    assert!(a_report.violations.is_empty(), "whole path resolves");
    assert!(result.unresolved.is_empty());
}

#[test]
fn item_import_resolves_to_longest_module_prefix() {
    // `two.rs` deliberately absent: the item part must not affect resolution.
    let modules = vec![
        make_module(
            "src/lib.rs",
            (Language::Rust, vec!["use crate::features::b::two;"]),
        ),
        make_module("src/features/b.rs", (Language::Rust, vec![])),
        make_module("src/features.rs", (Language::Rust, vec![])),
    ];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));

    let lib_report = report_for(&result, "src/lib.rs");
    assert!(
        lib_report.violations.is_empty(),
        "item import resolves to features/b"
    );
    assert!(result.unresolved.is_empty());
}

#[test]
fn item_import_without_module_stays_unresolved() {
    let modules = vec![make_module(
        "src/lib.rs",
        (Language::Rust, vec!["use crate::missing::thing;"]),
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));
    assert_eq!(result.unresolved.len(), 1);
    assert_eq!(result.unresolved[0].from, "src/lib.rs");
    assert_eq!(result.unresolved[0].target, "crate::missing::thing");
}

#[test]
fn external_import_produces_no_internal_edge() {
    let modules = vec![make_module(
        "src/lib.rs",
        (Language::Rust, vec!["use serde::x;"]),
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));

    let lib_report = report_for(&result, "src/lib.rs");
    assert!(
        lib_report.violations.is_empty(),
        "extern crates carry no internal edge"
    );
    assert_eq!(result.unresolved.len(), 1);
    assert_eq!(result.unresolved[0].target, "serde::x");
}

#[test]
fn std_imports_excluded_silently() {
    let modules = vec![make_module(
        "src/lib.rs",
        (
            Language::Rust,
            vec!["use std::collections::HashMap;", "use core::fmt;"],
        ),
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));
    assert!(result.unresolved.is_empty(), "std/core stay excluded");
    assert!(result.modules.iter().all(|r| r.violations.is_empty()));
}

#[test]
fn extern_crates_recorded_unresolved() {
    let modules = vec![make_module(
        "src/lib.rs",
        (Language::Rust, vec!["use serde_json;", "use std::fmt;"]),
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));
    assert_eq!(result.unresolved.len(), 1, "std dropped, extern recorded");
    assert_eq!(result.unresolved[0].from, "src/lib.rs");
    assert_eq!(result.unresolved[0].target, "serde_json");
    // std is excluded silently, never recorded as unresolved.
    assert!(!result
        .unresolved
        .iter()
        .any(|edge| edge.target == "std::fmt"));
}

#[test]
fn missing_targets_recorded_unresolved() {
    let modules = vec![make_module(
        "src/lib.rs",
        (Language::Rust, vec!["use crate::missing;"]),
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));
    assert_eq!(result.unresolved.len(), 1);
    assert_eq!(result.unresolved[0].from, "src/lib.rs");
    assert_eq!(result.unresolved[0].target, "crate::missing");
}

#[test]
fn unresolved_targets_do_not_count_as_coupling() {
    let modules = vec![make_module(
        "src/lib.rs",
        (Language::Rust, vec!["use serde_json;", "use anyhow;"]),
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
        (Language::Python, vec!["import os"]),
    )];
    let result = analyzed(modules, &make_thresholds((1, 0, 0, 0), false));
    assert_eq!(result.unresolved.len(), 1);
    assert_eq!(result.unresolved[0].target, "import os");
}
