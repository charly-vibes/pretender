//! Boundary configuration: the `[[boundaries]]` tables and their fail-open
//! warning machinery.
//!
//! # Responsibilities
//! Define [`BoundaryRule`] (with its manual `Deserialize` capturing unknown
//! keys) and [`BoundaryConfig`], the grouped top-level section holding the
//! `[[boundaries]]` tables, and the warning/union helpers over them.
//!
//! # Rationale
//! Split out of `config/sections.rs` so the `&mut`-accumulating visitor and
//! warning builders isolate in one file, keeping `sections.rs` under the
//! file-size and mutation-ratio gates.

use serde::de::{IgnoredAny, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use std::collections::BTreeSet;
use std::path::PathBuf;

use super::globs;
use super::sections::Plugins;

/// Grouped top-level config section holding the `[[boundaries]]` tables
/// (and, riding along to keep `Config`'s own field count under the gate
/// cap, the `[plugins]` table).
///
/// `Config` flattens this struct: the TOML surface is byte-identical to the
/// previous flat fields (`[[boundaries]]` array-of-tables plus `[plugins]`),
/// while `Deref<Target = [BoundaryRule]>` keeps `config.boundaries`
/// slice-shaped at every call site (`len()`, indexing, `&config.boundaries`
/// coercing to `&[BoundaryRule]`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct BoundaryConfig {
    /// Architecture boundary tables (add-boundary-rule); empty unless the
    /// repo declares `[[boundaries]]`, so configs without them parse
    /// identically to before.
    pub boundaries: Vec<BoundaryRule>,
    /// External plugin metric sections ([plugins]).
    pub plugins: Plugins,
}

impl std::ops::Deref for BoundaryConfig {
    type Target = [BoundaryRule];

    fn deref(&self) -> &[BoundaryRule] {
        &self.boundaries
    }
}

/// Deserialized manually so unknown keys are captured for the fail-open
/// warning (pretender-2e01 direction: warn on stderr, never reject a
/// previously accepted config) instead of being silently dropped like
/// unknown keys elsewhere.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BoundaryRule {
    /// Path glob selecting the governed files (e.g. `src/features/*`).
    pub from: String,
    /// Module-path globs the governed files may import (e.g. `src/core/**`).
    pub may_use: Vec<String>,
    /// Keys present in the table that the schema does not know; reported
    /// as warnings, never rejected.
    pub unknown_keys: Vec<String>,
}

/// serde visitor behind [`BoundaryRule`]'s manual `Deserialize`: keys are
/// plain strings, known keys decode into fields, unknown keys are captured
/// for the fail-open warning instead of being silently dropped.
struct BoundaryRuleVisitor;

impl<'de> Visitor<'de> for BoundaryRuleVisitor {
    type Value = BoundaryRule;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a [[boundaries]] table")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut from = None;
        let mut may_use = None;
        let mut unknown_keys = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "from" => from = Some(map.next_value::<String>()?),
                "may_use" => may_use = Some(map.next_value::<Vec<String>>()?),
                other => {
                    unknown_keys.push(other.to_string());
                    let _: IgnoredAny = map.next_value()?;
                }
            }
        }
        Ok(BoundaryRule {
            from: from.ok_or_else(|| serde::de::Error::missing_field("from"))?,
            may_use: may_use.ok_or_else(|| serde::de::Error::missing_field("may_use"))?,
            unknown_keys,
        })
    }
}

impl<'de> Deserialize<'de> for BoundaryRule {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(BoundaryRuleVisitor)
    }
}

impl BoundaryRule {
    /// True when the `from` glob selects `path` (both-spellings contract,
    /// same as the role globs).
    pub fn matches_from(&self, path: &std::path::Path) -> bool {
        match globs::compile(&self.from) {
            Ok(matcher) => globs::matches_path(&matcher, path),
            Err(_) => false,
        }
    }
}

/// Union of the `may_use` globs of every `[[boundaries]]` table whose
/// `from` selects `path` (an empty result means the path is not
/// boundary-scoped). Composition rule from the boundary spec: a file
/// matching several `from` globs is governed by the union.
pub fn boundary_may_use(boundaries: &[BoundaryRule], path: &std::path::Path) -> Vec<String> {
    let allowed_globs = boundaries
        .iter()
        .filter(|rule| rule.matches_from(path))
        .flat_map(|rule| rule.may_use.iter());
    // Fold keeps first-seen order while deduplicating (former push_unique).
    allowed_globs.fold(Vec::new(), |mut allowed, glob| {
        if !allowed.contains(glob) {
            allowed.push(glob.clone());
        }
        allowed
    })
}

/// Fail-open boundary warnings (pretender-2e01 direction): unknown keys
/// inside a table, two `from` globs overlapping on a scanned file with
/// divergent `may_use` sets, and a `from` glob matching no scanned file
/// (suggesting the `**` form). `None` scans limits the check to unknown
/// keys; the config is accepted either way — exit code and findings
/// unchanged.
pub fn boundary_warnings(boundaries: &[BoundaryRule], scanned: Option<&[PathBuf]>) -> Vec<String> {
    let governing = scanned.map(|files| governing_tables(boundaries, files));
    let overlap = governing
        .map(|governing| {
            [
                no_match_warnings(boundaries, &governing),
                overlap_warnings(boundaries, &governing),
            ]
            .concat()
        })
        .unwrap_or_default();
    [unknown_key_warnings(boundaries), overlap].concat()
}

/// One warning per unknown key captured at parse time, naming its table.
fn unknown_key_warnings(boundaries: &[BoundaryRule]) -> Vec<String> {
    boundaries
        .iter()
        .enumerate()
        .flat_map(|(index, rule)| {
            rule.unknown_keys.iter().map(move |key| {
                format!(
                    "unknown key `{key}` in [[boundaries]] table {index} (from = `{}`); ignored",
                    rule.from
                )
            })
        })
        .collect()
}

/// The tables governing each scanned file, computed once: per file, the
/// indices of the `[[boundaries]]` tables whose `from` glob selects it.
fn governing_tables(boundaries: &[BoundaryRule], files: &[PathBuf]) -> Vec<Vec<usize>> {
    files
        .iter()
        .map(|file| governing_indices(boundaries, file))
        .collect()
}

fn governing_indices(boundaries: &[BoundaryRule], file: &std::path::Path) -> Vec<usize> {
    boundaries
        .iter()
        .enumerate()
        .filter(|(_, rule)| rule.matches_from(file))
        .map(|(index, _)| index)
        .collect()
}

/// One warning per table whose `from` glob matched no scanned file,
/// suggesting the trailing-`**` form.
fn no_match_warnings(boundaries: &[BoundaryRule], governing: &[Vec<usize>]) -> Vec<String> {
    boundaries
        .iter()
        .enumerate()
        .filter(|(index, _)| !governing.iter().any(|tables| tables.contains(index)))
        .map(|(index, rule)| {
            let suggestion = format!("{}**", rule.from.trim_end_matches('*'));
            format!(
                "[[boundaries]] table {index}: `from` glob `{}` matched no scanned file; \
                 did you mean the `**` form (e.g. `{suggestion}`)?",
                rule.from
            )
        })
        .collect()
}

/// Overlap: tables governing the same file with different may_use sets
/// get one warning naming both (identical sets are not a divergence).
fn overlap_warnings(boundaries: &[BoundaryRule], governing: &[Vec<usize>]) -> Vec<String> {
    // The fold carries the reported-pair set alongside the warnings in
    // first-seen pair order (former `for` loops over the same iteration).
    let (out, _) = governing
        .iter()
        .flat_map(|tables| tables.windows(2))
        .map(|pair| (pair[0], pair[1]))
        .fold(
            (Vec::new(), BTreeSet::<(usize, usize)>::new()),
            |(mut out, mut reported), pair| {
                push_overlap_warning(boundaries, &mut reported, &mut out, pair);
                (out, reported)
            },
        );
    out
}

/// Emit the divergence warning for one overlapping pair, once per pair.
fn push_overlap_warning(
    boundaries: &[BoundaryRule],
    reported: &mut BTreeSet<(usize, usize)>,
    out: &mut Vec<String>,
    pair: (usize, usize),
) {
    let (a, b) = pair;
    if reported.contains(&pair) || may_use_set(&boundaries[a]) == may_use_set(&boundaries[b]) {
        return;
    }
    reported.insert(pair);
    out.push(format!(
        "[[boundaries]] tables {a} (`{}`) and {b} (`{}`) govern the same files \
         with different `may_use` sets; their union applies",
        boundaries[a].from, boundaries[b].from
    ));
}

/// The `may_use` set as a comparable sorted collection: identical sets on
/// overlapping `from` globs are not a divergence.
fn may_use_set(rule: &BoundaryRule) -> BTreeSet<&String> {
    rule.may_use.iter().collect()
}
