> *"Send in your skeletons*
> *Sing as their bones go marchin' in again*
> *The need you buried deep*
> *The secrets that you keep are ever ready*
> *Are you ready?*
> *I'm finished makin' sense*
> *Done pleading ignorance, that whole defense*
> *Spinning infinity, boy*
> *The wheel is spinnin' me, it's never ending, never ending*
> *Same old story"*
> — Foo Fighters

# pretender

> **Why:** code quality regressions slip in because complexity metrics live in
> dashboards nobody checks — pretender puts cyclomatic/cognitive/abc/params
> gates directly into CI, over exactly the code that changed, with CI configs
> generated for you.
> **Status:** [beta](docs/src/status.md) · init/report/ci-generate shipped · [Motivation & design](docs/src/status.md) · [charly-vibes Tool Ecosystem](https://charly-vibes.github.io/dulce-de-leche/ecosystem-map.html)
[![tracked with wai](https://img.shields.io/badge/tracked%20with-wai-blue)](https://github.com/charly-vibes/wai)

> **pretender will enable development teams using CI to detect structural quality
> regressions before merge by reducing the rate of undetected complexity increases
> to <5% of all PRs within 3 months of adoption, as measured by the ratio of
> CI-pretender-flagged issues vs. post-merge quality incidents, compared to
> baseline (no pretender).**

Pretender is a Rust CLI for teams that gate structural code quality in CI —
cyclomatic/cognitive/abc complexity, clones, and test-assertion floors over
exactly the code that changed, across thirteen languages, from one `pretender.toml`.

## When to use

- Use pretender when complexity metrics should **fail a PR** instead of living in
  a dashboard nobody checks.
- Use pretender when you want one config driving both the local pre-commit hook
  and CI, over the staged diff (`--staged`) or the PR diff (`--diff-only`).
- Use pretender when you want structural clone detection and per-test
  assertion floors enforced next to the same gate.

**Don't use it when** the question is behavior, not structure: use `ah`
(espectacular) for spec↔test correspondence and `testaruda` for test selection.
Pretender assumes your tests — not its gate — establish correctness, and it
complements type checkers and linters (clippy, eslint) rather than replacing
them.

## Install

```sh
cargo install pretender
```

### Binary (no Rust toolchain)

```bash
V=$(basename "$(curl -fsSLI -o /dev/null -w '%{url_effective}' \
  https://github.com/charly-vibes/pretender/releases/latest)" | sed 's/^v//')
TGT="$(uname -s | tr '[:upper:]' '[:lower:]')_$(uname -m | sed 's/^x86_64$/amd64/; s/^aarch64$/arm64/')"
curl -fsSL "https://github.com/charly-vibes/pretender/releases/download/v${V}/pretender_${V}_${TGT}.tar.gz" | tar xz
chmod +x pretender && sudo mv pretender /usr/local/bin/
```

### Homebrew (macOS & Linux)

```bash
brew tap charly-vibes/charly
brew install pretender
```

### Scoop (Windows)

```powershell
scoop bucket add charly https://github.com/charly-vibes/scoop-charly.git
scoop install pretender
```

### From source

```bash
git clone https://github.com/charly-vibes/pretender
cd pretender
cargo build --release
```

## Quick start

```sh
pretender init      # wizard: mode, threshold preset, languages → pretender.toml
                    # (plus optional pre-commit hook and CI workflow file)
pretender check .
# → exit 0 and no findings on a clean tree
```

Over threshold, each finding names the function and metric:

```
⚠ src/parser.py — parse_token(): cyclomatic 14 > 10
    ADVISORY cyclomatic 14 > 10
```

`⚠` advisories (`tiered` mode) exit 0; `✗` violations in the default `gate`
mode exit 1. Run `pretender explain <metric>` for any threshold's definition
and citation.

## Common workflows

1. **Gate staged work before committing** — `pretender check . --staged` →
   exit 0 green-lights the commit; findings name function and metric.
2. **Enforce in CI** — `pretender ci generate github` → writes
   `.github/workflows/pretender.yml`; commit it and every PR is gated.
3. **Review the PR diff only** — `pretender check . --diff-only` → findings
   restricted to files changed vs `origin/main`.

## Commands

| Command | Description |
|---------|-------------|
| `pretender init` | Interactive wizard: write `pretender.toml` (threshold preset default/strict), install hook, generate CI |
| `pretender check <paths...>` | Fast pass/fail scan against configured thresholds |
| `pretender doctor [--json]` | Diagnose configuration, hooks, and plugin health (warns if hook installed but no config) |
| `pretender complexity <path>` | Show cyclomatic complexity per function, sorted worst-first |
| `pretender report` | Render cached last check as human, markdown, or HTML |
| `pretender duplication <paths...>` | Structural clone detection via AST subtree hashing |
| `pretender mutation <paths...>` | Mutation testing wrapper (mutmut / cargo-mutants / Stryker / PIT) |
| `pretender hooks install\|uninstall [hook]` | Install or remove a git hook (pre-commit, pre-push; default pre-commit) |
| `pretender ci generate github` | Emit `.github/workflows/pretender.yml` |
| `pretender explain <metric>` | Print definition, threshold, and citation for a metric |
| `pretender feedback [--dry-run] [--from-last-error]` | File a structured issue against upstream repo |
| `pretender plugins` | Manage language and metric plugins [not yet implemented] |
| `pretender completions <shell>` | Generate shell completion scripts (bash, zsh, fish, etc.) |

## FAQ

More in [docs/src/faq.md](docs/src/faq.md).

### Do I need this if I already use clippy/eslint?

Linters catch lint-level issues; pretender gates *structural* quality —
cyclomatic/cognitive/abc complexity, clones, assertion floors — per function,
per role, over the diff.

### What does pretender write or modify?

`pretender.toml`, optionally `.git/hooks/pre-commit` (native shim),
`.github/workflows/pretender.yml`, and a cache under `XDG_CACHE_HOME`. It never
edits your source files.

## Documentation

- [Getting started](docs/src/getting-started.md)
- [Configuration reference](docs/src/configuration.md)
- [FAQ](docs/src/faq.md)
- [Status](docs/src/status.md)
- [Mutation testing](docs/src/mutation.md)
- [Writing plugins](docs/src/plugins.md)
- [Language support](pretender/languages/)

License: [Apache-2.0](LICENSE)

## Global flags

These flags are accepted before or after any subcommand:

```
  --verbose, -v     Increase output verbosity
  --quiet, -q       Suppress non-error output
  --json, -j        Machine-readable JSON output (auto-detected for non-TTY stdout)
  --human           Human-readable text output (default for TTY)
```

## Check flags

```
pretender check <paths...> [flags]

  --format human|json|sarif     Output format (default: human)
  --output <path>               Write report to file instead of stdout
  --mode guidance|tiered|gate   Override pretender.toml mode (default: gate —
                                advisory modes require --advisory-until DATE)
  --advisory-until <DATE>       Advisory lease expiry (ISO YYYY-MM-DD) for
                                tiered/guidance; expired lease fails closed
  --staged                      Check only git-staged files
  --diff-only                   Check only files changed vs --diff-base.
                                Note: only changed files are scanned, so
                                whole-graph checks (import cycles, coupling)
                                cannot see cycles wholly outside the diff.
  --diff-base <ref>             Base ref for --diff-only (default: origin/main)
```

## Metrics

| Metric | Formula | Default threshold |
|--------|---------|-------------------|
| `cyclomatic` | 1 + decision points | 10 |
| `cognitive` | Nesting-weighted branch sum | 15 |
| `abc` | √(A²+B²+C²) | 30 |
| `function_lines` | end_line − start_line + 1 | 30 |
| `file_lines` | Total lines in file | 400 |
| `nesting_max` | Maximum control-flow depth | 3 |
| `params` | Formal parameter count | 4 |
| `min_assertions` | Assertions per test function | 1 (test role) |

Run `pretender explain <metric>` for full definition and citation.

## Languages

C, C#, C++, Clojure, Go, Java, JavaScript, Julia, Python, R, Ruby, Rust, TypeScript

Language-specific node coverage and known gaps are documented per adapter in
[`pretender/languages/<name>/README.md`](pretender/languages/).

## Configuration

```toml
[pretender]
mode = "gate"            # gate (default, fail-closed) | tiered | guidance
# advisory_until = "2027-03-31"  # REQUIRED for tiered/guidance — dated
#                                # downgrade; expired lease fails closed
languages = ["auto"]
exclude = ["vendor/**", "node_modules/**", "**/*_generated.*"]
respect_gitignore = true  # skip git-ignored dirs (target/, vendor/, …) when walking

[thresholds]
cyclomatic_max = 10
cognitive_max = 15
function_lines_max = 30
file_lines_max = 400
nesting_max = 3
params_max = 4
abc_max = 30

[thresholds.test]
cyclomatic_max = 3
cognitive_max = 5
min_assertions = 1

[thresholds.library]
exported_cyclomatic_max = 8
exported_params_max = 3
exported_lines_max = 30

[bands]
cyclomatic = { green = 10, yellow = 15, red = 20 }
cognitive  = { green = 15, yellow = 25, red = 40 }
```

A canonical template with all sections documented (roles, thresholds,
coupling, duration check, bands, plugins, output) is available at
[`templates/pretender.toml.example`](templates/pretender.toml.example).
Start from there when configuring a new project.

## Development

```bash
just build
just test
just lint
just ci          # full verification pipeline
just preflight   # pre-PR checks
```


---

## A note on authorship

All the code in this repository was generated by a large language model. This is not a confession, nor an apology. It's a fact, like the one that says water boils at a hundred degrees at sea level: neutral, technical, and with consequences one discovers later.

What the human did is what tends to happen before and after things come into existence: thinking. Reviewing requirements, arguing about edge cases, understanding what needs to be built and why, deciding how the system should behave when reality —which is capricious and does not read documentation— confronts it with situations nobody anticipated. The hours of planning, of design, of reading specifications until exhaustion dissolves the boundary between understanding and hallucination.

The LLM writes. The human knows what it should say.

There is a distinction, even if looking at the commit history makes it hard to find. The distinction is that a machine can produce correct code without understanding anything, the same way a calculator can solve an integral without knowing what time is. Understanding what that integral is *for*, whether it actually solves the problem, whether the problem was the right problem to begin with — that remains human territory. For now.

*[Leer en español](https://charly-vibes.github.io/charly-vibes/)*

## Documentation provenance

Rendered docs are generated artifacts; the repository sources are
authoritative — edit the repo sources, not the rendered output.

## Research record

This repo's research/design/decision record is event-sourced with
[kaya](https://github.com/charly-vibes/kaya): `.kaya/ledger.jsonl` is the
append-only ledger; `docs/research/` and `docs/public/` carry generated
projections — build outputs, never hand-edited.

- `just record-capture` — observe `.wai/` artifacts and git history, rebuild
  projections (serialized under `.kaya/capture.lock`, skipped on a dirty
  tree); runs nightly via `.github/workflows/record.yml`
- `just record-check fail` — verify the committed record against its
  projections, link-check the built book, and gate record lag (bound 60
  commits); runs in pre-commit and CI (warn on PRs, fail on main)
- The pinned tool version lives in `versions.ddl.toml`
