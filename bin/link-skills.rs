#!/usr/bin/env rust-script
//! `~/.agents/skills` の各スキルを Antigravity（`~/.gemini/config/skills`）へ symlink する。
//! 既存ディレクトリは上書きしない。skills CLI で追加した後の配布用。
//!
//! 元実装: `link-skills.py`（同じ挙動を std のみで再現）。
//!
//! ```cargo
//! [package]
//! edition = "2021"
//! ```

#![forbid(unsafe_code)]
#![deny(warnings)]

use std::env;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let home = match env::var_os("HOME").filter(|v| !v.is_empty()) {
        Some(v) => PathBuf::from(v),
        None => {
            eprintln!("link-skills.rs: HOME is not set or empty");
            return ExitCode::FAILURE;
        }
    };
    let src = home.join(".agents/skills");
    let targets = [home.join(".gemini/config/skills")];

    let mut created: usize = 0;
    let mut skipped: usize = 0;
    for t in &targets {
        if let Err(e) = fs::create_dir_all(t) {
            eprintln!("link-skills.rs: {}: {}", t.display(), e);
            return ExitCode::FAILURE;
        }
        if let Err(e) = fs::set_permissions(t, fs::Permissions::from_mode(0o700)) {
            eprintln!("link-skills.rs: {}: {}", t.display(), e);
            return ExitCode::FAILURE;
        }
        let mut entries: Vec<PathBuf> = match fs::read_dir(&src) {
            Ok(rd) => rd.filter_map(Result::ok).map(|e| e.path()).collect(),
            Err(e) => {
                eprintln!("link-skills.rs: {}: {}", src.display(), e);
                return ExitCode::FAILURE;
            }
        };
        entries.sort();
        for s in entries {
            if !s.is_dir() {
                continue;
            }
            let Some(name) = s.file_name() else {
                continue;
            };
            let dst = t.join(name);
            if dst.exists() || dst.symlink_metadata().is_ok() {
                skipped += 1;
                continue;
            }
            if let Err(e) = symlink(&s, &dst) {
                eprintln!(
                    "link-skills.rs: {} -> {}: {}",
                    s.display(),
                    dst.display(),
                    e
                );
                return ExitCode::FAILURE;
            }
            created += 1;
        }
    }

    println!("created: {} skipped: {}", created, skipped);
    for t in &targets {
        let entries = fs::read_dir(t).map(|rd| rd.count()).unwrap_or(0);
        println!("{}: {} entries", t.display(), entries);
    }
    ExitCode::SUCCESS
}
