//! Policy-gap gate tests: configured-but-unevaluated coupling and
//! boundary policies fail closed in every mode. Moved verbatim from the
//! single-file gate test module; assertions unchanged.

use super::*;
use crate::report::BoundariesPolicyGap;

/// Report with only the coupling policy gap set; struct-update keeps the
/// fixture free of mutable bindings (mut_ratio debt).
fn report_with_coupling_gap(gap: &str) -> CheckReport {
    CheckReport {
        coupling_policy_gap: Some(gap.to_string()),
        ..report(vec![])
    }
}

/// Report with only the boundaries policy gap set.
fn report_with_boundaries_gap(gap: &str) -> CheckReport {
    CheckReport {
        boundaries_gap: BoundariesPolicyGap {
            boundaries_policy_gap: Some(gap.to_string()),
        },
        ..report(vec![])
    }
}

/// pretender-7ykn: configured coupling limits that cannot be evaluated
/// fail closed — advisory modes never soften this.
#[test]
fn gate_fails_on_unevaluated_coupling_policy_in_every_mode() {
    let r = report_with_coupling_gap("thresholds.coupling is configured but NOT evaluated");
    assert_eq!(
        decide_exit_code(&r, Mode::Gate, None, &HashSet::new()),
        ExitCode::FAILURE
    );
    assert_eq!(
        decide_exit_code(&r, Mode::Tiered, Some("2099-12-31"), &HashSet::new()),
        ExitCode::FAILURE
    );
    assert_eq!(
        decide_exit_code(&r, Mode::Guidance, Some("2099-12-31"), &HashSet::new()),
        ExitCode::FAILURE
    );
}

/// add-boundary-rule D5: [[boundaries]] on a language with no import
/// capture fails closed — advisory modes and leases never soften this.
#[test]
fn gate_fails_on_unevaluated_boundary_policy_in_every_mode() {
    let r = report_with_boundaries_gap(
        "boundaries configured but NOT evaluated: no import capture for Python",
    );
    assert_eq!(
        decide_exit_code(&r, Mode::Gate, None, &HashSet::new()),
        ExitCode::FAILURE
    );
    assert_eq!(
        decide_exit_code(&r, Mode::Tiered, Some("2099-12-31"), &HashSet::new()),
        ExitCode::FAILURE
    );
    assert_eq!(
        decide_exit_code(&r, Mode::Guidance, Some("2099-12-31"), &HashSet::new()),
        ExitCode::FAILURE
    );
}
