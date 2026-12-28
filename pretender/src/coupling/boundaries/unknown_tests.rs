//! Tests for the unknown-import rule and merge-base import identities.

use super::fixture::*;
use super::normalize::{import_identities, normalize_import};

#[test]
fn normalization_ignores_whitespace_and_brace_order_only() {
    assert_eq!(
        normalize_import("use crate::{b, a};"),
        normalize_import("use crate::{\n    a,\n    b,\n};")
    );
    // Distinct paths stay distinct under brace normalization.
    assert_ne!(
        normalize_import("use crate::a::b;"),
        normalize_import("use crate::a::c;")
    );
    // Rewriting a path changes the identity.
    assert_ne!(
        normalize_import("use crate::a;"),
        normalize_import("use crate::a::b;")
    );
}

#[test]
fn import_identities_catch_reflowed_statements() {
    let source = "pub fn f() {}\nuse crate::{\n    a,\n    b,\n};\npub(crate) use inner::x as y;\nlet s = \"use fake::thing;\";\nuse serde::Serialize;\n";
    let ids = import_identities(source);
    assert!(ids.contains(&normalize_import("use crate::{a, b};")));
    assert!(ids.contains(&normalize_import("pub(crate) use inner::x as y;")));
    // Extern crate imports count too (the rule is fail-on-new-unknown).
    assert!(ids.contains(&normalize_import("use serde::Serialize;")));
    // A `use`-looking line inside a string literal is never a start.
    assert!(!ids.contains(&normalize_import("use fake::thing;")));
}

#[test]
fn unknown_imports_without_base_are_observations() {
    // No merge base: report-only, never failing.
    let modules = with_imports(
        fixture(vec![]),
        vec![("src/features/a.rs", vec!["use crate::ghost;"])],
    );
    let pairs = borrowed(&modules);
    let (findings, observations) = super::check_unknown_imports(&pairs, &fixture_rules(), None);
    assert!(findings.is_empty(), "{findings:?}");
    assert_eq!(observations.len(), 1, "{observations:?}");
    assert_eq!(observations[0].from, "src/features/a.rs");
    assert_eq!(observations[0].target, "use crate::ghost;");
}

#[test]
fn unknown_imports_on_ungoverned_files_are_ignored() {
    let modules = with_imports(
        fixture(vec![]),
        vec![("src/main.rs", vec!["use crate::ghost;"])],
    );
    let pairs = borrowed(&modules);
    let (findings, observations) = super::check_unknown_imports(&pairs, &fixture_rules(), None);
    assert!(findings.is_empty());
    assert!(observations.is_empty());
}
