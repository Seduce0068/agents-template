#!/usr/bin/env rust-script
//! Deterministic reachability, broken-link, and size-budget checker for AGENTS.md / GEMINI.md.
//!
//! ```cargo
//! [package]
//! edition = "2024"
//! ```

#![forbid(unsafe_code)]
#![deny(warnings)]

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const DEFAULT_MAX_CHARS: usize = 10_000;
const DEFAULT_WARN_LINES: usize = 200;
const SKILL_BUDGET_HINT_THRESHOLD: usize = 80;

#[derive(Debug, Clone)]
struct Config {
    agents_home: Option<PathBuf>,
    gemini_md: Option<PathBuf>,
    no_gemini: bool,
    max_chars: usize,
    warn_lines: usize,
    strict_lines: bool,
    show_help: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            agents_home: None,
            gemini_md: None,
            no_gemini: false,
            max_chars: DEFAULT_MAX_CHARS,
            warn_lines: DEFAULT_WARN_LINES,
            strict_lines: false,
            show_help: false,
        }
    }
}

#[derive(Debug, Default)]
struct CheckReport {
    errors: Vec<String>,
    warnings: Vec<String>,
    infos: Vec<String>,
}

impl CheckReport {
    fn ok(&self) -> bool {
        self.errors.is_empty()
    }
}

fn print_help() {
    println!(
        "\
check-routes - Verify 1-hop reachability, links, and size budget for AGENTS.md / GEMINI.md

USAGE:
  check-routes [OPTIONS]

OPTIONS:
  --agents-home <dir>  Root of agents directory (default: $DSH_AGENTS_HOME, $HOME/.agents, or .)
  --gemini-md <path>   Path to GEMINI.md (default: $HOME/.gemini/GEMINI.md if present)
  --no-gemini          Skip GEMINI.md link checks (useful in CI)
  --max-chars <N>      Hard max character count for AGENTS.md (default: {DEFAULT_MAX_CHARS})
  --warn-lines <N>     Line count threshold for AGENTS.md (default: {DEFAULT_WARN_LINES})
  --strict-lines       Fail when AGENTS.md exceeds --warn-lines
  -h, --help           Show this help message"
    );
}

fn next_flag_value(
    flag: &str,
    inline: Option<&str>,
    iter: &mut impl Iterator<Item = String>,
) -> Result<String, String> {
    if let Some(val) = inline {
        if val.is_empty() {
            return Err(format!("{flag} requires a non-empty value"));
        }
        return Ok(val.to_string());
    }
    let val = iter
        .next()
        .ok_or_else(|| format!("{flag} requires a value"))?;
    if val.is_empty() {
        return Err(format!("{flag} requires a non-empty value"));
    }
    Ok(val)
}

fn parse_args<I>(args: I) -> Result<Config, String>
where
    I: IntoIterator<Item = String>,
{
    let mut cfg = Config::default();
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        if arg == "-h" || arg == "--help" {
            cfg.show_help = true;
            return Ok(cfg);
        }
        if arg == "--no-gemini" {
            cfg.no_gemini = true;
            continue;
        }
        if arg == "--strict-lines" {
            cfg.strict_lines = true;
            continue;
        }

        let (flag, inline) = match arg.split_once('=') {
            Some((k, v)) => (k, Some(v)),
            None => (arg.as_str(), None),
        };
        match flag {
            "--agents-home" => {
                let v = next_flag_value(flag, inline, &mut iter)?;
                cfg.agents_home = Some(PathBuf::from(v));
            }
            "--gemini-md" => {
                let v = next_flag_value(flag, inline, &mut iter)?;
                cfg.gemini_md = Some(PathBuf::from(v));
            }
            "--max-chars" => {
                let v = next_flag_value(flag, inline, &mut iter)?;
                let n: usize = v.parse().map_err(|_| {
                    format!("invalid --max-chars `{v}` (expected non-negative integer)")
                })?;
                cfg.max_chars = n;
            }
            "--warn-lines" => {
                let v = next_flag_value(flag, inline, &mut iter)?;
                let n: usize = v.parse().map_err(|_| {
                    format!("invalid --warn-lines `{v}` (expected non-negative integer)")
                })?;
                cfg.warn_lines = n;
            }
            _ if arg.starts_with('-') => {
                return Err(format!("unknown option `{arg}` (try --help)"));
            }
            _ => {
                return Err(format!(
                    "unexpected positional argument `{arg}` (try --help)"
                ));
            }
        }
    }

    Ok(cfg)
}

fn resolve_agents_home(cfg: &Config) -> PathBuf {
    if let Some(ref p) = cfg.agents_home {
        return p.clone();
    }
    if let Some(raw) = env::var_os("DSH_AGENTS_HOME")
        && !raw.is_empty()
    {
        return PathBuf::from(raw);
    }
    if let Some(home) = env::var_os("HOME")
        && !home.is_empty()
    {
        let candidate = PathBuf::from(home).join(".agents");
        if candidate.is_dir() {
            return candidate;
        }
    }
    PathBuf::from(".")
}

fn resolve_gemini_md(cfg: &Config) -> Result<Option<PathBuf>, String> {
    if cfg.no_gemini {
        return Ok(None);
    }
    if let Some(ref p) = cfg.gemini_md {
        if !p.is_file() {
            return Err(format!("--gemini-md file does not exist: {}", p.display()));
        }
        return Ok(Some(p.clone()));
    }
    if let Some(home) = env::var_os("HOME")
        && !home.is_empty()
    {
        let candidate = PathBuf::from(home).join(".gemini/GEMINI.md");
        if candidate.is_file() {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

fn is_path_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b'-')
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/')
}

fn has_parent_traversal(rel: &str) -> bool {
    rel.split('/')
        .any(|seg| seg.is_empty() || seg == "." || seg == "..")
}

/// Extracts normalized relative paths beneath `references/` (e.g. `secrets.md`, `model-registry/README.md`).
fn extract_reference_paths(text: &str) -> BTreeSet<String> {
    let prefix = "references/";
    let bytes = text.as_bytes();
    let mut out = BTreeSet::new();
    let mut pos = 0;

    while let Some(rel_idx) = text[pos..].find(prefix) {
        let start = pos + rel_idx;
        let boundary_ok = start == 0 || {
            let prev = bytes[start - 1];
            !(prev.is_ascii_alphanumeric() || prev == b'_' || prev == b'-')
        };

        let after_prefix = start + prefix.len();
        if boundary_ok {
            let mut end = after_prefix;
            while end < bytes.len() && is_path_char(bytes[end]) {
                end += 1;
            }
            let raw_rel = text[after_prefix..end].trim_end_matches('.');
            if raw_rel.ends_with(".md") && !has_parent_traversal(raw_rel) {
                out.insert(raw_rel.to_string());
            }
        }
        pos = after_prefix;
    }

    out
}

/// Detects bare `<name>.md` mentions in `AGENTS.md` that refer to top-level `references/*.md` without `references/`.
fn extract_bare_reference_names(text: &str, known_top_refs: &BTreeSet<String>) -> BTreeSet<String> {
    let bytes = text.as_bytes();
    let mut bare = BTreeSet::new();

    for name in known_top_refs {
        let mut offset = 0;
        let mut has_bare_occurrence = false;
        while let Some(rel) = text[offset..].find(name.as_str()) {
            let start = offset + rel;
            let end = start + name.len();
            let before_ok = start == 0 || !is_ident_char(bytes[start - 1]);
            let after_ok = end == bytes.len() || !is_ident_char(bytes[end]);
            if before_ok && after_ok {
                has_bare_occurrence = true;
                break;
            }
            offset = end;
        }
        if has_bare_occurrence {
            bare.insert(name.clone());
        }
    }

    bare
}

fn collect_monitored_references(
    agents_home: &Path,
) -> io::Result<(BTreeSet<String>, BTreeSet<String>)> {
    let ref_dir = agents_home.join("references");
    let mut monitored = BTreeSet::new();
    let mut top_level = BTreeSet::new();

    if !ref_dir.is_dir() {
        return Ok((monitored, top_level));
    }

    for entry in fs::read_dir(&ref_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file()
            && let Some(name) = path.file_name().and_then(|n| n.to_str())
            && name.ends_with(".md")
        {
            monitored.insert(name.to_string());
            top_level.insert(name.to_string());
        }
    }

    let model_reg_readme = ref_dir.join("model-registry").join("README.md");
    if model_reg_readme.is_file() {
        monitored.insert("model-registry/README.md".to_string());
    }

    Ok((monitored, top_level))
}

fn count_skills(agents_home: &Path) -> usize {
    let skills_dir = agents_home.join("skills");
    let Ok(entries) = fs::read_dir(skills_dir) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            let p = entry.path();
            p.is_dir() && p.join("SKILL.md").is_file()
        })
        .count()
}

fn run_checks(cfg: &Config) -> Result<CheckReport, String> {
    let mut report = CheckReport::default();
    let agents_home = resolve_agents_home(cfg);
    let agents_md_path = agents_home.join("AGENTS.md");

    let agents_text = fs::read_to_string(&agents_md_path)
        .map_err(|e| format!("failed reading {}: {e}", agents_md_path.display()))?;

    let chars = agents_text.chars().count();
    let lines = agents_text.lines().count();
    let est_tokens = ((chars as f64) * 1.2).round() as usize;

    if chars > cfg.max_chars {
        report.errors.push(format!(
            "NG [BUDGET] AGENTS.md: {chars} chars (~{est_tokens} tokens) > max {} chars",
            cfg.max_chars
        ));
    } else {
        report.infos.push(format!(
            "OK [BUDGET] AGENTS.md: {lines} lines, {chars}/{} chars (~{est_tokens} tokens)",
            cfg.max_chars
        ));
    }

    if lines > cfg.warn_lines {
        let msg = format!("AGENTS.md: {lines} lines > target {} lines", cfg.warn_lines);
        if cfg.strict_lines {
            report.errors.push(format!("NG [LINES] {msg}"));
        } else {
            report.warnings.push(format!("WARN [LINES] {msg}"));
        }
    }

    let (monitored_refs, top_level_refs) = collect_monitored_references(&agents_home)
        .map_err(|e| format!("failed scanning references/: {e}"))?;
    let ref_dir = agents_home.join("references");
    let agents_links = extract_reference_paths(&agents_text);

    for rel in &agents_links {
        if !ref_dir.join(rel).is_file() {
            report
                .errors
                .push(format!("NG [BROKEN] AGENTS.md -> references/{rel}"));
        }
    }

    for bare in extract_bare_reference_names(&agents_text, &top_level_refs) {
        report.warnings.push(format!(
            "WARN [STYLE] AGENTS.md mentions bare `{bare}` without `references/` prefix"
        ));
    }

    let mut top_contents: BTreeMap<String, String> = BTreeMap::new();
    for top in &top_level_refs {
        if let Ok(content) = fs::read_to_string(ref_dir.join(top)) {
            top_contents.insert(top.clone(), content);
        }
    }

    let mut direct_hits = 0usize;
    for rel in &monitored_refs {
        if agents_links.contains(rel) {
            direct_hits += 1;
            continue;
        }
        let referrers: Vec<&str> = top_contents
            .iter()
            .filter(|(other, content)| {
                other.as_str() != rel.as_str() && content.contains(rel.as_str())
            })
            .map(|(other, _)| other.as_str())
            .collect();
        if referrers.is_empty() {
            report.errors.push(format!(
                "NG [ORPHAN] references/{rel} (not linked from AGENTS.md)"
            ));
        } else {
            report.errors.push(format!(
                "NG [NESTED-ONLY] references/{rel} (referenced only from: {})",
                referrers.join(", ")
            ));
        }
    }

    if report.errors.iter().all(|e| {
        !e.contains("[ORPHAN]") && !e.contains("[NESTED-ONLY]") && !e.contains("[BROKEN] AGENTS.md")
    }) {
        report.infos.push(format!(
            "OK [ROUTES] AGENTS.md: {direct_hits}/{} monitored references reachable in 1 hop",
            monitored_refs.len()
        ));
    }

    if let Some(gemini_path) = resolve_gemini_md(cfg)? {
        let gemini_text = fs::read_to_string(&gemini_path)
            .map_err(|e| format!("failed reading {}: {e}", gemini_path.display()))?;
        let gemini_ref_links = extract_reference_paths(&gemini_text);
        let mut gemini_broken = 0usize;

        if gemini_text.contains("~/.agents/AGENTS.md") && !agents_md_path.is_file() {
            report
                .errors
                .push("NG [BROKEN] GEMINI.md -> ~/.agents/AGENTS.md".to_string());
            gemini_broken += 1;
        }
        for rel in &gemini_ref_links {
            if !ref_dir.join(rel).is_file() {
                report
                    .errors
                    .push(format!("NG [BROKEN] GEMINI.md -> references/{rel}"));
                gemini_broken += 1;
            }
        }
        if gemini_broken == 0 {
            report.infos.push(format!(
                "OK [GEMINI] {}: {} reference link(s) valid",
                gemini_path.display(),
                gemini_ref_links.len()
            ));
        }
    }

    let skill_count = count_skills(&agents_home);
    if skill_count > SKILL_BUDGET_HINT_THRESHOLD {
        report.infos.push(format!(
            "INFO [SKILLS] skills={skill_count} (>{SKILL_BUDGET_HINT_THRESHOLD}; consider pruning unused skills to avoid context-budget exclusions)"
        ));
    } else {
        report
            .infos
            .push(format!("INFO [SKILLS] skills={skill_count}"));
    }

    Ok(report)
}

fn main() {
    let cfg = match parse_args(env::args().skip(1)) {
        Ok(c) => c,
        Err(msg) => {
            eprintln!("check-routes error: {msg}");
            std::process::exit(2);
        }
    };
    if cfg.show_help {
        print_help();
        return;
    }

    let report = match run_checks(&cfg) {
        Ok(r) => r,
        Err(msg) => {
            eprintln!("check-routes error: {msg}");
            std::process::exit(2);
        }
    };

    for info in &report.infos {
        println!("{info}");
    }
    for warn in &report.warnings {
        println!("{warn}");
    }
    for err in &report.errors {
        println!("{err}");
    }

    if !report.ok() {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos();
            let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = env::temp_dir().join(format!(
                "check-routes-test-{label}-{}-{nanos}-{seq}",
                std::process::id()
            ));
            fs::create_dir_all(dir.join("references")).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn write(&self, rel: &str, content: &str) {
            let target = self.0.join(rel);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(target, content).unwrap();
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn clean_repo_passes_all_checks() {
        let tmp = TempDir::new("clean");
        tmp.write(
            "AGENTS.md",
            "# Core\n- Use `references/secrets.md`\n- See `~/.agents/references/model-registry/README.md`\n",
        );
        tmp.write("references/secrets.md", "# Secrets\n");
        tmp.write("references/model-registry/README.md", "# Models\n");
        tmp.write(
            "GEMINI.md",
            "Read `~/.agents/AGENTS.md` and `~/.agents/references/secrets.md`.\n",
        );

        let cfg = Config {
            agents_home: Some(tmp.path().to_path_buf()),
            gemini_md: Some(tmp.path().join("GEMINI.md")),
            strict_lines: true,
            ..Config::default()
        };
        let report = run_checks(&cfg).unwrap();
        assert!(
            report.ok(),
            "expected pass, got errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "got warnings: {:?}",
            report.warnings
        );
    }

    #[test]
    fn detects_orphan_and_nested_only_references() {
        let tmp = TempDir::new("orphan-nested");
        tmp.write("AGENTS.md", "# Core\n- Read `references/entry.md`.\n");
        tmp.write("references/entry.md", "See `references/nested.md`.\n");
        tmp.write("references/nested.md", "# Nested only\n");
        tmp.write("references/orphan.md", "# Unreferenced\n");

        let cfg = Config {
            agents_home: Some(tmp.path().to_path_buf()),
            no_gemini: true,
            ..Config::default()
        };
        let report = run_checks(&cfg).unwrap();
        assert!(!report.ok());
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.contains("NG [ORPHAN] references/orphan.md")),
            "missing ORPHAN error in {:?}",
            report.errors
        );
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.contains("NG [NESTED-ONLY] references/nested.md")
                    && e.contains("entry.md")),
            "missing NESTED-ONLY error in {:?}",
            report.errors
        );
    }

    #[test]
    fn detects_broken_links_in_agents_and_gemini() {
        let tmp = TempDir::new("broken");
        tmp.write("AGENTS.md", "# Core\n- Missing `references/missing-a.md`\n");
        tmp.write("GEMINI.md", "Check `~/.agents/references/missing-g.md`.\n");

        let cfg = Config {
            agents_home: Some(tmp.path().to_path_buf()),
            gemini_md: Some(tmp.path().join("GEMINI.md")),
            ..Config::default()
        };
        let report = run_checks(&cfg).unwrap();
        assert!(!report.ok());
        assert!(
            report
                .errors
                .iter()
                .any(|e| e == "NG [BROKEN] AGENTS.md -> references/missing-a.md"),
            "missing broken AGENTS link in {:?}",
            report.errors
        );
        assert!(
            report
                .errors
                .iter()
                .any(|e| e == "NG [BROKEN] GEMINI.md -> references/missing-g.md"),
            "missing broken GEMINI link in {:?}",
            report.errors
        );
    }

    #[test]
    fn enforces_char_budget_and_line_warning_mode() {
        let tmp = TempDir::new("budget");
        let lines_only = (0..5)
            .map(|i| format!("- line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        tmp.write("AGENTS.md", &lines_only);

        let warn_cfg = Config {
            agents_home: Some(tmp.path().to_path_buf()),
            no_gemini: true,
            max_chars: 200,
            warn_lines: 3,
            strict_lines: false,
            ..Config::default()
        };
        let warn_rep = run_checks(&warn_cfg).unwrap();
        assert!(
            warn_rep.ok(),
            "line over threshold without strict_lines should pass"
        );
        assert!(warn_rep.warnings.iter().any(|w| w.contains("WARN [LINES]")));

        let strict_cfg = Config {
            strict_lines: true,
            ..warn_cfg
        };
        let strict_rep = run_checks(&strict_cfg).unwrap();
        assert!(!strict_rep.ok(), "strict_lines should fail");
        assert!(strict_rep.errors.iter().any(|e| e.contains("NG [LINES]")));

        let char_cfg = Config {
            agents_home: Some(tmp.path().to_path_buf()),
            no_gemini: true,
            max_chars: 10,
            warn_lines: 100,
            ..Config::default()
        };
        let char_rep = run_checks(&char_cfg).unwrap();
        assert!(!char_rep.ok());
        assert!(char_rep.errors.iter().any(|e| e.contains("NG [BUDGET]")));
    }
}
