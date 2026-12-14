//! Line-level rule predicates used by the audit scanner.
//!
//! These helpers inspect already comment/string-stripped Rust source spans and
//! answer one question each, so `audit.rs` can stay focused on scanning and scoring.

use crate::audit::{Finding, Severity};
use crate::audit_scope::Scope;
use crate::audit_strip::{contains_word, contains_word_at_start, is_ident_byte};

pub(crate) fn collect_attribute_span(lines: &[&str], start_idx: usize, max_lines: usize) -> String {
    let mut joined = String::new();
    let mut depth = 0_i32;
    let mut opened = false;
    let mut in_string = false;
    let mut escaped = false;
    let mut in_block_comment = false;
    let end = (start_idx + max_lines).min(lines.len());
    for line in &lines[start_idx..end] {
        if !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(line.trim());
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let ch = chars[i];
            let next = chars.get(i + 1).copied();
            if in_block_comment {
                if ch == '*' && next == Some('/') {
                    in_block_comment = false;
                    i += 2;
                    continue;
                }
                i += 1;
                continue;
            }
            if in_string {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_string = false;
                }
                i += 1;
                continue;
            }
            if ch == '/' && next == Some('/') {
                break;
            }
            if ch == '/' && next == Some('*') {
                in_block_comment = true;
                i += 2;
                continue;
            }
            match ch {
                '"' => in_string = true,
                '(' => {
                    opened = true;
                    depth += 1;
                }
                ')' if opened => {
                    depth -= 1;
                    if depth == 0 {
                        return joined;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
    joined
}

pub(crate) fn collect_multiline_span(
    stripped: &[String],
    start_idx: usize,
    stop_chars: &[char],
    max_lines: usize,
) -> String {
    let mut joined = String::new();
    let end = (start_idx + max_lines).min(stripped.len());
    for line in &stripped[start_idx..end] {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(t);
        if t.chars().any(|c| stop_chars.contains(&c)) {
            break;
        }
    }
    joined
}

pub(crate) fn has_unsafe_item(code: &str) -> bool {
    let bytes = code.as_bytes();
    let mut start = 0;
    while let Some(pos) = code[start..].find("unsafe") {
        let abs = start + pos;
        let before_ok = abs == 0 || !is_ident_byte(bytes[abs - 1]);
        let after = &code[abs + 6..];
        let after_ok = after.starts_with(char::is_whitespace) || after.starts_with('{');
        if before_ok && after_ok {
            let rest = after.trim_start();
            if rest.starts_with('{')
                || contains_word_at_start(rest, "fn")
                || contains_word_at_start(rest, "impl")
                || contains_word_at_start(rest, "trait")
                || contains_word_at_start(rest, "extern")
            {
                return true;
            }
        }
        start = abs + 6;
    }
    false
}

/// True for a `pub unsafe fn` declaration (including `pub(crate)`,
/// `pub const unsafe fn`, and `pub unsafe extern "C" fn`) in stripped code.
pub(crate) fn is_pub_unsafe_fn(code: &str) -> bool {
    let tokens = tokenize(code);
    let Some(pub_idx) = tokens.iter().position(|t| *t == "pub") else {
        return false;
    };
    let mut idx = pub_idx + 1;
    // Optional restricted visibility: pub(crate) / pub(super) / pub(in path).
    if tokens.get(idx) == Some(&"(") {
        let mut depth = 0_usize;
        while idx < tokens.len() {
            match tokens[idx] {
                "(" => depth += 1,
                ")" => {
                    depth -= 1;
                    if depth == 0 {
                        idx += 1;
                        break;
                    }
                }
                _ => {}
            }
            idx += 1;
        }
    }
    let mut saw_unsafe = false;
    loop {
        match tokens.get(idx).copied() {
            Some("const" | "async" | "default") => idx += 1,
            Some("unsafe") => {
                saw_unsafe = true;
                idx += 1;
            }
            Some("extern") => {
                idx += 1;
                // ABI string literal (contents are stripped to `""`).
                if tokens.get(idx) == Some(&"\"\"") {
                    idx += 1;
                }
            }
            _ => break,
        }
    }
    saw_unsafe && tokens.get(idx) == Some(&"fn")
}

fn tokenize(code: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut chars = code.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            let mut end = i + ch.len_utf8();
            while let Some(&(j, next)) = chars.peek() {
                if next.is_ascii_alphanumeric() || next == '_' {
                    end = j + next.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            tokens.push(&code[i..end]);
        } else if ch == '"' && code[i..].starts_with("\"\"") {
            tokens.push("\"\"");
            chars.next();
        } else if ch == '(' || ch == ')' {
            tokens.push(&code[i..i + 1]);
        }
    }
    tokens
}

fn is_safety_heading(text: &str) -> bool {
    let text = text.trim_start();
    let hashes = text.chars().take_while(|c| *c == '#').count();
    if hashes == 0 {
        return false;
    }
    let rest = text[hashes..].trim_start();
    rest == "Safety"
        || rest
            .strip_prefix("Safety")
            .is_some_and(|tail| tail.starts_with(|c: char| !c.is_alphanumeric() && c != '_'))
}

/// True when the doc comment / `#[doc = "..."]` attributes directly above
/// `lines[idx]` contain a `# Safety` heading.
pub(crate) fn has_safety_doc_heading(lines: &[&str], idx: usize) -> bool {
    let mut back = idx;
    while back > 0 {
        back -= 1;
        let prev = lines[back].trim();
        if prev.starts_with("///") && !prev.starts_with("////") {
            if is_safety_heading(&prev[3..]) {
                return true;
            }
        } else if prev.starts_with("#[") {
            if prev.contains("doc") && contains_safety_heading(prev) {
                return true;
            }
        } else if prev.starts_with("/**") || prev.starts_with('*') || prev.ends_with("*/") {
            if contains_safety_heading(prev) {
                return true;
            }
        } else {
            break;
        }
    }
    false
}

fn contains_safety_heading(text: &str) -> bool {
    let mut start = 0;
    while let Some(pos) = text[start..].find('#') {
        if is_safety_heading(&text[start + pos..]) {
            return true;
        }
        start += pos + 1;
    }
    false
}

pub(crate) fn has_raw_bool_param(code: &str) -> bool {
    let Some(fn_pos) = code.find("fn ") else {
        return false;
    };
    let after_fn = &code[fn_pos + 3..];
    let mut angle_depth = 0_usize;
    let mut prev_char = '\0';
    let mut paren_open = None;
    for (idx, ch) in after_fn.char_indices() {
        match ch {
            '<' => angle_depth += 1,
            '>' if prev_char != '-' => angle_depth = angle_depth.saturating_sub(1),
            '(' if angle_depth == 0 => {
                paren_open = Some(idx);
                break;
            }
            _ => {}
        }
        prev_char = ch;
    }
    let Some(paren_open) = paren_open else {
        return false;
    };
    let inside = &after_fn[paren_open + 1..];
    let mut depth = 1_usize;
    let mut end_idx = inside.len();
    for (idx, ch) in inside.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end_idx = idx;
                    break;
                }
            }
            _ => {}
        }
    }
    let params = &inside[..end_idx];
    let mut start = 0;
    while let Some(colon) = params[start..].find(':') {
        let after_colon = params[start + colon + 1..].trim_start();
        if contains_word_at_start(after_colon, "bool") {
            return true;
        }
        start += colon + 1;
    }
    false
}

pub(crate) fn has_box_dyn_error_pub_api(code: &str) -> bool {
    let is_pub_fn = contains_word(code, "pub") && contains_word(code, "fn");
    if !is_pub_fn {
        return false;
    }
    let mut start = 0;
    while let Some(pos) = code[start..].find("Box<") {
        let abs = start + pos;
        let rest = code[abs + 4..].trim_start();
        if let Some(after_dyn) = rest.strip_prefix("dyn")
            && (after_dyn.starts_with(char::is_whitespace) || after_dyn.is_empty())
        {
            let ty = after_dyn.trim_start();
            if contains_word_at_start(ty, "Error")
                || contains_word_at_start(ty, "std::error::Error")
            {
                return true;
            }
        }
        start = abs + 4;
    }
    false
}

pub(crate) fn is_silent_error_drop(code: &str) -> bool {
    let trimmed = code.trim_start();
    let Some(after_let) = trimmed.strip_prefix("let") else {
        return false;
    };
    if !after_let.starts_with(char::is_whitespace) {
        return false;
    }
    let after_let = after_let.trim_start();
    let Some(after_underscore) = after_let.strip_prefix('_') else {
        return false;
    };
    let after_underscore = after_underscore.trim_start();
    if !after_underscore.starts_with('=') {
        return false;
    }
    const FALLIBLE_CALLS: &[&str] = &[
        "send",
        "write",
        "write_all",
        "flush",
        "remove_file",
        "remove_dir_all",
        "create_dir_all",
        "rename",
        "copy",
        "set_permissions",
    ];
    FALLIBLE_CALLS.iter().any(|call| {
        let bytes = code.as_bytes();
        let mut start = 0;
        while let Some(pos) = code[start..].find(call) {
            let abs = start + pos;
            let before_ok = abs == 0 || !is_ident_byte(bytes[abs - 1]);
            let after = &code[abs + call.len()..];
            if before_ok && after.trim_start().starts_with('(') {
                return true;
            }
            start = abs + call.len();
        }
        false
    })
}

/// True for a `std::process::exit(` / `process::exit(` call in stripped code.
/// The `process` segment must start at an identifier boundary so names like
/// `myprocess::exit(` do not match, and `exit` must be the called function so
/// `process::exit_code(` does not match either.
pub(crate) fn has_process_exit_call(code: &str) -> bool {
    let bytes = code.as_bytes();
    let mut start = 0;
    while let Some(pos) = code[start..].find("process") {
        let abs = start + pos;
        let before_ok = abs == 0 || !is_ident_byte(bytes[abs - 1]);
        if before_ok {
            let after = code[abs + "process".len()..].trim_start();
            if let Some(after_colons) = after.strip_prefix("::") {
                let after_colons = after_colons.trim_start();
                if let Some(after_exit) = after_colons.strip_prefix("exit")
                    && after_exit.trim_start().starts_with('(')
                {
                    return true;
                }
            }
        }
        start = abs + "process".len();
    }
    false
}

/// PROCESS_EXIT_IN_LIB finding for one production line, if it calls
/// `process::exit`. Binary entry points (`src/main.rs`, `src/bin/**`) own the
/// process and may exit, so they are exempt; the caller already restricted
/// this to production scope, which excludes `tests/`, benches, examples,
/// build scripts, and `#[cfg(test)]` regions.
pub(crate) fn process_exit_in_lib_finding(
    code: &str,
    rel_path: &str,
    line: usize,
) -> Option<Finding> {
    let normalized = rel_path.replace('\\', "/");
    let segments: Vec<&str> = normalized.split('/').collect();
    let is_binary_entry = normalized == "src/main.rs"
        || normalized.ends_with("/src/main.rs")
        || segments.windows(2).any(|pair| pair == ["src", "bin"]);
    if is_binary_entry || !has_process_exit_call(code) {
        return None;
    }
    Some(Finding::new(
        "PROCESS_EXIT_IN_LIB",
        Severity::Error,
        rel_path,
        line,
        "Avoid std::process::exit in library code; return an error or ExitCode so callers control process exit.",
        Scope::Production,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_exit_call_matches_only_exit_calls() {
        assert!(has_process_exit_call("std::process::exit(1);"));
        assert!(has_process_exit_call("process::exit(0)"));
        assert!(has_process_exit_call("::std::process :: exit (2);"));
        assert!(!has_process_exit_call("process::exit_code(1);"));
        assert!(!has_process_exit_call("myprocess::exit(1);"));
        assert!(!has_process_exit_call("child.exit(1);"));
    }

    #[test]
    fn raw_bool_param_skips_generic_bounds() {
        assert!(!has_raw_bool_param("pub fn run<T: Fn(bool)>(cb: T) {}"));
        assert!(has_raw_bool_param(
            "pub fn run<T: Fn()>(flag: bool, cb: T) {}"
        ));
    }

    #[test]
    fn pub_unsafe_fn_detection() {
        assert!(is_pub_unsafe_fn("pub unsafe fn read(ptr: *const u8) {}"));
        assert!(is_pub_unsafe_fn("pub(crate) const unsafe fn read() {}"));
        assert!(is_pub_unsafe_fn("pub unsafe extern \"\" fn read() {}"));
        assert!(is_pub_unsafe_fn("    pub unsafe fn read(&self) {}"));
        assert!(!is_pub_unsafe_fn("pub fn read() {}"));
        assert!(!is_pub_unsafe_fn("unsafe fn read() {}"));
        assert!(!is_pub_unsafe_fn("pub unsafe trait Read {}"));
        assert!(!is_pub_unsafe_fn("pub fn unsafe_read() {}"));
        assert!(is_pub_unsafe_fn("pub\u{85}unsafe fn read() {}"));
    }

    #[test]
    fn safety_doc_heading_detection() {
        let documented = [
            "/// Reads a byte.",
            "///",
            "/// # Safety",
            "/// `ptr` must be valid.",
            "#[inline]",
            "pub unsafe fn read(ptr: *const u8) {}",
        ];
        assert!(has_safety_doc_heading(&documented, 5));
        let attr_documented = [
            "#[doc = \" # Safety\"]",
            "pub unsafe fn read(ptr: *const u8) {}",
        ];
        assert!(has_safety_doc_heading(&attr_documented, 1));
        let undocumented = ["/// Reads a byte.", "pub unsafe fn read(ptr: *const u8) {}"];
        assert!(!has_safety_doc_heading(&undocumented, 1));
        let detached = ["/// # Safety", "", "pub unsafe fn read(ptr: *const u8) {}"];
        assert!(!has_safety_doc_heading(&detached, 2));
        let prose_only = [
            "/// Safety: ptr must be valid.",
            "pub unsafe fn read(ptr: *const u8) {}",
        ];
        assert!(!has_safety_doc_heading(&prose_only, 1));
    }

    #[test]
    fn box_dyn_error_checks_all_occurrences_and_boundaries() {
        assert!(has_box_dyn_error_pub_api(
            "pub fn f(a: Box<u8>) -> Result<(), Box<dyn Error>> {}"
        ));
        assert!(!has_box_dyn_error_pub_api(
            "pub fn f() -> Box<dyn std::error::ErrorKind> {}"
        ));
    }
}
