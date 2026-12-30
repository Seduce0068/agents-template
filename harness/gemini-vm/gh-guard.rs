#![forbid(unsafe_code)]
#![deny(warnings)]

//! Thin Rust wrapper for `/usr/bin/gh` placed ahead in PATH (e.g. `~/.cargo/bin/gh`).
//! Deterministically enforces Gemini Task PR rules:
//!   1. `gh pr create` must include a standalone `Author-Harness: <token>` line.
//!   2. `gh pr merge` blocks self-merging PRs authored by `gemini`.

use std::env;
use std::fs;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};

// Gemini Task VM (Linux) 専用ガード。non-Unix ではコンパイル互換のみ維持し PATH 上の gh へフォールバックする。
#[cfg(unix)]
const REAL_GH: &str = "/usr/bin/gh";
#[cfg(not(unix))]
const REAL_GH: &str = "gh";
const ALLOWED: &[&str] = &["dsh", "agy", "opencode", "gemini", "human", "bot", "claude"];

fn extract_author_harness(body: &str) -> Result<String, String> {
    let mut found = Vec::new();
    for line in body.lines().map(str::trim) {
        let lower = line.to_ascii_lowercase();
        let stripped = lower
            .strip_prefix("- ")
            .or_else(|| lower.strip_prefix("* "))
            .unwrap_or(&lower)
            .trim_start();
        let key_check = stripped.strip_prefix("**").unwrap_or(stripped);
        let Some(after_key) = key_check.strip_prefix("author-harness") else {
            continue;
        };
        if !after_key
            .strip_prefix("**")
            .unwrap_or(after_key)
            .trim_start()
            .starts_with(':')
        {
            continue;
        }
        let Some(rest) = lower.strip_prefix("author-harness:") else {
            return Err(format!(
                "gh-guard: invalid Author-Harness line '{line}'. \
                 Use standalone 'Author-Harness: gemini' (no bullets, bold, or backticks)."
            ));
        };
        let token = rest.trim();
        if !ALLOWED.contains(&token) {
            return Err(format!(
                "gh-guard: invalid Author-Harness token '{token}'. Allowed: {}",
                ALLOWED.join("|")
            ));
        }
        found.push(token.to_string());
    }
    found.sort();
    found.dedup();
    if found.is_empty() {
        return Err(
            "gh-guard: `gh pr create` blocked because PR body lacks a standalone 'Author-Harness: gemini' line."
                .to_string(),
        );
    }
    if found.len() > 1 {
        return Err(format!(
            "gh-guard: conflicting Author-Harness declarations: {found:?}"
        ));
    }
    Ok(found.remove(0))
}

fn find_pr_body_in_args(args: &[String]) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--body" || a == "-b" {
            return args.get(i + 1).cloned();
        }
        if let Some(rest) = a.strip_prefix("--body=") {
            return Some(rest.to_string());
        }
        if a == "--body-file" || a == "-F" {
            let path = args.get(i + 1)?;
            if path == "-" {
                return None;
            }
            return fs::read_to_string(path).ok();
        }
        if let Some(rest) = a.strip_prefix("--body-file=") {
            if rest == "-" {
                return None;
            }
            return fs::read_to_string(rest).ok();
        }
        i += 1;
    }
    None
}

fn check_pr_create(args: &[String]) -> Result<(), String> {
    if let Some(body) = find_pr_body_in_args(args) {
        let _ = extract_author_harness(&body)?;
        return Ok(());
    }
    if args
        .iter()
        .any(|a| a == "--fill" || a == "--fill-first" || a == "--fill-verbose")
    {
        return Err(
            "gh-guard: `gh pr create --fill*` blocked; pass --body containing a standalone 'Author-Harness: gemini' line."
                .to_string(),
        );
    }
    Ok(())
}

fn check_pr_merge(args: &[String]) -> Result<(), String> {
    let mut view_args = vec!["pr".to_string(), "view".to_string()];
    let mut i = 2;
    while i < args.len() {
        let a = &args[i];
        if a == "-R" || a == "--repo" {
            view_args.push(a.clone());
            if let Some(v) = args.get(i + 1) {
                view_args.push(v.clone());
            }
            i += 2;
            continue;
        }
        if a.starts_with("--repo=") || (!a.starts_with('-') && view_args.len() == 2) {
            view_args.push(a.clone());
        }
        i += 1;
    }
    view_args.push("--json".to_string());
    view_args.push("body".to_string());
    view_args.push("--jq".to_string());
    view_args.push(".body".to_string());

    if let Ok(out) = Command::new(REAL_GH).args(&view_args).output()
        && out.status.success()
    {
        let body = String::from_utf8_lossy(&out.stdout);
        if let Ok(author) = extract_author_harness(&body)
            && author == "gemini"
        {
            return Err(
                "gh-guard: self-merge blocked for 'Author-Harness: gemini' PR. \
                 Delegate review & merge via `pc-cli call pc.agy_run_start` (with an allowed `cwd`) or `pc.dsh_run_start`."
                    .to_string(),
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.len() >= 2 && args[0] == "pr" && args[1] == "create" {
        if let Err(msg) = check_pr_create(&args) {
            eprintln!("{msg}");
            return ExitCode::FAILURE;
        }
    } else if args.len() >= 2 && args[0] == "pr" && args[1] == "merge" {
        if let Err(msg) = check_pr_merge(&args) {
            eprintln!("{msg}");
            return ExitCode::FAILURE;
        }
    }

    #[cfg(unix)]
    {
        let err = Command::new(REAL_GH).args(&args).exec();
        eprintln!("gh-guard: failed to exec {REAL_GH}: {err}");
        ExitCode::FAILURE
    }
    #[cfg(not(unix))]
    {
        match Command::new(REAL_GH).args(&args).status() {
            Ok(status) => {
                let code = match status.code() {
                    Some(0) => 0,
                    Some(c) if (1..=255).contains(&c) => c as u8,
                    _ => 1,
                };
                ExitCode::from(code)
            }
            Err(err) => {
                eprintln!("gh-guard: failed to run {REAL_GH}: {err}");
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_valid_gemini_body() {
        assert_eq!(
            extract_author_harness("## Summary\n\nAuthor-Harness: gemini\n").as_deref(),
            Ok("gemini")
        );
    }

    #[test]
    fn blocks_missing_or_formatted_author_harness() {
        assert!(extract_author_harness("## Summary\nno header").is_err());
        assert!(extract_author_harness("- Author-Harness: gemini").is_err());
        assert!(extract_author_harness("Author-Harness: `gemini`").is_err());
        assert!(extract_author_harness("Author-Harness: gemini-task").is_err());
    }
}
