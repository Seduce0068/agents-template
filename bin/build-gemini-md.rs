//! Deterministically builds `harness/agy/GEMINI.md` from `AGENTS.md` (shared core)
//! and `harness/agy/overlay.md` (agy-specific delta).
//!
//! Usage:
//!   rust-script bin/build-gemini-md.rs [--agents-home <dir>] [--check]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const SHARED_CORE_START: &str = "## 作業別ルーティング表";

fn extract_shared_core(agents_md: &str) -> Result<&str, String> {
    let idx = agents_md
        .find(SHARED_CORE_START)
        .ok_or_else(|| format!("marker not found in AGENTS.md: {SHARED_CORE_START}"))?;
    Ok(agents_md[idx..].trim_end())
}

fn render_gemini_md(agents_md: &str, overlay_md: &str) -> Result<String, String> {
    let shared_core = extract_shared_core(agents_md)?;
    let overlay = overlay_md.trim_end();
    if overlay.is_empty() {
        return Err("harness/agy/overlay.md is empty".to_string());
    }
    Ok(format!("{overlay}\n\n{shared_core}\n"))
}

struct Args {
    agents_home: PathBuf,
    check: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut agents_home = PathBuf::from(".");
    let mut check = false;
    let mut iter = env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--agents-home" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--agents-home requires a path".to_string())?;
                agents_home = PathBuf::from(value);
            }
            "--check" => check = true,
            "--help" | "-h" => {
                println!("Usage: build-gemini-md [--agents-home <dir>] [--check]");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Args { agents_home, check })
}

fn run(args: &Args) -> Result<String, String> {
    let agents_path = args.agents_home.join("AGENTS.md");
    let overlay_path = args.agents_home.join("harness/agy/overlay.md");
    let out_path = args.agents_home.join("harness/agy/GEMINI.md");

    let agents_md = fs::read_to_string(&agents_path)
        .map_err(|e| format!("failed to read {}: {e}", agents_path.display()))?;
    let overlay_md = fs::read_to_string(&overlay_path)
        .map_err(|e| format!("failed to read {}: {e}", overlay_path.display()))?;

    let rendered = render_gemini_md(&agents_md, &overlay_md)?;

    if args.check {
        let existing = fs::read_to_string(&out_path)
            .map_err(|e| format!("failed to read {}: {e}", out_path.display()))?;
        if existing != rendered {
            return Err(format!(
                "FAIL: {} is out of date. Run: rust-script bin/build-gemini-md.rs --agents-home {}",
                out_path.display(),
                args.agents_home.display()
            ));
        }
        Ok(format!(
            "OK: {} is up-to-date ({} chars, {} lines)",
            out_path.display(),
            rendered.chars().count(),
            rendered.lines().count()
        ))
    } else {
        write_atomic(&out_path, &rendered)?;
        Ok(format!(
            "GENERATED: {} ({} chars, {} lines)",
            out_path.display(),
            rendered.chars().count(),
            rendered.lines().count()
        ))
    }
}

fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let tmp = path.with_extension("md.tmp");
    fs::write(&tmp, content).map_err(|e| format!("failed to write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!(
            "failed to rename {} -> {}: {e}",
            tmp.display(),
            path.display()
        )
    })
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    match run(&args) {
        Ok(msg) => {
            println!("{msg}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_overlay_and_shared_core() {
        let agents = "# Header\n\n## AGENTS.md の取り扱い（メタルール）\n- meta\n\n## 作業別ルーティング表（1 階層）\n\n- shared\n";
        let overlay = "# GEMINI.md\n\n## agy 固有ルール\n\n- agy only\n";
        let out = render_gemini_md(agents, overlay).expect("render should succeed");
        assert!(out.contains("## agy 固有ルール"));
        assert!(out.contains("## 作業別ルーティング表（1 階層）"));
        assert!(!out.contains("AGENTS.md の取り扱い"));
        assert!(out.ends_with('\n'));
    }

    #[test]
    fn fails_when_shared_core_marker_missing() {
        let err = render_gemini_md("# No marker", "# Overlay\n").unwrap_err();
        assert!(err.contains("marker not found"));
    }

    #[test]
    fn fails_when_overlay_empty() {
        let agents = "## 作業別ルーティング表\n- body\n";
        let err = render_gemini_md(agents, "   \n").unwrap_err();
        assert!(err.contains("empty"));
    }
}
