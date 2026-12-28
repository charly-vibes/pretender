# import-boundaries Specification (delta)

## ADDED Requirements

### Requirement: Boundary Declaration

Configuration SHALL declare one or more boundaries, each a `from` glob selecting files and a `may_use` glob list selecting the modules those files may import. A file matching several `from` globs SHALL be governed by the union of their `may_use` sets, together with the modules of the importing file's own module subtree (its directory and below). Files matching no boundary SHALL NOT be boundary-evaluated.

#### Scenario: Unscoped file is not evaluated

- **WHEN** a file matches no boundary `from` glob
- **THEN** the boundary check produces no findings for that file

### Requirement: Overlapping Boundary Warning

When the `from` globs of two boundaries overlap and their `may_use` sets differ, configuration validation SHALL warn about the overlap, naming both boundaries.

#### Scenario: Overlapping boundaries with divergent permissions warn

- **WHEN** two boundaries' `from` globs both match the same file and their `may_use` sets differ
- **THEN** configuration validation emits a warning naming both boundaries before the run proceeds

### Requirement: Boundary Finding on Forbidden Import

A boundary-scoped file SHALL produce a boundary finding when it imports a project module outside the set of modules it may use. Each boundary finding SHALL state the violating import, the owning boundary, and a fix hint (copy the needed part, or move it to the shared module if a third consumer needs it).

#### Scenario: Feature importing another feature

- **WHEN** a boundary declares `from = "src/features/*"` with `may_use = ["src/core/**"]` and a file under `src/features/` imports a module under another `src/features/` path
- **THEN** a boundary finding is produced naming the import and the fix hint

#### Scenario: Allowed import produces nothing

- **WHEN** a boundary-scoped file imports only modules inside its `may_use` globs or within its own module subtree
- **THEN** no boundary finding is produced

### Requirement: Unknown-Import Fail Rule

A boundary-scoped file SHALL produce a failing boundary finding when it contains an import that cannot be resolved and that import was not already present unresolved at the merge base. An unresolvable import already present at the merge base SHALL be reported as a non-failing boundary observation. Languages whose grammar captures no imports SHALL refuse to pass boundary evaluation fail-closed, reusing the existing policy-gap behavior rather than producing a green pass.

#### Scenario: Newly unresolved import fails the gate

- **WHEN** a change adds an unresolvable internal import to a boundary-scoped file
- **THEN** the gate fails with a boundary finding for the unknown import

#### Scenario: Pre-existing unresolved import does not block

- **WHEN** an unresolvable import exists at the merge base with the same normalized import text and the change does not alter it
- **THEN** it is reported as an observation and the gate does not fail on it

#### Scenario: No import capture refuses to pass

- **WHEN** a boundary is declared for files whose language grammar captures no imports
- **THEN** the run reports the policy gap and exits non-zero instead of passing

### Requirement: Merge-Base Import Identity

Presence of an import at the merge base SHALL be determined by normalized import text, ignoring whitespace and grouping-brace differences. A rewritten unresolved import is new text and SHALL fail; only formatting-only changes of the same import SHALL keep base presence.

#### Scenario: Rewritten unresolved import is new debt

- **WHEN** the merge base had `use crate::a;` unresolved and the change replaces it with `use crate::a::b;`, also unresolvable
- **THEN** the gate fails on the new unresolved import `use crate::a::b;`

#### Scenario: Formatting-only change does not re-fail

- **WHEN** the change reflows `use crate::{a, b};` across lines without changing the imported symbols
- **THEN** the import keeps its merge-base presence and does not fail as new

### Requirement: Baseline Independence

Boundary findings SHALL NOT be suppressed by the gate baseline file; a boundary finding whose key appears in the baseline SHALL still fail the gate.

#### Scenario: Baseline does not suppress a boundary violation

- **WHEN** a boundary finding is produced and its finding key is present in the gate baseline
- **THEN** the gate still fails on it
