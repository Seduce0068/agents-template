#!/usr/bin/env rust-script
//! スキルディレクトリの健全性・重複・リンク整合性チェック（std-only, edition 2024）。
//!
//! 検査内容:
//! 1. `skills/<name>/SKILL.md` の存在、YAML frontmatter、`name` 一致、`description` 必須
//! 2. `skills/<name>/SKILL.md` 内の相対 Markdown リンク切れ（コードフェンス・インラインコード外）
//! 3. `skills/`・`skills-azure/`・`skills-archive/` 間の重複スキル数と内容乖離の監査
//!    (`--max-overlap N` で増加防止のラチェット、`--strict-dups` で重複0強制)
//!
//! 使い方:
//!   rustc --edition 2024 .github/scripts/check-skills.rs -o /tmp/check-skills
//!   /tmp/check-skills --agents-home . --max-overlap 22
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
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Default)]
struct Config {
    agents_home: PathBuf,
    max_overlap: Option<usize>,
    strict_dups: bool,
}

#[derive(Debug, Default)]
struct AuditReport {
    skill_count: usize,
    frontmatter_errors: Vec<String>,
    broken_links: Vec<String>,
    overlap_azure: BTreeMap<String, bool>, // name -> SKILL.md identical to skills/
    overlap_archive: BTreeMap<String, bool>, // name -> SKILL.md identical to skills/
    three_way: Vec<String>,
    unique_overlaps: BTreeSet<String>,
}

fn parse_args<I>(args: I) -> Result<Config, String>
where
    I: IntoIterator<Item = String>,
{
    let mut cfg = Config {
        agents_home: PathBuf::from("."),
        max_overlap: None,
        strict_dups: false,
    };
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--agents-home" => {
                let val = it
                    .next()
                    .ok_or_else(|| "missing value for --agents-home".to_string())?;
                cfg.agents_home = PathBuf::from(val);
            }
            "--max-overlap" => {
                let val = it
                    .next()
                    .ok_or_else(|| "missing value for --max-overlap".to_string())?;
                let parsed: usize = val
                    .parse()
                    .map_err(|_| format!("invalid --max-overlap value: {val}"))?;
                cfg.max_overlap = Some(parsed);
            }
            "--strict-dups" => {
                cfg.strict_dups = true;
            }
            "-h" | "--help" => {
                return Err(
                    "Usage: check-skills [--agents-home <dir>] [--max-overlap <n>] [--strict-dups]"
                        .to_string(),
                );
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(cfg)
}

fn list_skill_dirs(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Ok(rd) = fs::read_dir(dir) else {
        return out;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Ok(name) = entry.file_name().into_string() {
                if !name.starts_with('.') {
                    out.insert(name);
                }
            }
        }
    }
    out
}

fn extract_frontmatter(text: &str) -> Option<&str> {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))?;
    let mut offset = 0usize;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed == "---" {
            return Some(&rest[..offset]);
        }
        offset += line.len();
    }
    if rest[offset..].trim_end_matches(['\r', '\n']) == "---" {
        return Some(&rest[..offset]);
    }
    None
}

fn frontmatter_name(fm: &str) -> Option<String> {
    for line in fm.lines() {
        let Some(rest) = line.strip_prefix("name:") else {
            continue;
        };
        let rest = rest.trim().trim_matches(['\'', '"']);
        if !rest.is_empty() {
            return Some(rest.to_string());
        }
    }
    None
}

fn has_description(fm: &str) -> bool {
    let lines: Vec<&str> = fm.lines().collect();
    for (idx, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("description:") else {
            continue;
        };
        let val = rest.trim();
        if matches!(val, ">" | ">-" | ">+" | "|" | "|-" | "|+") {
            return lines
                .get(idx + 1)
                .map(|next| {
                    (next.starts_with(' ') || next.starts_with('\t')) && !next.trim().is_empty()
                })
                .unwrap_or(false);
        }
        return !val.is_empty();
    }
    false
}

fn extract_markdown_links(text: &str) -> Vec<(usize, String)> {
    let mut links = Vec::new();
    let mut in_fence = false;
    let mut fence_char = '`';

    for (line_idx, raw_line) in text.lines().enumerate() {
        let trimmed = raw_line.trim_start();
        if let Some(first) = trimmed.chars().next() {
            if (first == '`' || first == '~') && trimmed.chars().take(3).all(|c| c == first) {
                if !in_fence {
                    in_fence = true;
                    fence_char = first;
                } else if fence_char == first {
                    in_fence = false;
                }
                continue;
            }
        }
        if in_fence {
            continue;
        }

        let mut clean = String::with_capacity(raw_line.len());
        let mut in_code = false;
        for ch in raw_line.chars() {
            if ch == '`' {
                in_code = !in_code;
                continue;
            }
            if !in_code {
                clean.push(ch);
            }
        }

        let bytes = clean.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'[' {
                if let Some(close_rel) = clean[i + 1..].find("](") {
                    let target_start = i + 1 + close_rel + 2;
                    if let Some(paren_rel) = clean[target_start..].find(')') {
                        let raw_target = clean[target_start..target_start + paren_rel].trim();
                        if !raw_target.is_empty() {
                            links.push((line_idx + 1, raw_target.to_string()));
                        }
                        i = target_start + paren_rel + 1;
                        continue;
                    }
                }
            }
            i += 1;
        }
    }
    links
}

fn is_external_or_anchor(target: &str) -> bool {
    target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with("mailto:")
        || target.starts_with('#')
        || target.starts_with('/')
        || target.starts_with('~')
}

fn audit_repo(agents_home: &Path) -> AuditReport {
    let mut report = AuditReport::default();
    let skills_root = agents_home.join("skills");
    let azure_root = agents_home.join("skills-azure");
    let archive_root = agents_home.join("skills-archive");

    let skills = list_skill_dirs(&skills_root);
    let azure = list_skill_dirs(&azure_root);
    let archive = list_skill_dirs(&archive_root);
    report.skill_count = skills.len();

    for name in &skills {
        let skill_dir = skills_root.join(name);
        let skill_md = skill_dir.join("SKILL.md");
        let Ok(text) = fs::read_to_string(&skill_md) else {
            report
                .frontmatter_errors
                .push(format!("skills/{name}/SKILL.md: missing or unreadable"));
            continue;
        };

        let Some(fm) = extract_frontmatter(&text) else {
            report
                .frontmatter_errors
                .push(format!("skills/{name}/SKILL.md: missing YAML frontmatter"));
            continue;
        };

        match frontmatter_name(fm) {
            None => report
                .frontmatter_errors
                .push(format!("skills/{name}/SKILL.md: missing frontmatter name")),
            Some(found) if &found != name => report.frontmatter_errors.push(format!(
                "skills/{name}/SKILL.md: frontmatter name '{found}' != directory '{name}'"
            )),
            Some(_) => {}
        }

        if !has_description(fm) {
            report.frontmatter_errors.push(format!(
                "skills/{name}/SKILL.md: missing frontmatter description"
            ));
        }

        for (line_no, raw_target) in extract_markdown_links(&text) {
            let target_no_title = raw_target
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches(['<', '>']);
            if target_no_title.is_empty() || is_external_or_anchor(target_no_title) {
                continue;
            }
            let path_part = target_no_title.split(['#', '?']).next().unwrap_or("");
            if path_part.is_empty() {
                continue;
            }
            let resolved = skill_dir.join(path_part);
            if !resolved.exists() {
                report.broken_links.push(format!(
                    "skills/{name}/SKILL.md:{line_no}: broken link '{raw_target}'"
                ));
            }
        }
    }

    for name in skills.intersection(&azure) {
        let c1 = fs::read(skills_root.join(name).join("SKILL.md")).ok();
        let c2 = fs::read(azure_root.join(name).join("SKILL.md")).ok();
        report
            .overlap_azure
            .insert(name.clone(), c1.is_some() && c1 == c2);
        report.unique_overlaps.insert(name.clone());
    }

    for name in skills.intersection(&archive) {
        let c1 = fs::read(skills_root.join(name).join("SKILL.md")).ok();
        let c3 = fs::read(archive_root.join(name).join("SKILL.md")).ok();
        report
            .overlap_archive
            .insert(name.clone(), c1.is_some() && c1 == c3);
        report.unique_overlaps.insert(name.clone());
    }

    for name in &report.unique_overlaps {
        if azure.contains(name) && archive.contains(name) {
            report.three_way.push(name.clone());
        }
    }

    report
}

fn main() -> ExitCode {
    let cfg = match parse_args(env::args().skip(1)) {
        Ok(c) => c,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };

    let report = audit_repo(&cfg.agents_home);
    let mut failed = false;

    if report.frontmatter_errors.is_empty() {
        println!(
            "OK [FRONTMATTER] {}/{} skills valid",
            report.skill_count, report.skill_count
        );
    } else {
        failed = true;
        println!(
            "NG [FRONTMATTER] {} error(s) across {} skills:",
            report.frontmatter_errors.len(),
            report.skill_count
        );
        for err in &report.frontmatter_errors {
            println!("  - {err}");
        }
    }

    if report.broken_links.is_empty() {
        println!("OK [LINKS] 0 broken relative links in skills/*/SKILL.md");
    } else {
        failed = true;
        println!(
            "NG [LINKS] {} broken relative link(s):",
            report.broken_links.len()
        );
        for err in &report.broken_links {
            println!("  - {err}");
        }
    }

    let azure_div = report.overlap_azure.values().filter(|&&eq| !eq).count();
    let archive_div = report.overlap_archive.values().filter(|&&eq| !eq).count();
    let unique_count = report.unique_overlaps.len();

    let limit = if cfg.strict_dups {
        Some(0)
    } else {
        cfg.max_overlap
    };

    if unique_count == 0 {
        println!(
            "OK [OVERLAP] 0 overlapping skills across skills/, skills-azure/, skills-archive/"
        );
    } else if let Some(max_allowed) = limit {
        if unique_count > max_allowed {
            failed = true;
            println!(
                "NG [OVERLAP] {unique_count} overlapping skills exceed --max-overlap {max_allowed} (skills-azure={}, diverged={azure_div}; skills-archive={}, diverged={archive_div}; 3-way={})",
                report.overlap_azure.len(),
                report.overlap_archive.len(),
                report.three_way.len()
            );
        } else {
            println!(
                "WARN [OVERLAP] {unique_count}/{max_allowed} overlapping skills within ratchet (skills-azure={}, diverged={azure_div}; skills-archive={}, diverged={archive_div}; 3-way={})",
                report.overlap_azure.len(),
                report.overlap_archive.len(),
                report.three_way.len()
            );
        }
    } else {
        println!(
            "WARN [OVERLAP] {unique_count} overlapping skills (skills-azure={}, diverged={azure_div}; skills-archive={}, diverged={archive_div}; 3-way={})",
            report.overlap_azure.len(),
            report.overlap_archive.len(),
            report.three_way.len()
        );
    }

    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!(
            "check-skills-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    #[test]
    fn valid_skill_and_links_pass() {
        let root = make_temp_dir("valid");
        write(
            &root.join("skills/alpha/SKILL.md"),
            "---\nname: alpha\ndescription: >-\n  Multi-line description.\n---\nSee [guide](refs/guide.md) and [web](https://example.com).\n```md\n[ignored](missing.md)\n```\nInline `[also-ignored](nope.md)`.\n",
        );
        write(&root.join("skills/alpha/refs/guide.md"), "# Guide\n");

        let report = audit_repo(&root);
        assert_eq!(report.skill_count, 1);
        assert!(report.frontmatter_errors.is_empty());
        assert!(report.broken_links.is_empty());
        assert!(report.unique_overlaps.is_empty());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_frontmatter_and_broken_link_errors() {
        let root = make_temp_dir("errors");
        write(
            &root.join("skills/bad-name/SKILL.md"),
            "---\nname: wrong\ndescription: ok\n---\n[broken](does-not-exist.md)\n",
        );
        write(&root.join("skills/no-fm/SKILL.md"), "# No frontmatter\n");
        write(
            &root.join("skills/no-desc/SKILL.md"),
            "---\nname: no-desc\n---\nBody\n",
        );

        let report = audit_repo(&root);
        assert_eq!(report.frontmatter_errors.len(), 3);
        assert_eq!(report.broken_links.len(), 1);
        assert!(report.broken_links[0].contains("does-not-exist.md"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_two_way_and_three_way_overlaps_and_divergence() {
        let root = make_temp_dir("overlaps");
        let base = "---\nname: azure-demo\ndescription: demo\n---\nBody v1\n";
        let diverged = "---\nname: azure-demo\ndescription: demo\n---\nBody v2\n";

        write(&root.join("skills/azure-demo/SKILL.md"), base);
        write(&root.join("skills-azure/azure-demo/SKILL.md"), diverged);
        write(&root.join("skills-archive/azure-demo/SKILL.md"), base);

        let report = audit_repo(&root);
        assert_eq!(report.unique_overlaps.len(), 1);
        assert_eq!(report.three_way, vec!["azure-demo".to_string()]);
        assert_eq!(report.overlap_azure.get("azure-demo"), Some(&false));
        assert_eq!(report.overlap_archive.get("azure-demo"), Some(&true));

        let _ = fs::remove_dir_all(&root);
    }
}
