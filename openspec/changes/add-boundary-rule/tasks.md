# Tasks

## 1. Prerequisites

- [ ] 1.1 Land pretender-nagq (longest real-path match in resolution + unresolved edges exposed in CheckReport) and its four coupling fixtures (whole-path, item-path, missing-module, external)

## 2. Config

- [x] 2.1 Parse `[[boundaries]]` tables (`from`, `may_use`) into the config model with union composition across matching tables, using a path-glob matcher generalized from the existing role matcher (`config/sections.rs`)
- [x] 2.2 Warn on unknown keys inside `[[boundaries]]` (stderr, naming key and table) without rejecting (fail-open per pretender-2e01); warn when two `from` globs overlap with divergent `may_use`; warn+degrade when a `from` glob matches no scanned file (suggest `**` form)
- [x] 2.3 Add the boundary table to `templates/pretender.toml.example` with a features/core example

## 3. Boundary check

- [x] 3.1 Classify imports per file: internal-resolved / internal-unresolved / external (crate-path-prefix rule: `crate::`, `self::`, `super::`; workspace-member classification deferred — members count as external)
- [x] 3.2 Implement the boundary check over classification: finding when a scoped file imports outside the union of its `may_use` globs and its own module subtree (directory and below); fix hint (copy part, or move to shared module)
- [x] 3.3 Implement the unknown-import rule: failing finding for unresolved internal imports not present at the merge base, matched by normalized import text; recover base import state by reading base-version content (`git show <diff_base>:<path>`) of changed boundary-scoped files; report-only observation for pre-existing ones; report-only + explicit warning when no base is available
- [x] 3.4 Wire boundary findings into `CheckReport` (new `boundaries` section) and the gate verdict (hard fail, cycle-style); fail-closed policy-gap reuse for languages without import capture
- [x] 3.5 Surface boundary findings in the report/JSON output and human output with the standard fix-hint rendering

## 4. Tests

- [x] 4.1 Resolution: item import binds to parent module; ambiguous deep path binds longest-first; missing module stays unresolved
- [x] 4.2 Boundary fixtures per shape: allowed import (pass), forbidden cross-feature import (finding), missing-module new import (gate fail), external import (pass)
- [x] 4.3 Unknown-import base comparison: new unresolved fails; same normalized text at base passes with observation; rewriting an unresolved import fails as new; formatting-only reflow keeps base presence; no-base mode degrades with warning
- [x] 4.4 Config: valid table parses and composes; unknown key warns without rejecting; overlapping `from` globs with divergent `may_use` warn; no-match `from` warns
- [x] 4.5 Python project with declared boundary: run refuses to pass (policy gap) instead of green
- [x] 4.6 Baseline independence: a boundary finding present in `pretender-baseline.json` still fails the gate

## 5. Docs

- [x] 5.1 Document `[[boundaries]]` in the config docs with the features/core example and the unknown-import fail rule
- [x] 5.2 Record that shared resolution changes existing coupling counts and how to refresh baselines/leases
- [x] 5.3 Call out the resolution change and boundary check in CHANGELOG
- [x] 5.4 Dogfood: enable a `[[boundaries]]` table in pretender's own config and run the gate as adoption proof
