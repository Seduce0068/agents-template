#!/usr/bin/env rust-script
//! Record which skills agents actually invoke, from DSH session logs.
//!
//! DSH persists each session as zstd-compressed JSONL. A skill invocation is a
//! `tool/call` event whose tool name is `skill` and whose arguments carry the
//! skill name, so the whole history can be aggregated without any harness
//! cooperation. Output is a small JSON ledger used to decide which skills are
//! worth keeping.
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
//!      SKILLS_USAGE_OUT (default ~/.local/state/skills-usage.json).

#![forbid(unsafe_code)]
#![deny(warnings)]

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const ZSTD_BATCH: usize = 100;

#[derive(Default)]
struct Usage {
    count: u64,
    first_ms: u64,
    last_ms: u64,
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
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        if file_type.is_dir() {
            collect(&path, zstd, plain);
        } else if file_type.is_file()
            && let Some(name) = path.file_name().and_then(|n| n.to_str())
        {
            if name.starts_with("session.v") && name.ends_with(".jsonl.zstd") {
                zstd.push(path);
            } else if name.starts_with("session.v") && name.ends_with(".jsonl") {
                plain.push(path);
            }
        }
    }
}

fn handle_line(line: &str, usage: &mut BTreeMap<String, Usage>) {
    if !line.contains("\"tool/call\"") {
        return;
    }
    let Ok(event) = serde_json::from_str::<serde_json::Value>(line) else {
        return;
    };
    if event.get("type").and_then(|t| t.as_str()) != Some("tool/call") {
        return;
    }
    let data = &event["data"];
    if data.get("name").and_then(|n| n.as_str()) != Some("skill") {
        return;
    }
    let Some(arguments) = data.get("arguments").and_then(|a| a.as_str()) else {
        return;
    };
    let Ok(args) = serde_json::from_str::<serde_json::Value>(arguments) else {
        return;
    };
    let Some(name) = args.get("name").and_then(|n| n.as_str()) else {
        return;
    };
    let time = data.get("time").and_then(|t| t.as_u64()).unwrap_or(0);
    let entry = usage.entry(name.to_string()).or_default();
    entry.count += 1;
    if entry.first_ms == 0 || (time != 0 && time < entry.first_ms) {
        entry.first_ms = time;
    }
    if time > entry.last_ms {
        entry.last_ms = time;
    }
}

fn read_lines<R: BufRead>(reader: R, usage: &mut BTreeMap<String, Usage>) {
    for line in reader.lines().map_while(Result::ok) {
        handle_line(&line, usage);
    }
}

fn scan_zstd(files: &[PathBuf], usage: &mut BTreeMap<String, Usage>) {
    if files.is_empty() {
        return;
    }
    let Ok(mut child) = Command::new("zstd")
        .arg("-dc")
        .arg("--")
        .args(files)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        eprintln!("warning: failed to spawn zstd");
        return;
    };
    if let Some(stdout) = child.stdout.take() {
        read_lines(BufReader::new(stdout), usage);
    }
    let _ = child.wait();
}

fn main() -> ExitCode {
    let home = home();
    let sessions = env::var_os("DSH_SESSIONS_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".dsh/sessions"));
    let archive = env::var_os("DSH_ARCHIVE_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".dsh/archive"));
    let out = env::var_os("SKILLS_USAGE_OUT")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/state/skills-usage.json"));

    let mut zstd = Vec::new();
    let mut plain = Vec::new();
    for root in [&sessions, &archive] {
        collect(root, &mut zstd, &mut plain);
    }

    let mut usage = BTreeMap::new();
    for chunk in zstd.chunks(ZSTD_BATCH) {
        scan_zstd(chunk, &mut usage);
    }
    for file in &plain {
        if let Ok(file) = fs::File::open(file) {
            read_lines(BufReader::new(file), &mut usage);
        }
    }

    let mut ledger = serde_json::Map::new();
    for (name, u) in &usage {
        ledger.insert(
            name.clone(),
            serde_json::json!({
                "count": u.count,
                "first_ms": u.first_ms,
                "last_ms": u.last_ms,
            }),
        );
    }
    let document = serde_json::json!({
        "version": 1,
        "generated_at": generated_at(),
        "scanned": {
            "zstd_sessions": zstd.len(),
            "plain_sessions": plain.len(),
        },
        "skills": ledger,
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
    println!("wrote {} ({} skills recorded)", out.display(), usage.len());
    for (name, u) in &usage {
        println!("  {name}: {}", u.count);
    }
    ExitCode::SUCCESS
}

fn generated_at() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{now}")
}

#[cfg(test)]
mod tests {
    use super::*;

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
