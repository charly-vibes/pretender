//! Shared path-glob matching for configured globs (roles, boundaries).
//!
//! # Responsibilities
//! Compile TOML glob strings via `globset` and match file paths under the
//! both-spellings contract: walker output (`./dir/file`) and explicit
//! `./dir` arguments both match walker-relative globs.
//!
//! # Rationale
//! Generalized out of `role_resolution.rs` so the boundary `from`/
//! `may_use` globs reuse the same matcher instead of growing a second
//! glob implementation; role detection keeps its per-pattern specificity
//! bookkeeping but delegates the path-matching rule here.

use globset::{Glob, GlobMatcher};
use std::path::Path;

/// Compile a TOML glob string into a matcher.
pub fn compile(glob: &str) -> Result<GlobMatcher, globset::Error> {
    Ok(Glob::new(glob)?.compile_matcher())
}

/// True when `matcher` matches `path` under the both-spellings contract:
/// walking `.` yields `./`-prefixed entries and explicit `./dir`
/// arguments carry the same prefix, while globs are written
/// walker-relative (pretender-jg9y).
pub fn matches_path(matcher: &GlobMatcher, path: &Path) -> bool {
    let walker_relative = path
        .strip_prefix(".")
        .ok()
        .filter(|rest| !rest.as_os_str().is_empty());
    matcher.is_match(path) || walker_relative.is_some_and(|rest| matcher.is_match(rest))
}
