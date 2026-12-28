//! Use-tree flattening: turn captured `use` declarations into full
//! segment paths.

/// Flatten a captured `use` declaration into full segment paths: visibility
/// and keyword stripped, braces expanded depth-first, aliases dropped, and
/// globs collapsed to their parent module path.
pub(super) fn rust_targets(import_text: &str) -> Vec<Vec<String>> {
    flatten_tree(strip_use_prefix(import_text))
}

/// Expand one use-tree fragment; a brace group flattens each member under
/// the group's head path.
fn flatten_tree(fragment: &str) -> Vec<Vec<String>> {
    match fragment.split_once('{') {
        Some((head, rest)) => flatten_group(segments(head), trim_group(rest)),
        None => vec![segments(fragment)],
    }
}

/// Flatten one brace group's comma-separated members.
fn flatten_group(head: Vec<String>, rest: &str) -> Vec<Vec<String>> {
    split_top_commas(rest)
        .iter()
        .flat_map(|part| flatten_tree(part))
        .filter(|sub| !sub.is_empty())
        .map(|sub| head.iter().cloned().chain(sub).collect())
        .collect()
}

/// Drop the closing brace a nested group left behind.
fn trim_group(rest: &str) -> &str {
    let trimmed = rest.trim_end();
    trimmed.strip_suffix('}').unwrap_or(trimmed)
}

/// Split on commas at bracket depth 0.
///
/// String literals are not tracked; a mis-split can only keep an
/// assertion/target conservative, never overcount.
fn split_top_commas(s: &str) -> Vec<&str> {
    let (parts, start) =
        depth_zero_commas(s).fold((Vec::new(), 0usize), |(mut parts, start), i| {
            if i > start {
                parts.push(s[start..i].trim());
            }
            (parts, i + 1)
        });
    parts
        .into_iter()
        .chain(std::iter::once(s[start..].trim()))
        .collect()
}

/// Byte offsets of the commas in `s` sitting at bracket depth 0: bracket
/// pairs opened before the comma are closed before it, so a comma inside a
/// nested tree is never a separator. Empty segments stay excluded by the
/// caller's `i > start` guard, exactly as before.
fn depth_zero_commas(s: &str) -> impl Iterator<Item = usize> + '_ {
    s.char_indices()
        .scan(0usize, |depth, (i, ch)| {
            let comma = match ch {
                '(' | '[' | '{' => {
                    *depth += 1;
                    None
                }
                ')' | ']' | '}' => {
                    *depth = depth.saturating_sub(1);
                    None
                }
                ',' if *depth == 0 => Some(i),
                _ => None,
            };
            Some(comma)
        })
        .flatten()
}

/// The path segments of one use-tree fragment: `::`-separated, empty and
/// glob segments dropped, `as` aliases stripped.
fn segments(fragment: &str) -> Vec<String> {
    fragment
        .split("::")
        .map(str::trim)
        .filter(|seg| !seg.is_empty() && *seg != "*")
        .map(strip_alias)
        .collect()
}

/// `b as alias` resolves to `b`.
fn strip_alias(seg: &str) -> String {
    seg.split_once(" as ")
        .map_or(seg.trim().to_string(), |(path, _)| path.trim().to_string())
}

/// Strip the `;`, visibility modifiers, and `use` keyword from a captured
/// declaration, leaving the tree text.
fn strip_use_prefix(text: &str) -> &str {
    let trimmed = text.trim();
    let body = trimmed.strip_suffix(';').unwrap_or(trimmed);
    strip_use_keyword(strip_visibility(body))
}

/// Strip leading `pub`, `pub(...)`, `pub(in path)` visibility.
fn strip_visibility(mut body: &str) -> &str {
    while let Some(rest) = body.strip_prefix("pub") {
        body = skip_visibility_group(rest).trim_start();
    }
    body
}

/// Step past one parenthesized visibility group's contents.
fn skip_visibility_group(rest: &str) -> &str {
    match rest.strip_prefix('(') {
        Some(inner) => inner.split_once(')').map_or(rest, |(_, tail)| tail),
        None => rest,
    }
}

/// Strip the `use` keyword (word-boundary safe: `useful::x` stays intact).
fn strip_use_keyword(body: &str) -> &str {
    match body.strip_prefix("use") {
        Some(rest) if rest.starts_with(' ') => rest.trim_start(),
        _ => body,
    }
}
