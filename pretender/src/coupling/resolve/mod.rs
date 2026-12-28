//! Rust import resolution: map captured import text to files in the scan set.
//!
//! Purpose: coupling/cycle edges must come from resolved import targets, not
//! raw text matches (pretender-psf5 — `use crate::b;` never equals `src/b.rs`).
//! Responsibilities: flatten `use`-tree text into path lists, mirror the Rust
//! module system (`crate::`, `self::`, `super::`, and `mod`-declaration file
//! layouts), resolve each path against the scanned file set, and record
//! targets that resolve to nothing instead of dropping them.
//! Rationale: sibling of the graph/counts logic in the parent `coupling`
//! module and of `cycles.rs`; resolution stays language-aware so adapters
//! without a file-mapped import form keep their edges visible as unresolved.

mod flatten;
mod layout;

use crate::model::{Language, Module};
use std::collections::HashSet;

/// An import edge whose target could not be resolved to a scanned file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedEdge {
    /// Normalized module path of the importing file.
    pub from: String,
    /// The unresolved target, as `::`-joined path segments (e.g.
    /// `serde_json::Value` or `crate::missing`).
    pub target: String,
}

/// Resolve one module's captured imports into in-project dependency paths
/// plus the edges that could not be resolved.
///
/// The dependency set counts duplicate imports of the same file once.
/// Self-edges (a file importing itself) are dropped: they carry no coupling
/// signal and would fake one-node cycles.
pub(super) fn resolve_imports(
    from: &str,
    module: &Module,
    files: &HashSet<String>,
) -> (HashSet<String>, Vec<UnresolvedEdge>) {
    let resolutions: Vec<Result<String, UnresolvedEdge>> = import_targets(module)
        .iter()
        .filter(|t| !is_std_prelude(t))
        .map(|t| resolve_one(t, from, files))
        .collect();
    let deps = resolutions
        .iter()
        .filter_map(|r| r.as_ref().ok())
        .filter(|dep| **dep != from)
        .cloned()
        .collect();
    let unresolved = resolutions.into_iter().filter_map(Result::err).collect();
    (deps, unresolved)
}

/// Flattened import targets for one module.
///
/// Rust mirrors the module system; every other adapter's captures have no
/// defined file mapping yet, so their raw text rides along as an unresolved
/// target.
fn import_targets(module: &Module) -> Vec<Vec<String>> {
    match module.language {
        Language::Rust => module
            .imports
            .iter()
            .flat_map(|imp| flatten::rust_targets(&imp.module))
            .collect(),
        _ => module
            .imports
            .iter()
            .map(|imp| vec![imp.module.clone()])
            .collect(),
    }
}

/// Raw import texts of `module` whose resolution produced at least one
/// unresolved edge, in capture order. The boundary unknown-import rule
/// compares these against the merge base by normalized text (see
/// `boundaries::normalize_import`); resolution per import mirrors
/// `resolve_imports` so both always agree.
pub(super) fn unresolved_import_texts(
    from: &str,
    module: &Module,
    files: &HashSet<String>,
) -> Vec<String> {
    module
        .imports
        .iter()
        .map(|imp| imp.module.as_str())
        .filter(|text| import_unresolved(text, from, module, files))
        .map(str::to_string)
        .collect()
}

/// Whether any resolution target of one captured import fails, mirroring
/// `resolve_imports` exactly.
fn import_unresolved(text: &str, from: &str, module: &Module, files: &HashSet<String>) -> bool {
    let targets = match module.language {
        Language::Rust => flatten::rust_targets(text),
        // No file-mapped import form: the raw text never resolves.
        _ => vec![vec![text.to_string()]],
    };
    targets
        .iter()
        .any(|t| !is_std_prelude(t) && resolve_one(t, from, files).is_err())
}

/// std/core prelude imports are unresolvable by design and stay excluded,
/// matching the pre-resolution policy (everything else is recorded).
fn is_std_prelude(target: &[String]) -> bool {
    matches!(
        target.first().map(String::as_str),
        Some("std") | Some("core")
    )
}

/// Resolve one flattened target: `Ok(scanned-file path)` for in-project
/// hits, `Err(recorded edge)` for extern crates, missing files, or
/// unresolvable keyword chains.
fn resolve_one(
    target: &[String],
    from: &str,
    files: &HashSet<String>,
) -> Result<String, UnresolvedEdge> {
    layout::resolve_target(target, from, files).ok_or_else(|| UnresolvedEdge {
        from: from.to_string(),
        target: target.join("::"),
    })
}
