//! Merge-base import-identity normalization: formatting-insensitive
//! identities of `use` statements in raw source text (no re-parsing).

use std::collections::HashSet;

/// Normalized merge-base identity of one import statement (add-boundary-rule
/// "Merge-Base Import Identity"): all whitespace removed, and the members of
/// every `{...}` group sorted, so formatting-only reflows never change
/// identity while any path or symbol change does (`a::b` vs `a::c` stay
/// distinct under brace normalization).
pub(super) fn normalize_import(text: &str) -> String {
    let squeezed: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    sort_brace_groups(&squeezed)
}

/// Sort a vector in place and return it, so call sites bind the sorted
/// result immutably.
fn sorted<T: Ord>(items: Vec<T>) -> Vec<T> {
    let mut sorted = items;
    sorted.sort();
    sorted
}

/// Sort the comma-separated members of each brace group (Rust use trees
/// nest one group per level; deeper groups are sorted recursively).
fn sort_brace_groups(s: &str) -> String {
    let Some(open) = s.find('{') else {
        return s.to_string();
    };
    let Some(close) = matching_brace(s, open) else {
        return s.to_string();
    };
    let members = sorted(
        split_top_level(&s[open + 1..close])
            .into_iter()
            .map(|member| sort_brace_groups(&member))
            .collect::<Vec<String>>(),
    );
    format!("{}{}{}", &s[..=open], members.join(","), &s[close..])
}

/// Index of the `}` closing the `{` at `open` (byte offsets).
fn matching_brace(s: &str, open: usize) -> Option<usize> {
    s[open..]
        .char_indices()
        .scan(0usize, |depth, (offset, c)| {
            let hit = match c {
                '{' => {
                    *depth += 1;
                    false
                }
                '}' => {
                    *depth -= 1;
                    *depth == 0
                }
                _ => false,
            };
            Some(if hit { Some(open + offset) } else { None })
        })
        .flatten()
        .next()
}

/// Byte offsets of the commas in `s` sitting at bracket depth 0.
fn top_level_commas(s: &str) -> Vec<usize> {
    s.char_indices()
        .scan(0usize, |depth, (i, c)| {
            let comma = match c {
                '{' | '(' | '[' => {
                    *depth += 1;
                    None
                }
                '}' | ')' | ']' => {
                    *depth = depth.saturating_sub(1);
                    None
                }
                ',' if *depth == 0 => Some(i),
                _ => None,
            };
            Some(comma)
        })
        .flatten()
        .collect()
}

/// Split on commas at bracket depth 0.
fn split_top_level(s: &str) -> Vec<String> {
    let (pieces, start) =
        top_level_commas(s)
            .into_iter()
            .fold((Vec::new(), 0usize), |(mut pieces, start), i| {
                if i > start {
                    pieces.push(s[start..i].to_string());
                }
                (pieces, i + 1)
            });
    let tail = (start < s.len()).then(|| s[start..].to_string());
    pieces.into_iter().chain(tail).collect()
}

/// Normalized identities of every `use` statement in raw source text, for
/// merge-base comparison without re-parsing: statements start at a line
/// whose first tokens are `use` or a `pub`-prefixed `use` (visibility
/// form included) and run to the closing `;`, joining reflowed lines.
/// A line-initial `use` inside a string literal would add a spurious base
/// identity — it can only make the rule *more* lenient, and line-initial
/// `use` in a literal is not a real shape.
pub(super) fn import_identities(source: &str) -> HashSet<String> {
    let (statements, _, _) = source.lines().fold(
        (Vec::new(), String::new(), false),
        |(mut statements, pending, in_statement), line| {
            let trimmed = line.trim_start();
            if !in_statement && !is_use_start(trimmed) {
                return (statements, pending, in_statement);
            }
            let pending = format!("{pending}{trimmed}");
            match pending.find(';') {
                Some(end) => {
                    statements.push(normalize_import(&pending[..=end]));
                    (statements, String::new(), false)
                }
                None => (statements, pending, true),
            }
        },
    );
    statements.into_iter().collect()
}

/// Whether a trimmed line starts a `use` statement: optionally `pub` with
/// a parenthesized visibility form, then the `use` keyword.
fn is_use_start(line: &str) -> bool {
    let body = if let Some(rest) = line.strip_prefix("pub") {
        let rest = rest.trim_start();
        match rest.starts_with('(') {
            true => match rest.find(')') {
                Some(i) => &rest[i + 1..],
                None => return false,
            },
            false => rest,
        }
    } else {
        line
    };
    let body = body.trim_start();
    body == "use" || body.starts_with("use ") || body.starts_with("use{")
}
