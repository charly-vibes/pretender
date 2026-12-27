# Design note: vacuous assertions and the assertion minimum (pretender-r1yd)

## Problem

The assertion-minimum check (`thresholds.test.min_assertions`) counts
assertions per test, not whether they prove anything. A test whose body is
`assert!(true)` satisfies the minimum while pinning no behavior.

## Chosen option (shipped): ignore constant-only assertions

Constant-only assertions no longer credit the minimum:

- `assert!(true)` / `assert!(false, "msg")` — boolean-literal operand
- `assert_eq!(x, x)` / `assert_ne!(x, x)` (and `debug_assert_*` twins) —
  identical operands
- Python bare `assert True`, Julia `@assert true` — boolean-literal operand

Implementation is a conservative text classifier over the captured
assertion node (`src/engine/assertion_text.rs`, counting in
`engine::walk::count_assertions`): anything unrecognizable stays credited;
only provably constant-only forms are discounted. False discounts (dropping
a real assertion from the count) are the failure mode we avoid, so the
classifier deliberately under-recognizes.

Scope note: this changes the *counted* assertions per unit, which is the
same number the report displays and the rule scores — one number, one
meaning.

## Alternative considered (not built): demote the assertion count

Demote `min_assertions` in favour of mutation score as the test-quality
signal: repos with mutation testing wired would score test strength from
kill rate instead of assertion presence.

This is blocked on the mutation-ownership decision: pretender owns mutation
execution + scoring (espectacular-djw option A, to be recorded in pretender
docs by pretender-qfw4, gh#30). Until that boundary is recorded and
`pretender mutation --format json` is the supported integration point,
promoting mutation score would couple this check to an ownership decision
that is still open. Revisit once pretender-qfw4 lands; if option A holds,
`min_assertions` can become advisory in repos that run mutation scoring,
with the kill rate taking the enforcement role.
