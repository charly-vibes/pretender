//! Boundary report fields grouped out of `CheckReport`.
//!
//! # Responsibilities
//! Own the grouped boundary data model: `[[boundaries]]` findings,
//! non-gating observations, and the fail-closed policy gap. Members moved
//! verbatim from `CheckReport` (add-boundary-rule) so the parent struct
//! stays within the `excessive_fields` cap.
//!
//! # Rationale
//! `CheckReport` serializes these with `#[serde(flatten)]`, so the JSON
//! keys, values, and their order are byte-identical to the pre-grouping
//! layout; only the Rust field-access path changed (`report.boundary_findings
//! .boundaries` etc.).

use crate::report::{BoundaryObservationReport, BoundaryViolationReport};
use serde::{Deserialize, Serialize};

/// `[[boundaries]]` findings and non-gating observations, grouped so
/// `CheckReport` stays within the field-count cap.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct BoundaryFindings {
    /// `[[boundaries]]` findings: governed files importing modules outside
    /// their `may_use` union and own module subtree. Advisory for now —
    /// gate participation is a later change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) boundaries: Vec<BoundaryViolationReport>,
    /// Non-gating boundary observations (add-boundary-rule 3.3): unresolved
    /// imports of boundary-scoped files that were already unresolved at the
    /// merge base, or reported without a merge base to compare against.
    /// Deliberately separate from `boundaries` — these never fail the gate.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) boundary_observations: Vec<BoundaryObservationReport>,
}

/// Fail-closed boundary policy gap, grouped out of `CheckReport`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct BoundariesPolicyGap {
    /// Fail-closed policy failure for boundaries (add-boundary-rule D5):
    /// Some(reason) when `[[boundaries]]` tables are configured but cannot be
    /// evaluated — e.g. the scanned set contains a language with no import
    /// capture. Gate verdict: fails in every mode, never a silent green pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) boundaries_policy_gap: Option<String>,
}
