#!/usr/bin/env rust-script
//! Measure token savings recorded in DSH session logs.
//!
//! DSH persists each session as zstd-compressed JSONL. Two event kinds carry
//! measurable savings:
//!
//! - `compaction/prune`: `shadowedTokenCount` is the number of tokens the
//!   context pruner removed from the prompt (exact, harness-recorded).
//! - `usage`: per-step `inputTokens` / `outputTokens` / `cacheReadTokens`
//!   (billed volume; cache reads are the discounted share).
//!
//! Subagent sessions are counted separately: their work volume never entered
//! the parent context, which is the isolation benefit (a proxy, not a saving).
//!
//! ```cargo
//! [package]
//! edition = "2024"
//! [dependencies]
//! serde_json = "1"
//! ```
//!
//! Env: DSH_SESSIONS_DIR (default ~/.dsh/sessions),
//!      DSH_ARCHIVE_DIR (default ~/.dsh/archive),
//!      TOKEN_SAVINGS_OUT (default ~/.local/state/token-savings.json).

#![forbid(unsafe_code)]
#![deny(warnings)]

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const ZSTD_BATCH: usize = 100;

#[derive(Default)]
struct Totals {
    pruned_context_tokens: u64,
    prune_events: u64,
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: u64,
    subagent_input_tokens: u64,
    subagent_sessions: u64,
    sessions: u64,
}

fn resolve_home_from(home: Option<&OsStr>, userprofile: Option<&OsStr>) -> Option<PathBuf> {
    home.filter(|v| !v.is_empty())
        .or_else(|| userprofile.filter(|v| !v.is_empty()))
        .map(PathBuf::from)
}

fn home() -> PathBuf {
    resolve_home_from(
        env::var_os("HOME").as_deref(),
        env::var_os("USERPROFILE").as_deref(),
    )
    .unwrap_or_default()
}

fn collect(root: &Path, zstd: &mut Vec<PathBuf>, plain: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, zstd, plain);
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with("session.v") && name.ends_with(".jsonl.zstd") {
                zstd.push(path);
            } else if name.starts_with("session.v") && name.ends_with(".jsonl") {
                plain.push(path);
            }
        }
    }
}

fn u64_at(value: &serde_json::Value) -> u64 {
    value.as_u64().unwrap_or(0)
}

fn handle_line(line: &str, totals: &mut Totals, subagent: &mut bool) {
    if !line.contains("compaction/prune")
        && !line.contains("\"usage\"")
        && !line.contains("\"type\":\"session\"")
    {
        return;
    }
    let Ok(event) = serde_json::from_str::<serde_json::Value>(line) else {
        return;
    };
    let kind = event.get("type").and_then(|t| t.as_str()).unwrap_or("");
    let data = &event["data"];
    if kind == "session" {
        // One header per session file; the zstd batch concatenates many files.
        totals.sessions += 1;
        // The header carries parentSession at the top level (not under `data`).
        let parent = event
            .get("parentSession")
            .or_else(|| data.get("parentSession"));
        let is_subagent = parent
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.trim().is_empty());
        *subagent = is_subagent;
        if is_subagent {
            totals.subagent_sessions += 1;
        }
        return;
    }
    if kind == "compaction/prune" {
        totals.pruned_context_tokens += u64_at(&data["shadowedTokenCount"]);
        totals.prune_events += 1;
        return;
    }
    if let Some(usage) = data.get("usage") {
        let input = u64_at(&usage["inputTokens"]);
        totals.input_tokens += input;
        totals.output_tokens += u64_at(&usage["outputTokens"]);
        totals.cache_read_tokens += u64_at(&usage["cacheReadTokens"]);
        if *subagent {
            totals.subagent_input_tokens += input;
        }
    }
}

fn read_lines<R: BufRead>(reader: R, totals: &mut Totals) {
    let mut subagent = false;
    for line in reader.lines().map_while(Result::ok) {
        handle_line(&line, totals, &mut subagent);
    }
}

fn scan_zstd(files: &[PathBuf], totals: &mut Totals) {
    if files.is_empty() {
        return;
    }
    let Ok(mut child) = Command::new("zstd")
        .args(["-dc", "--"])
        .args(files)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        eprintln!("warning: failed to spawn zstd");
        return;
    };
    if let Some(stdout) = child.stdout.take() {
        read_lines(BufReader::new(stdout), totals);
    }
    let _ = child.wait();
}

fn epoch_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn main() -> ExitCode {
    let home = home();
    let env_path = |key: &str, default: PathBuf| {
        env::var(key)
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or(default)
    };
    let sessions = env_path("DSH_SESSIONS_DIR", home.join(".dsh/sessions"));
    let archive = env_path("DSH_ARCHIVE_DIR", home.join(".dsh/archive"));
    let out = env_path(
        "TOKEN_SAVINGS_OUT",
        home.join(".local/state/token-savings.json"),
    );

    let mut zstd = Vec::new();
    let mut plain = Vec::new();
    for root in [&sessions, &archive] {
        collect(root, &mut zstd, &mut plain);
    }

    let mut totals = Totals::default();
    for chunk in zstd.chunks(ZSTD_BATCH) {
        scan_zstd(chunk, &mut totals);
    }
    for file in &plain {
        if let Ok(file) = fs::File::open(file) {
            read_lines(BufReader::new(file), &mut totals);
        }
    }

    let prompt_tokens = totals.input_tokens + totals.cache_read_tokens;
    let cached_share = if prompt_tokens > 0 {
        100.0 * totals.cache_read_tokens as f64 / prompt_tokens as f64
    } else {
        0.0
    };
    let document = serde_json::json!({
        "version": 1,
        "generated_at": epoch_secs(),
        "scanned": { "zstd_sessions": zstd.len(), "plain_sessions": plain.len() },
        "totals": {
            "sessions": totals.sessions,
            "pruned_context_tokens": totals.pruned_context_tokens,
            "prune_events": totals.prune_events,
            "input_tokens": totals.input_tokens,
            "output_tokens": totals.output_tokens,
            "cache_read_tokens": totals.cache_read_tokens,
            "cache_read_share_percent": (cached_share * 10.0).round() / 10.0,
            "subagent_sessions": totals.subagent_sessions,
            "subagent_isolated_input_tokens": totals.subagent_input_tokens,
        },
        "notes": [
            "pruned_context_tokens はコンテキスト整理で実際に除去されたトークン数（実測）",
            "cache_read_tokens はキャッシュから読んだ割合（コスト削減でありトークン削減ではない）",
            "subagent_isolated_input_tokens は親コンテキストに入らなかった子セッションの入力量（分離の目安）"
        ]
    });

    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = fs::create_dir_all(parent);
    }
    match serde_json::to_string_pretty(&document) {
        Ok(text) => {
            if let Err(err) = fs::write(&out, text + "\n") {
                eprintln!("error: failed to write {}: {err}", out.display());
                return ExitCode::FAILURE;
            }
        }
        Err(err) => {
            eprintln!("error: failed to serialize: {err}");
            return ExitCode::FAILURE;
        }
    }
    println!("wrote {}", out.display());
    println!("  sessions:               {}", totals.sessions);
    println!(
        "  pruned context tokens:  {} ({} events)",
        totals.pruned_context_tokens, totals.prune_events
    );
    println!("  input tokens:           {}", totals.input_tokens);
    println!("  output tokens:          {}", totals.output_tokens);
    println!(
        "  cache read tokens:      {} ({cached_share:.1}% of input)",
        totals.cache_read_tokens
    );
    println!("  subagent sessions:      {}", totals.subagent_sessions);
    println!("  subagent input tokens:  {}", totals.subagent_input_tokens);
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn resets_subagent_flag_on_next_parent_session_in_batch() {
        let stream = concat!(
            "{\"type\":\"session\",\"parentSession\":\"parent-1\"}\n",
            "{\"type\":\"step\",\"data\":{\"usage\":{\"inputTokens\":100,\"outputTokens\":10,\"cacheReadTokens\":20}}}\n",
            "{\"type\":\"session\"}\n",
            "{\"type\":\"step\",\"data\":{\"usage\":{\"inputTokens\":500,\"outputTokens\":50,\"cacheReadTokens\":40}}}\n",
        );
        let mut totals = Totals::default();
        read_lines(Cursor::new(stream), &mut totals);
        assert_eq!(totals.sessions, 2);
        assert_eq!(totals.subagent_sessions, 1);
        assert_eq!(totals.input_tokens, 600);
        assert_eq!(totals.subagent_input_tokens, 100);
    }

    #[test]
    fn resolve_home_falls_back_to_userprofile() {
        assert_eq!(
            resolve_home_from(Some(OsStr::new("")), Some(OsStr::new("C:\\Users\\alice"))),
            Some(PathBuf::from("C:\\Users\\alice"))
        );
        assert_eq!(
            resolve_home_from(
                Some(OsStr::new("/home/alice")),
                Some(OsStr::new("C:\\Users\\alice"))
            ),
            Some(PathBuf::from("/home/alice"))
        );
        assert_eq!(resolve_home_from(None, None), None);
    }
}
