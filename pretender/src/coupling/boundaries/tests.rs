//! Tests for the resolved-import boundary check.

use super::check::in_own_subtree;
use super::fixture::*;
use crate::config::{glob_compile, glob_matches_path, BoundaryRule};
use std::path::Path;

/// Sort a vector in place and return it, so the sorted-keys assertion
/// binds its result immutably.
fn sorted<T: Ord>(items: Vec<T>) -> Vec<T> {
    let mut sorted = items;
    sorted.sort();
    sorted
}

#[test]
fn feature_importing_core_is_allowed() {
    let findings = check(
        fixture(vec![]),
        vec![("src/features/a.rs", vec!["use crate::core::core;"])],
        &fixture_rules(),
    );
    assert!(findings.is_empty());
}

#[test]
fn feature_importing_other_feature_violates_once_with_hint() {
    let findings = check(
        fixture(vec![]),
        vec![("src/features/a.rs", vec!["use crate::features::b;"])],
        &fixture_rules(),
    );
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].from, "src/features/a.rs");
    assert_eq!(findings[0].target, "src/features/b.rs");
    assert_eq!(findings[0].boundary, "src/features/*");
    assert_eq!(findings[0].hint, super::FIX_HINT);
}

#[test]
fn own_subtree_import_is_allowed() {
    let findings = check(
        fixture(vec![make_module("src/features/a/helper.rs", vec![])]),
        vec![(
            "src/features/a/mod.rs",
            vec!["use crate::features::a::helper;"],
        )],
        &fixture_rules(),
    );
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn external_import_never_violates() {
    let findings = check(
        fixture(vec![]),
        vec![("src/features/a.rs", vec!["use serde_json::Value;"])],
        &fixture_rules(),
    );
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn ungoverned_file_is_not_evaluated() {
    let findings = check(
        fixture(vec![]),
        vec![("src/main.rs", vec!["use crate::features::b;"])],
        &fixture_rules(),
    );
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn no_boundaries_config_is_a_no_op() {
    let findings = check(
        fixture(vec![]),
        vec![("src/features/a.rs", vec!["use crate::features::b;"])],
        &[],
    );
    assert!(findings.is_empty());
}

#[test]
fn multiple_boundaries_union_their_may_use() {
    let rules = vec![
        rule("src/features/a.rs", &["src/features/b.rs"]),
        rule("src/features/*.rs", &["src/core/**"]),
    ];
    let findings = check(
        fixture(vec![]),
        vec![(
            "src/features/a.rs",
            vec!["use crate::features::b;", "use crate::core::core;"],
        )],
        &rules,
    );
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn unresolved_internal_target_cannot_violate() {
    let findings = check(
        fixture(vec![]),
        vec![("src/features/a.rs", vec!["use crate::features::missing;"])],
        &fixture_rules(),
    );
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn findings_are_sorted_by_from_then_target() {
    let findings = check(
        fixture(vec![]),
        vec![(
            "src/features/b.rs",
            vec!["use crate::features::a;", "use crate::features::main_x;"],
        )],
        &fixture_rules(),
    );
    let keys: Vec<_> = findings
        .iter()
        .map(|f| (f.from.as_str(), f.target.as_str()))
        .collect();
    let sorted_keys = sorted(keys.clone());
    assert_eq!(keys, sorted_keys);
}

#[test]
fn subtree_prefix_covers_leaf_and_children() {
    assert!(in_own_subtree("src/a.rs", "src/a.rs"));
    assert!(in_own_subtree("src/a.rs", "src/a/helper.rs"));
    assert!(!in_own_subtree("src/a.rs", "src/b.rs"));
    assert!(in_own_subtree("src/a/mod.rs", "src/a/helper.rs"));
    assert!(in_own_subtree("src/a/mod.rs", "src/a/mod.rs"));
    assert!(!in_own_subtree("src/a/mod.rs", "src/b.rs"));
}

#[test]
fn from_glob_matches_via_shared_matcher() {
    let rule: &BoundaryRule = &fixture_rules()[0];
    let matcher = glob_compile(&rule.from).unwrap();
    assert!(glob_matches_path(&matcher, Path::new("src/features/a.rs")));
    assert!(!glob_matches_path(&matcher, Path::new("src/core/core.rs")));
}
