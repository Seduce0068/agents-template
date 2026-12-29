#![forbid(unsafe_code)]
#![deny(warnings)]

//! Thin Rust wrapper for `/usr/bin/gh` placed ahead in PATH (e.g. `~/.cargo/bin/gh`).
//! Deterministically enforces Gemini Task PR rules:
//!   1. `gh pr create` must include a standalone `Author-Harness: <token>` line and may
//!      include standalone `Co-Author-Harness:` lines, validated like repository PR guards.
//!   2. `gh pr merge` / `gh pr review --approve` / `gh api` PR merge or review calls block
//!      when `gemini` appears in either `Author-Harness:` or `Co-Author-Harness:`.
//!   3. `gh pr create` with stdin or an unreadable `--body-file` fails closed.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};

const REAL_GH: &str = "/usr/bin/gh";
const ALLOWED: &[&str] = &["dsh", "agy", "opencode", "gemini", "human", "bot", "claude"];
const SELF_HARNESS: &str = "gemini";

fn fence_marker(stripped: &str) -> Option<(char, usize)> {
    let mut chars = stripped.chars();
    let ch = chars.next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let len = 1 + chars.take_while(|&c| c == ch).count();
    if len >= 3 {
        Some((ch, len))
    } else {
        None
    }
}

fn looks_like_header(stripped: &str, key: &str) -> bool {
    let mut s = stripped;
    if let Some(rest) = s.strip_prefix('-').or_else(|| s.strip_prefix('*')) {
        let trimmed = rest.trim_start();
        if trimmed.len() < rest.len() {
            s = trimmed;
        }
    }
    if let Some(rest) = s.strip_prefix("**") {
        s = rest;
    }
    let Some(prefix) = s.get(..key.len()) else {
        return false;
    };
    if !prefix.eq_ignore_ascii_case(key) {
        return false;
    }
    let mut rest = &s[key.len()..];
    if let Some(after_bold) = rest.strip_prefix("**") {
        rest = after_bold;
    }
    rest.trim_start().starts_with(':')
}

fn is_valid_harness_token(token: &str) -> bool {
    !token.is_empty()
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn parse_author_harness_strict(line: &str) -> Option<String> {
    let key = "author-harness:";
    let prefix = line.get(..key.len())?;
    if !prefix.eq_ignore_ascii_case(key) {
        return None;
    }
    let token = line[key.len()..].trim();
    if !is_valid_harness_token(token) {
        return None;
    }
    Some(token.to_ascii_lowercase())
}

fn parse_co_author_harness_strict(line: &str) -> Option<Vec<String>> {
    let key = "co-author-harness:";
    let prefix = line.get(..key.len())?;
    if !prefix.eq_ignore_ascii_case(key) {
        return None;
    }
    let rest = line[key.len()..].trim();
    if rest.is_empty() {
        return None;
    }
    let mut tokens = Vec::new();
    for part in rest.split(',') {
        let token = part.trim();
        if !is_valid_harness_token(token) {
            return None;
        }
        tokens.push(token.to_ascii_lowercase());
    }
    Some(tokens)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PrHarnesses {
    author: String,
    co_authors: Vec<String>,
}

impl PrHarnesses {
    fn contributors(&self) -> Vec<&str> {
        let mut out = vec![self.author.as_str()];
        for token in self.co_authors.iter().map(String::as_str) {
            if !out.contains(&token) {
                out.push(token);
            }
        }
        out
    }
}

fn parse_pr_harnesses_from_pr_body(body: &str) -> Result<PrHarnesses, String> {
    let mut in_fence = false;
    let mut fence_char = '\0';
    let mut fence_len = 0usize;
    let mut raw_author_lines = Vec::new();
    let mut raw_co_author_lines = Vec::new();
    for line in body.lines() {
        let stripped = line.trim();
        if let Some((ch, len)) = fence_marker(stripped) {
            if !in_fence {
                in_fence = true;
                fence_char = ch;
                fence_len = len;
            } else if ch == fence_char && len >= fence_len && stripped.len() == len {
                in_fence = false;
            }
            continue;
        }
        if in_fence {
            continue;
        }
        if looks_like_header(stripped, "author-harness") {
            raw_author_lines.push(stripped.to_string());
        } else if looks_like_header(stripped, "co-author-harness") {
            raw_co_author_lines.push(stripped.to_string());
        }
    }
    if raw_author_lines.is_empty() {
        return Err(
            "gh-guard: PR body lacks a standalone 'Author-Harness: <token>' line".to_string(),
        );
    }
    let mut parsed = Vec::new();
    for line in &raw_author_lines {
        let token = parse_author_harness_strict(line)
            .ok_or_else(|| format!("gh-guard: invalid Author-Harness declaration: '{line}'"))?;
        if !ALLOWED.contains(&token.as_str()) {
            return Err(format!(
                "gh-guard: invalid Author-Harness token '{token}'. Allowed: {}",
                ALLOWED.join("|")
            ));
        }
        parsed.push(token);
    }
    let first = parsed[0].clone();
    if parsed.iter().any(|token| token != &first) {
        let mut found = parsed;
        found.sort();
        found.dedup();
        return Err(format!(
            "gh-guard: conflicting Author-Harness declarations: {found:?}"
        ));
    }
    let mut co_authors = BTreeSet::new();
    for line in &raw_co_author_lines {
        let tokens = parse_co_author_harness_strict(line)
            .ok_or_else(|| format!("gh-guard: invalid Co-Author-Harness declaration: '{line}'"))?;
        for token in tokens {
            if !ALLOWED.contains(&token.as_str()) {
                return Err(format!(
                    "gh-guard: invalid Co-Author-Harness token '{token}'. Allowed: {}",
                    ALLOWED.join("|")
                ));
            }
            co_authors.insert(token);
        }
    }
    Ok(PrHarnesses {
        author: first,
        co_authors: co_authors.into_iter().collect(),
    })
}

fn is_self_sod_violation(harnesses: &PrHarnesses) -> bool {
    harnesses.contributors().contains(&SELF_HARNESS)
}

fn read_pr_body_file(path: &str) -> Result<Option<String>, String> {
    if path == "-" {
        return Err(
            "gh-guard: `gh pr create --body-file -` (stdin body) blocked; pass --body or a readable --body-file containing a standalone 'Author-Harness: <token>' line."
                .to_string(),
        );
    }
    fs::read_to_string(path).map(Some).map_err(|err| {
        format!("gh-guard: failed to read PR body file '{path}' (fail-closed): {err}")
    })
}

fn find_pr_body_in_args(args: &[String]) -> Result<Option<String>, String> {
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--body" || a == "-b" {
            let value = args
                .get(i + 1)
                .ok_or_else(|| "gh-guard: `--body` requires a value (fail-closed).".to_string())?;
            return Ok(Some(value.clone()));
        }
        if let Some(rest) = a.strip_prefix("--body=") {
            return Ok(Some(rest.to_string()));
        }
        if a == "--body-file" || a == "-F" {
            let path = args.get(i + 1).ok_or_else(|| {
                "gh-guard: `--body-file` requires a path (fail-closed).".to_string()
            })?;
            return read_pr_body_file(path);
        }
        if let Some(rest) = a.strip_prefix("--body-file=") {
            return read_pr_body_file(rest);
        }
        i += 1;
    }
    Ok(None)
}

fn check_pr_create(args: &[String]) -> Result<(), String> {
    if let Some(body) = find_pr_body_in_args(args)? {
        let _ = parse_pr_harnesses_from_pr_body(&body)?;
        return Ok(());
    }
    if args
        .iter()
        .any(|a| a == "--fill" || a == "--fill-first" || a == "--fill-verbose")
    {
        return Err(
            "gh-guard: `gh pr create --fill*` blocked; pass --body containing a standalone 'Author-Harness: <token>' line."
                .to_string(),
        );
    }
    Ok(())
}

fn approval_payload_matches(value: &str) -> bool {
    let lowered = value.to_ascii_lowercase();
    let compact: String = lowered
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace() && *ch != '"' && *ch != '\'')
        .collect();
    compact.contains("event=approve") || compact.contains("event:approve")
}

fn pr_api_endpoint_path(endpoint: &str) -> &str {
    let endpoint = endpoint.trim();
    let endpoint = endpoint
        .strip_prefix("https://api.github.com/")
        .or_else(|| endpoint.strip_prefix("http://api.github.com/"))
        .unwrap_or(endpoint);
    endpoint
        .split('?')
        .next()
        .unwrap_or(endpoint)
        .trim_matches('/')
}

fn parse_pr_api_pull_target(endpoint: &str) -> Option<(String, String, String)> {
    let path = pr_api_endpoint_path(endpoint);
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    if parts.len() == 6
        && parts[0].eq_ignore_ascii_case("repos")
        && parts[3].eq_ignore_ascii_case("pulls")
        && (parts[5].eq_ignore_ascii_case("merge") || parts[5].eq_ignore_ascii_case("reviews"))
        && !parts[1].is_empty()
        && !parts[2].is_empty()
        && !parts[4].is_empty()
    {
        Some((
            parts[1].to_string(),
            parts[2].to_string(),
            parts[4].to_string(),
        ))
    } else {
        None
    }
}

fn pr_api_pull_operation(endpoint: &str) -> Option<&'static str> {
    let path = pr_api_endpoint_path(endpoint);
    let last = path.rsplit('/').next()?;
    if last.eq_ignore_ascii_case("merge") {
        Some("merge")
    } else if last.eq_ignore_ascii_case("reviews") {
        Some("approve")
    } else {
        None
    }
}

fn classify_gh_api_pr_action(args: &[String]) -> Option<(String, String, String, &'static str)> {
    if args.first().map(String::as_str) != Some("api") {
        return None;
    }
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return None;
    }
    let approval_payload = args.iter().any(|arg| approval_payload_matches(arg));
    let mut endpoint: Option<&str> = None;
    let mut method: Option<String> = None;
    let mut method_flag_present = false;
    let mut write_field_present = false;
    let mut i = 1;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--" {
            i += 1;
            continue;
        }
        if arg == "-X" || arg == "--method" {
            method_flag_present = true;
            if let Some(value) = args.get(i + 1) {
                method = Some(value.trim().to_ascii_uppercase());
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if let Some(rest) = arg.strip_prefix("--method=") {
            method_flag_present = true;
            method = Some(rest.trim().to_ascii_uppercase());
            i += 1;
            continue;
        }
        if let Some(rest) = arg.strip_prefix("-X") {
            method_flag_present = true;
            method = Some(rest.trim().to_ascii_uppercase());
            i += 1;
            continue;
        }
        if matches!(
            arg.as_str(),
            "-f" | "-F" | "--field" | "--raw-field" | "--input"
        ) {
            write_field_present = true;
            i += 2;
            continue;
        }
        if arg.starts_with("--field=")
            || arg.starts_with("--raw-field=")
            || arg.starts_with("--input=")
            || ((arg.starts_with("-f") || arg.starts_with("-F")) && arg.len() > 2)
        {
            write_field_present = true;
            i += 1;
            continue;
        }
        if matches!(
            arg.as_str(),
            "-H" | "--header" | "-q" | "--jq" | "-t" | "--template" | "--hostname" | "--cache"
        ) {
            i += 2;
            continue;
        }
        if arg.starts_with("--header=")
            || arg.starts_with("--jq=")
            || arg.starts_with("--template=")
            || arg.starts_with("--hostname=")
            || arg.starts_with("--cache=")
        {
            i += 1;
            continue;
        }
        if arg.starts_with('-') {
            i += 1;
            continue;
        }
        if endpoint.is_none() {
            endpoint = Some(arg.as_str());
        }
        i += 1;
    }
    let endpoint = endpoint?;
    let (owner, repo, number) = parse_pr_api_pull_target(endpoint)?;
    let operation = pr_api_pull_operation(endpoint)?;
    let method_ambiguous =
        method_flag_present && method.as_deref().map_or(true, |value| value.is_empty());
    let non_get = method_ambiguous
        || method.as_deref().is_some_and(|value| value != "GET")
        || (method.is_none() && write_field_present);
    if non_get || approval_payload {
        Some((owner, repo, number, operation))
    } else {
        None
    }
}

fn build_pr_view_args(args: &[String]) -> Vec<String> {
    let mut view_args = vec!["pr".to_string(), "view".to_string()];
    let mut i = 2;
    let mut target_seen = false;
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
        if a == "-b"
            || a == "--body"
            || a == "-F"
            || a == "--body-file"
            || a == "--subject"
            || a == "--match-head-commit"
        {
            i += 2;
            continue;
        }
        if a.starts_with("--repo=") {
            view_args.push(a.clone());
        } else if !a.starts_with('-') && !target_seen {
            view_args.push(a.clone());
            target_seen = true;
        }
        i += 1;
    }
    view_args
}

fn check_pr_sod(args: &[String], operation: &str) -> Result<(), String> {
    run_pr_sod_check(build_pr_view_args(args), operation)
}

fn check_pr_sod_for_api_target(
    owner: &str,
    repo: &str,
    number: &str,
    operation: &str,
) -> Result<(), String> {
    let view_args = vec![
        "pr".to_string(),
        "view".to_string(),
        number.to_string(),
        "-R".to_string(),
        format!("{owner}/{repo}"),
    ];
    run_pr_sod_check(view_args, operation)
}

fn run_pr_sod_check(mut view_args: Vec<String>, operation: &str) -> Result<(), String> {
    view_args.push("--json".to_string());
    view_args.push("body".to_string());
    view_args.push("--jq".to_string());
    view_args.push(".body".to_string());

    let out = Command::new(REAL_GH)
        .args(&view_args)
        .output()
        .map_err(|err| {
            format!(
                "gh-guard: {operation} blocked because `gh pr view` failed (fail-closed): {err}"
            )
        })?;
    if !out.status.success() {
        return Err(format!(
            "gh-guard: {operation} blocked because `gh pr view` failed (fail-closed)."
        ));
    }
    let body = String::from_utf8_lossy(&out.stdout);
    let harnesses = parse_pr_harnesses_from_pr_body(&body).map_err(|reason| {
        format!(
            "gh-guard: {operation} blocked because PR harness metadata cannot be verified (fail-closed): {reason}"
        )
    })?;
    if is_self_sod_violation(&harnesses) {
        return Err(format!(
            "gh-guard: self-{operation} blocked for a PR listing 'gemini' in Author-Harness/Co-Author-Harness. \
             Delegate review & merge via `pc-cli call pc.agy_run_start` (with an allowed `cwd`) or `pc.dsh_run_start`."
        ));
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
    } else if args.len() >= 2
        && args[0] == "pr"
        && (args[1] == "merge"
            || (args[1] == "review"
                && args
                    .iter()
                    .any(|a| a == "-a" || a == "--approve" || a.starts_with("--approve="))))
    {
        let operation = if args[1] == "merge" {
            "merge"
        } else {
            "approve"
        };
        if let Err(msg) = check_pr_sod(&args, operation) {
            eprintln!("{msg}");
            return ExitCode::FAILURE;
        }
    } else if args.first().map(String::as_str) == Some("api") {
        if let Some((owner, repo, number, operation)) = classify_gh_api_pr_action(&args) {
            if let Err(msg) = check_pr_sod_for_api_target(&owner, &repo, &number, operation) {
                eprintln!("{msg}");
                return ExitCode::FAILURE;
            }
        }
    }

    let err = Command::new(REAL_GH).args(&args).exec();
    eprintln!("gh-guard: failed to exec {REAL_GH}: {err}");
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args_of(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_string()).collect()
    }

    #[test]
    fn allows_valid_gemini_body() {
        assert_eq!(
            parse_pr_harnesses_from_pr_body("## Summary\n\nAuthor-Harness: gemini\n"),
            Ok(PrHarnesses {
                author: "gemini".to_string(),
                co_authors: vec![],
            })
        );
    }

    #[test]
    fn blocks_missing_or_formatted_author_harness() {
        for body in [
            "## Summary\nno header",
            "- Author-Harness: gemini",
            "**Author-Harness: gemini**",
            "Author-Harness: `gemini`",
            "Author-Harness: gemini-task",
            "Author-Harness: gemini\nAuthor-Harness: agy",
            "```\nAuthor-Harness: gemini\n```",
        ] {
            assert!(
                parse_pr_harnesses_from_pr_body(body).is_err(),
                "body={body}"
            );
        }
    }

    #[test]
    fn parses_single_co_author_harness_declaration() {
        let parsed =
            parse_pr_harnesses_from_pr_body("Author-Harness: gemini\nCo-Author-Harness: agy\n")
                .unwrap();
        assert_eq!(parsed.author, "gemini");
        assert_eq!(parsed.co_authors, vec!["agy".to_string()]);
        assert_eq!(parsed.contributors(), vec!["gemini", "agy"]);
    }

    #[test]
    fn parses_comma_separated_and_repeated_co_author_harness_declarations() {
        let parsed = parse_pr_harnesses_from_pr_body(
            "Author-Harness: gemini\n\
             Co-Author-Harness: dsh, agy\n\
             co-author-harness: claude, DSH\n",
        )
        .unwrap();
        assert_eq!(
            parsed.co_authors,
            vec!["agy".to_string(), "claude".to_string(), "dsh".to_string()]
        );
        assert_eq!(
            parsed.contributors(),
            vec!["gemini", "agy", "claude", "dsh"]
        );

        let deduped = parse_pr_harnesses_from_pr_body(
            "Author-Harness: gemini\nCo-Author-Harness: agy, gemini\nCo-Author-Harness: agy\n",
        )
        .unwrap();
        assert_eq!(
            deduped.co_authors,
            vec!["agy".to_string(), "gemini".to_string()]
        );
        assert_eq!(deduped.contributors(), vec!["gemini", "agy"]);
    }

    #[test]
    fn self_harness_co_author_is_a_sod_violation() {
        for body in [
            "Author-Harness: gemini\n",
            "Author-Harness: gemini\nCo-Author-Harness: agy\n",
            "Author-Harness: agy\nCo-Author-Harness: gemini\n",
            "Author-Harness: agy\nCo-Author-Harness: dsh, GEMINI\n",
        ] {
            let parsed = parse_pr_harnesses_from_pr_body(body).unwrap();
            assert!(is_self_sod_violation(&parsed), "body={body}");
        }
        let other = parse_pr_harnesses_from_pr_body(
            "Author-Harness: agy\nCo-Author-Harness: dsh, claude\n",
        )
        .unwrap();
        assert!(!is_self_sod_violation(&other));
    }

    #[test]
    fn ignores_harness_declarations_inside_code_fences() {
        let parsed = parse_pr_harnesses_from_pr_body(
            "Author-Harness: gemini\n\
             ```\n\
             Co-Author-Harness: agy\n\
             Co-Author-Harness: gemini-task\n\
             ```\n\
             Co-Author-Harness: claude\n",
        )
        .unwrap();
        assert_eq!(parsed.co_authors, vec!["claude".to_string()]);
        assert_eq!(parsed.contributors(), vec!["gemini", "claude"]);

        let tilde = parse_pr_harnesses_from_pr_body(
            "Author-Harness: gemini\n~~~\nCo-Author-Harness: agy\n~~~\n",
        )
        .unwrap();
        assert!(tilde.co_authors.is_empty());
    }

    #[test]
    fn invalid_or_unknown_harness_tokens_fail_closed() {
        for body in [
            "Author-Harness: gemini\nCo-Author-Harness: gemini-task\n",
            "Author-Harness: gemini\nCo-Author-Harness: agy, gemini-task\n",
            "Author-Harness: gemini\nCo-Author-Harness: antigravity\n",
            "Author-Harness: gemini\nCo-Author-Harness: agy,\n",
            "Author-Harness: gemini\n- Co-Author-Harness: agy\n",
            "Author-Harness: gemini\n**Co-Author-Harness: agy**\n",
            "Author-Harness: gemini-task\nCo-Author-Harness: agy\n",
            "Author-Harness: gemini, agy\nCo-Author-Harness: dsh\n",
        ] {
            assert!(
                parse_pr_harnesses_from_pr_body(body).is_err(),
                "body={body}"
            );
        }
    }

    #[test]
    fn check_pr_create_fails_closed_on_stdin_body_file() {
        for args in [
            vec!["pr", "create", "--body-file", "-"],
            vec!["pr", "create", "--body-file=-"],
            vec!["pr", "create", "-F", "-"],
        ] {
            let owned: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
            let err = check_pr_create(&owned).unwrap_err();
            assert!(err.contains("stdin body"), "err={err}");
        }
    }

    #[test]
    fn check_pr_create_fails_closed_on_unreadable_body_file() {
        let unique = std::env::temp_dir().join(format!(
            "gh-guard-missing-body-{}-{}.md",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let missing = unique.to_string_lossy().into_owned();
        let missing_args = vec![
            "pr".to_string(),
            "create".to_string(),
            "--body-file".to_string(),
            missing,
        ];
        let err = check_pr_create(&missing_args).unwrap_err();
        assert!(err.contains("failed to read PR body file"), "err={err}");

        let directory = std::env::temp_dir().to_string_lossy().into_owned();
        let directory_args = vec![
            "pr".to_string(),
            "create".to_string(),
            "-F".to_string(),
            directory,
        ];
        assert!(check_pr_create(&directory_args).is_err());
        assert!(check_pr_create(&args_of(&["pr", "create", "--body-file"])).is_err());
        assert!(check_pr_create(&args_of(&["pr", "create", "--body"])).is_err());
    }

    #[test]
    fn check_pr_create_validates_direct_body() {
        assert!(check_pr_create(&args_of(&[
            "pr",
            "create",
            "--body",
            "Author-Harness: gemini"
        ]))
        .is_ok());
        assert!(check_pr_create(&args_of(&["pr", "create", "-b", "no harness"])).is_err());
    }

    #[test]
    fn detects_gh_api_pr_merge_and_review_endpoints() {
        let action = |args: &[&str]| classify_gh_api_pr_action(&args_of(args));
        for (args, expected) in [
            (
                &["api", "repos/o/r/pulls/1/merge", "-X", "PUT"][..],
                Some(("o".to_string(), "r".to_string(), "1".to_string(), "merge")),
            ),
            (
                &["api", "--method", "POST", "repos/o/r/pulls/1/merge"][..],
                Some(("o".to_string(), "r".to_string(), "1".to_string(), "merge")),
            ),
            (
                &["api", "repos/o/r/pulls/2/reviews", "-X", "POST"][..],
                Some(("o".to_string(), "r".to_string(), "2".to_string(), "approve")),
            ),
            (
                &["api", "repos/o/r/pulls/3/reviews", "-f", "event=APPROVE"][..],
                Some(("o".to_string(), "r".to_string(), "3".to_string(), "approve")),
            ),
            (
                &[
                    "api",
                    "/repos/o/r/pulls/4/reviews",
                    "--method",
                    "POST",
                    "--raw-field",
                    "event=APPROVE",
                ][..],
                Some(("o".to_string(), "r".to_string(), "4".to_string(), "approve")),
            ),
            (
                &[
                    "api",
                    "https://api.github.com/repos/o/r/pulls/5/merge",
                    "-XPUT",
                ][..],
                Some(("o".to_string(), "r".to_string(), "5".to_string(), "merge")),
            ),
            (
                &[
                    "api",
                    "repos/o/r/pulls/6/reviews",
                    "-X",
                    "GET",
                    "-f",
                    "event=APPROVE",
                ][..],
                Some(("o".to_string(), "r".to_string(), "6".to_string(), "approve")),
            ),
        ] {
            assert_eq!(action(args), expected, "args={args:?}");
        }

        for args in [
            &["api", "repos/o/r/pulls/1/reviews"][..],
            &["api", "-X", "GET", "repos/o/r/pulls/1/reviews"][..],
            &["api", "repos/o/r/pulls/1/merge", "-X", "GET"][..],
            &["api", "repos/o/r/pulls/1/merge", "--method=GET"][..],
            &["api", "repos/o/r/pulls/1"][..],
            &["api", "repos/o/r/issues/1/comments", "-X", "POST"][..],
            &["api", "--help", "repos/o/r/pulls/1/reviews"][..],
        ] {
            assert_eq!(action(args), None, "args={args:?}");
        }
    }

    #[test]
    fn parses_gh_api_pr_pull_target() {
        assert_eq!(
            parse_pr_api_pull_target("https://api.github.com/repos/o/r/pulls/12/merge?x=1"),
            Some(("o".to_string(), "r".to_string(), "12".to_string()))
        );
        assert_eq!(
            parse_pr_api_pull_target("/repos/o/r/pulls/7/reviews"),
            Some(("o".to_string(), "r".to_string(), "7".to_string()))
        );
        assert_eq!(parse_pr_api_pull_target("repos/o/r/issues/7/reviews"), None);
    }
}
