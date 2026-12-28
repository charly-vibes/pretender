//! Boundary wiring for the check scan: fail-open config warnings, the
//! boundaries policy-gap decision, and report attachment.
//!
//! # Responsibilities
//! Everything boundary-specific between "have config" and "have a
//! CheckReport": the stderr warnings, the fail-closed policy-gap text, and
//! the `boundaries`/`boundary_observations` report fields. Shared policy-gap
//! formatting helpers live here too so both gaps emit identical wording.
//!
//! # Rationale
//! Split out of `check/scan/mod.rs` so the orchestration file stays under
//! the file-size gate; bodies moved verbatim.

use crate::report::{BoundaryObservationReport, BoundaryViolationReport, CheckReport};
use crate::CheckArgs;
use pretender::config::{BoundaryRule, Config};
use pretender::coupling;
use pretender::coupling::boundaries::{BoundaryObservation, BoundaryViolation};
use pretender::model::Module;
use pretender::registry;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Merge base for the boundary unknown-import rule: only base-filtered
/// runs (`--diff-only` / `--diff-base`) compare against one; `--staged`
/// and full scans have no merge base and degrade to report-only with an
/// explicit warning. Mirrors the base resolution of `super::allowed_files`.
pub(super) fn unknown_import_base(args: &CheckArgs, config: &Config) -> Option<(PathBuf, String)> {
    if args.scan.staged || (!args.scan.diff_only && args.scan.diff_base.is_none()) {
        return None;
    }
    let base = args
        .scan
        .diff_base
        .clone()
        .unwrap_or_else(|| config.scope.diff_base.clone());
    Some((
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        base,
    ))
}

/// Fail-open `[[boundaries]]` config warnings (add-boundary-rule task 2.2,
/// pretender-2e01 direction): emitted once per run against the scanned
/// file set, never rejecting the config or changing the exit code.
pub(super) fn warn_boundary_config(config: &Config, files: &[PathBuf]) {
    for message in pretender::config::boundary_warnings(&config.boundaries, Some(files)) {
        eprintln!("warning: {message}");
    }
}

/// Loud fail-closed policy failure (pretender-7ykn): Some(reason) when
/// coupling/cycle limits are configured but any scanned file's language has
/// no import capture, so the limits were not evaluated.
pub(super) fn coupling_policy_gap(
    modules: &[super::PathModule],
    config: &Config,
) -> Option<String> {
    if !coupling::is_enabled(&config.thresholds.coupling) {
        return None;
    }
    gap_message(&unevaluable_files(modules))
}

/// Fail-closed boundary policy failure (add-boundary-rule tasks 3.5/D5):
/// Some(reason) when `[[boundaries]]` tables are configured but any scanned
/// file's language has no import capture, so the rules were not evaluated.
pub(super) fn boundaries_policy_gap(
    modules: &[super::PathModule],
    config: &Config,
) -> Option<String> {
    if config.boundaries.is_empty() {
        return None;
    }
    boundary_gap_message(&unevaluable_files(modules))
}

/// The boundary policy-failure text naming the languages and files that
/// could not be resolved; `None` when every scanned language is evaluable.
fn boundary_gap_message(unevaluable: &[(String, String)]) -> Option<String> {
    if unevaluable.is_empty() {
        return None;
    }
    Some(format!(
        "boundaries configured but NOT evaluated: no import capture for {} \
         (files: {}); fail-closed, not a green pass — add an adapter with import capture, \
         restrict the scan to Rust sources, or remove the [[boundaries]] tables",
        language_summary(unevaluable),
        file_sample(unevaluable),
    ))
}

/// The policy-failure text naming the languages and files that could not be
/// resolved; `None` when every scanned language is evaluable.
fn gap_message(unevaluable: &[(String, String)]) -> Option<String> {
    if unevaluable.is_empty() {
        return None;
    }
    Some(format!(
        "thresholds.coupling is configured but NOT evaluated: no import capture for {} \
         (files: {}); fail-closed, not a green pass — add an adapter with import capture, \
         restrict the scan to Rust sources, or remove the coupling limits",
        language_summary(unevaluable),
        file_sample(unevaluable),
    ))
}

/// Scanned files whose language cannot produce an import graph.
fn unevaluable_files(modules: &[super::PathModule]) -> Vec<(String, String)> {
    modules
        .iter()
        .filter(|module| !registry::captures_imports(&module.module.language))
        .map(|module| {
            (
                format!("{:?}", module.module.language),
                module.path.display().to_string(),
            )
        })
        .collect()
}

/// Per-language counts of the unevaluable files, e.g. `Python ×2`.
fn language_summary(files: &[(String, String)]) -> String {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (language, _) in files {
        *counts.entry(language).or_insert(0) += 1;
    }
    let parts: Vec<String> = counts
        .iter()
        .map(|(language, count)| format!("{language} ×{count}"))
        .collect();
    parts.join(", ")
}

/// Up to three example paths so the message names concrete files.
fn file_sample(files: &[(String, String)]) -> String {
    const SAMPLE: usize = 3;
    let paths: Vec<&str> = files.iter().take(SAMPLE).map(|(_, p)| p.as_str()).collect();
    if files.len() > SAMPLE {
        return format!("{}, …", paths.join(", "));
    }
    paths.join(", ")
}

/// Run the boundary check when `[[boundaries]]` tables are configured and
/// attach the findings to the report. Independent of the coupling
/// thresholds: boundaries are their own check, gated only by config
/// presence.
pub(super) fn attach_boundaries(
    report: &mut CheckReport,
    modules: &[super::PathModule],
    config: &Config,
    base: Option<(PathBuf, String)>,
) {
    if config.boundaries.is_empty() {
        return;
    }
    let pairs = &super::module_pairs(modules);
    let base_ref = base
        .as_ref()
        .map(|(cwd, base)| (cwd.as_path(), base.as_str()));
    let (unknown, observations) = sorted_boundary_findings(pairs, &config.boundaries, base_ref);
    report.boundary_findings.boundaries = boundary_findings(unknown);
    warn_unknown_import_base(base_ref.is_none(), &observations);
    report.boundary_findings.boundary_observations = boundary_observations(observations);
}

/// Every boundary finding in one deterministic order: unresolved imports
/// at the merge base plus `may_use` violations, sorted by (from, target).
fn sorted_boundary_findings(
    pairs: &[(PathBuf, &Module)],
    boundaries: &[BoundaryRule],
    base_ref: Option<(&Path, &str)>,
) -> (Vec<BoundaryViolation>, Vec<BoundaryObservation>) {
    let (mut unknown, observations) =
        coupling::boundaries::check_unknown_imports(pairs, boundaries, base_ref);
    unknown.extend(coupling::boundaries::check_boundaries(pairs, boundaries));
    unknown.sort_by(|a, b| (&a.from, &a.target).cmp(&(&b.from, &b.target)));
    (unknown, observations)
}

/// Report-type mapping for boundary findings.
fn boundary_findings(findings: Vec<BoundaryViolation>) -> Vec<BoundaryViolationReport> {
    findings
        .into_iter()
        .map(|v| BoundaryViolationReport {
            from: v.from,
            target: v.target,
            boundary: v.boundary,
            hint: v.hint,
        })
        .collect()
}

/// Report-type mapping for non-gating boundary observations.
fn boundary_observations(
    observations: Vec<coupling::boundaries::BoundaryObservation>,
) -> Vec<BoundaryObservationReport> {
    observations
        .into_iter()
        .map(|o| BoundaryObservationReport {
            from: o.from,
            target: o.target,
        })
        .collect()
}

/// Explicit degrade warning (add-boundary-rule 3.3): unresolved imports
/// without a merge base are observations, never silently passed.
fn warn_unknown_import_base(
    no_base: bool,
    observations: &[coupling::boundaries::BoundaryObservation],
) {
    if no_base && !observations.is_empty() {
        eprintln!(
            "warning: boundary unknown-import comparison unavailable: no merge base; \
             unresolved imports reported as observations, not failures"
        );
    }
}
