//! Constant-only assertion detection (pretender-r1yd).
//!
//! Purpose: keep vacuous assertions — `assert!(true)`,
//! `assert_eq!(x, x)` on identical operands, bare `assert True`, Julia
//! `@assert true` — from crediting the assertion-minimum check.
//! Responsibilities: classify a captured assertion node's text
//! conservatively: anything unrecognizable stays credited; only provably
//! constant-only forms are discounted.
//! Rationale: sibling of the counting walk in `walk.rs`; text-based so it
//! applies to every adapter that captures `@assert`.

/// Single-operand assertion forms where the first operand decides.
const SINGLE_OPERAND: [&str; 2] = ["assert", "debug_assert"];
/// Two-operand comparison forms where operand equality decides.
const PAIRED_OPERANDS: [&str; 4] = [
    "assert_eq",
    "assert_ne",
    "debug_assert_eq",
    "debug_assert_ne",
];
/// Boolean literals that make an operand provably constant.
const BOOL_LITERALS: [&str; 4] = ["true", "false", "True", "False"];

/// True when `text` is a recognized assertion form whose operands are
/// provably constant.
pub(crate) fn is_constant_only(text: &str) -> bool {
    let Some((name, args)) = name_and_args(text.trim()) else {
        return false;
    };
    operands_are_constant(name, &split_operands(args))
}

/// Route a recognized assertion name to its constant-only rule; unknown
/// names (method-chain asserts, pytest helpers) stay credited.
fn operands_are_constant(name: &str, operands: &[&str]) -> bool {
    if SINGLE_OPERAND.contains(&name) {
        return first_is_bool_literal(operands);
    }
    if PAIRED_OPERANDS.contains(&name) {
        return operands_identical(operands);
    }
    false
}

/// Split `assert!(…)` / `assert …` / `@assert …` into macro name and
/// operand text; `None` for forms this classifier does not recognize.
fn name_and_args(text: &str) -> Option<(&str, &str)> {
    let trimmed = text.strip_prefix('@').unwrap_or(text);
    let (name, rest) = leading_word(trimmed)?;
    Some((name, operand_text(rest)))
}

/// The word at the text head plus the remainder.
fn leading_word(text: &str) -> Option<(&str, &str)> {
    let end = text.find(|c: char| !(c.is_alphanumeric() || c == '_'))?;
    Some((&text[..end], &text[end..]))
}

/// Operand text after the macro bang (parenthesized form) or directly
/// after the name (bare form, e.g. Python `assert True`).
fn operand_text(rest: &str) -> &str {
    match rest.trim_start().strip_prefix('!') {
        Some(after_bang) => parenthesized(after_bang.trim_start()).unwrap_or(""),
        None => rest,
    }
}

/// The text between the opening paren and the final close.
fn parenthesized(rest: &str) -> Option<&str> {
    let inner = rest.strip_prefix('(')?;
    inner.strip_suffix(')')
}

/// Split on commas at bracket depth 0.
///
/// String literals are not tracked; a mis-split can only keep an assertion
/// credited, never discount a real one.
fn split_operands(args: &str) -> Vec<&str> {
    let (mut operands, _, start) = args.char_indices().fold(
        (Vec::new(), 0usize, 0usize),
        |(mut operands, depth, start), (i, ch)| match ch {
            '(' | '[' | '{' => (operands, depth + 1, start),
            ')' | ']' | '}' => (operands, depth.saturating_sub(1), start),
            ',' if depth == 0 => {
                operands.push(&args[start..i]);
                (operands, depth, i + 1)
            }
            _ => (operands, depth, start),
        },
    );
    operands.push(&args[start..]);
    operands
}

/// The first operand is a boolean literal (message arguments ignored).
fn first_is_bool_literal(operands: &[&str]) -> bool {
    operands
        .first()
        .map(|first| BOOL_LITERALS.contains(&first.trim()))
        .unwrap_or(false)
}

/// The first two operands are textually identical (message ignored).
fn operands_identical(operands: &[&str]) -> bool {
    match (operands.first(), operands.get(1)) {
        (Some(a), Some(b)) => a.trim() == b.trim(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_macro_forms_are_classified() {
        assert!(is_constant_only("assert!(true)"));
        assert!(is_constant_only("assert!(false, \"always fails\")"));
        assert!(is_constant_only("assert_eq!(x, x)"));
        assert!(is_constant_only("assert_eq!(x, x, \"m\")"));
        assert!(!is_constant_only("assert!(flag)"));
        assert!(!is_constant_only("assert_eq!(x, y)"));
    }

    #[test]
    fn bare_and_julia_forms_are_classified() {
        assert!(is_constant_only("assert True"));
        assert!(is_constant_only("@assert true"));
        assert!(!is_constant_only("assert value == expected"));
        assert!(!is_constant_only("@assert x > 0"));
    }

    #[test]
    fn unrecognized_forms_stay_credited() {
        assert!(!is_constant_only("cmd.assert().success()"));
        assert!(!is_constant_only("assert"));
        assert!(!is_constant_only(""));
    }
}
