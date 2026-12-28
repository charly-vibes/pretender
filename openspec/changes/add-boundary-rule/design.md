# Design

## Context

The resolver today is an exact two-candidate existence check (`src/coupling/resolve.rs:142,148,101`): `candidate_paths` builds `{dir}/{joined}.rs` and `{dir}/{joined}/mod.rs`, and a target resolves only if one of those is a scanned file. Item paths therefore fall to `UnresolvedEdge` (`resolve.rs:89-91`), and `CouplingAnalysis.unresolved` (`src/coupling.rs:54,148-150`) is populated but never read in production — `attach_coupling` (`src/check/scan/mod.rs:237-256`) consumes only `modules` and `cycles`. Cycle detection runs on the same resolved graph (`cycles.rs:15` over `graph.outgoing`, wired at `coupling.rs:109`). Languages without `@import` capture already fail closed through `coupling_policy_gap` (`check/scan/mod.rs:126-155`, `gate/mod.rs:59,71`). pretender-nagq lands longest real-path matching and exposes unresolved edges in `CheckReport`; this change consumes that.

Rust is the only language with import capture today (`languages/rust/metrics.scm:24-25`, `(use_declaration) @import`).

## Goals / Non-Goals

**Goals:**
- Boundary enforcement as a normal check: config-declared, finding-based, gate-participating, reported through the existing surface.
- Resolution that makes boundaries meaningful for Rust's dominant import style (item imports).
- Unknown-import rule that fails on what a change introduces while not punishing pre-existing debt or macro-generated modules.

**Non-Goals:**
- Import capture for Python/TypeScript/Go/Java (separate changes, one per adapter, each with the four-shape fixture set plus a namespace-package fixture).
- Changing coupling threshold semantics or cycle reporting beyond what shared resolution changes incidentally.
- A module-state registry ("crystal/fluid" labels): the folder convention plus boundaries carries that policy for now.

## Decisions

**D1 — Longest-prefix match, computed against the scanned file set.**
Resolve `crate::a::b::c` by testing `a`, `a/b`, `a/b/c` prefixes (each as `x.rs` / `x/mod.rs`) longest-first; first hit wins; the remainder (`.c`) is the item part and does not affect resolution. Alternative considered: the chat's "match the longest path that is a real file" is the same rule; a suffix-array/module-index approach was rejected as over-engineering for current repo sizes — the candidate set per import is tiny.
Risk: an existing module named like a deep path (`src/a/b.rs` and `src/a.rs` both real) changes which module an import binds to vs today. Mitigation: ambiguity is impossible under longest-first (deterministic); coupling count shifts are expected and covered by updating fixture expectations.

**D2 — Boundary evaluation consumes resolution output only; no language knowledge.**
The check sees three classes per import: resolved-to-module, unresolved, external. Boundary logic is therefore language-agnostic from day one, which is what later adapters plug into. Alternative: teach the check Rust item semantics — rejected, it would couple the rule to the grammar.

**D3 — Unknown-import rule keys on merge-base comparison, not blanket failure.**
The gate fails on an unresolved internal import only when it is new relative to the merge base ("compare unknowns with the base branch", wai research `2026-12-28-agent-architecture-investigation-grounded-on-im.md`). Pre-existing unresolved imports are observations, matched by normalized import text (whitespace and grouping-brace differences ignored): reformatting an import never re-fails, but rewriting `use crate::a` to `use crate::a::b` is new text and fails — touching an unresolvable import is the moment to resolve it or justify keeping it. This avoids the false-fail class from `include!`/`#[path]`/build-script-generated modules, which produce valid code with no capturable `use` at HEAD (`metrics.scm` captures only `use_declaration`). The merge-base ref is the existing scan input — `diff_base` selects changed files (`scan/mod.rs:59-91`, `git::diff_base_files`) — but base import state is not in that output: task 3.3 recovers it by reading base-version content (`git show <diff_base>:<path>`) for changed boundary-scoped files. When no base is available (full scan, no VCS), the rule degrades to report-only with a warning stating unknowns were not compared.

**D4 — External classification stays simple: crate-path prefix.**
Rust: `crate::`, `self::`, `super::` are internal; everything else external. Workspace-member classification is deferred — no workspace metadata is read today, so member-crate imports classify as external and stay subject to the unknown-import rule's conservative fail-on-new-unknown behavior. `#[path]` attributes and `include!` remain invisible at HEAD; they surface only as their textual `use` fallout. Alternative: parse `mod` declarations for module tree completeness — deferred; the unknown-import rule covers the gap conservatively (fail-closed on new unknowns).

**D5 — Findings ride the existing check surface.**
A boundary finding is a new check declaration (same family as coupling finding declarations, per the config rule: "Name the metric or command surface the change affects and which declaration the finding belongs to"). Gate participation follows the existing threshold/policy plumbing; `gate/mod.rs` treats non-empty boundary findings like cycle findings (hard fail). Exit behavior and report JSON gain a `boundaries` section mirroring `cycles`. Boundary findings are not baseline-suppressible: `pretender-baseline.json` continues to govern advisory findings only, so a boundary finding fails the gate even when its key is baselined (spec requirement Baseline Independence).

**D6 — Config shape mirrors the design chat's sketch.**
`[[boundaries]]` with `from`/`may_use` globs, union composition across matching tables, with the importing file's own module subtree (its directory and below) always allowed — defined in the spec, not configurable. Glob semantics generalize the existing role path-glob matcher (`config/sections.rs:198`) into a shared matcher rather than introducing a new one. Unknown keys inside the table warn on stderr rather than reject, consistent with the fail-open validation direction of pretender-2e01 (gh#102b), whose anti-goal is rejecting previously accepted configs.

## Risks / Trade-offs

- [Resolution change shifts coupling/complexity-adjacent counts for existing repos] → Update baseline/lease expectations in the same change; call out in CHANGELOG; boundary check is off until a repo declares boundaries, so adoption is opt-in per repo.
- [Merge-base unavailable in some invocation modes] → Degrade to report-only with an explicit warning; never silently pass (rule: unknown means Unknown, not OK).
- [Glob misunderstandings (`src/features/*` vs `**`)] → Document both in the config example; validation error suggests the `**` form when a `from` matches no scanned file.
- [Macro-generated `use` lines that tree-sitter sees but that don't exist textually] → Fail-closed unknown-import keeps these safe; pre-existing ones are observations, so macro-heavy files don't block adoption.
