#![forbid(unsafe_code)]
#![deny(warnings)]

//! Global Rust pre-push hook for VM environments (e.g. `~/.githooks/pre-push`).
//! Enforces:
//!   1. Noreply author/committer email (`*@users.noreply.github.com`, `noreply@github.com`, `*@localhost`).
//!   2. Betterleaks secret scan on pushed commit range (when binary is present).
//!   3. Non-Rust script ratchet for newly added `.py`/`.sh`/`.ps1`/`.bat`/`.cmd` unless allowlisted.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const NON_RUST_EXTS: &[&str] = &["py", "sh", "ps1", "bat", "cmd"];

fn is_zero_sha(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b == b'0')
}

fn is_allowed_email(email: &str) -> bool {
    let lower = email.trim().to_ascii_lowercase();
    !lower.is_empty()
        && (lower.ends_with("@users.noreply.github.com")
            || lower == "noreply@github.com"
            || lower.ends_with("@localhost"))
}

fn mask_email(email: &str) -> String {
    if email.is_empty() {
        return "(empty)".to_string();
    }
    if let Some((local, domain)) = email.split_once('@') {
        let l = local.chars().next().unwrap_or('?');
        let d = domain.chars().next().unwrap_or('?');
        format!("{l}***@{d}***")
    } else {
        let l = email.chars().next().unwrap_or('?');
        format!("{l}***")
    }
}

fn load_allowlist(repo_root: &Path) -> BTreeSet<String> {
    let path = repo_root.join(".github/non-rust-allowlist.txt");
    let Ok(text) = fs::read_to_string(path) else {
        return BTreeSet::new();
    };
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim().replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .collect()
}

fn is_non_rust_script(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| NON_RUST_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn find_betterleaks() -> Option<PathBuf> {
    if let Some(paths) = env::var_os("PATH") {
        for dir in env::split_paths(&paths) {
            let candidate = dir.join("betterleaks");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Some(home) = env::var_os("HOME") {
        let home = PathBuf::from(home);
        for rel in [".cargo/bin/betterleaks", ".local/bin/betterleaks"] {
            let candidate = home.join(rel);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let usr_local = PathBuf::from("/usr/local/bin/betterleaks");
    if usr_local.is_file() {
        return Some(usr_local);
    }
    None
}

fn git_out(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

fn main() -> ExitCode {
    let remote_name = env::args().nth(1).unwrap_or_default();
    let repo_root = git_out(&["rev-parse", "--show-toplevel"])
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| ".".to_string());
    let root_path = Path::new(&repo_root);
    let allowlist = load_allowlist(root_path);

    let mut stdin_buf = String::new();
    if io::stdin().read_to_string(&mut stdin_buf).is_err() {
        eprintln!("pre-push: failed to read stdin");
        return ExitCode::FAILURE;
    }

    let has_remote_refs = !remote_name.is_empty()
        && git_out(&[
            "for-each-ref",
            "--format=%(refname)",
            &format!("refs/remotes/{remote_name}"),
        ])
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);

    let betterleaks = find_betterleaks();
    let mut blocked = false;

    for line in stdin_buf.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 4 {
            continue;
        }
        let (_local_ref, local_sha, remote_ref, remote_sha) =
            (parts[0], parts[1], parts[2], parts[3]);
        if is_zero_sha(local_sha) {
            continue;
        }

        let range_args: Vec<String> = if is_zero_sha(remote_sha) {
            if has_remote_refs {
                vec![
                    local_sha.to_string(),
                    "--not".to_string(),
                    format!("--remotes={remote_name}"),
                ]
            } else {
                vec!["-n".to_string(), "50".to_string(), local_sha.to_string()]
            }
        } else {
            vec![format!("{remote_sha}..{local_sha}")]
        };

        let mut rev_args = vec!["rev-list".to_string()];
        rev_args.extend(range_args.iter().cloned());
        let rev_refs: Vec<&str> = rev_args.iter().map(String::as_str).collect();
        let commits = git_out(&rev_refs).unwrap_or_default();
        if commits.trim().is_empty() {
            continue;
        }

        let mut log_args = vec!["log", "--no-walk", "--format=%H%x09%ae%x09%ce"];
        let commit_list: Vec<&str> = commits.lines().filter(|l| !l.trim().is_empty()).collect();
        log_args.extend(commit_list.iter().copied());
        if let Some(rows) = git_out(&log_args) {
            for row in rows.lines() {
                let cols: Vec<&str> = row.split('\t').collect();
                if cols.len() < 3 {
                    continue;
                }
                let sha = &cols[0][..cols[0].len().min(12)];
                if !is_allowed_email(cols[1]) {
                    eprintln!(
                        "pre-push: BLOCK {remote_ref} ({sha}) non-noreply author email: {}",
                        mask_email(cols[1])
                    );
                    blocked = true;
                }
                if !is_allowed_email(cols[2]) {
                    eprintln!(
                        "pre-push: BLOCK {remote_ref} ({sha}) non-noreply committer email: {}",
                        mask_email(cols[2])
                    );
                    blocked = true;
                }
            }
        }

        if !is_zero_sha(remote_sha) {
            let diff_range = format!("{remote_sha}..{local_sha}");
            if let Some(added) = git_out(&["diff", "--name-only", "--diff-filter=A", &diff_range]) {
                for file in added.lines().map(str::trim).filter(|l| !l.is_empty()) {
                    let norm = file.replace('\\', "/");
                    if is_non_rust_script(&norm) && !allowlist.contains(&norm) {
                        eprintln!(
                            "pre-push: BLOCK non-rust script '{norm}'. \
                             Use Rust or add '{norm} # <reason>' to .github/non-rust-allowlist.txt."
                        );
                        blocked = true;
                    }
                }
            }
        }

        if let Some(bl) = &betterleaks {
            let log_opts = range_args.join(" ");
            let mut cmd = Command::new(bl);
            cmd.current_dir(root_path)
                .env_remove("BETTERLEAKS_CONFIG")
                .env_remove("GITLEAKS_CONFIG")
                .env_remove("BETTERLEAKS_CONFIG_TOML")
                .env_remove("GITLEAKS_CONFIG_TOML")
                .args([
                    "git",
                    "--no-banner",
                    "--redact",
                    "--ignore-gitleaks-allow",
                    "--exit-code",
                    "1",
                    "--log-opts",
                    &log_opts,
                    ".",
                ]);
            if root_path.join(".betterleaks.toml").is_file() {
                cmd.args(["--config", ".betterleaks.toml"]);
            }
            match cmd.status() {
                Ok(status) if status.success() => {}
                Ok(status) => {
                    eprintln!(
                        "pre-push: BLOCK betterleaks detected potential secret(s) in {log_opts} (exit={:?})",
                        status.code()
                    );
                    blocked = true;
                }
                Err(err) => {
                    eprintln!("pre-push: WARN could not run betterleaks: {err}");
                }
            }
        }
    }

    if blocked {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_policy_accepts_noreply_and_blocks_personal() {
        assert!(is_allowed_email(
            "32996406+Seduce0068@users.noreply.github.com"
        ));
        assert!(is_allowed_email("noreply@github.com"));
        assert!(is_allowed_email("dev@localhost"));
        assert!(!is_allowed_email("user@gmail.com"));
    }

    #[test]
    fn non_rust_ext_detection() {
        assert!(is_non_rust_script("tools/a.py"));
        assert!(is_non_rust_script("scripts/run.sh"));
        assert!(!is_non_rust_script("bin/tool.rs"));
    }
}
