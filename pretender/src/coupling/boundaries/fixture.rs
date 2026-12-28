//! Shared `[[boundaries]]` fixtures for the boundary test modules.

use super::types::BoundaryViolation;
use crate::config::BoundaryRule;
use crate::model::{Import, Language, Module, Span};
use std::path::PathBuf;

/// One `[[boundaries]]` fixture rule.
pub(super) fn rule(from: &str, may_use: &[&str]) -> BoundaryRule {
    BoundaryRule {
        from: from.to_string(),
        may_use: may_use.iter().map(|glob| glob.to_string()).collect(),
        unknown_keys: Vec::new(),
    }
}

/// The features/core boundary fixture: features may use core, not each
/// other.
pub(super) fn fixture_rules() -> Vec<BoundaryRule> {
    vec![rule("src/features/*", &["src/core/**"])]
}

/// One `Import` fixture with the statement text as its module.
pub(super) fn make_import(text: &str) -> Import {
    Import {
        module: text.to_string(),
        name: None,
        alias: None,
        span: Span {
            start_line: 1,
            end_line: 1,
        },
    }
}

pub(super) fn make_module(path: &str, imports: Vec<&str>) -> (PathBuf, Module) {
    let path = PathBuf::from(path);
    let module = Module {
        path: path.clone(),
        language: Language::Rust,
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

/// Build the fixture project.
pub(super) fn fixture(extras: Vec<(PathBuf, Module)>) -> Vec<(PathBuf, Module)> {
    let base = vec![
        make_module("src/features/a.rs", vec![]),
        make_module("src/features/b.rs", vec![]),
        make_module("src/core/core.rs", vec![]),
        make_module("src/main.rs", vec![]),
    ];
    base.into_iter().chain(extras).collect()
}

/// Apply per-file imports to the fixture project, returning the modules.
pub(super) fn with_imports(
    modules: Vec<(PathBuf, Module)>,
    imports: Vec<(&str, Vec<&str>)>,
) -> Vec<(PathBuf, Module)> {
    with_imports_into(modules, imports)
}

/// Borrow the modules the way the checks take them.
pub(super) fn borrowed(modules: &[(PathBuf, Module)]) -> Vec<(PathBuf, &Module)> {
    modules.iter().map(|(p, m)| (p.clone(), m)).collect()
}

/// Run the boundary check over the fixture project with per-file imports
/// applied.
pub(super) fn check(
    modules: Vec<(PathBuf, Module)>,
    imports: Vec<(&str, Vec<&str>)>,
    rules: &[BoundaryRule],
) -> Vec<BoundaryViolation> {
    let modules = with_imports_into(modules, imports);
    super::check_boundaries(&borrowed(&modules), rules)
}

fn with_imports_into(
    mut modules: Vec<(PathBuf, Module)>,
    imports: Vec<(&str, Vec<&str>)>,
) -> Vec<(PathBuf, Module)> {
    for (path, texts) in imports {
        if let Some(entry) = modules.iter_mut().find(|(p, _)| p == &PathBuf::from(path)) {
            entry.1.imports = texts.into_iter().map(make_import).collect();
        }
    }
    modules
}
