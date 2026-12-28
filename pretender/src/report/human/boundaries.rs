//! Human-format architecture-boundary sections.
//!
//! # Responsibilities
//! Render the run-level boundary findings section and its non-gating
//! observations counterpart, byte-identically to the pre-extraction
//! human writer; moved verbatim from `report/human/mod.rs`.
//!
//! # Rationale
//! Extracted so the human writer module stays within the gate's
//! file-lines cap; the boundary field reads go through the grouped
//! `BoundaryFindings` struct, whose `#[serde(flatten)]` keeps the JSON
//! shape byte-identical.

use super::palette::HumanPalette;
use super::CheckReport;
use crate::report::BoundaryViolationReport;
use anyhow::Result;
use std::io::Write;

/// The run-level architecture-boundary section: one line per governed file
/// importing a module outside its allowed set. Advisory for now — gate
/// participation is a later change.
pub(crate) fn write_human_boundaries(
    sink: &mut dyn Write,
    report: &CheckReport,
    palette: &HumanPalette,
) -> Result<()> {
    if report.boundary_findings.boundaries.is_empty() {
        return Ok(());
    }
    writeln!(sink, "\nArchitecture boundary findings:")?;
    for finding in &report.boundary_findings.boundaries {
        write_human_boundary_finding(sink, finding, palette)?;
    }
    write_human_boundary_observations(sink, report)
}

/// One finding line: blocking icon, the governed edge, the rule that
/// matched, and the remediation hint.
fn write_human_boundary_finding(
    sink: &mut dyn Write,
    finding: &BoundaryViolationReport,
    palette: &HumanPalette,
) -> Result<()> {
    writeln!(
        sink,
        "  {}{}{} {} -> {} (boundary from = `{}`): {}",
        palette.red,
        palette.icon,
        palette.reset,
        finding.from,
        finding.target,
        finding.boundary,
        finding.hint,
    )?;
    Ok(())
}

/// The non-gating counterpart of the findings section: unresolved imports
/// of boundary-scoped files already present at the merge base, reported
/// without failing the gate (add-boundary-rule 3.3).
fn write_human_boundary_observations(sink: &mut dyn Write, report: &CheckReport) -> Result<()> {
    if report.boundary_findings.boundary_observations.is_empty() {
        return Ok(());
    }
    writeln!(
        sink,
        "\nBoundary observations (known unresolved imports; not gate-failing):"
    )?;
    for observation in &report.boundary_findings.boundary_observations {
        writeln!(sink, "  {} -> {}", observation.from, observation.target)?;
    }
    Ok(())
}
