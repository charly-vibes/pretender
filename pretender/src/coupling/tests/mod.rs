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

mod metrics;
mod resolution;

use super::*;
use crate::model::{Import, Language, Module, Span};
use std::path::PathBuf;

/// One fixture module: its path plus a `(language, captured imports)`
/// spec, so the fixture builder stays at the parameter cap.
fn make_module(path: &str, spec: (Language, Vec<&str>)) -> (PathBuf, Module) {
    let (language, imports) = spec;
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
fn with_crate_root(mut modules: Vec<(PathBuf, Module)>) -> Vec<(PathBuf, Module)> {
    modules.push(make_module("src/lib.rs", (Language::Rust, vec![])));
    modules
}

fn analyzed(modules: Vec<(PathBuf, Module)>, thresholds: &CouplingThresholds) -> CouplingAnalysis {
    let refs: Vec<(PathBuf, &Module)> = modules.iter().map(|(p, m)| (p.clone(), m)).collect();
    analyze(&refs, thresholds)
}

/// An a/b/c crate plus lib root; `src/a.rs` imports the given targets.
fn abc_crate(a_imports: Vec<&str>) -> Vec<(PathBuf, Module)> {
    with_crate_root(vec![
        make_module("src/a.rs", (Language::Rust, a_imports)),
        make_module("src/b.rs", (Language::Rust, vec![])),
        make_module("src/c.rs", (Language::Rust, vec![])),
    ])
}

/// The module report for `path`, panicking with a clear message when absent.
fn report_for<'a>(result: &'a CouplingAnalysis, path: &str) -> &'a ModuleReport {
    result
        .modules
        .iter()
        .find(|r| r.path == path)
        .unwrap_or_else(|| panic!("module report for {path}"))
}
