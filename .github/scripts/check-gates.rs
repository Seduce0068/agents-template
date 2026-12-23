#![forbid(unsafe_code)]
#![deny(warnings)]

//! Deterministic lint gates promoted from recurring agent mistakes (AGENTS.md §3).
//! Zero external dependencies so CI runs directly with `rustc --edition 2024`.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const NON_RUST_EXTS: &[&str] = &["py", "sh", "ps1", "bat", "cmd"];

#[derive(Default)]
struct Config {
    repo_root: PathBuf,
    base_ref: Option<String>,
    allowlist_path: Option<PathBuf>,
    check_non_rust: bool,
    check_okf: bool,
    check_workflows: bool,
    check_comments: bool,
}

fn parse_args(args: &[String]) -> Result<Config, String> {
    let mut cfg = Config {
        repo_root: PathBuf::from("."),
        ..Config::default()
    };
    let mut any_selected = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo-root" => {
                i += 1;
                let v = args.get(i).ok_or("--repo-root requires a path")?;
                cfg.repo_root = PathBuf::from(v);
            }
            "--base" => {
                i += 1;
                let v = args.get(i).ok_or("--base requires a git rev")?;
                if !v.is_empty() {
                    cfg.base_ref = Some(v.clone());
                }
            }
            "--allowlist" => {
                i += 1;
                let v = args.get(i).ok_or("--allowlist requires a path")?;
                cfg.allowlist_path = Some(PathBuf::from(v));
            }
            "--check-non-rust" => {
                cfg.check_non_rust = true;
                any_selected = true;
            }
            "--check-okf" => {
                cfg.check_okf = true;
                any_selected = true;
            }
            "--check-workflows" => {
                cfg.check_workflows = true;
                any_selected = true;
            }
            "--check-comments" => {
                cfg.check_comments = true;
                any_selected = true;
            }
            "--all" => {
                cfg.check_non_rust = true;
                cfg.check_okf = true;
                cfg.check_workflows = true;
                cfg.check_comments = true;
                any_selected = true;
            }
            other => return Err(format!("unknown flag: {other}")),
        }
        i += 1;
    }
    if !any_selected {
        cfg.check_non_rust = true;
        cfg.check_okf = true;
        cfg.check_workflows = true;
        cfg.check_comments = true;
    }
    Ok(cfg)
}

fn load_allowlist(path: &Path) -> BTreeSet<String> {
    let Ok(text) = fs::read_to_string(path) else {
        return BTreeSet::new();
    };
    text.lines()
        .map(|line| line.split('#').next().unwrap_or("").trim())
        .filter(|entry| !entry.is_empty())
        .map(|entry| entry.replace('\\', "/"))
        .collect()
}

fn is_non_rust_script(path: &str) -> bool {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());
    matches!(ext.as_deref(), Some(e) if NON_RUST_EXTS.contains(&e))
}

fn check_non_rust_paths(added_paths: &[String], allowlist: &BTreeSet<String>) -> Vec<String> {
    let mut errors = Vec::new();
    for path in added_paths {
        let norm = path.replace('\\', "/");
        if is_non_rust_script(&norm) && !allowlist.contains(&norm) {
            errors.push(format!(
                "non-rust-script: '{norm}' was newly added. \
                 Rewrite it in Rust (rust-script or rustc --edition 2024), or if strictly required \
                 by an external tool, add '{norm} # <reason>' to .github/non-rust-allowlist.txt."
            ));
        }
    }
    errors
}

fn git_stdout(repo_root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

fn is_zero_sha(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b == b'0')
}

fn added_files_since(repo_root: &Path, base_ref: Option<&str>) -> Vec<String> {
    let Some(base) = base_ref.filter(|b| !is_zero_sha(b)) else {
        return Vec::new();
    };
    let range = format!("{base}...HEAD");
    git_stdout(
        repo_root,
        &["diff", "--name-only", "--diff-filter=A", &range],
    )
    .unwrap_or_default()
    .lines()
    .map(str::trim)
    .filter(|l| !l.is_empty())
    .map(str::to_string)
    .collect()
}

fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))?;
    let end = rest.find("\n---")?;
    let fm = &rest[..end];
    let after = &rest[end + 4..];
    let body = after
        .strip_prefix('\n')
        .or_else(|| after.strip_prefix("\r\n"))
        .unwrap_or(after);
    Some((fm, body))
}

fn check_okf_markdown(path_label: &str, text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let Some((fm, body)) = split_frontmatter(text) else {
        return errors;
    };

    // Only enforce OKF rules on documents that look like OKF documents (`type:` + `generated:`).
    let has_type = fm.lines().any(|l| l.trim_start().starts_with("type:"));
    let has_generated = fm.lines().any(|l| l.trim_start().starts_with("generated:"));
    if !has_type || !has_generated {
        return errors;
    }

    let mut in_generated = false;
    for line in fm.lines() {
        let trimmed = line.trim();
        if line.starts_with("generated:") {
            in_generated = true;
            continue;
        }
        if in_generated && !line.starts_with(' ') && !line.starts_with('\t') && !trimmed.is_empty()
        {
            in_generated = false;
        }
        if in_generated && let Some(rest) = trimmed.strip_prefix("at:") {
            let ts = rest.trim().trim_matches('"').trim_matches('\'');
            if ts.ends_with('Z') || ts.ends_with('z') {
                errors.push(format!(
                    "okf-timestamp: '{path_label}' has generated.at='{ts}' using UTC 'Z'. \
                     Use explicit '+09:00' RFC 3339 offset instead."
                ));
            } else if !ts.contains("+09:00")
                && !ts.contains('+')
                && !ts
                    .char_indices()
                    .nth(10)
                    .map(|(i, _)| &ts[i..])
                    .unwrap_or("")
                    .contains('-')
            {
                errors.push(format!(
                    "okf-timestamp: '{path_label}' has generated.at='{ts}' without timezone offset. \
                     Use RFC 3339 format with '+09:00'."
                ));
            }
        }
    }

    // Check body H1 and code-fence balance outside fenced blocks.
    let mut open_fence: Option<(char, usize)> = None;
    for (idx, line) in body.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim_start();
        let leading_bt = trimmed.bytes().take_while(|&b| b == b'`').count();
        let leading_tl = trimmed.bytes().take_while(|&b| b == b'~').count();

        if let Some((fc, fcount)) = open_fence {
            let match_count = if fc == '`' { leading_bt } else { leading_tl };
            if match_count >= fcount && trimmed[match_count..].trim().is_empty() {
                open_fence = None;
            }
            continue;
        }

        if leading_bt >= 3 {
            open_fence = Some(('`', leading_bt));
            continue;
        }
        if leading_tl >= 3 {
            open_fence = Some(('~', leading_tl));
            continue;
        }

        if line.starts_with("# ") {
            errors.push(format!(
                "okf-body-h1: '{path_label}' body line {line_no} starts with '# '. \
                 OKF document body headings must start at '##'."
            ));
        }
    }

    if let Some((fc, fcount)) = open_fence {
        errors.push(format!(
            "okf-unclosed-fence: '{path_label}' has an unclosed code fence ({}{fcount} chars). \
             Wrap nested triple-backtick blocks with 4+ backticks or tildes.",
            fc
        ));
    }

    errors
}

fn check_workflow_with_keys(path_label: &str, text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut in_reusable_uses = false;
    let mut uses_indent: usize = 0;
    let mut in_with = false;
    let mut with_indent: usize = 0;

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();

        if in_with && indent <= with_indent {
            in_with = false;
        }
        if in_reusable_uses && indent < uses_indent {
            in_reusable_uses = false;
            in_with = false;
        }

        if let Some(rest) = trimmed.strip_prefix("uses:") {
            let target = rest.trim();
            if target.starts_with("Seduce0068/workflows/") {
                in_reusable_uses = true;
                uses_indent = indent;
                in_with = false;
            } else {
                in_reusable_uses = false;
                in_with = false;
            }
            continue;
        }

        if in_reusable_uses && trimmed == "with:" && indent >= uses_indent {
            in_with = true;
            with_indent = indent;
            continue;
        }

        if in_with && indent > with_indent {
            if let Some((key, _)) = trimmed.split_once(':') {
                let key = key.trim();
                if key.contains('-') {
                    let suggestion = key.replace('-', "_");
                    errors.push(format!(
                        "workflow-input-kebab: '{path_label}:{line_no}' uses hyphenated input '{key}' \
                         for Seduce0068/workflows. Rename it to snake_case '{suggestion}' to avoid startup_failure."
                    ));
                }
            }
        }
    }

    errors
}

fn check_rust_added_comments(diff_text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut current_file = String::new();
    let mut in_rs_file = false;

    for line in diff_text.lines() {
        if let Some(rest) = line.strip_prefix("+++ b/") {
            current_file = rest.trim().to_string();
            in_rs_file = current_file.ends_with(".rs");
            continue;
        }
        if !in_rs_file {
            continue;
        }
        let Some(added) = line.strip_prefix('+') else {
            continue;
        };
        if added.starts_with("++") {
            continue;
        }
        let trimmed = added.trim_start();
        if !trimmed.starts_with("//") {
            continue;
        }
        let body = trimmed.trim_start_matches('/').trim_start();
        if let Some(after) = body.strip_prefix("TODO") {
            let is_marker = after.is_empty()
                || after.starts_with(':')
                || after.starts_with('(')
                || after.starts_with(' ')
                || after.starts_with('\t');
            if is_marker {
                let has_ref = after.starts_with('(')
                    && after.contains(')')
                    && (after.contains('#') || after.contains("ADR-") || after.contains("http"));
                if !has_ref {
                    errors.push(format!(
                        "unreferenced-todo: '{current_file}' adds bare TODO without reference: '{trimmed}'. \
                         Use 'TODO(#123): ...' or 'TODO(ADR-0001): ...', or move tracking to GitHub Issues."
                    ));
                }
            }
        }
    }

    errors
}

fn collect_md_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("md") {
            out.push(path);
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cfg = match parse_args(&args) {
        Ok(c) => c,
        Err(msg) => {
            eprintln!("check-gates: {msg}");
            return ExitCode::from(2);
        }
    };

    let mut errors = Vec::new();

    if cfg.check_non_rust {
        let allowlist_path = cfg
            .allowlist_path
            .clone()
            .unwrap_or_else(|| cfg.repo_root.join(".github/non-rust-allowlist.txt"));
        let allowlist = load_allowlist(&allowlist_path);
        let added = added_files_since(&cfg.repo_root, cfg.base_ref.as_deref());
        errors.extend(check_non_rust_paths(&added, &allowlist));
    }

    if cfg.check_okf {
        let mut md_files = Vec::new();
        let agents_md = cfg.repo_root.join("AGENTS.md");
        if agents_md.is_file() {
            md_files.push(agents_md);
        }
        collect_md_files(&cfg.repo_root.join("references"), &mut md_files);
        collect_md_files(&cfg.repo_root.join("docs"), &mut md_files);
        collect_md_files(&cfg.repo_root.join("notes"), &mut md_files);
        md_files.sort();
        for path in md_files {
            if let Ok(text) = fs::read_to_string(&path) {
                let rel = path
                    .strip_prefix(&cfg.repo_root)
                    .unwrap_or(&path)
                    .display()
                    .to_string();
                errors.extend(check_okf_markdown(&rel, &text));
            }
        }
    }

    if cfg.check_workflows {
        let wf_dir = cfg.repo_root.join(".github/workflows");
        if let Ok(entries) = fs::read_dir(&wf_dir) {
            let mut files: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("yml" | "yaml")))
                .collect();
            files.sort();
            for path in files {
                if let Ok(text) = fs::read_to_string(&path) {
                    let rel = path
                        .strip_prefix(&cfg.repo_root)
                        .unwrap_or(&path)
                        .display()
                        .to_string();
                    errors.extend(check_workflow_with_keys(&rel, &text));
                }
            }
        }
    }

    if cfg.check_comments
        && let Some(base) = cfg.base_ref.as_deref().filter(|b| !is_zero_sha(b))
    {
        let range = format!("{base}...HEAD");
        if let Some(diff) = git_stdout(&cfg.repo_root, &["diff", "-U0", &range, "--", "*.rs"]) {
            errors.extend(check_rust_added_comments(&diff));
        }
    }

    if errors.is_empty() {
        println!("check-gates: OK");
        ExitCode::SUCCESS
    } else {
        for err in &errors {
            eprintln!("NG   {err}");
        }
        eprintln!("check-gates: {} violation(s) found", errors.len());
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_rust_ratchet_blocks_new_script_unless_allowlisted() {
        let added = vec!["tools/helper.py".to_string(), "bin/tool.rs".to_string()];
        let empty = BTreeSet::new();
        assert_eq!(check_non_rust_paths(&added, &empty).len(), 1);

        let mut allow = BTreeSet::new();
        allow.insert("tools/helper.py".to_string());
        assert!(check_non_rust_paths(&added, &allow).is_empty());
    }

    #[test]
    fn okf_rejects_z_timestamp_and_body_h1() {
        let bad = "---\ntype: Note\ngenerated:\n  by: gemini\n  at: \"2026-12-22T00:00:00Z\"\n---\n\n# Bad H1\n";
        let errs = check_okf_markdown("notes/test.md", bad);
        assert!(errs.iter().any(|e| e.contains("okf-timestamp")));
        assert!(errs.iter().any(|e| e.contains("okf-body-h1")));
    }

    #[test]
    fn okf_accepts_plus_0900_and_nested_4backtick_fence() {
        let good = "---\ntype: Playbook\ngenerated:\n  by: gemini\n  at: \"2026-12-22T09:45:00+09:00\"\n---\n\n## Steps\n\n````markdown\n```bash\necho ok\n```\n````\n";
        assert!(check_okf_markdown("notes/good.md", good).is_empty());
    }

    #[test]
    fn workflow_rejects_hyphenated_inputs_for_reusable_workflows() {
        let yml = "\
jobs:
  ci:
    uses: Seduce0068/workflows/.github/workflows/rust-gates.yml@v1
    with:
      rust-version: stable
      run_clippy: true
";
        let errs = check_workflow_with_keys(".github/workflows/ci.yml", yml);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].contains("rust_version"));
    }

    #[test]
    fn okf_handles_non_ascii_timestamp_without_panic() {
        let bad = "---\ntype: Note\ngenerated:\n  by: gemini\n  at: \"２０２６年１２月２２日\"\n---\n\n## Body\n";
        let errs = check_okf_markdown("notes/non_ascii.md", bad);
        assert!(errs.iter().any(|e| e.contains("okf-timestamp")));
    }

    #[test]
    fn comments_reject_bare_todo_but_allow_referenced_todo_and_mentions() {
        let diff = "\
+++ b/bin/sample.rs
+// TODO fix later
+// TODO(#123): clean up after migration
+// TODO(ADR-0004): align retry budget
+// mentions \"TODO\" in docs without being a marker
+// TODO_LIST is an identifier, not a marker
";
        let errs = check_rust_added_comments(diff);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].contains("bare TODO"));
    }
}
