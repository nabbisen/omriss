//! **The one way a test reads source text** (RFC-064 §9f.6).
//!
//! Tests across the workspace read `.rs` files to hold a rule ("only this module writes a file",
//! "the settings are loaded in one place"). They must read what ships and not what tests it, and
//! they used to do that by cutting a file at its **first** `#[cfg(test)]`, so any code after a
//! test module was invisible to the rule, and a violation there passed.
//!
//! [`without_test_modules`] removes **test modules and nothing else**: `#[cfg(test)] mod x;` (a
//! file) and `#[cfg(test)] mod x { … }` (a block, closed by its own brace, found with the strings,
//! characters and comments of Rust in mind). Everything else stays, including code after a test
//! module and other `#[cfg(test)]` items. Line numbers are kept (a removed module leaves its
//! line breaks), so a report can say where.

/// `text` with its test modules removed, line endings read as Unix ones.
pub fn without_test_modules(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    let mut copied = 0;
    while let Some(found) = find_code(&text, at, "#[cfg(test)]") {
        match test_module_end(&text, found + "#[cfg(test)]".len()) {
            Some(end) => {
                out.push_str(&text[copied..found]);
                // What was removed keeps its line breaks.
                out.extend(
                    bytes[found..end]
                        .iter()
                        .filter(|b| **b == b'\n')
                        .map(|_| '\n'),
                );
                copied = end;
                at = end;
            }
            // `#[cfg(test)]` on something that is not a module: it stays, and so does what follows.
            None => at = found + "#[cfg(test)]".len(),
        }
    }
    out.push_str(&text[copied..]);
    out
}

/// The lines of `text` that are code once its test modules are gone, as `(line number, line)`.
/// Comment lines (`//`, `///`, `//!`) and blank lines (a removed module leaves some) are left out.
pub fn production_lines(text: &str) -> Vec<(usize, String)> {
    without_test_modules(text)
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with("//"))
        .map(|(i, line)| (i + 1, line.to_string()))
        .collect()
}

/// The first place at or after `from` where `needle` is written as code: not inside a comment,
/// a string or a character literal.
fn find_code(text: &str, from: usize, needle: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        match skip_non_code(bytes, i) {
            Some(next) => i = next,
            None => {
                if bytes[i..].starts_with(needle.as_bytes()) {
                    return Some(i);
                }
                i += 1;
            }
        }
    }
    None
}

/// If a comment, string or character literal starts at `i`, the index after it.
fn skip_non_code(b: &[u8], i: usize) -> Option<usize> {
    let rest = &b[i..];
    if rest.starts_with(b"//") {
        return Some(
            rest.iter()
                .position(|c| *c == b'\n')
                .map_or(b.len(), |p| i + p),
        );
    }
    if rest.starts_with(b"/*") {
        // Block comments nest.
        let (mut depth, mut j) = (0usize, i);
        while j < b.len() {
            if b[j..].starts_with(b"/*") {
                depth += 1;
                j += 2;
            } else if b[j..].starts_with(b"*/") {
                depth -= 1;
                j += 2;
                if depth == 0 {
                    return Some(j);
                }
            } else {
                j += 1;
            }
        }
        return Some(b.len());
    }
    // A raw string: `r"…"`, `r#"…"#`, `br##"…"##`.
    let raw = if rest.starts_with(b"br") {
        2
    } else if rest.starts_with(b"r") {
        1
    } else {
        0
    };
    if raw > 0 && (i == 0 || !is_ident(b[i - 1])) {
        let hashes = rest[raw..].iter().take_while(|c| **c == b'#').count();
        if rest.get(raw + hashes) == Some(&b'"') {
            let close: Vec<u8> = std::iter::once(b'"')
                .chain(std::iter::repeat_n(b'#', hashes))
                .collect();
            let body = i + raw + hashes + 1;
            return Some(
                b[body..]
                    .windows(close.len())
                    .position(|w| w == close.as_slice())
                    .map_or(b.len(), |p| body + p + close.len()),
            );
        }
    }
    if rest[0] == b'"' {
        let mut j = i + 1;
        while j < b.len() {
            match b[j] {
                b'\\' => j += 2,
                b'"' => return Some(j + 1),
                _ => j += 1,
            }
        }
        return Some(b.len());
    }
    // A character literal, not a lifetime: `'x'`, `'\n'`, `'\u{1F600}'`, `'{'`.
    if rest[0] == b'\'' && (i == 0 || !is_ident(b[i - 1])) {
        if rest.get(1) == Some(&b'\\') {
            if let Some(p) = rest[2..].iter().position(|c| *c == b'\'') {
                return Some(i + 2 + p + 1);
            }
        } else if let Some(ch) = std::str::from_utf8(&b[i + 1..])
            .ok()
            .and_then(|s| s.chars().next())
        {
            let end = i + 1 + ch.len_utf8();
            if b.get(end) == Some(&b'\'') {
                return Some(end + 1);
            }
        }
    }
    None
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// After a `#[cfg(test)]` attribute ending at `from`: if what it marks is a module, the index
/// after the module (after its `;`, or after the `}` that closes its block). `None` if it marks
/// anything else.
fn test_module_end(text: &str, from: usize) -> Option<usize> {
    let b = text.as_bytes();
    let mut i = from;
    loop {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        // More attributes on the same item: `#[allow(…)]`, `#[path = "…"]`.
        if b[i..].starts_with(b"#[") {
            let mut depth = 0usize;
            while i < b.len() {
                if let Some(next) = skip_non_code(b, i) {
                    i = next;
                    continue;
                }
                match b[i] {
                    b'[' => depth += 1,
                    b']' => {
                        depth -= 1;
                        if depth == 0 {
                            i += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            continue;
        }
        break;
    }
    let mut rest = &text[i..];
    // A visibility: `pub`, `pub(crate)`, `pub(super)`, `pub(in path)`.
    if let Some(after) = rest.strip_prefix("pub") {
        let after = after.trim_start();
        rest = match after.strip_prefix('(') {
            Some(inner) => inner.split_once(')')?.1.trim_start(),
            None => after,
        };
    }
    let name = rest.strip_prefix("mod")?;
    if !name.starts_with(|c: char| c.is_ascii_whitespace()) {
        return None;
    }
    let mut j = text.len() - name.len();
    // The name, then `;` or `{`.
    while j < b.len() && b[j] != b';' && b[j] != b'{' {
        j += 1;
    }
    match b.get(j)? {
        b';' => Some(j + 1),
        _ => {
            let mut depth = 0usize;
            while j < b.len() {
                if let Some(next) = skip_non_code(b, j) {
                    j = next;
                    continue;
                }
                match b[j] {
                    b'{' => depth += 1,
                    b'}' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(j + 1);
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            Some(b.len())
        }
    }
}

#[cfg(test)]
mod tests;
