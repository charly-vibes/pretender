//! Architecture-boundary check over resolved import edges.
//!
//! Purpose: enforce `[[boundaries]]` rules — a file matching a boundary's
//! `from` glob may only import modules in the union of the governing
//! boundaries' `may_use` globs plus its own module subtree.
//! Responsibilities: classify each scanned module's imports using only the
//! existing resolution output (resolved targets, unresolved edges, extern
//! crates), evaluate files governed by at least one boundary, and emit one
//! finding per violating resolved import with the owning `from` glob and a
//! fix hint. Unresolved and extern targets cannot match a module-path glob
//! and never violate; keyword mirroring (`crate::`/`self::`/`super::`)
//! stays in `resolve.rs`.
//! Rationale: sibling of `resolve.rs` — it consumes its resolved-edge
//! output without re-parsing source, and matches paths through the shared
//! matcher in `config::globs` instead of growing a second glob
//! implementation.

mod check;
mod normalize;
mod types;
mod unknown;

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unknown_tests;

pub use check::check_boundaries;
pub use types::{BoundaryObservation, BoundaryViolation, FIX_HINT, UNKNOWN_IMPORT_HINT};
pub use unknown::check_unknown_imports;
