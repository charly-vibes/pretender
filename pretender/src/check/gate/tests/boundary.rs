//! Boundary gate tests: `[[boundaries]]` findings gate like cycles and
//! never enter the baselined set. Moved verbatim from the single-file
//! gate test module; assertions unchanged.

use super::*;

/// The single boundary crossing shared by the boundary fixtures.
fn boundary_crossing() -> crate::report::BoundaryViolationReport {
    crate::report::BoundaryViolationReport {
        from: "src/plugins/leaky.rs".to_string(),
        target: "src/core/internals.rs".to_string(),
        boundary: "src/plugins/*".to_string(),
        hint: "may_use does not cover src/core/internals.rs".to_string(),
    }
}

fn boundary_report() -> CheckReport {
    let mut r = report(vec![]);
    r.boundary_findings.boundaries.push(boundary_crossing());
    r
}

#[test]
fn gate_fails_on_boundary_violation_without_baseline() {
    // Cycles-style hard fail: one boundary crossing gates with no
    // baseline anywhere in the picture.
    let r = boundary_report();
    assert_eq!(
        decide_exit_code(&r, Mode::Gate, None, &HashSet::new()),
        ExitCode::FAILURE
    );
}

/// The shifted-violation fixture plus one boundary crossing: the state
/// after adopting a baseline over every metric violation.
fn baselined_boundary_report() -> CheckReport {
    let mut r = shifted_violation_report();
    r.boundary_findings.boundaries.push(boundary_crossing());
    r
}

/// Architecture rules are not debt you can file away: a boundary finding
/// never gets a finding ID, so the baselined set cannot contain it.
#[test]
fn boundary_findings_never_enter_the_baselined_set() {
    let r = baselined_boundary_report();
    let baselined = baselined_ids(&r);
    assert!(
        baselined.iter().all(|id| !id.contains("boundaries")),
        "boundary findings never enter the baselined set: {baselined:?}"
    );
}

/// Adopting a baseline over every metric violation must not cover the
/// boundary finding — it gates anyway.
#[test]
fn gate_fails_on_boundary_violation_present_in_baseline() {
    let r = baselined_boundary_report();
    let baselined = baselined_ids(&r);
    assert_eq!(
        decide_exit_code(&r, Mode::Gate, None, &baselined),
        ExitCode::FAILURE
    );
}

#[test]
fn boundary_findings_gate_in_every_mode_and_lease_cannot_soften() {
    let r = boundary_report();
    for mode in [Mode::Gate, Mode::Tiered, Mode::Guidance] {
        assert_eq!(
            decide_exit_code(&r, mode, Some("2099-12-31"), &HashSet::new()),
            if mode == Mode::Gate {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            },
            "mode {mode:?}"
        );
    }
}
