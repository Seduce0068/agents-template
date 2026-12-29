#!/usr/bin/env rust-script
//! AI 環境の新規セットアップ（dry-run 既定）
//!
//! 目的: 新しい Kubuntu / Termux / macOS に、AI 環境の正本と実行基盤を
//! できるだけ 1 コマンドで復元する。秘密情報は扱わない。
//!
//! 使い方:
//!   bootstrap.rs --dry-run
//!   bootstrap.rs --apply --profile minimal
//!   bootstrap.rs --apply --profile full
//!
//! 設計:
//!   - 既定は dry-run。--apply を明示したときだけ環境を変更する。
//!     dry-run でもローカルにレポートだけ書き出す。
//!   - 既存のインストーラ（dsh-config/tools/install.sh）を再利用する。
//!   - 既存の設定ディレクトリは上書きしない。git repo なら pull だけ。
//!   - 秘密は環境変数 / ファイル参照の「不足名」だけを報告する。
//!   - 失敗しても各フェーズを続け、最後にレポートする（--strict で失敗終了）。
//!
//! 元実装: `bootstrap.sh`（同じ挙動を std のみで再現）。
//!
//! ```cargo
//! [package]
//! edition = "2021"
//! ```

#![forbid(unsafe_code)]
#![deny(warnings)]

use std::collections::BTreeSet;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const PKGS_DEBIAN: [&str; 10] = [
    "git",
    "curl",
    "ca-certificates",
    "jq",
    "ripgrep",
    "build-essential",
    "python3",
    "python3-venv",
    "unzip",
    "xz-utils",
];
const PKGS_TERMUX: [&str; 6] = ["git", "curl", "jq", "ripgrep", "build-essential", "python"];
const PKGS_MACOS: [&str; 5] = ["git", "curl", "jq", "ripgrep", "python"];

fn log(msg: &str) {
    println!("{}", msg);
}

fn phase(title: &str) {
    println!("\n== {} ==", title);
}

fn mode_str(apply: bool) -> &'static str {
    if apply {
        "apply"
    } else {
        "dry-run"
    }
}

fn p(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn resolve_home_from(home: Option<&OsStr>, userprofile: Option<&OsStr>) -> Option<PathBuf> {
    home.filter(|v| !v.is_empty())
        .or_else(|| userprofile.filter(|v| !v.is_empty()))
        .map(PathBuf::from)
}

fn home_dir() -> PathBuf {
    match resolve_home_from(
        env::var_os("HOME").as_deref(),
        env::var_os("USERPROFILE").as_deref(),
    ) {
        Some(v) => v,
        None => {
            eprintln!("bootstrap.rs: HOME or USERPROFILE: unbound variable");
            std::process::exit(1);
        }
    }
}

fn env_or(name: &str, default: &str) -> String {
    match env::var_os(name) {
        Some(v) if !v.is_empty() => v.to_string_lossy().into_owned(),
        _ => default.to_string(),
    }
}

/// 値を取るオプションの引数。値がなければ bash の `shift` 失敗（set -e）と同じく exit 1。
fn take_value(argv: &[String], i: &mut usize) -> String {
    match argv.get(*i + 1) {
        Some(v) => {
            *i += 1;
            v.clone()
        }
        None => std::process::exit(1),
    }
}

fn exit_code(status: ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }
    #[cfg(unix)]
    {
        128 + status.signal().unwrap_or(0)
    }
    #[cfg(not(unix))]
    {
        1
    }
}

fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        match fs::metadata(path) {
            Ok(m) => m.is_file() && (m.permissions().mode() & 0o111) != 0,
            Err(_) => false,
        }
    }
    #[cfg(not(unix))]
    {
        fs::metadata(path).map(|m| m.is_file()).unwrap_or(false)
    }
}

#[cfg(any(windows, test))]
fn candidate_executable_windows(dir: &Path, cmd: &str, pathext: Option<&OsStr>) -> bool {
    if dir.join(cmd).is_file() {
        return true;
    }
    let raw_exts = pathext
        .filter(|v| !v.is_empty())
        .map(|v| v.to_string_lossy().into_owned())
        .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".to_string());
    let lower_cmd = cmd.to_ascii_lowercase();
    raw_exts
        .split(';')
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .any(|ext| {
            let normalized = if ext.starts_with('.') {
                ext.to_string()
            } else {
                format!(".{ext}")
            };
            !lower_cmd.ends_with(&normalized.to_ascii_lowercase())
                && dir.join(format!("{cmd}{normalized}")).is_file()
        })
}

/// `command -v` 相当。
fn have(cmd: &str) -> bool {
    if cmd.contains('/') || (cfg!(windows) && cmd.contains('\\')) {
        return is_executable(Path::new(cmd));
    }
    let path = env::var_os("PATH").unwrap_or_default();
    #[cfg(windows)]
    {
        let pathext = env::var_os("PATHEXT");
        env::split_paths(&path)
            .any(|dir| candidate_executable_windows(&dir, cmd, pathext.as_deref()))
    }
    #[cfg(not(windows))]
    {
        env::split_paths(&path).any(|dir| is_executable(&dir.join(cmd)))
    }
}

/// `PATH` に `needle` が含まれるか。
fn path_contains(path: &str, needle: &str) -> bool {
    let target = Path::new(needle);
    env::split_paths(path).any(|entry| entry == target)
}

/// コマンド置換相当（末尾改行を除去）。失敗時は空文字。
fn capture(program: &str, args: &[&str]) -> String {
    match Command::new(program)
        .args(args)
        .stderr(Stdio::null())
        .output()
    {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .trim_end_matches('\n')
            .to_string(),
        Err(_) => String::new(),
    }
}

fn version_first_line(cmd: &str) -> String {
    match Command::new(cmd)
        .arg("--version")
        .stderr(Stdio::null())
        .output()
    {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .to_string(),
        Err(_) => String::new(),
    }
}

fn date_iso() -> String {
    match Command::new("date")
        .arg("--iso-8601=seconds")
        .stderr(Stdio::null())
        .output()
    {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .trim_end_matches('\n')
            .to_string(),
        _ => capture("date", &[]),
    }
}

fn date_stamp() -> String {
    let s = capture("date", &["+%Y-%m-%d-%H%M%S"]);
    if s.is_empty() {
        eprintln!("bootstrap.rs: date failed");
        std::process::exit(1);
    }
    s
}

fn date_stamp_compact() -> String {
    let s = capture("date", &["+%Y%m%d-%H%M%S"]);
    if s.is_empty() {
        eprintln!("bootstrap.rs: date failed");
        std::process::exit(1);
    }
    s
}

/// `curl -fsS --max-time 3 <url>` が成功するか（出力は捨てる）。
fn curl_ok(url: &str) -> bool {
    Command::new("curl")
        .args(["-fsS", "--max-time", "3", url])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// 0600 権限で一時ファイルを作成し、Drop 時に自動削除するガード。
struct TempFile {
    path: PathBuf,
}

impl TempFile {
    fn create() -> Self {
        let dir = env::temp_dir();
        let pid = std::process::id();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut n: u32 = 0;
        loop {
            let candidate = dir.join(format!("bootstrap-{pid}-{nanos}-{n}.tmp"));
            let mut opts = fs::OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                opts.mode(0o600);
            }
            match opts.open(&candidate) {
                Ok(_) => return Self { path: candidate },
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => {
                    eprintln!("bootstrap.rs: mktemp: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// rustup インストーラを 0600 一時ファイルへ完全ダウンロードしてから実行する。
fn rustup_install() -> i32 {
    let tmp = TempFile::create();
    let tmp_s = p(tmp.path());
    let curl_rc = match Command::new("curl")
        .args([
            "--proto",
            "=https",
            "--tlsv1.2",
            "--connect-timeout",
            "15",
            "--max-time",
            "120",
            "-fsSL",
            "https://sh.rustup.rs",
            "-o",
            &tmp_s,
        ])
        .status()
    {
        Ok(s) => exit_code(s),
        Err(e) => {
            eprintln!("bootstrap.rs: curl: {}", e);
            return 127;
        }
    };
    if curl_rc != 0 {
        return curl_rc;
    }
    match Command::new("sh")
        .args([&tmp_s, "-y", "--profile", "minimal"])
        .status()
    {
        Ok(s) => exit_code(s),
        Err(e) => {
            eprintln!("bootstrap.rs: sh: {}", e);
            127
        }
    }
}

/// `grep -oE '\{env:[A-Z0-9_]+\}' | sed ... | sort -u`
fn env_ref_names(s: &str) -> BTreeSet<String> {
    let bytes = s.as_bytes();
    let mut out = BTreeSet::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"{env:") {
            let start = i + 5;
            let mut j = start;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == b'_')
            {
                j += 1;
            }
            if j > start && j < bytes.len() && bytes[j] == b'}' {
                out.insert(s[start..j].to_string());
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// 元実装の `sort -u` と同じ順序（ロケール依存）にする。
fn sort_unique(names: &BTreeSet<String>) -> Vec<String> {
    if names.is_empty() {
        return Vec::new();
    }
    let mut input = String::new();
    for name in names {
        input.push_str(name);
        input.push('\n');
    }
    let fallback = || names.iter().cloned().collect::<Vec<String>>();
    let mut child = match Command::new("sort")
        .arg("-u")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return fallback(),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    match child.wait_with_output() {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(str::to_string)
            .collect(),
        _ => fallback(),
    }
}

fn usage_text() -> &'static str {
    r#"Usage: bootstrap.rs [options]

Options:
  --dry-run            何も書き込まない（既定）
  --apply              実際にインストール・同期する
  --profile minimal|full
                       minimal: 基盤 + 設定。full: Rust / RAG チェックも追加
  --dsh-version V      DSH のバージョン（既定: alpha）
  --opencode-version V opencode のバージョン（任意）
  --skip-packages      OS パッケージを入れない
  --skip-rust          Rust / rust-script を入れない
  --skip-node          Node を入れない
  --skip-dsh           DSH を入れない
  --skip-opencode      opencode を入れない
  --skip-config        opencode 設定の clone/pull をしない
  --skip-sync          mcp / agents の同期をしない
  --skip-validate      最終検証をしない
  --force-config       既存の ~/.config/opencode を退避して置き換える
  --strict             失敗があれば exit 1
  -h, --help           このヘルプ
"#
}

fn usage() {
    print!("{}", usage_text());
}

struct Config {
    home: PathBuf,
    apply: bool,
    strict: bool,
    profile: String,
    skip_packages: bool,
    skip_rust: bool,
    skip_node: bool,
    skip_dsh: bool,
    skip_opencode: bool,
    skip_config: bool,
    skip_sync: bool,
    skip_validate: bool,
    force_config: bool,
    dsh_version: String,
    opencode_version: String,
    agents_home: PathBuf,
    bootstrap_home: PathBuf,
    opencode_config: PathBuf,
    dsh_config_repo: String,
    opencode_config_repo: String,
    agents_repo: String,
    rag_repo: String,
    knowledge_repo: String,
    qdrant_url: String,
    llama_server_url: String,
}

impl Config {
    fn from_env() -> Self {
        let home = home_dir();
        Config {
            apply: false,
            strict: false,
            profile: "minimal".to_string(),
            skip_packages: false,
            skip_rust: false,
            skip_node: false,
            skip_dsh: false,
            skip_opencode: false,
            skip_config: false,
            skip_sync: false,
            skip_validate: false,
            force_config: false,
            dsh_version: env_or("DSH_VERSION", "alpha"),
            opencode_version: env_or("OPENCODE_VERSION", ""),
            agents_home: PathBuf::from(env_or(
                "AGENTS_HOME",
                &home.join(".agents").to_string_lossy(),
            )),
            bootstrap_home: PathBuf::from(env_or(
                "BOOTSTRAP_HOME",
                &home.join(".local/share/ai-bootstrap").to_string_lossy(),
            )),
            opencode_config: PathBuf::from(env_or(
                "OPENCODE_CONFIG",
                &home.join(".config/opencode").to_string_lossy(),
            )),
            dsh_config_repo: env_or(
                "DSH_CONFIG_REPO",
                "https://github.com/Seduce0068/dsh-config",
            ),
            opencode_config_repo: env_or(
                "OPENCODE_CONFIG_REPO",
                "https://github.com/Seduce0068/opencode-settings-template",
            ),
            agents_repo: env_or("AGENTS_REPO", "https://github.com/<owner>/agents-template"),
            rag_repo: env_or("RAG_REPO", "https://github.com/Seduce0068/rag-poc"),
            knowledge_repo: env_or("KNOWLEDGE_REPO", "https://github.com/Seduce0068/knowledge"),
            qdrant_url: env_or("QDRANT_URL", "http://127.0.0.1:6333"),
            llama_server_url: env_or("LLAMA_SERVER_URL", "http://127.0.0.1:8090"),
            home,
        }
    }
}

struct State {
    cfg: Config,
    failed: Vec<String>,
    missing_secrets: Vec<String>,
}

impl State {
    fn fail(&mut self, msg: &str) {
        self.failed.push(msg.to_string());
        log(&format!("WARN: {}", msg));
    }

    /// bash の `run`: dry-run ではログだけ、apply では実行。
    fn run(&self, program: &str, args: &[&str]) -> i32 {
        if !self.cfg.apply {
            let mut parts: Vec<String> = Vec::with_capacity(args.len() + 1);
            parts.push(program.to_string());
            parts.extend(args.iter().map(|a| a.to_string()));
            log(&format!("[dry-run] {}", parts.join(" ")));
            return 0;
        }
        match Command::new(program).args(args).status() {
            Ok(s) => exit_code(s),
            Err(e) => {
                eprintln!("bootstrap.rs: {}: {}", program, e);
                127
            }
        }
    }

    /// `run` の失敗で終了する（bash の `set -e` 相当）。
    fn run_or_exit(&self, program: &str, args: &[&str]) {
        let code = self.run(program, args);
        if code != 0 {
            std::process::exit(code);
        }
    }

    /// `run ... || fail "..."`。
    fn run_guarded(&mut self, program: &str, args: &[&str], what: &str) {
        if self.run(program, args) != 0 {
            self.fail(what);
        }
    }

    /// `run ... >/dev/null 2>&1`（dry-run のログもリダイレクトで消える点まで再現）。
    fn run_quiet(&self, program: &str, args: &[&str]) -> i32 {
        if !self.cfg.apply {
            return 0;
        }
        match Command::new(program)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
        {
            Ok(s) => exit_code(s),
            Err(e) => {
                eprintln!("bootstrap.rs: {}: {}", program, e);
                127
            }
        }
    }
}

fn detect_os(uname_s: &str) -> String {
    match uname_s {
        "Linux" => {
            if have("apt-get") {
                "debian".to_string()
            } else if have("pkg")
                && env::var_os("TERMUX_VERSION")
                    .map(|v| !v.is_empty())
                    .unwrap_or(false)
            {
                "termux".to_string()
            } else {
                "linux-other".to_string()
            }
        }
        "Darwin" => "macos".to_string(),
        _ => "unsupported".to_string(),
    }
}

fn main() {
    let argv: Vec<String> = env::args().skip(1).collect();
    let mut cfg = Config::from_env();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--dry-run" => cfg.apply = false,
            "--apply" => cfg.apply = true,
            "--profile" => {
                cfg.profile = take_value(&argv, &mut i);
            }
            "--dsh-version" => {
                cfg.dsh_version = take_value(&argv, &mut i);
            }
            "--opencode-version" => {
                cfg.opencode_version = take_value(&argv, &mut i);
            }
            "--skip-packages" => cfg.skip_packages = true,
            "--skip-rust" => cfg.skip_rust = true,
            "--skip-node" => cfg.skip_node = true,
            "--skip-dsh" => cfg.skip_dsh = true,
            "--skip-opencode" => cfg.skip_opencode = true,
            "--skip-config" => cfg.skip_config = true,
            "--skip-sync" => cfg.skip_sync = true,
            "--skip-validate" => cfg.skip_validate = true,
            "--force-config" => cfg.force_config = true,
            "--strict" => cfg.strict = true,
            "-h" | "--help" => {
                usage();
                return;
            }
            other => {
                eprintln!("unknown option: {}", other);
                eprint!("{}", usage_text());
                std::process::exit(2);
            }
        }
        i += 1;
    }

    if cfg.profile != "minimal" && cfg.profile != "full" {
        eprintln!("invalid profile: {}", cfg.profile);
        std::process::exit(2);
    }

    let uname_s = capture("uname", &["-s"]);
    let os = detect_os(&uname_s);
    let mode = mode_str(cfg.apply);
    log("AI environment bootstrap");
    log(&format!("  profile: {}", cfg.profile));
    log(&format!("  mode:    {}", mode));
    log(&format!("  os:      {}", os));
    log(&format!("  agents:  {}", cfg.agents_home.display()));
    log(&format!("  data:    {}", cfg.bootstrap_home.display()));

    let mut state = State {
        cfg,
        failed: Vec::new(),
        missing_secrets: Vec::new(),
    };

    // ---- 1. Preflight -------------------------------------------------------
    phase("1. Preflight");
    for cmd in ["git", "curl"] {
        if !have(cmd) {
            state.fail(&format!("{} がありません。先に導入してください", cmd));
        }
    }
    if !state.cfg.agents_home.join(".git").is_dir()
        && !state.cfg.agents_home.join("skills").is_dir()
    {
        let agents = p(&state.cfg.agents_home);
        let repo = state.cfg.agents_repo.clone();
        state.fail(&format!(
            "{} がありません。先に agents リポジトリを clone してください",
            agents
        ));
        log(&format!("  git clone {} {}", repo, agents));
    }
    let path_var = env::var("PATH").unwrap_or_default();
    let local_bin = state.cfg.home.join(".local/bin");
    if !path_contains(&path_var, &p(&local_bin)) {
        state.fail(&format!(
            "{} が PATH にありません（Node / opencode の symlink 先）",
            local_bin.display()
        ));
    }
    if have("npm") {
        let prefix = capture("npm", &["config", "get", "prefix"]);
        if !prefix.is_empty() && !path_contains(&path_var, &format!("{}/bin", prefix)) {
            state.fail(&format!(
                "{}/bin が PATH にありません（グローバル CLI の symlink 先）",
                prefix
            ));
        }
    }
    let _ = fs::create_dir_all(&state.cfg.bootstrap_home);

    // ---- 2. OS packages -----------------------------------------------------
    phase("2. OS packages");
    if state.cfg.skip_packages {
        log("skip");
    } else {
        match os.as_str() {
            "debian" => {
                if have("sudo") {
                    state.run_or_exit("sudo", &["apt-get", "update"]);
                    let mut args = vec!["apt-get", "install", "-y"];
                    args.extend(PKGS_DEBIAN);
                    state.run_or_exit("sudo", &args);
                } else {
                    state.fail("sudo がないため apt を実行できません");
                }
            }
            "termux" => {
                let mut args = vec!["install", "-y"];
                args.extend(PKGS_TERMUX);
                state.run_or_exit("pkg", &args);
            }
            "macos" => {
                if have("brew") {
                    let mut args = vec!["install"];
                    args.extend(PKGS_MACOS);
                    state.run_or_exit("brew", &args);
                } else {
                    state.fail("Homebrew がありません");
                }
            }
            _ => state.fail(&format!("未対応 OS: {}", uname_s)),
        }
    }

    // ---- 3. Rust / rust-script ---------------------------------------------
    phase("3. Rust / rust-script");
    if state.cfg.skip_rust || state.cfg.profile != "full" {
        log("skip（full プロファイルで導入）");
    } else if have("rust-script") {
        log(&format!(
            "rust-script: {}",
            version_first_line("rust-script")
        ));
    } else {
        if have("rustup") {
            state.run_or_exit(
                "rustup",
                &["toolchain", "install", "stable", "--profile", "minimal"],
            );
        } else {
            log("rustup を導入します");
            if state.cfg.apply {
                let code = rustup_install();
                if code != 0 {
                    std::process::exit(code);
                }
            } else {
                log("[dry-run] rustup installer");
            }
        }
        state.run_or_exit("cargo", &["install", "rust-script", "--locked"]);
    }

    // ---- 3.5 RAG prerequisites ---------------------------------------------
    phase("3.5 RAG prerequisites");
    if state.cfg.profile != "full" {
        log("skip（full プロファイルで確認）");
    } else {
        let qdrant = state.cfg.qdrant_url.clone();
        if curl_ok(&format!("{}/", qdrant)) {
            log(&format!("OK   Qdrant: {}", qdrant));
        } else {
            state.fail(&format!("Qdrant に接続できない: {}", qdrant));
        }
        let llama = state.cfg.llama_server_url.clone();
        if curl_ok(&format!("{}/health", llama)) {
            log(&format!("OK   llama-server: {}", llama));
        } else {
            state.fail(&format!("llama-server に接続できない: {}", llama));
        }
        let rag_dir = state.cfg.bootstrap_home.join("rag-poc");
        let rag = p(&rag_dir);
        if rag_dir.join(".git").is_dir() {
            state.run_or_exit("git", &["-C", &rag, "fetch", "--depth", "1", "origin"]);
            state.run_or_exit("git", &["-C", &rag, "pull", "--ff-only"]);
        } else {
            let repo = state.cfg.rag_repo.clone();
            state.run_or_exit("git", &["clone", "--depth", "1", &repo, &rag]);
        }
        let know_dir = state.cfg.bootstrap_home.join("knowledge");
        let know = p(&know_dir);
        if know_dir.join(".git").is_dir() {
            state.run_or_exit("git", &["-C", &know, "fetch", "--depth", "1", "origin"]);
            state.run_or_exit("git", &["-C", &know, "pull", "--ff-only"]);
        } else {
            let repo = state.cfg.knowledge_repo.clone();
            state.run_or_exit("git", &["clone", "--depth", "1", &repo, &know]);
        }
        log(&format!("RAG のコーパス投入は手動: {}/README.md", rag));
    }

    // ---- 4. Node.js / DSH ---------------------------------------------------
    phase("4. Node.js / DSH");
    if !state.cfg.skip_node || !state.cfg.skip_dsh {
        let dsh_dir = state.cfg.bootstrap_home.join("dsh-config");
        let dsh = p(&dsh_dir);
        if dsh_dir.join(".git").is_dir() {
            state.run_or_exit("git", &["-C", &dsh, "fetch", "--depth", "1", "origin"]);
            state.run_or_exit("git", &["-C", &dsh, "pull", "--ff-only"]);
        } else {
            let repo = state.cfg.dsh_config_repo.clone();
            state.run_or_exit("git", &["clone", "--depth", "1", &repo, &dsh]);
        }
        let mut install_args: Vec<String> =
            vec!["--dsh-version".to_string(), state.cfg.dsh_version.clone()];
        if state.cfg.skip_node {
            install_args.push("--dsh-only".to_string());
        }
        if state.cfg.skip_dsh {
            install_args.push("--node-only".to_string());
        }
        let install_sh = format!("{}/tools/install.sh", dsh);
        let mut args: Vec<&str> = vec![&install_sh];
        if state.cfg.apply {
            args.push("--apply");
        }
        args.extend(install_args.iter().map(|s| s.as_str()));
        if state.cfg.apply {
            state.run_or_exit("bash", &args);
        } else if dsh_dir.is_dir() {
            // 元実装どおり dry-run でも --apply なしでインストーラを実行し、失敗は無視する。
            let _ = Command::new("bash").args(&args).status();
        } else {
            log(&format!(
                "[dry-run] bash {} {}",
                install_sh,
                install_args.join(" ")
            ));
        }
    } else {
        log("skip");
    }

    // ---- 5. opencode --------------------------------------------------------
    phase("5. opencode");
    if state.cfg.skip_opencode {
        log("skip");
    } else if have("opencode") {
        log(&format!("opencode: {}", version_first_line("opencode")));
    } else if state.cfg.apply {
        let rc = {
            let tmp = TempFile::create();
            let tmp_s = p(tmp.path());
            let curl_rc = state.run(
                "curl",
                &[
                    "--proto",
                    "=https",
                    "--tlsv1.2",
                    "--connect-timeout",
                    "15",
                    "--max-time",
                    "120",
                    "-fsSL",
                    "https://opencode.ai/install",
                    "-o",
                    &tmp_s,
                ],
            );
            if curl_rc != 0 {
                curl_rc
            } else if state.cfg.opencode_version.is_empty() {
                state.run("bash", &[&tmp_s, "--no-modify-path"])
            } else {
                let version = state.cfg.opencode_version.clone();
                state.run("bash", &[&tmp_s, "--no-modify-path", "--version", &version])
            }
        };
        if rc != 0 {
            std::process::exit(rc);
        }
    } else {
        log("[dry-run] curl https://opencode.ai/install -> bash --no-modify-path");
    }

    // ---- 6. opencode config -------------------------------------------------
    phase("6. opencode config");
    if state.cfg.skip_config {
        log("skip");
    } else if state.cfg.opencode_config.join(".git").is_dir() {
        let cfg_dir = p(&state.cfg.opencode_config);
        state.run_or_exit("git", &["-C", &cfg_dir, "fetch", "--depth", "1", "origin"]);
        state.run_or_exit("git", &["-C", &cfg_dir, "pull", "--ff-only"]);
    } else if state.cfg.opencode_config.exists() && !state.cfg.force_config {
        let cfg_dir = p(&state.cfg.opencode_config);
        state.fail(&format!(
            "{} が既にあり、git repo ではありません（--force-config で退避）",
            cfg_dir
        ));
    } else {
        if state.cfg.opencode_config.exists() && state.cfg.force_config {
            let cfg_dir = p(&state.cfg.opencode_config);
            let backup = format!("{}.bak-{}", cfg_dir, date_stamp_compact());
            state.run_or_exit("mv", &[&cfg_dir, &backup]);
        }
        let cfg_dir = p(&state.cfg.opencode_config);
        let repo = state.cfg.opencode_config_repo.clone();
        state.run_or_exit("git", &["clone", "--depth", "1", &repo, &cfg_dir]);
    }

    // ---- 7. MCP / agents sync ----------------------------------------------
    phase("7. MCP / agents sync");
    if state.cfg.skip_sync {
        log("skip");
    } else if !have("rust-script") {
        state.fail("rust-script がないため mcp-sync / agents-sync を実行できません");
    } else {
        let mcp_sync = format!("{}/bin/mcp-sync.rs", p(&state.cfg.agents_home));
        let agents_sync = format!("{}/bin/agents-sync.rs", p(&state.cfg.agents_home));
        state.run_guarded("rust-script", &[&mcp_sync, "--check"], "mcp-sync --check");
        state.run_or_exit("rust-script", &[&mcp_sync, "--apply"]);
        state.run_guarded(
            "rust-script",
            &[&agents_sync, "--check"],
            "agents-sync --check",
        );
        state.run_or_exit("rust-script", &[&agents_sync, "--apply"]);
        let link_skills = state.cfg.agents_home.join("bin/link-skills.rs");
        if link_skills.is_file() {
            let ls = p(&link_skills);
            state.run_or_exit("rust-script", &[&ls]);
        }
    }

    // ---- 8. Secret checklist ----------------------------------------------
    phase("8. Secret checklist");
    let mcp_json = state.cfg.agents_home.join("mcp.json");
    if mcp_json.is_file() {
        if let Ok(content) = fs::read_to_string(&mcp_json) {
            for name in sort_unique(&env_ref_names(&content)) {
                if env::var_os(&name).is_none() {
                    state.missing_secrets.push(name);
                }
            }
        }
    }
    if state.missing_secrets.is_empty() {
        log("env 参照の不足なし");
    } else {
        log("不足している環境変数（値は表示しない）:");
        for name in &state.missing_secrets {
            log(&format!("  - {}", name));
        }
    }

    // ---- 9. Validate -------------------------------------------------------
    phase("9. Validate");
    if state.cfg.skip_validate {
        log("skip");
    } else {
        for cmd in ["git", "curl", "jq", "rg", "node", "npm"] {
            if have(cmd) {
                log(&format!("OK   {}", cmd));
            } else {
                state.fail(&format!("{} がない", cmd));
            }
        }
        for cmd in ["dsh", "opencode", "rust-script"] {
            if have(cmd) {
                log(&format!("OK   {}: {}", cmd, version_first_line(cmd)));
            } else {
                state.fail(&format!("{} がない", cmd));
            }
        }
        if have("opencode") {
            let code = state.run_quiet("opencode", &["mcp", "list"]);
            if code != 0 {
                state.fail("opencode mcp list");
            }
        }
        let check = state.cfg.agents_home.join("bin/check.rs");
        if is_executable(&check) {
            let check_s = p(&check);
            let code = state.run(&check_s, &["--quiet"]);
            if code != 0 {
                state.fail("agents check.rs");
            }
        }
    }

    // ---- 10. Report --------------------------------------------------------
    phase("10. Report");
    let report_dir = state.cfg.bootstrap_home.join("reports");
    let _ = fs::create_dir_all(&report_dir);
    let report = report_dir.join(format!("{}.md", date_stamp()));
    let mut body = String::new();
    body.push_str("# AI environment bootstrap\n\n");
    body.push_str(&format!("- Generated: {}\n", date_iso()));
    body.push_str(&format!("- Mode: {}\n", mode));
    body.push_str(&format!("- Profile: {}\n", state.cfg.profile));
    body.push_str(&format!("- OS: {}\n", os));
    body.push_str(&format!("- Agents: {}\n", state.cfg.agents_home.display()));
    body.push_str(&format!("- DSH version: {}\n", state.cfg.dsh_version));
    body.push_str("\n## Missing env names\n\n");
    if state.missing_secrets.is_empty() {
        body.push_str("- none\n");
    } else {
        for name in &state.missing_secrets {
            body.push_str(&format!("- {}\n", name));
        }
    }
    body.push_str("\n## Failures\n\n");
    if state.failed.is_empty() {
        body.push_str("- none\n");
    } else {
        for item in &state.failed {
            body.push_str(&format!("- {}\n", item));
        }
    }
    body.push_str("\n## Next steps\n\n");
    body.push_str("- [ ] 不足している環境変数を秘密管理から設定する\n");
    body.push_str("- [ ] `opencode mcp list` と `dsh --profile web --dump-config` を確認する\n");
    body.push_str("- [ ] `~/.agents/bin/check.rs` を通す\n");
    body.push_str("- [ ] `gh auth status` / `gcloud auth list` を確認する\n");
    body.push_str("- [ ] DSH の profile / plugin を復元する場合は dsh-config の README に従う\n");
    body.push_str("- [ ] RAG を使う場合は Qdrant / llama-server / コーパスを用意する\n");
    let _ = fs::write(&report, body);
    log(&format!("report: {}", report.display()));

    if state.cfg.strict && !state.failed.is_empty() {
        std::process::exit(1);
    }
    log(&format!("完了: {}", mode));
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

    #[test]
    fn windows_pathext_lookup_finds_cmd_and_exe() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!(
            "bootstrap_pathext_test_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("git.EXE"), b"").unwrap();
        assert!(candidate_executable_windows(&dir, "git", None));
        assert!(!candidate_executable_windows(&dir, "missing", None));
        let _ = fs::remove_dir_all(&dir);
    }
}
