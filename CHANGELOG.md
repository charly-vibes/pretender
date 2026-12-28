# Changelog

## [Unreleased]

## [0.15.0] - 2026-12-28

### Added

- **Architecture boundaries (`[[boundaries]]`, add-boundary-rule)** — new
  config section: files matching a boundary's `from` glob may only import
  modules in its `may_use` globs plus their own module subtree. Findings
  fail gate mode like cycles and are never baseline-suppressible. The
  unknown-import fail rule fails a boundary-scoped file on unresolved
  imports that are new relative to the merge base (identity compared on
  normalized import text, so formatting-only reflows pass); pre-existing
  unresolved imports are reported as non-gating observations, and runs
  without a merge base degrade to report-only with an explicit warning.
  See `[[boundaries]]` in docs/src/configuration.md.

### Changed

- **Coupling counts shift with import resolution** — shared resolution
  (pretender-psf5, below) changes which imports bind to real modules, so
  coupling/import-cycle counts can move on existing repos. Refresh the gate
  baseline (`pretender check --adopt`) and advisory leases after upgrading.

### Fixed

- **Import resolution (pretender-psf5)** — coupling and import-cycle checks
  now resolve Rust imports (`crate::`/`self::`/`super::`, braced trees,
  globs, aliases) to real files instead of comparing raw import text against
  paths; cycles on real source fail the gate, and unresolvable targets are
  recorded instead of dropped.
- **Fail-closed unevaluated coupling (pretender-7ykn)** — configuring
  `[thresholds.coupling]` or cycle detection for a language without import
  capture now fails the run in every mode with an explicit "not evaluated"
  policy failure naming the languages and files.
- **Parse failures gate (pretender-dybt)** — a file that fails to parse
  yields an `Error` diagnostic naming the file and the first error site;
  gate mode fails instead of treating unknown as OK.
- **Vacuous assertions (pretender-r1yd)** — constant-only assertions
  (`assert!(true)`, `assert_eq!(x, x)`, bare `assert True`) no longer
  satisfy `min_assertions`.

### Changed

- **Docs accuracy (pretender-b126)** — the never-existing `pretender lint`
  command is gone from the status page; the function-length default is
  stated as 30 everywhere; default-mode text is unified on `gate`.

## [0.14.0] - 2026-12-02

### Added

- **Update notice** — best-effort update check against crates.io prints
  after command output; cached-passive and fail-silent, no telemetry.
- **Release artifact** — the wild contract bundle is attached to every
  release.

### Fixed

- **Four heuristic gaps (pretender-jg9y)** — (1) Rust `min_assertions` now
  counts every link in an assert_cmd-style method chain
  (`.assert().success().stdout(...)` counts 3) via a new
  `@assert.method_call` capture in the Rust query; (2) `unwraps` pins the
  `unwrap_or` family as non-counting and excludes `.expect(...)` inside
  `#[cfg(test)]`-gated modules for test-role files
  (`detect_unwraps_with_role`); (3) `mock_count` skips shared test-support
  helper paths (any boundary-aligned `support` directory segment) while
  leaf tests keep firing; (4) full-repo gate runs now resolve role globs
  against `./`-prefixed walked paths, so library-role `exported_params`
  (and other role-gated rules) report identically to path-scoped runs.
- **Credential-safe issue URLs** — repo slug resolution delegates to
  genesis::git `remote_key`, so PAT/userinfo remote URLs no longer leak
  credentials into generated issue URLs.

### Changed

- genesis 0.15: history events write atomically (`atomic_write` replaces
  the fsync-less tmp+rename); git2 queries dropped in favor of
  genesis::git 0.14.

## [0.13.0] - 2026-11-27

### Fixed

- **Clojure `[smell_weights]` now reach ABC (x078, PR #93)** — **behavior
  change**: the Calls capture in the clojure query was unanchored, so every
  list element's `value:` field matched and last-wins overwrote the head
  callee; weight lookups missed and fell back to 1.0. Anchored to the head
  symbol; three clojure abc values in the golden fixture changed
  (complex-func 7.211 → 8.062). Regenerated `governance/golden.json`.
- `pretender duplication` scans `.` by default instead of reporting "no
  structural clones detected" with zero paths (gh #89).
- `pretender feedback` works in non-Rust projects instead of hard-failing on
  the missing local `Cargo.toml` (gh #91).
- `pretender explain` documents the coupling metric and its thresholds (part
  of gh #90).

### Added

- **Beads store lint gate (yn0j, PR #93)** — `just beads-lint` requires every
  non-empty line of `.beads/issues.jsonl` to parse as an issue; wired into
  `ci`, the pre-commit hook, and CI as the cheapest gate.
- Espectacular cargo runner enabled and four stale contract test bindings
  rebound to real tests (c60, PR #93); `params-metric` capability spec
  synced with its contract (`fix-rust-params-capture` archived).

### Changed

- genesis-vibes pin 0.12.3 → 0.13.2 (6tyf); regex 1.13.2, anyhow 1.0.105,
  clap_complete 4.6.12 (dependabot).

## [0.12.0] - 2026-11-25

### Added

- **Declarative language registry (948q, PRs #70–#72)** — adapters, extension
  sets, and grammar wiring are data-driven from a registry instead of
  hand-written structs; the 13 dead per-language adapter structs were deleted.
  No CLI behavior change.
- **Analyzer fidelity: Python and Clojure capture coverage (1v8k epic, PRs
  #74–#80)** —
  - Python: `match` arms as `match-case` branches (the `match` itself adds
    none), comprehension `for` clauses as `loop` branches with each `if`
    filter as `comprehension-filter` (guards single-count).
  - Clojure: `cond`/`case`/`condp` as one `cond-clause` branch per
    test/result pair, `recur` as a `recur` branch, exactly one `catch` per
    catch clause (`try`/`finally` are not branches); nesting via block wrap
    (branch/loop bodies nest; `let`/`binding`/`do`/`testing` do not);
    parameters extracted from arity vectors (one per binding name, incl.
    `&` rest as one `&` parameter); `deftest` forms become units of kind
    `Test` with is-family (`is`, `is-not`, `are`, `assert`, `thrown?`,
    `thrown-with-msg?`, `with-test`) assertion counts (`testing` is
    consumed scaffolding; assertions inside still count); `defrecord`/
    `deftype`/`defprotocol` members resolve to `Method`.
  - Clojure multi-arity `defn` now produces **one unit per arity** (params
    per arity, per-arity metrics) — previously it matched no pattern at all,
    so multi-arity files analyzed as clean.
  - Every language README documents its **Known unsupported metrics**,
    classified as *not implemented yet* (ticket pointer) vs *not supported
    by the grammar* (grammar + version + reason).

### Fixed

- **Phantom function units from failing query text predicates
  (pretender-krou)** — tree-sitter-clojure 0.1.0 (ABI 14) under
  tree-sitter 0.25 does not suppress query matches whose `#match?`/
  `#eq?`/`#any-of?` predicate fails; failing structural matches replayed
  stale capture buffers carrying `@function.definition`, so ordinary call
  forms could appear as function units (repro: `(defn f [x] (inc x))` +
  `(foo x [y] z)` produced a phantom unit named `x`; the shipped query
  yielded 38 junk function captures on a 1-defn source — now 0). The engine
  re-extracts text predicates from the query source per pattern slice and
  re-validates every match at collection time.

### Changed

- **Reported outputs change for existing Clojure and Python code.** Clojure
  files with multi-arity `defn` now yield units (previously absent — a
  silent false green), control forms no longer pollute call counts, and
  branch/nesting/params counts rise where the new captures apply. Python
  code using `match` or comprehensions reports higher cyclomatic/cognitive.
  Consumers pinning a `pretender-baseline.json` should re-baseline after
  upgrading.

- **Data-model checks: `excessive_fields` and `primitive_field` (add-data-model-checks)** — type definitions are now first-class on the universal model: a `TypeDefinition` entity (name, kind, span, fields) populated by optional `@type.*` tree-sitter captures. Captured: Rust `struct_item` → Struct; Go `struct_type` → Struct; Python `class_definition` → Class (`@dataclass` ships as Class); Java and C# `class_declaration`/`record_declaration` → Class/Record; JavaScript and TypeScript `class_declaration` → Class (TS also captures class `property_signature` fields); C `struct_specifier` → Struct (unions not captured); C++ `struct_specifier`/`class_specifier` → Struct/Class; Julia `struct_definition` → Struct. Zero captures (empty `type_defini…
  - **`excessive_fields`** flags a type with more than `excessive_fields_max` fields (default 10; `0` disables). The default 10 is provisional pending corpus calibration (pretender-uwz) — documented precedents range from 7 (pylint) to 20 (SonarQube).
  - **`primitive_field`** flags primitive-typed fields on captured types; **opt-in and experimental** (`primitive_field_check = false` by default), with a configurable `domain_patterns` list extending the domain-name patterns (case-insensitive substring match) used to flag candidate domain-typed names.
  - New config keys under `[thresholds.app]`: `excessive_fields_max` (integer, default 10), `primitive_field_check` (boolean, default false), and `domain_patterns` (string list, default empty — app-level only, not role-overridable).
  - Findings (`ViolationReport`) now carry an optional `line` value, emitted in JSON and used for the SARIF region `start_line`; output stays byte-identical when no line is set.

### Fixed

- **`pretender init` no longer injects the `WAI` and `DONT` blocks it does not
  own, and the doctor no longer reports their absent provenance as drift
  (pretender-1ap)** — ownership follows publication: wai authors the `WAI`
  block, dont authors `DONT`, and pretender publishes no AGENTS.md region, so
  init had no business writing either one. `pretender init` now writes only
  `pretender.toml` (plus the optional hook and CI workflow), leaving an existing
  `AGENTS.md` byte-identical, and the `genesis.managed_block_drift` doctor check
  is no longer registered — a wai- or dont-authored block can no longer be
  reported as drifted against a pretender generator. A CLI test pins both the
  byte-identical file and the absence of any drift finding naming `WAI` or
  `DONT`.

- **`pretender init` no longer writes the retired `OPENSPEC` managed block** —
  openspec 1.0.0 stopped publishing its AGENTS.md block (it writes
  `openspec/config.yaml` instead), so pretender was a second writer into a
  retired region. Init's remaining blocks are gone too (see pretender-1ap
  above). Fixes the ddl doctor advisory `ddl.repo.blocks`
  ("AGENTS.md carries the retired OPENSPEC:START managed block") that turned
  ddl CI red on repos where `pretender init` had run.

## [0.11.1] - 2026-11-15

### Fixed

- **Exclude globs match dot-prefixed walked paths** — walking `.` yields
  `./tests/x.rs`, which never matched `tests/**` (or the wizard defaults
  `vendor/**`, `node_modules/**`), so configured exclusions were silently
  inert. Paths are now matched raw and with leading `./` stripped, and
  patterns are normalized the same way. Absolute paths keep prior behavior.
- **`--diff-only` covers the pending commit** — `diff_base_files` diffed
  only `base..HEAD`, so at pre-commit the staged/worktree changes were
  invisible and the previous commit's files were gated instead. The diff now
  unions `base..HEAD`, `HEAD..index` and `index..worktree`; newly staged
  untracked files count as additions. Default base ref unchanged.

## [0.11.0] - 2026-11-04

### Changed

- **Tightened built-in defaults (update-app-threshold-defaults)** —
  `function_lines_max` 40 → 30 (dogfood p95 was 47), and the seven
  previously-disabled shipped checks are now enabled at their documented
  convention values: `unwrap_max = 5`, `void_mutators_max = 3`,
  `bool_cluster_max = 3`, `mut_ratio_max = 0.3`, `inheritance_depth_max = 2`,
  test `mock_count_max = 5`, test `unwrap_max = 5`, test `lazy_cluster_min = 3`.
  **Gate-mode migration:** these activate on existing repos without config
  changes — run `pretender check --adopt` to baseline the current state, or
  switch to `mode = "tiered"` with an advisory lease. Rule IDs, SARIF schema,
  and metric semantics are unchanged; repos with explicit thresholds in
  `pretender.toml` are unaffected.

### Added

- **Threshold presets for `pretender init`** — the wizard now asks
  `Threshold preset (default/strict) [default]:` after the mode question;
  non-interactive runs accept `--preset <default|strict>` (default `default`,
  and an explicit `--preset` suppresses the prompt, mirroring `--mode`). Init
  writes the chosen preset's threshold tables explicitly into the generated
  `pretender.toml`, making the config self-documenting and stable against
  future default changes. The `strict` preset pins tighter headline limits
  (app cyclomatic 8, cognitive 12, function lines 25, nesting 2, params 3,
  ABC 25, duplication 4%, file lines 300; test cyclomatic 2, cognitive 3,
  function lines 60, nesting 2). Combining gate mode with `strict` prints the
  `check --adopt` / tiered-lease migration hint.

### Fixed

- `templates/pretender.toml.example` no longer lists `mi_min`,
  `coverage_line_min`, `coverage_branch_min`, `mutation_min` — keys removed
  from the schema in v0.5.0 that were silently ignored.

## [0.10.0] - 2026-10-16

### Added

- **Gate baseline adoption (gently-if4)** — `pretender check --adopt` writes
  the current scan's stable finding IDs into `pretender-baseline.json` next
  to `pretender.toml`. With that baseline present, `check --mode gate` fails
  only on genuinely new findings; known (baselined) violations pass with a
  `gate: N known (baselined), M new` summary line. A mechanical reformat can
  no longer hard-block gate mode with "0 new" findings. Without a baseline,
  gate mode stays fail-closed (any violation fails). The IDs reuse the u8a
  stable-finding scheme (`path::unit::rule`, no line numbers), and file-scope
  violations (`file_lines`, `mock_count`, …) are now tracked in history too.

## [0.9.0] — 2026-10-09

### Added

- **.gitignore-aware walk by default (pretender-094)** — when walking
  directories, `pretender` now skips anything git-ignored (repo + nested
  `.gitignore`, global `core.excludesFile`, `.git/info/exclude`), so
  `target/`, `node_modules/`, and vendored code stop being scanned without
  per-repo exclude lists. Kills the `./`-anchoring footgun class entirely:
  walked paths no longer need `./target/**` twins of `target/**` patterns
  (leaked 104 vendored-mermaid findings into specodelic's walk gate).
  Opt out with `pretender.respect_gitignore = false` or
  `check --scan-ignored`; explicitly passed file paths and `--staged` are
  never filtered. Outside a git repo the walk stays unfiltered.

### Fixed

- **Executable release tarballs + curl install docs** — release artifacts
  now carry the executable bit so `curl … | sh` installs work out of the
  box; install docs and LLM summaries on Pages updated to match.
- **genesis-vibes 0.11.1 → 0.12.3 (pretender-ipn)** — no API changes to
  modules pretender uses (audit in PR #45); keeps the suite-current
  infrastructure dep from drifting.

## [0.8.0] — 2026-10-01

### Added

- **Managed-block provenance + drift check (pretender-ivo)** — `pretender init`
  now injects WAI/OPENSPEC/DONT managed blocks via
  `BlockInjector::with_provenance("pretender")`, stamping a provenance footer
  (generator, version, source, sha8) into each block. A new doctor check,
  `genesis.managed_block_drift`, warns when managed blocks drift from the
  genesis specs or are missing from an existing AGENTS.md (foreign repos
  without AGENTS.md stay quiet). Underlying genesis-vibes dependency bumped
  0.8.3 → 0.11.1.

### Fixed

- **tree-sitter-rust 0.23 → 0.24.2 (pretender-mlw)** — Rust files using
  `&raw` locals no longer trigger a false "Parse errors detected" warning.
  The found impact was worse than noise: the engine early-returned empty
  units on parse errors, so such files silently lost ALL metrics
  (complexity, coupling, checks) — parse errors are now reported as
  diagnostics and remaining files are still analyzed. ABI compatibility
  with the tree-sitter 0.25 runtime verified by the full test suite.
- **`check --staged` short-circuit is format-aware (pretender-xgt)** — when
  nothing is staged (or changed under `--diff-only`/`--diff-base`), the
  short-circuit printed human text regardless of `--format`, so JSON/SARIF
  consumers got unparseable stdout. Human output keeps the friendly
  one-liner; JSON now emits a proper empty `check` envelope (including the
  `advisory-lease` warning when lease fail-closed triggers) and SARIF emits
  an empty report. Exit code still honors lease fail-closed.

## [0.7.1] — 2026-10-01

### Fixed

- **Advisory-lease fail-closed now explains itself (GH #35)** — when
  `mode = "tiered"`/`"guidance"` runs without a current `advisory_until`
  lease, `pretender check` exits 1 as designed, but now prints a remediation
  diagnostic to stderr (`set advisory_until in pretender.toml, pass
  --advisory-until YYYY-MM-DD, or switch to mode=gate`) instead of silently
  failing with all-green output. The JSON envelope no longer claims
  `"ok": true` on that path: it reports `"ok": false` and carries a
  structured `advisory-lease` warning with the same message.

## [0.7.0] — 2026-10-01

### Changed

- **Gate-by-default + advisory lease TTL (pretender-1te)** — `mode` now
  defaults to `"gate"` (fail-closed). `tiered` and `guidance` are dated
  downgrades: they require an `advisory_until` ISO date (YYYY-MM-DD) in
  `pretender.toml` (or `--advisory-until DATE` on the CLI). An expired,
  missing, or unparseable lease makes `pretender check` FAIL — the
  quality-drift detector forcing a renewed, dated, reviewable decision
  instead of a permanent silent advisory. Renewal = push the date forward
  (a visible diff). Gate mode never consults the lease. Date math is
  zero-dependency (lexicographic ISO compare + Hinnant civil-from-days).

### Added

- `PretenderSection.advisory_until` config field and `--advisory-until`
  CLI flag (overrides the config lease when given).
- `Mode::is_advisory()` + `is_lease_expired()` in `pretender::config`.

### Fixed

- cli_test output helpers (`check`, `check_default`) carry a current
  lease so output-focused tests keep advisory semantics; exit-policy
  tests build raw commands (appending `--mode` to the helper made clap
  exit 2 — flag shadowing).

---

All notable changes to Pretender are documented here.

## [0.6.0] — 2026-09-29

### Changed

- **Hook install/uninstall migrated onto `genesis::git_hooks`** (genesis-vibes
  0.4 → 0.8.3) — private hook-management code in `main.rs` replaced by the
  shared genesis module. Behavior upgrade: hook install now respects git's
  `core.hooksPath` config. Foreign-hook refusal behavior and messages are
  unchanged. JSON envelopes now carry `cli_version` (genesis 0.8 API).

### Added

- **`pretender hooks install pre-push` / `hooks uninstall pre-push`** —
  pre-push hook support (previously only pre-commit). Defaults to pre-commit
  when no hook name is given.
- **Resolution tracking** — `pretender check` persists a stable finding-ID
  snapshot (`path::unit_name::rule_key`; safe against line-number shifts) on
  every run, including clean runs, and reports a delta on human output:
  `→ resolution: 3 fixed, 5 still open, 2 new (43%)`. The delta plus a
  resolution rate (`fixed / (fixed + still_open)`) also appears in JSON
  output under `data.history.resolution` and in `summaries.json`, making
  adoption value (fixed-vs-flagged ratio) measurable. New history artifact:
  `history/last-findings.json`.
- **`Hook location` doctor check** — resolves `core.hooksPath` across all
  config scopes via `genesis::git_hooks::effective_hooks_dir` and warns when
  git will invoke hooks from a directory other than where the pretender hook
  was installed (e.g. a global `core.hooksPath` shim silently makes the gate
  inert). An empty-string `core.hooksPath` (hooks disabled) is an error.

## [0.5.0] — 2026-08-05

### Fixed

- **`complexity` crashes on directory paths** — `pretender complexity .` now
  expands directories via `collect_input_files()` instead of calling
  `fs::read_to_string` on a directory.
- **`mutation` fails on directory paths** — `pretender mutation <dir>` now
  expands directories before language detection, fixing
  "no supported source files found" errors.
- **Nested definitions inflate enclosing-function complexity** — branches inside
  nested functions and closures are no longer counted against the parent in all
  13 non-Python languages. `walk_block()` and `collect_nested_blocks()` now use
  the language-aware `is_nested_definition()` predicate (covers Rust
  `function_item`, Go/Java/C# `method_declaration`, Go `func_literal`, Rust
  `closure_expression`, and lambda kinds).
- **Global `--json` flag ignored by `check`** — `pretender --json check .` now
  emits JSON output, matching `doctor`.
- **Generated CI workflow had wrong GitHub org URL** — `ci generate github` now
  emits `charly-vibes/pretender`, matching the `Cargo.toml` `repository` field.
- **Hooks written to CWD-relative `.git` paths** — `hooks install|uninstall` now
  discover the repository root by walking up from the current directory,
  preventing bogus nested `.git` directories when invoked from a subdirectory.
  Running hooks outside a git repo fails clearly.
- **`-v` short flag unusable after `check` subcommand** — check's local `--verbose`
  (no short form) shadowed the global `-v`. Renamed to `--show-all`.
- **Phantom config thresholds removed** — `mi_min`, `coverage_line_min`,
  `coverage_branch_min`, `mutation_min` were documented as enforced but never
  read by `check`. Removed from the schema and docs (existing configs with these
  keys are silently ignored). Mutation score remains gateable via
  `pretender mutation --score-min N`.
- **`plugins` subcommand marked as not yet implemented** in `--help` output.

### Docs

- **Falsifiable value proposition** added to README, AGENTS.md, and
  `openspec/project.md`.
- **Behavioral guardrails** (Goal Sandwich, prohibitions, escalation triggers,
  Minimal Footprint, drift detection) added to AGENTS.md.
- `docs/getting-started.md` output example matches actual `check` human format.
- `docs/status.md` marks `check --staged` as fully implemented.
- Removed duplicate "Check flags" section from README.
- `docs/mutation.md` `--score-min` reference updated after threshold removal.

## [0.4.0] — 2026-07-31

### Added

- **Global `--verbose`/`--quiet` flags** — progressive disclosure via genesis `CliVerbosity` conventions
- **Global `--json`/`--human` flags** — format selection with TTY auto-detect via genesis `CliFormat`
- **`pretender completions <shell>`** — shell completion generation via genesis `cli::generate_completions`
- **`pretender doctor --json`** — JSON output for diagnostics (replaces `--format json`)
- **`pretender feedback --from-last-error`** — auto-populates issue body from last error scratch
- **`--version --json`** — structured version output in genesis envelope format
- **Genesis discovery manifest** — `pretender init` registers in `.genesis/tools.toml`
- **Status contributor** — pretender reports health status for cross-tool dashboard
- **Compile tests for all 14 genesis modules** — cli, scaffold, discovery, fixture, aix
  coverage merged into `genesis_compile_test.rs` (now 12 tests)

### Changed

- **Adopted genesis v0.4.0 modules**: `doctor` (DoctorCheck trait + DoctorRunner),
  `feedback` (handle_feedback), `cli` (completions + version-json), `scaffold`
  (init), `status` (StatusContributor), `discovery` (manifest registration),
  `fixture` (Fixture/FixtureBuilder), `aix` (agents_block helper)
- **Doctor checks rewritten** using `DoctorCheck` trait — 6 diagnostic checks
  with proper skip/dependency logic via `Severity::Warning`
- **Doctor JSON output** now uses genesis envelope shape (`data.checks` array)
- **Feedback subcommand** delegates to genesis `handle_feedback()` (unified
  across all charly-vibes tools)
- **Init command** uses genesis `Scaffold` builder and registers in tool manifest

### Removed

- Custom `DoctorFormat` enum (replaced by genesis `OutputFormat`)
- Custom `build_feedback_body()` (replaced by genesis `handle_feedback`)
- Redundant `create_issue`/`redactor` imports (handled by genesis)

## [0.3.1] — 2026-07-28

### Fixed

- **Crash on Unix sockets in directory walk** — `pretender check .` no longer
  panics when `.git/fsmonitor--daemon.ipc` (or other socket/FIFO entries) is
  encountered during tree traversal. Non-regular, non-directory filesystem
  entries are now silently skipped.
- **Stale version assertion in test** — `test_version_flag_works` was checking
  for `"0.2."` after the crate was bumped to `0.3.0`. Updated to `"0.3."`.

## [0.3.0] — 2026-07-18

### Added

- **Feedback loop extended to all metrics** — `pretender check` now emits
  violation events for ALL threshold categories (cyclomatic, params, nesting,
  function_lines, abc, duplication, min_assertions), not just cognitive.
  History is persisted to `.pretender/history/` with 90-day retention.
- **JSON output includes history** — `pretender check --format json` now
  includes `history` field with hotspots and recurring patterns.
- **Default path** — `pretender check`, `complexity`, `duplication` now
  default to scanning the current directory when no path is given.
- **Agent integration template** — `docs/agent-integration.md` provides
  copyable CLAUDE.md/AGENTS.md snippets for project discoverability.
- **wai way integration** — `check_pretender()` added to `wai way`;
  `wai way code-quality` topic guide covers installation, configuration,
  hooks, and CI.
- **Research docs** — `docs/research/agent-adoption.md` and related docs
  document pretender adoption analysis.

### Changed

- Bumped MSRV-compatible dependency versions.
- Internal: HistorySummary, HotspotSummary, PatternSummary now implement Clone.

### Fixed

- CLI no longer requires a path argument for check, complexity, duplication.
- Clippy lints (single_element_loop).

## [0.2.0] — 2026-07-08

### Added

#### Language plugins
- **R** — language plugin (tree-sitter-r), extensions `.r`, `.R`
- **Julia** — language plugin (tree-sitter-julia), extension `.jl`
- **C#** — language plugin (tree-sitter-c-sharp), extension `.cs`;
  pinned to compatible ABI version
- **Clojure** — language plugin (tree-sitter-clojure), extensions
  `.clj`, `.cljs`, `.cljc`, `.edn`; homoiconic syntax evaluated via
  symbol-text matching with `#match?` predicates

#### Diagnostics
- `pretender doctor` — 6 built-in health checks for config, hooks,
  plugin manifests, and doctor exit codes; `--format human|json`
- **Unsupported-language warning** — `pretender check` warns on stderr
  when explicit paths contain no files with supported language extensions

#### Engine improvements
- **tree-sitter upgrade** — 0.23 → 0.25 (v0.23.2 → v0.25.10);
  `QueryCursor::matches` adapted to streaming-iterator API;
  all grammar crates updated to latest compatible versions
- **Body-as-branch handling** — function body checked against capture
  map before walking children, fixing languages where the entire
  body is a single branch form (e.g. Clojure `(if ...)` as defn body)

#### Test infrastructure
- Integration tests for all new language plugins
- Updated unsupported-language test to use `.hs` (Haskell fixture)

### Changed

- `tree-sitter` dependency relaxed from `"0.23"` to `"0.25"`
- `tree-sitter-c-sharp` unpinned from `=0.23.0` to `"0.23"`
- Added `streaming-iterator = "0.1"` dependency
- Added `tree-sitter-clojure = "0.1"` dependency
- `Language` enum extended with `R`, `Julia`, `CSharp`, `Clojure`

## [0.1.0] — MVP

### Added

#### Core CLI
- `pretender init` — interactive wizard; writes `pretender.toml`, installs hook, generates CI workflow
- `pretender check <paths...>` — fast pass/fail scan against configured thresholds
  - `--format human|json|sarif` output formats
  - `--output <path>` write report to file
  - `--mode guidance|tiered|gate` runtime mode override
  - `--staged` check only git-staged files (pre-commit integration)
  - `--diff-only` / `--diff-base <ref>` check only files changed relative to a base ref
- `pretender complexity <path>` — show cyclomatic complexity per function, sorted worst-first
- `pretender report` — render cached last check as `human`, `markdown`, or `html`
- `pretender duplication <paths...>` — structural clone detection via normalised AST subtree hashing
  - `--min-nodes <n>` minimum subtree size (default 10)
  - `--cross-file` detect clones across files
- `pretender mutation <paths...>` — mutation testing wrapper (mutmut / cargo-mutants / Stryker / PIT)
  - `--score-min <n>` minimum mutation score gate (default 60)
  - `--dry-run` list planned mutation sites without running tests
  - `--format human|json`
- `pretender hooks install|uninstall` — safe pre-commit hook management with Pretender-marker guard
- `pretender ci generate github` — emit `.github/workflows/pretender.yml`
- `pretender explain <metric>` — print definition, formula, default threshold, citation, and improvement tip for any built-in metric

#### Metrics (all languages)
- **Cyclomatic complexity** — 1 + decision points; threshold 10 (McCabe 1976)
- **Cognitive complexity** — nesting-weighted mental effort; threshold 15 (Campbell/SonarSource 2018)
- **ABC score** — √(A²+B²+C²) with per-call smell weights; threshold 30 (Fitzpatrick 1997)
- **Function lines** — line span of a function; threshold 40
- **File lines** — total lines in a file; threshold 400
- **Nesting depth** — maximum control-flow nesting; threshold 3
- **Parameter count** — formal parameters per function; threshold 4
- **Min assertions** — minimum assertions per test function; threshold 1 (test role)
- **Exported surface limits** — tighter cyclomatic (8), params (3), lines (30) for library exported symbols

#### Languages
- Python, Rust, Go, JavaScript, TypeScript, Java, Ruby, C, C++ — all backed by tree-sitter adapters

#### Configuration (`pretender.toml`)
- `[pretender]` — mode, language list, exclude patterns
- `[thresholds]` — per-metric limits with role-specific overrides (`[thresholds.test]`, `[thresholds.library]`, `[thresholds.script]`)
- `[bands]` — yellow/red bands for cyclomatic and cognitive (tiered mode)
- `[scope]` — `diff_base`, `diff_only`
- `[roles.*]` — path-glob overrides per role
- Role detection: pragma → configured glob → file-name heuristic → `app`

#### External plugins
- Plugin runner for ESLint, Ruff, Clippy, staticcheck — reads `~/.config/pretender/metrics/` TOML manifests
- External findings merged into `check` output alongside built-in metric violations

#### History & feedback loop
- `cognitive_max` violations persisted to `.pretender/events.jsonl`; rolling 90-day window
- Hotspot and pattern summaries printed after `check` (human format)

#### Output formats
- Human (coloured terminal, severity bands)
- JSON (structured `CheckReport`)
- SARIF 2.1.0 (GitHub Code Scanning compatible)
- Markdown and HTML report via `pretender report`

### Reserved (not yet implemented)
- `pretender plugins list|add|remove` — tracked in pretender-07m
