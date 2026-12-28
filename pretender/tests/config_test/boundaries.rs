//! `[[boundaries]]` config parsing and fail-open warnings (test 4.4,
//! add-boundary-rule): valid tables parse and union-compose, unknown keys
//! warn without rejecting, overlapping `from` globs with divergent
//! `may_use` warn, and a no-match `from` warns with the `**` suggestion.

use std::path::PathBuf;

use pretender::config::{boundary_may_use, boundary_warnings, Config};

fn parse(toml: &str) -> Config {
    Config::parse_str(toml).unwrap_or_else(|e| panic!("config should parse: {e}"))
}

#[test]
fn boundary_table_parses_and_union_composes() {
    let config = parse(
        r#"
[[boundaries]]
from = "src/features/checkout/*"
may_use = ["src/core/**"]

[[boundaries]]
from = "src/features/**"
may_use = ["src/lib/**"]
"#,
    );
    assert_eq!(config.boundaries.len(), 2);
    assert_eq!(config.boundaries[0].from, "src/features/checkout/*");
    assert_eq!(config.boundaries[0].may_use, ["src/core/**"]);
    assert!(config.boundaries[0].unknown_keys.is_empty());

    let file = std::path::Path::new("src/features/checkout/cart.rs");
    assert_eq!(
        boundary_may_use(&config.boundaries, file),
        ["src/core/**", "src/lib/**"]
    );
    // A feature file outside checkout matches only the wide table.
    assert_eq!(
        boundary_may_use(
            &config.boundaries,
            std::path::Path::new("src/features/search.rs")
        ),
        ["src/lib/**"]
    );
    // Unscoped files are not governed at all.
    assert!(boundary_may_use(&config.boundaries, std::path::Path::new("src/main.rs")).is_empty());
}

#[test]
fn boundary_absent_table_parses_empty() {
    let config = parse("[pretender]\nmode = \"gate\"\n");
    assert!(config.boundaries.is_empty());
}

#[test]
fn unknown_boundary_key_warns_without_rejecting() {
    let config = parse(
        r#"
[[boundaries]]
from = "src/features/*"
may_use = ["src/core/**"]
deny = true
"#,
    );
    assert_eq!(config.boundaries.len(), 1);
    assert_eq!(config.boundaries[0].unknown_keys, ["deny"]);
    let warnings = boundary_warnings(&config.boundaries, None);
    assert_eq!(warnings.len(), 1);
    assert!(
        warnings[0].contains("`deny`") && warnings[0].contains("[[boundaries]]"),
        "warning should name key and table: {}",
        warnings[0]
    );
}

#[test]
fn overlapping_from_with_divergent_may_use_warns_once() {
    let config = parse(
        r#"
[[boundaries]]
from = "src/features/checkout/*"
may_use = ["src/core/**"]

[[boundaries]]
from = "src/features/**"
may_use = ["src/lib/**"]
"#,
    );
    let files = vec![PathBuf::from("src/features/checkout/cart.rs")];
    let warnings = boundary_warnings(&config.boundaries, Some(&files));
    assert_eq!(warnings.len(), 1, "warnings: {warnings:?}");
    assert!(
        warnings[0].contains("src/features/checkout/*") && warnings[0].contains("src/features/**"),
        "warning should name both boundaries: {}",
        warnings[0]
    );

    // Identical may_use sets on overlapping from-globs are not a
    // divergence: no warning.
    let same = parse(
        r#"
[[boundaries]]
from = "src/features/checkout/*"
may_use = ["src/core/**"]

[[boundaries]]
from = "src/features/**"
may_use = ["src/core/**"]
"#,
    );
    assert!(boundary_warnings(&same.boundaries, Some(&files)).is_empty());
}

#[test]
fn no_match_from_warns_with_double_star_suggestion() {
    let config = parse(
        r#"
[[boundaries]]
from = "src/features/*"
may_use = ["src/core/**"]
"#,
    );
    let files = vec![PathBuf::from("src/main.rs"), PathBuf::from("./src/lib.rs")];
    let warnings = boundary_warnings(&config.boundaries, Some(&files));
    assert_eq!(warnings.len(), 1, "warnings: {warnings:?}");
    assert!(
        warnings[0].contains("src/features/*") && warnings[0].contains("**"),
        "warning should suggest the `**` form: {}",
        warnings[0]
    );
}

#[test]
fn matching_from_produces_no_scan_warnings() {
    let config = parse(
        r#"
[[boundaries]]
from = "src/features/*"
may_use = ["src/core/**"]
"#,
    );
    // Both spellings of walker output count as matches.
    let files = vec![
        PathBuf::from("src/features/cart.rs"),
        PathBuf::from("./src/features/search.rs"),
    ];
    assert!(boundary_warnings(&config.boundaries, Some(&files)).is_empty());
}
