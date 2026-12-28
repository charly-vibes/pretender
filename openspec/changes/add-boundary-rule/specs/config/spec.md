# config Specification (delta)

## ADDED Requirements

### Requirement: Boundary Config Table

`pretender.toml` SHALL accept zero or more `[[boundaries]]` array tables, each with a required `from` glob string and a required `may_use` array of glob strings. Multiple tables SHALL compose: a file matching several `from` globs is governed by the union of their `may_use` sets.

#### Scenario: Valid boundary table parses

- **WHEN** configuration contains `[[boundaries]]` with `from = "src/features/*"` and `may_use = ["src/core/**"]`
- **THEN** the table parses and the boundary is active for the run

### Requirement: Boundary Config Key Warning

Unknown keys inside a `[[boundaries]]` table SHALL produce a validation warning on stderr naming the key and table; the configuration SHALL still be accepted (rejecting previously accepted configs is an anti-goal per pretender-2e01/gh#102b).

#### Scenario: Unknown key is warned

- **WHEN** a `[[boundaries]]` table contains a key outside `from`/`may_use`
- **THEN** a warning naming the offending key and table is emitted on stderr and the run proceeds
