//! Resolved-import boundary check: which governed files import outside
//! their allowed set.

use super::types::{BoundaryViolation, FIX_HINT};
use crate::config::{boundary_may_use, glob_compile, glob_matches_path, BoundaryRule};
use crate::model::Module;
use globset::GlobMatcher;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Check every governed module's resolved imports against the configured
/// boundaries. Files matching no boundary `from` glob are not evaluated;
/// with no `[[boundaries]]` tables at all this is a no-op.
pub fn check_boundaries(
    modules: &[(PathBuf, &Module)],
    boundaries: &[BoundaryRule],
) -> Vec<BoundaryViolation> {
    if boundaries.is_empty() {
        return Vec::new();
    }
    let files: HashSet<String> = modules.iter().map(|(path, _)| normalize(path)).collect();
    let mut findings: Vec<BoundaryViolation> = modules
        .iter()
        .flat_map(|(path, module)| boundary_file_findings(boundaries, &files, path, module))
        .collect();
    findings.sort_by(|a, b| (&a.from, &a.target).cmp(&(&b.from, &b.target)));
    findings
}

/// One governed file's findings: every resolved import target outside the
/// file's own module subtree and outside every governing `may_use` glob.
/// Ungoverned files (no matching `from` glob) contribute nothing.
fn boundary_file_findings(
    boundaries: &[BoundaryRule],
    files: &HashSet<String>,
    path: &Path,
    module: &Module,
) -> Vec<BoundaryViolation> {
    let from = normalize(path);
    let Some(matchers) = allowed_matchers(boundaries, &from) else {
        return Vec::new();
    };
    let (deps, _unresolved) = crate::coupling::resolve::resolve_imports(&from, module, files);
    deps.iter()
        .filter(|target| !in_own_subtree(&from, target))
        .filter(|target| !glob_allows(&matchers, target))
        .map(|target| boundary_violation(boundaries, &from, target))
        .collect()
}

/// Compiled `may_use` matchers for the first boundary governing `from`;
/// `None` when no boundary's `from` glob matches (ungoverned file).
fn allowed_matchers(boundaries: &[BoundaryRule], from: &str) -> Option<Vec<GlobMatcher>> {
    let allowed = boundary_may_use(boundaries, Path::new(from));
    if allowed.is_empty() {
        return None;
    }
    Some(
        allowed
            .iter()
            .filter_map(|glob| glob_compile(glob).ok())
            .collect(),
    )
}

/// Whether any governing `may_use` matcher accepts the resolved target.
fn glob_allows(matchers: &[GlobMatcher], target: &str) -> bool {
    matchers
        .iter()
        .any(|matcher| glob_matches_path(matcher, Path::new(target)))
}

/// One boundary finding for a violating resolved import: the governed
/// file, the target, the owning `from` glob, and the shared fix hint.
fn boundary_violation(boundaries: &[BoundaryRule], from: &str, target: &str) -> BoundaryViolation {
    BoundaryViolation {
        from: from.to_string(),
        target: target.to_string(),
        boundary: governing_from(boundaries, from),
        hint: FIX_HINT.to_string(),
    }
}

/// The `from` glob of the first boundary table governing `path` (tables
/// compose by union, so the first governing table owns the finding).
pub(super) fn governing_from(boundaries: &[BoundaryRule], path: &str) -> String {
    boundaries
        .iter()
        .find(|rule| rule.matches_from(Path::new(path)))
        .map(|rule| rule.from.clone())
        .unwrap_or_default()
}

/// True when `target` is inside the importing file's own module subtree:
/// the file's own leaf module plus every module at or below it. A
/// non-`mod` file (`src/a.rs`) owns `src/a.rs` and `src/a/**`; a
/// directory module (`src/a/mod.rs`, or a crate root `lib.rs`/`main.rs`)
/// owns everything under its directory.
pub(super) fn in_own_subtree(file: &str, target: &str) -> bool {
    if target == file {
        return true;
    }
    let prefix = subtree_prefix(file);
    target.starts_with(&prefix)
}

/// The path prefix covering a file's child modules (always ending in `/`).
fn subtree_prefix(file: &str) -> String {
    let name = file.rsplit('/').next().unwrap_or(file);
    if name == "mod.rs" || name == "lib.rs" || name == "main.rs" {
        // `&file[..dir_len]` already ends in `/`.
        file[..file.len() - name.len()].to_string()
    } else {
        match file.strip_suffix(".rs") {
            Some(stem) => format!("{stem}/"),
            None => String::new(),
        }
    }
}

/// Walker-relative form of a scanned file path (strip a leading `./`),
/// matching how coupling keys its graph nodes.
pub(super) fn normalize(path: &Path) -> String {
    let s = path.display().to_string();
    s.strip_prefix("./").unwrap_or(&s).to_string()
}
