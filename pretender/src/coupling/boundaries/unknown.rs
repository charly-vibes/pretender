//! The unknown-import rule: merge-base comparison of unresolved imports.

use super::check::{governing_from, normalize};
use super::normalize::{import_identities, normalize_import};
use super::types::{BoundaryObservation, BoundaryViolation, UNKNOWN_IMPORT_HINT};
use crate::config::{boundary_may_use, BoundaryRule};
use crate::model::Module;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The unknown-import fail rule (add-boundary-rule 3.3, design D3): for
/// each boundary-scoped file, unresolved imports fail as new boundary
/// findings when they are not present at the merge base; imports
/// unresolved at base with the same normalized text become observations.
///
/// `base` is `Some((cwd, diff_base))` when the run has a merge base; each
/// governed file's base content is read with `git show <diff_base>:<path>`
/// (`Ok(None)` — a new file — makes all its imports new). `None` degrades
/// the rule to report-only: every unresolved import is an observation,
/// never a failure.
pub fn check_unknown_imports(
    modules: &[(PathBuf, &Module)],
    boundaries: &[BoundaryRule],
    base: Option<(&Path, &str)>,
) -> (Vec<BoundaryViolation>, Vec<BoundaryObservation>) {
    let mut ctx = UnknownCtx::new(boundaries, base, modules);
    for (path, module) in modules {
        ctx.scan_file(path, module);
    }
    ctx.finish()
}

/// What the merge base holds for one governed file.
enum BasePresence {
    /// The file existed at the base; the set holds its normalized import
    /// identities.
    AtBase(HashSet<String>),
    /// The file has no base version — every import is new.
    NewFile,
    /// Base content could not be read; treat as no comparison (the rule
    /// degrades to report-only for the file).
    Unknown,
}

/// Classification state for one `check_unknown_imports` run: scanned-file
/// set for resolution, merge-base handle, and the accumulated output.
struct UnknownCtx<'a> {
    boundaries: &'a [BoundaryRule],
    base: Option<(&'a Path, &'a str)>,
    files: HashSet<String>,
    findings: Vec<BoundaryViolation>,
    observations: Vec<BoundaryObservation>,
}

impl<'a> UnknownCtx<'a> {
    fn new(
        boundaries: &'a [BoundaryRule],
        base: Option<(&'a Path, &'a str)>,
        modules: &[(PathBuf, &Module)],
    ) -> Self {
        Self {
            boundaries,
            base,
            files: modules.iter().map(|(path, _)| normalize(path)).collect(),
            findings: Vec::new(),
            observations: Vec::new(),
        }
    }

    /// Sorted findings and observations; ungoverned files contributed
    /// nothing, so an empty boundary set is the same no-op as before.
    fn finish(mut self) -> (Vec<BoundaryViolation>, Vec<BoundaryObservation>) {
        self.findings
            .sort_by(|a, b| (&a.from, &a.target).cmp(&(&b.from, &b.target)));
        self.observations
            .sort_by(|a, b| (&a.from, &a.target).cmp(&(&b.from, &b.target)));
        (self.findings, self.observations)
    }

    /// Evaluate one governed file's unresolved imports against the merge
    /// base.
    fn scan_file(&mut self, path: &Path, module: &Module) {
        let from = normalize(path);
        if boundary_may_use(self.boundaries, Path::new(&from)).is_empty() {
            return;
        }
        let boundary = governing_from(self.boundaries, &from);
        let state = base_state(self.base, path);
        let unresolved =
            crate::coupling::resolve::unresolved_import_texts(&from, module, &self.files);
        for text in unresolved {
            let decision = (boundary.as_str(), is_new(&state, &text));
            self.route(&from, text, decision);
        }
    }

    /// Route one unresolved import: new relative to the base → failing
    /// finding; anything unprovable (pre-existing, no base, failed read)
    /// → observation, never a failure.
    fn route(&mut self, from: &str, text: String, decision: (&str, bool)) {
        let (boundary, is_new) = decision;
        if is_new {
            self.findings.push(BoundaryViolation {
                from: from.to_string(),
                target: text,
                boundary: boundary.to_string(),
                hint: UNKNOWN_IMPORT_HINT.to_string(),
            });
        } else {
            self.observations.push(BoundaryObservation {
                from: from.to_string(),
                target: text,
            });
        }
    }
}

/// New = absent from the base identities; a new file's imports are all
/// new. No merge base, or a failed base read, proves nothing new.
fn is_new(state: &BasePresence, text: &str) -> bool {
    match state {
        BasePresence::AtBase(ids) => !ids.contains(&normalize_import(text)),
        BasePresence::NewFile => true,
        BasePresence::Unknown => false,
    }
}

/// What the merge base holds for one governed file: base content read
/// once per governed file, before its unresolved imports are known.
fn base_state(base: Option<(&Path, &str)>, path: &Path) -> BasePresence {
    let Some((cwd, diff_base)) = base else {
        return BasePresence::Unknown;
    };
    match crate::git::base_content(cwd, diff_base, path) {
        Ok(Some(source)) => BasePresence::AtBase(import_identities(&source)),
        // No base version: a new file — every import is new.
        Ok(None) => BasePresence::NewFile,
        // A git failure is environmental, never the file being new:
        // degrade leniently instead of misfailing.
        Err(_) => BasePresence::Unknown,
    }
}
