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
use std::ffi::OsStr;
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::{symlink, PermissionsExt};
#[cfg(windows)]
use std::os::windows::fs::symlink_dir;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn resolve_home_from(home: Option<&OsStr>, userprofile: Option<&OsStr>) -> Option<PathBuf> {
    home.filter(|v| !v.is_empty())
        .or_else(|| userprofile.filter(|v| !v.is_empty()))
        .map(PathBuf::from)
}

fn create_dir_link(src: &Path, dst: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        symlink(src, dst)
    }
    #[cfg(windows)]
    {
        symlink_dir(src, dst)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (src, dst);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "directory symlink is unsupported on this platform",
        ))
    }
}

fn main() -> ExitCode {
    let home = match resolve_home_from(
        env::var_os("HOME").as_deref(),
        env::var_os("USERPROFILE").as_deref(),
    ) {
        Some(v) => v,
        None => {
            eprintln!("link-skills.rs: HOME or USERPROFILE is not set or empty");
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
        #[cfg(unix)]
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
            if let Err(e) = create_dir_link(&s, &dst) {
                eprintln!(
                    "link-skills.rs: {} -> {}: {}",
                    s.display(),
                    dst.display(),
                    e
                );
                #[cfg(windows)]
                if e.kind() == io::ErrorKind::PermissionDenied || e.raw_os_error() == Some(1314) {
                    eprintln!(
                        "link-skills.rs: hint: enable Windows Developer Mode or run with SeCreateSymbolicLinkPrivilege"
                    );
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_home_falls_back_to_userprofile_and_skips_empty() {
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
