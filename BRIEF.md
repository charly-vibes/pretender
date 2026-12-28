# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- pretender-juxp — [gh#105] Close upstream: scp-remote feedback bug fixed in v0.14.0 (verified) (status: open; priority: 1; age: 25d)
- pretender-2e01 — [gh#102b] Warn on unknown/ignored config keys (fail-open config validation) (status: open; priority: 2; age: 25d)
- pretender-31im — [audit] lcom_hs_max accepted and spec-required but never computed — silent no-op for every language (status: open; priority: 2; age: 31d)
- pretender-43iw — [gh#90] [thresholds.coupling] silently a no-op for Python: no import captures outside Rust, explain lacks coupling docs (status: open; priority: 2; age: 31d)
- pretender-4cs — Terminate hanging or noisy external scanners within configured budgets (status: open; priority: 2; age: 80d; blocked by: pretender-fqk)
- pretender-7nzu — bd 1.3.0 export/import asymmetry: export omits schema-required metadata.lane and metadata.estimate_minutes, so re-import of any own export fails (status: open; priority: 2; age: 26d)
- pretender-80ey — [gh#102a] openspec proposal: comprehension decision-count knob (status: open; priority: 2; age: 25d)
- pretender-fqk — Distinguish external scanner failures from clean quality results (status: open; priority: 2; age: 80d)
- pretender-k33c — MAJOR: adopt ErrorRecord::new (genesis 0.14) — capture stderr message in feedback records (status: open; priority: 2; age: 31d)
- pretender-qjo2 — native .ddl/pretender/ state lookup (ddl DDL-5e98.3.8) (status: open; priority: 2; age: 14d)
- pretender-qxku — [gh#104] Design: test-def infrastructure role + helper assertion-credit (resolve anti-gaming conflict first) (status: open; priority: 2; age: 25d)
- pretender-2uv — openspec 1.x upgrade blocked: 10 validation failures under @fission-ai/openspec@1.14.2 (status: open; priority: 3; age: 73d)
- pretender-bs5w — [gh#103] openspec proposal: table-driven test recognition (Go range-struct tables, python case-table loops) (status: open; priority: 3; age: 25d; blocked by: pretender-qxku)
- pretender-dj5 — Convert gate-blocked findings into bd issues so fixes enter the work queue (status: open; priority: 3; age: 99d)
- pretender-lz9t — [feature] docs-freshness check: derive status.md rows / README defaults from the binary (clap help + explain output) (status: open; priority: 3; age: 1d)
(5 more omitted)

## Blocked / waiting

- pretender-4cs — Terminate hanging or noisy external scanners within configured budgets (status: open; priority: 2; age: 80d; blocked by: pretender-fqk)
- pretender-bs5w — [gh#103] openspec proposal: table-driven test recognition (Go range-struct tables, python case-table loops) (status: open; priority: 3; age: 25d; blocked by: pretender-qxku)

## Next / ready

- pretender-juxp — [gh#105] Close upstream: scp-remote feedback bug fixed in v0.14.0 (verified) (status: open; priority: 1; age: 25d)
- pretender-2e01 — [gh#102b] Warn on unknown/ignored config keys (fail-open config validation) (status: open; priority: 2; age: 25d)
- pretender-31im — [audit] lcom_hs_max accepted and spec-required but never computed — silent no-op for every language (status: open; priority: 2; age: 31d)
- pretender-43iw — [gh#90] [thresholds.coupling] silently a no-op for Python: no import captures outside Rust, explain lacks coupling docs (status: open; priority: 2; age: 31d)
- pretender-7nzu — bd 1.3.0 export/import asymmetry: export omits schema-required metadata.lane and metadata.estimate_minutes, so re-import of any own export fails (status: open; priority: 2; age: 26d)
(13 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- 5ea4842cf02044a678554b447940d624e3108375 fix: resolve real Rust imports for coupling/cycles, fail closed on unevaluable limits, gate parse errors, ignore vacuous assertions (psf5,7ykn,7nq3,dybt,b126,r1yd) (2026-12-27T21:40:35Z)
- 0a03a554fc929e31879119a6edfe3bff2f14c1eb chore(beads): file 6 audit tickets — coupling/cycle silent-pass class (psf5,7ykn,7nq3,r1yd,dybt,b126) (2026-12-27T18:01:02Z)
- ac9c7aa44270456d519f9b04d29a334e2c7b1848 chore(record): capture scheduled snapshot (2026-12-04T05:14:00Z)
- 0af8bf2a2086fc72e897dbbe3c93c306dab48a78 chore(beads): link sihr to upstream genesis#18 (hardcoded fallback URL, filed against 0.16.0/main) (2026-12-03T16:08:14Z)
- eebae3a1f8a8ea1f8efb7fc7dd7b66741aeb849c chore(beads): file sihr — feedback fallback URL hardcodes github.com (upstream genesis-vibes, gh#105 class) (2026-12-03T16:05:07Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 2 commits in the 14-day window link no tracker id or open work-item path: 0a03a554fc929e31879119a6edfe3bff2f14c1eb (chore(beads): file 6 audit tickets — coupling/cycle silent-pass class (psf5,7ykn,7nq3,r1yd,dybt,b126)); 5ea4842cf02044a678554b447940d624e3108375 (fix: resolve real Rust imports for coupling/cycles, fail closed on unevaluable limits, gate parse errors, ignore vacuous assertions (psf5,7ykn,7nq3,dybt,b126,r1yd)); spec_change_without_bead: openspec changes link no tracker id: `add-boundary-rule` changed 0 days ago
- signal: orphan commits — 2 commits in the 14-day window link no tracker id or open work-item path: 0a03a554fc929e31879119a6edfe3bff2f14c1eb (chore(beads): file 6 audit tickets — coupling/cycle silent-pass class (psf5,7ykn,7nq3,r1yd,dybt,b126)); 5ea4842cf02044a678554b447940d624e3108375 (fix: resolve real Rust imports for coupling/cycles, fail closed on unevaluable limits, gate parse errors, ignore vacuous assertions (psf5,7ykn,7nq3,dybt,b126,r1yd))
- signal: spec change without bead — openspec changes link no tracker id: `add-boundary-rule` changed 0 days ago

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-28T22:30:51Z | fresh | none |
| git | present | 2026-12-27T21:40:35Z | fresh | none |
| openspec | present | 2026-12-28T19:01:22Z | fresh | none |
| whisper | present | 2026-12-03T20:41:12Z | stale | none |
| curation | present | 2026-11-21T12:36:02Z | stale | none |

Curation: updated_at 2026-11-21T12:36:02Z; confirmed_at none.

Freshness: generated_at 2026-12-28T22:34:41Z; per-source observed_at and staleness are listed above.
