#!/usr/bin/env rust-script
//! エージェント設定の健全性チェック。正本（~/.agents）と各ハーネスの実ファイルの
//! ドリフトを検出する。読み取り専用で、ファイルは変更しない。
//!
//! 使い方: ~/.agents/bin/check.rs [--quiet] [--routes-only] [--drift-only]
//!   --routes-only: bin/check-routes.rs（導線・サイズ上限・オーバーレイ契約検査）のみ実行
//!   --drift-only:  ハーネス間ドリフト検査のみ実行
//!
//! ```cargo
//! [package]
//! edition = "2024"
//! [dependencies]
//! serde_json = "1"
//! ```

#![forbid(unsafe_code)]
#![deny(warnings)]

use serde_json::Value;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn home() -> PathBuf {
    env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .or_else(|| env::var_os("USERPROFILE").filter(|v| !v.is_empty()))
        .map(PathBuf::from)
        .unwrap_or_default()
}

struct Reporter {
    quiet: bool,
    failed: bool,
}

impl Reporter {
    fn say(&self, line: &str) {
        if !self.quiet {
            println!("{line}");
        }
    }

    fn fail(&mut self) {
        self.failed = true;
    }
}

/// Run a command and return (success, combined output).
fn run(program: &str, args: &[String], cwd: Option<&Path>) -> (bool, String) {
    let mut cmd = Command::new(program);
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    match cmd.output() {
        Ok(out) => {
            let mut text = String::from_utf8_lossy(&out.stdout).to_string();
            text.push_str(&String::from_utf8_lossy(&out.stderr));
            (out.status.success(), text)
        }
        Err(err) => (false, format!("{program}: {err}")),
    }
}

fn last_line(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .last()
        .unwrap_or("")
        .to_string()
}

fn is_executable(meta: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

fn which(program: &str) -> bool {
    env::var_os("PATH")
        .map(|paths| {
            env::split_paths(&paths).any(|dir| {
                let candidate = dir.join(program);
                fs::metadata(&candidate)
                    .map(|m| is_executable(&m))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

fn indent(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| format!("       {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn check_skills(agents_home: &Path) -> bool {
    let root = agents_home.join("skills");
    let mut names: Vec<String> = match fs::read_dir(&root) {
        Ok(entries) => entries
            .flatten()
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect(),
        Err(_) => Vec::new(),
    };
    names.sort();
    let mut bad: Vec<(String, String)> = Vec::new();
    for name in &names {
        let path = root.join(name).join("SKILL.md");
        let Ok(text) = fs::read_to_string(&path) else {
            bad.push((name.clone(), "SKILL.md なし".to_string()));
            continue;
        };
        let head: String = text.chars().take(4000).collect();
        let Some(fm) = frontmatter(&head) else {
            bad.push((name.clone(), "frontmatter なし".to_string()));
            continue;
        };
        match frontmatter_name(&fm) {
            None => bad.push((name.clone(), "name なし".to_string())),
            Some(found) if &found != name => {
                bad.push((name.clone(), format!("name 不一致: {found}")));
            }
            Some(_) => {}
        }
        if !has_description(&fm) {
            bad.push((name.clone(), "description なし".to_string()));
        }
    }
    println!("  {} スキル / 不正 {}", names.len(), bad.len());
    for (name, why) in &bad {
        println!("  NG   {name}: {why}");
    }
    bad.is_empty()
}

fn frontmatter(head: &str) -> Option<String> {
    let rest = head.strip_prefix("---\n").or_else(|| head.strip_prefix("---\r\n"))?;
    let end = rest.find("\n---")?;
    Some(rest[..end].to_string())
}

fn frontmatter_name(fm: &str) -> Option<String> {
    for line in fm.lines() {
        let Some(rest) = line.strip_prefix("name:") else {
            continue;
        };
        let rest = rest.trim_start().trim_start_matches(['\'', '"']);
        let name: String = rest
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != '\'' && *c != '"')
            .collect();
        return Some(name);
    }
    None
}

fn has_description(fm: &str) -> bool {
    if fm.contains("description: >-") {
        return true;
    }
    fm.lines().any(|line| {
        line.strip_prefix("description:")
            .map(|rest| !rest.trim().is_empty())
            .unwrap_or(false)
    })
}

fn check_skill_lock(agents_home: &Path) -> bool {
    let path = agents_home.join(".skill-lock.json");
    let Ok(text) = fs::read_to_string(&path) else {
        return true;
    };
    let Ok(doc) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    let home = home();
    let mut bad = 0;
    if let Some(skills) = doc.get("skills").and_then(|v| v.as_object()) {
        for (name, meta) in skills {
            let Some(skill_path) = meta.get("skillPath").and_then(|v| v.as_str()) else {
                continue;
            };
            let mut candidates: Vec<PathBuf> = if Path::new(skill_path).is_absolute() {
                vec![PathBuf::from(skill_path)]
            } else {
                vec![agents_home.join(skill_path), home.join(skill_path)]
            };
            // skills CLI の GitHub 由来エントリは skillPath が取得元リポジトリ内の
            // パスになる。インストール済みの実体も候補に含めて誤検知を防ぐ。
            candidates.push(agents_home.join("skills").join(name).join("SKILL.md"));
            if !candidates.iter().any(|c| c.exists()) {
                eprintln!("  NG   {name}: {skill_path}");
                bad += 1;
            }
        }
    }
    if bad == 0 {
        println!("  OK   skillPath すべて存在");
        true
    } else {
        println!("  NG   skillPath 欠落あり");
        false
    }
}

const HARNESS_INVARIANTS: &[&str] = &[
    "PR 自己承認・自己マージ禁止",
    "hub.get_state",
    "hub.memory_search",
    "memory-mcp-meta",
    "policy-guard",
    "hub-sync",
    "Policy_discussion_casualconversation",
    "agent-hub/memory/",
    "references/knowledge-management.md",
    "事象 → 根本原因 → 回避策・判断",
];

fn check_harness_drift(agents_home: &Path, reporter: &mut Reporter) {
    let agents_md_path = agents_home.join("AGENTS.md");
    let gemini_src_path = agents_home.join("harness/agy/GEMINI.md");

    let agents_md = match fs::read_to_string(&agents_md_path) {
        Ok(s) => s,
        Err(err) => {
            reporter.say(&format!("  NG   AGENTS.md 読込失敗: {err}"));
            reporter.fail();
            return;
        }
    };
    let gemini_src = match fs::read_to_string(&gemini_src_path) {
        Ok(s) => s,
        Err(err) => {
            reporter.say(&format!("  NG   harness/agy/GEMINI.md 読込失敗: {err}"));
            reporter.fail();
            return;
        }
    };

    let contains_invariant = |text: &str, marker: &str| {
        text.contains(marker)
            || (marker == "Policy_discussion_casualconversation"
                && text.contains("<private-notes-repo>"))
    };

    let missing_agents: Vec<&str> = HARNESS_INVARIANTS
        .iter()
        .copied()
        .filter(|m| !contains_invariant(&agents_md, m))
        .collect();
    let missing_gemini: Vec<&str> = HARNESS_INVARIANTS
        .iter()
        .copied()
        .filter(|m| !contains_invariant(&gemini_src, m))
        .collect();

    if missing_agents.is_empty() && missing_gemini.is_empty() {
        reporter.say(&format!(
            "  OK   AGENTS.md <-> harness/agy/GEMINI.md 不変条件一致（{} 項目）",
            HARNESS_INVARIANTS.len()
        ));
    } else {
        if !missing_agents.is_empty() {
            reporter.say(&format!(
                "  NG   AGENTS.md に不変条件が欠落: {}",
                missing_agents.join(", ")
            ));
        }
        if !missing_gemini.is_empty() {
            reporter.say(&format!(
                "  NG   harness/agy/GEMINI.md に不変条件が欠落: {}",
                missing_gemini.join(", ")
            ));
        }
        reporter.fail();
    }

    let gemini_home_md = home().join(".gemini/GEMINI.md");
    if gemini_home_md.exists() {
        let same_target = fs::canonicalize(&gemini_home_md)
            .ok()
            .zip(fs::canonicalize(&gemini_src_path).ok())
            .map(|(a, b)| a == b)
            .unwrap_or(false);
        let same_content = fs::read_to_string(&gemini_home_md)
            .map(|s| s == gemini_src)
            .unwrap_or(false);
        if same_target || same_content {
            reporter.say("  OK   ~/.gemini/GEMINI.md が正本と一致");
        } else {
            reporter.say("  NG   ~/.gemini/GEMINI.md が harness/agy/GEMINI.md とドリフトしています");
            reporter.fail();
        }
    } else {
        reporter.say("  SKIP ~/.gemini/GEMINI.md 未配置");
    }

    let opencode_md = home().join(".config/opencode/AGENTS.md");
    if opencode_md.is_file() {
        match fs::read_to_string(&opencode_md) {
            Ok(text) if text.contains("~/.agents/AGENTS.md") => {
                reporter.say("  OK   ~/.config/opencode/AGENTS.md が正本を参照");
            }
            Ok(_) => {
                reporter.say("  NG   ~/.config/opencode/AGENTS.md に正本 (~/.agents/AGENTS.md) 参照がありません");
                reporter.fail();
            }
            Err(err) => {
                reporter.say(&format!("  NG   ~/.config/opencode/AGENTS.md 読込失敗: {err}"));
                reporter.fail();
            }
        }
    } else {
        reporter.say("  SKIP ~/.config/opencode/AGENTS.md 未配置");
    }

    let muse_md = env::var("MUSE_AGENTS_MD")
        .ok()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join("muse-hub/AGENTS.md"));
    if muse_md.is_file() {
        match fs::read_to_string(&muse_md) {
            Ok(text)
                if text.contains("hub.get_state")
                    || text.contains("Pc Gw")
                    || text.contains("agent-hub") =>
            {
                reporter.say(&format!("  OK   {} が PC Hub を参照", muse_md.display()));
            }
            Ok(_) => {
                reporter.say(&format!(
                    "  NG   {} に PC Hub 参照（hub.get_state / Pc Gw / agent-hub）がありません",
                    muse_md.display()
                ));
                reporter.fail();
            }
            Err(err) => {
                reporter.say(&format!("  NG   {} 読込失敗: {err}", muse_md.display()));
                reporter.fail();
            }
        }
    } else {
        reporter.say("  SKIP Muse AGENTS.md 未配置");
    }
}

fn main() -> ExitCode {
    let agents_home = env::var("DSH_AGENTS_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join(".agents"));
    let mut quiet = false;
    let mut routes_only = false;
    let mut drift_only = false;
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--quiet" => quiet = true,
            "--routes-only" => routes_only = true,
            "--drift-only" => drift_only = true,
            other => {
                eprintln!("usage: check.rs [--quiet] [--routes-only] [--drift-only] (got `{other}`)");
                return ExitCode::from(2);
            }
        }
    }
    let mut reporter = Reporter {
        quiet,
        failed: false,
    };
    let agents_display = agents_home.display().to_string();

    if !routes_only && !drift_only {
        reporter.say("=== 1. 正本ファイルの存在 ===");
        for file in ["AGENTS.md", "mcp.json", "agents", "bin/agents-sync.rs", "bin/mcp-sync.rs"] {
            if agents_home.join(file).exists() {
                reporter.say(&format!("  OK   {file}"));
            } else {
                reporter.say(&format!("  NG   {file}（正本がありません）"));
                reporter.fail();
            }
        }

        reporter.say("\n=== 2. スキル形式（ディレクトリ名 = frontmatter name / description 必須） ===");
        if !check_skills(&agents_home) {
            reporter.fail();
        }

        reporter.say("\n=== 3. サブエージェント定義の同期 ===");
        let sync = agents_home.join("bin/agents-sync.rs");
        let (ok, out) = run(
            "rust-script",
            &[sync.display().to_string(), "--check".to_string()],
            None,
        );
        if ok {
            reporter.say(&format!("  OK   {}", last_line(&out)));
        } else {
            reporter.say("  NG   ドリフトがあります:");
            reporter.say(&indent(&out));
            reporter.fail();
        }

        reporter.say("\n=== 4. DSH ホームのプリセット適用状態 ===");
        let (ok, out) = run(
            "rust-script",
            &[sync.display().to_string(), "--check-dsh".to_string()],
            None,
        );
        if ok {
            reporter.say(&format!("  OK   {}", last_line(&out)));
        } else {
            reporter.say("  NG   未適用または不一致:");
            let filtered: Vec<&str> = out
                .lines()
                .filter(|l| {
                    ["OK", "drift", "未適用", "agents-sync"]
                        .iter()
                        .any(|p| l.starts_with(p))
                })
                .collect();
            reporter.say(&indent(&filtered.join("\n")));
            reporter.fail();
        }

        let mcp_sync = agents_home.join("bin/mcp-sync.rs");
        reporter.say("\n=== 5. MCP 単一ソースの同期（opencode） ===");
        let (ok, out) = run(
            "rust-script",
            &[mcp_sync.display().to_string(), "--check".to_string()],
            None,
        );
        if ok {
            reporter.say(&format!("  OK   {}", last_line(&out)));
        } else {
            reporter.say("  NG   ドリフトがあります:");
            let filtered: Vec<&str> = out
                .lines()
                .filter(|l| l.starts_with("diff") || l.starts_with("mcp-sync"))
                .collect();
            reporter.say(&indent(&filtered.join("\n")));
            reporter.fail();
        }

        reporter.say("\n=== 6. MCP 単一ソースの同期（DSH プロファイル） ===");
        let (ok, out) = run(
            "rust-script",
            &[mcp_sync.display().to_string(), "--check-dsh".to_string()],
            None,
        );
        if ok {
            reporter.say(&format!("  OK   {}", last_line(&out)));
        } else {
            reporter.say("  NG   ドリフトがあります:");
            let filtered: Vec<&str> = out
                .lines()
                .filter(|l| {
                    l.starts_with("diff") || l.starts_with("mcp-sync") || l.starts_with("skip")
                })
                .collect();
            reporter.say(&indent(&filtered.join("\n")));
            reporter.fail();
        }

        reporter.say("\n=== 7. 指示ファイルの markdownlint ===");
        let cfg = home().join(".config/opencode/.markdownlint-cli2.jsonc");
        if which("markdownlint-cli2") {
            if cfg.is_file() {
                let agents_md = agents_home.join("AGENTS.md").display().to_string();
                let readme = agents_home.join("README.md").display().to_string();
                let opencode_md = home().join(".config/opencode/AGENTS.md").display().to_string();
                let (ok, out) = run(
                    "markdownlint-cli2",
                    &[
                        "--config".to_string(),
                        cfg.display().to_string(),
                        agents_md.clone(),
                        readme.clone(),
                        opencode_md.clone(),
                    ],
                    Some(&home().join(".config/opencode")),
                );
                if ok {
                    reporter.say(&format!("  OK   {}", last_line(&out)));
                } else {
                    reporter.say("  NG   markdownlint 違反:");
                    let errors: Vec<&str> = out
                        .lines()
                        .filter(|l| l.contains("error"))
                        .take(20)
                        .collect();
                    reporter.say(&indent(&errors.join("\n")));
                    reporter.fail();
                }
            } else {
                reporter.say("  SKIP markdownlint 設定が見つかりません");
            }
        } else {
            reporter.say("  SKIP markdownlint-cli2 が未導入");
        }

        reporter.say("\n=== 8. hooks 参照先の存在 ===");
        let githooks = agents_home.join("git-hooks");
        if githooks.is_dir() {
            let mut hooks_ok = true;
            if let Ok(entries) = fs::read_dir(&githooks) {
                let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
                paths.sort();
                for path in paths {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("?")
                        .to_string();
                    let executable = fs::metadata(&path)
                        .map(|m| is_executable(&m))
                        .unwrap_or(false);
                    if executable {
                        reporter.say(&format!("  OK   git-hooks/{name}"));
                    } else {
                        reporter.say(&format!("  NG   git-hooks/{name}（実行権限なし）"));
                        hooks_ok = false;
                    }
                }
            }
            if !hooks_ok {
                reporter.fail();
            }
        } else {
            reporter.say("  --   git-hooks なし（未使用）");
        }

        reporter.say("\n=== 9. skill-lock の skillPath 存在 ===");
        if !check_skill_lock(&agents_home) {
            reporter.fail();
        }
    }

    if !drift_only {
        reporter.say("\n=== 10. references 導線・サイズ上限・オーバーレイ契約 ===");
        let routes = agents_home.join("bin/check-routes.rs");
        let (ok, out) = run(
            "rust-script",
            &[
                routes.display().to_string(),
                "--agents-home".to_string(),
                agents_display.clone(),
            ],
            None,
        );
        for line in out.lines().filter(|l| !l.trim().is_empty()) {
            reporter.say(&format!("  {line}"));
        }
        if !ok {
            reporter.fail();
        }
    }

    if !routes_only {
        reporter.say("\n=== 11. ハーネス間指示ファイルのドリフト検査 ===");
        check_harness_drift(&agents_home, &mut reporter);
    }

    reporter.say("");
    if reporter.failed {
        reporter.say("結果: 差分または不正があります。上記を確認してください。");
        ExitCode::FAILURE
    } else {
        reporter.say("結果: すべて一致（ドリフトなし）");
        ExitCode::SUCCESS
    }
}
