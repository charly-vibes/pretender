//! Rust module-system layout mirroring: keyword walks, candidate paths,
//! and crate-root detection for target resolution.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Resolve one target path against the scanned file set.
///
/// Longest real-path prefix wins: `crate::a::b::c` resolves to the longest
/// of `a`, `a/b`, `a/b/c` that names a scanned module (item imports like
/// `crate::features::b::two` therefore resolve to `features/b`); the
/// remaining segments are the imported item and do not affect resolution.
/// Only when no prefix addresses a real module does resolution fail.
pub(super) fn resolve_target(
    segs: &[String],
    current: &str,
    files: &HashSet<String>,
) -> Option<String> {
    let (dir, names) = keyword_dir(segs, current, files)?;
    (0..=names.len())
        .rev()
        .filter_map(|len| {
            candidate_paths(&dir, &names[..len])
                .into_iter()
                .find(|candidate| files.contains(candidate))
        })
        .next()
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

/// Candidate file paths for a module-path prefix: both 2018 file layout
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
