# universal-code-model Specification (delta)

## ADDED Requirements

### Requirement: Longest-Prefix Import Resolution

An import path inside the scanned project SHALL resolve by matching the longest dotted prefix that addresses a real module file, so that an import naming an item (a symbol, not a file) resolves to the module that exports it. An import path for which no prefix addresses a real module SHALL remain unresolved. Resolution SHALL be shared by every check that consumes the import graph.

#### Scenario: Item import resolves to its module

- **WHEN** a file contains `use crate::features::b::two;` and `src/features/b.rs` exists but `src/features/b/two.rs` does not
- **THEN** the import resolves to the module `src/features/b.rs`

#### Scenario: Missing module stays unresolved

- **WHEN** an import names no prefix that addresses a real module file
- **THEN** the import is recorded as unresolved, not silently dropped

#### Scenario: External paths are not project imports

- **WHEN** an import path does not start with the project's crate path (for Rust: `crate::`, `self::`, and `super::` prefixes are internal)
- **THEN** it is classified external and is outside internal-import evaluation
