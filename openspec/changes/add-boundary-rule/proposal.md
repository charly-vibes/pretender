# Proposal

## Why

Pretender's coupling analysis resolves imports with an exact two-candidate lookup (`{dir}/{joined}.rs` or `{dir}/{joined}/mod.rs`), so an item import like `use crate::features::b::two` resolves only when `src/features/b/two.rs` exists — otherwise it lands in `CouplingAnalysis.unresolved`, which nothing in production reads. A survey on 2026-12-28 found 0 of 249 `use crate::` lines across three surveyed ecosystem Rust repos name a file directly, so any architectural rule built on today's resolution would miss essentially every violation. There is also no way to declare allowed dependency directions: features can import features, and nothing flags it.

This blocks the "crystal relies only on crystal" enforcement from the agent-architecture design (wai research `2026-12-28-agent-architecture-investigation-grounded-on-im.md`) and the already-filed prerequisite pretender-nagq (item-path resolution + surfacing unresolved edges).

## What Changes

- Add a boundary check: config tables declare which module globs may import which. A file whose resolved imports leave its allowed set is a boundary finding (a new check declaration alongside complexity/coupling, reported through the existing finding surface and gate).
- Change import resolution from exact path match to longest-prefix match against real module files: the longest dotted path that addresses an existing module resolves; a non-module last segment (an item, not a file) does not force the whole import to unresolved.
- Make unresolved internal imports first-class for the boundary gate: a file in a declared boundary scope that gains an import which cannot be resolved is itself a boundary finding ("unknown import"), while external crate imports stay exempt. Unresolvable imports that already existed on the merge base are reported but do not fail, so macro-generated or `include!`-assembled modules don't false-fail on adoption.
- Fail closed as today: languages whose grammars capture no imports still refuse to pass boundary evaluation (reuse the existing coupling policy gap).

Out of scope (later changes): adapters for Python/TypeScript/Go/Java import capture; coupling/cycle behavior beyond what shared resolution gives them.

## Capabilities

### New Capabilities
- `import-boundaries`: declaring module dependency directions and enforcing them on resolved imports, including the fail-on-unknown-import rule for boundary-scoped files and the rule that boundary findings are not baseline-suppressible.

### Modified Capabilities
- `universal-code-model`: adds the longest-prefix import resolution rule to the shared import-graph model (replacing the exact two-candidate match).
- `config`: adds the `[[boundaries]]` table (`from`, `may_use` globs) to `pretender.toml` and its validation (unknown boundary keys warn on stderr, not reject — consistent with the fail-open validation direction of pretender-2e01/gh#102b).

## Impact

- Code: `src/coupling/resolve.rs` + `src/coupling.rs` (resolution, shared with coupling/cycle checks — their counts will change as more imports resolve), `src/check/scan/mod.rs` (new check wiring), `src/check/gate/mod.rs` (boundary findings participate in gate verdict), `src/config/` (table parsing + validation, path-glob matcher generalization), `languages/rust/metrics.scm` (unchanged — `use_declaration` capture is sufficient for Rust).
- Universal model: resolution semantics change (affects any consumer of the import graph); no adapter changes; CLI surface unchanged (findings flow through existing report/gate paths).
- Depends on: pretender-nagq (longest real-path match + unresolved edges in CheckReport). This change builds its gate rule on top of that fix.
- Ecosystem: makes the "features don't import each other" rule enforceable; adopters enable it per repo via `pretender.toml` with no CLI changes.
