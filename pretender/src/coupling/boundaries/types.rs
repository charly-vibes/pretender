//! Shared boundary-finding types and fix hints.

/// The fix hint attached to every boundary finding, matching the advisory
/// tone of the other structural findings.
pub const FIX_HINT: &str =
    "copy the small part you need, or move it to the shared module if a third feature needs it too";

/// One boundary-rule import violation: a governed file importing an
/// in-project module outside its allowed set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryViolation {
    /// Path of the governed (importing) file.
    pub from: String,
    /// Resolved module path of the imported target.
    pub target: String,
    /// The `from` glob of the governing `[[boundaries]]` table.
    pub boundary: String,
    /// How to fix the violation.
    pub hint: String,
}

/// Fix hint for the unknown-import rule: distinct from `FIX_HINT`, which
/// addresses resolved imports crossing a boundary; this one addresses an
/// import that resolves to nothing in the scanned tree.
pub const UNKNOWN_IMPORT_HINT: &str =
    "this import resolves to no module in the scan — fix the path, add the module, \
     or declare the extern dependency; a newly introduced unresolved import fails the rule";

/// One non-gating boundary observation: an unresolved import already
/// present at the merge base (or reported without a base to compare
/// against). Observations never fail the gate — only new unresolved
/// imports do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryObservation {
    /// Path of the governed (importing) file.
    pub from: String,
    /// Raw text of the unresolved import.
    pub target: String,
}
