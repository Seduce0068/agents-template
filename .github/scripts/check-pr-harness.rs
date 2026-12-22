#![forbid(unsafe_code)]
#![deny(warnings)]

use std::collections::BTreeSet;
use std::env;
use std::process::ExitCode;

const ALLOWED: &[&str] = &["dsh", "agy", "opencode", "gemini", "human", "bot", "claude"];

fn strip_optional_list_and_bold(line: &str) -> &str {
    let mut s = line.trim();
    if let Some(rest) = s.strip_prefix("- ").or_else(|| s.strip_prefix("* ")) {
        s = rest.trim_start();
    }
    if let Some(rest) = s.strip_prefix("**") {
        s = rest;
    }
    s
}

fn starts_with_author_harness_key(line: &str) -> bool {
    let s = strip_optional_list_and_bold(line);
    let lower = s.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("author-harness") else {
        return false;
    };
    let rest = rest.strip_prefix("**").unwrap_or(rest);
    rest.trim_start().starts_with(':')
}

fn parse_strict_author_harness(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let lower = trimmed.to_ascii_lowercase();
    let rest = lower.strip_prefix("author-harness:")?;
    let token = rest.trim();
    if token.is_empty() {
        return None;
    }
    if !token
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
    {
        return None;
    }
    Some(token.to_string())
}

fn validate_pr_body(body: &str) -> Result<String, String> {
    let allowed_str = ALLOWED.join("|");
    let raw_lines: Vec<&str> = body
        .lines()
        .map(str::trim)
        .filter(|line| starts_with_author_harness_key(line))
        .collect();

    if raw_lines.is_empty() {
        return Err(format!(
            "PR body must include a standalone line 'Author-Harness: <{allowed_str}>' \
             (no backticks, bullets, bold, or parenthetical suffixes; put model/env in Author-Model / Author-Env)."
        ));
    }

    let mut parsed: BTreeSet<String> = BTreeSet::new();
    for line in raw_lines {
        match parse_strict_author_harness(line) {
            Some(token) if ALLOWED.contains(&token.as_str()) => {
                parsed.insert(token);
            }
            _ => {
                return Err(format!(
                    "Invalid Author-Harness declaration: '{line}'. \
                     Use exact canonical token 'Author-Harness: <{allowed_str}>' \
                     (no aliases like gemini-task/antigravity, no backticks/bullets/parentheticals)."
                ));
            }
        }
    }

    if parsed.len() > 1 {
        let vals: Vec<String> = parsed.into_iter().collect();
        return Err(format!(
            "Conflicting Author-Harness declarations found: {vals:?}"
        ));
    }

    Ok(parsed.into_iter().next().unwrap_or_default())
}

fn main() -> ExitCode {
    let body = env::var("PR_BODY").unwrap_or_default();
    match validate_pr_body(&body) {
        Ok(harness) => {
            println!("Verified Author-Harness: {harness}");
            ExitCode::SUCCESS
        }
        Err(msg) => {
            println!("::error::{msg}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_canonical_declaration() {
        let body = "## Summary\n\nAuthor-Harness: gemini\nAuthor-Model: gemini-4-neon\n";
        assert_eq!(validate_pr_body(body).as_deref(), Ok("gemini"));
    }

    #[test]
    fn accepts_case_insensitive_key_and_value() {
        assert_eq!(
            validate_pr_body("author-harness: AGY").as_deref(),
            Ok("agy")
        );
    }

    #[test]
    fn rejects_missing_declaration() {
        assert!(validate_pr_body("## Summary\nNo metadata here.").is_err());
    }

    #[test]
    fn rejects_bullet_bold_or_backticks() {
        assert!(validate_pr_body("- Author-Harness: dsh").is_err());
        assert!(validate_pr_body("**Author-Harness:** dsh").is_err());
        assert!(validate_pr_body("Author-Harness: `dsh`").is_err());
    }

    #[test]
    fn rejects_alias_or_parenthetical() {
        assert!(validate_pr_body("Author-Harness: gemini-task").is_err());
        assert!(validate_pr_body("Author-Harness: dsh (headless)").is_err());
    }

    #[test]
    fn rejects_conflicting_declarations() {
        let body = "Author-Harness: gemini\nAuthor-Harness: dsh\n";
        assert!(validate_pr_body(body).is_err());
    }
}
