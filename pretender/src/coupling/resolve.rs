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

use crate::model::{Language, Module};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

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
            .flat_map(|imp| rust_targets(&imp.module))
            .collect(),
        _ => module
            .imports
            .iter()
            .map(|imp| vec![imp.module.clone()])
            .collect(),
    }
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
    resolve_target(target, from, files).ok_or_else(|| UnresolvedEdge {
        from: from.to_string(),
        target: target.join("::"),
    })
}

/// Resolve one target path against the scanned file set.
fn resolve_target(segs: &[String], current: &str, files: &HashSet<String>) -> Option<String> {
    let (dir, names) = keyword_dir(segs, current, files)?;
    candidate_paths(&dir, &names)
        .into_iter()
        .find(|candidate| files.contains(candidate))
}

/// Walk the leading module-system keywords (`crate`/`self`/`super`) into the
/// base directory; the remaining segments are plain names. `None` marks an
/// extern-crate import — its first segment names a crate, never a file.
fn keyword_dir(
    segs: &[String],
    current: &str,
    files: &HashSet<String>,
) -> Option<(String, Vec<String>)> {
    // `super` segments keep walking up parents; mid-path crate/self
    // keywords are not valid Rust — keeping them as names stays unresolved.
    let dir = segs[1..]
        .iter()
        .filter(|seg| seg.as_str() == "super")
        .try_fold(base_dir(segs.first()?, current, files)?, |dir, _| {
            dir.parent().map(Path::to_path_buf)
        })?;
    let names: Vec<String> = segs[1..]
        .iter()
        .filter(|seg| seg.as_str() != "super")
        .cloned()
        .collect();
    Some((dir.to_string_lossy().into_owned(), names))
}

/// The base directory a leading keyword resolves to.
fn base_dir(first: &str, current: &str, files: &HashSet<String>) -> Option<PathBuf> {
    match first {
        "crate" => crate_base(current, files).map(PathBuf::from),
        "self" => Some(PathBuf::from(module_dir(current))),
        "super" => PathBuf::from(module_dir(current))
            .parent()
            .map(Path::to_path_buf),
        _ => None,
    }
}

/// Candidate file paths for a module path: both 2018 file layout
/// (`name.rs`) and `mod.rs` directory layout, `.rs` preferred.
fn candidate_paths(dir: &str, names: &[String]) -> Vec<String> {
    let joined = names.join("/");
    if joined.is_empty() {
        return vec![format!("{dir}.rs"), format!("{dir}/mod.rs")];
    }
    vec![
        format!("{dir}/{joined}.rs"),
        format!("{dir}/{joined}/mod.rs"),
    ]
}

/// The `crate::` root directory for `current`: integration tests, benches,
/// examples, and `src/bin/*` are their own crate roots; otherwise the nearest
/// ancestor with `src/lib.rs` or `src/main.rs` wins, and its `src` is the
/// module root. `None` leaves `crate::` targets unresolved.
fn crate_base(current: &str, files: &HashSet<String>) -> Option<String> {
    if let Some(dir) = own_crate_root(current) {
        return Some(dir);
    }
    Path::new(current)
        .parent()?
        .ancestors()
        .map(|dir| dir.join("src").display().to_string())
        .find(|src| is_crate_root(src, files))
}

/// Whether `src` is a crate's module root: it holds `lib.rs` or `main.rs`.
fn is_crate_root(src: &str, files: &HashSet<String>) -> bool {
    files.contains(&format!("{src}/lib.rs")) || files.contains(&format!("{src}/main.rs"))
}

/// The directory of a crate whose root is a single file (tests/benches/
/// examples/`src/bin`), so `crate::` resolves inside it.
fn own_crate_root(current: &str) -> Option<String> {
    let dir = Path::new(current).parent()?;
    match dir.file_name()?.to_str()? {
        "tests" | "benches" | "examples" => Some(dir.display().to_string()),
        "bin" if dir.parent().and_then(|p| p.file_name()) == Some(std::ffi::OsStr::new("src")) => {
            Some(dir.display().to_string())
        }
        _ => None,
    }
}

/// The directory holding `current`'s child modules: `src/a.rs`' children
/// live in `src/a/`, and a crate root (`lib`/`main`) or `mod.rs` keeps its
/// children in its own directory — the 2018 module-system layout.
fn module_dir(current: &str) -> String {
    let path = Path::new(current);
    let dir = path.parent().unwrap_or(Path::new(""));
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    match stem {
        "lib" | "main" | "mod" => dir.display().to_string(),
        _ => dir.join(stem).display().to_string(),
    }
}

/// Flatten a captured `use` declaration into full segment paths: visibility
/// and keyword stripped, braces expanded depth-first, aliases dropped, and
/// globs collapsed to their parent module path.
fn rust_targets(import_text: &str) -> Vec<Vec<String>> {
    flatten_tree(strip_use_prefix(import_text))
}

/// Expand one use-tree fragment; a brace group flattens each member under
/// the group's head path.
fn flatten_tree(fragment: &str) -> Vec<Vec<String>> {
    match fragment.split_once('{') {
        Some((head, rest)) => flatten_group(segments(head), trim_group(rest)),
        None => vec![segments(fragment)],
    }
}

/// Flatten one brace group's comma-separated members.
fn flatten_group(head: Vec<String>, rest: &str) -> Vec<Vec<String>> {
    split_top_commas(rest)
        .iter()
        .flat_map(|part| flatten_tree(part))
        .filter(|sub| !sub.is_empty())
        .map(|sub| head.iter().cloned().chain(sub).collect())
        .collect()
}

/// Drop the closing brace a nested group left behind.
fn trim_group(rest: &str) -> &str {
    let trimmed = rest.trim_end();
    trimmed.strip_suffix('}').unwrap_or(trimmed)
}

/// Split on commas at bracket depth 0.
///
/// String literals are not tracked; a mis-split can only keep an
/// assertion/target conservative, never overcount.
fn split_top_commas(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (i, ch) in s.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(s[start..].trim());
    parts
}

/// The path segments of one use-tree fragment: `::`-separated, empty and
/// glob segments dropped, `as` aliases stripped.
fn segments(fragment: &str) -> Vec<String> {
    fragment
        .split("::")
        .map(str::trim)
        .filter(|seg| !seg.is_empty() && *seg != "*")
        .map(strip_alias)
        .collect()
}

/// `b as alias` resolves to `b`.
fn strip_alias(seg: &str) -> String {
    seg.split_once(" as ")
        .map_or(seg.trim().to_string(), |(path, _)| path.trim().to_string())
}

/// Strip the `;`, visibility modifiers, and `use` keyword from a captured
/// declaration, leaving the tree text.
fn strip_use_prefix(text: &str) -> &str {
    let trimmed = text.trim();
    let body = trimmed.strip_suffix(';').unwrap_or(trimmed);
    strip_use_keyword(strip_visibility(body))
}

/// Strip leading `pub`, `pub(...)`, `pub(in path)` visibility.
fn strip_visibility(mut body: &str) -> &str {
    while let Some(rest) = body.strip_prefix("pub") {
        body = skip_visibility_group(rest).trim_start();
    }
    body
}

/// Step past one parenthesized visibility group's contents.
fn skip_visibility_group(rest: &str) -> &str {
    match rest.strip_prefix('(') {
        Some(inner) => inner.split_once(')').map_or(rest, |(_, tail)| tail),
        None => rest,
    }
}

/// Strip the `use` keyword (word-boundary safe: `useful::x` stays intact).
fn strip_use_keyword(body: &str) -> &str {
    match body.strip_prefix("use") {
        Some(rest) if rest.starts_with(' ') => rest.trim_start(),
        _ => body,
    }
}
