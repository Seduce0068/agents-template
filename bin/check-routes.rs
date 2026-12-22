#!/usr/bin/env rust-script
//! Deterministic reachability, broken-link, size-budget, and overlay-contract checker
//! for AGENTS.md / GEMINI.md / harness/opencode/agents.json.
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

// INVARIANT: Keep synchronized with HARNESS_INVARIANTS in bin/check.rs.
const APPEND_ONLY_SLOT_MARKERS: &[&str] = &[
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

const OPENCODE_OVERLAY_TOP_KEYS: &[&str] = &["$comment", "version", "accessPermissions", "agents"];
const OPENCODE_OVERLAY_AGENT_KEYS: &[&str] = &["model", "fallbackModels"];
const OPENCODE_ACCESS_CLASSES: &[&str] = &["read-only", "tests-only"];
const OPENCODE_RULE_KEYS: &[&str] = &["action", "resource", "effect"];
const OPENCODE_ALLOWED_ACTIONS: &[&str] = &[
    "read",
    "glob",
    "grep",
    "edit",
    "shell",
    "subagent",
    "webfetch",
    "websearch",
];
const OPENCODE_ALLOWED_EFFECTS: &[&str] = &["allow", "deny", "ask"];
const READ_ONLY_DENY_ACTIONS: &[&str] = &["edit", "shell", "subagent"];
const TESTS_ONLY_DENY_ACTIONS: &[&str] = &["shell", "subagent"];
const MAX_JSON_DEPTH: usize = 64;

#[derive(Debug, Clone)]
struct Config {
    agents_home: Option<PathBuf>,
    gemini_md: Option<PathBuf>,
    no_gemini: bool,
    no_overlay_checks: bool,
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
            no_overlay_checks: false,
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
check-routes - Verify 1-hop reachability, links, size budget, and overlay contracts

USAGE:
  check-routes [OPTIONS]

OPTIONS:
  --agents-home <dir>  Root of agents directory (default: $DSH_AGENTS_HOME, $HOME/.agents, or .)
  --gemini-md <path>   Path to GEMINI.md (default: $HOME/.gemini/GEMINI.md if present)
  --no-gemini          Skip GEMINI.md link and mirror checks
  --no-overlay-checks  Skip strict overlay checks (OVERLAY-SLOT & OVERLAY-JSON) for minimal repos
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
        if arg == "--no-overlay-checks" {
            cfg.no_overlay_checks = true;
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

#[derive(Debug, Clone, PartialEq)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            JsonValue::Object(m) => Some(m),
            _ => None,
        }
    }

    fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            JsonValue::Array(a) => Some(a),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::String(s) => Some(s),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> JsonParser<'a> {
    fn parse(input: &'a str) -> Result<JsonValue, String> {
        let mut p = Self {
            bytes: input.as_bytes(),
            pos: 0,
            depth: 0,
        };
        p.skip_ws();
        let val = p.parse_value()?;
        p.skip_ws();
        if p.pos != p.bytes.len() {
            return Err(format!("trailing bytes at offset {}", p.pos));
        }
        Ok(val)
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\r' | b'\n')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Result<JsonValue, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b't') => self.expect_lit(b"true", JsonValue::Bool(true)),
            Some(b'f') => self.expect_lit(b"false", JsonValue::Bool(false)),
            Some(b'n') => self.expect_lit(b"null", JsonValue::Null),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(other) => Err(format!(
                "unexpected byte {:?} at {}",
                other as char, self.pos
            )),
            None => Err("unexpected EOF".to_string()),
        }
    }

    fn expect_lit(&mut self, lit: &[u8], val: JsonValue) -> Result<JsonValue, String> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err(format!("invalid literal at {}", self.pos))
        }
    }

    fn parse_number(&mut self) -> Result<JsonValue, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
            }
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(format!("invalid number at {start}")),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            let frac_start = self.pos;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
            if self.pos == frac_start {
                return Err(format!("invalid fractional part in number at {start}"));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let exp_start = self.pos;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
            if self.pos == exp_start {
                return Err(format!("invalid exponent in number at {start}"));
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|e| e.to_string())?
            .to_string();
        Ok(JsonValue::Number(s))
    }

    fn parse_hex4(&mut self) -> Result<u16, String> {
        if self.pos + 4 > self.bytes.len() {
            return Err("truncated \\u escape".to_string());
        }
        let hex =
            std::str::from_utf8(&self.bytes[self.pos..self.pos + 4]).map_err(|e| e.to_string())?;
        let code =
            u16::from_str_radix(hex, 16).map_err(|_| format!("invalid \\u escape: {hex}"))?;
        self.pos += 4;
        Ok(code)
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err(format!("expected '\"' at {}", self.pos));
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b < 0x20 {
                return Err(format!(
                    "unescaped control byte 0x{b:02x} in string at {}",
                    self.pos
                ));
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = self
                    .peek()
                    .ok_or_else(|| "unterminated escape".to_string())?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code) {
                            if self.pos + 2 > self.bytes.len()
                                || self.bytes[self.pos] != b'\\'
                                || self.bytes[self.pos + 1] != b'u'
                            {
                                return Err(format!("unpaired high surrogate \\u{code:04X}"));
                            }
                            self.pos += 2;
                            let low = self.parse_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return Err(format!(
                                    "invalid low surrogate \\u{low:04X} after \\u{code:04X}"
                                ));
                            }
                            let combined = 0x10000
                                + (((u32::from(code) - 0xD800) << 10) | (u32::from(low) - 0xDC00));
                            let ch = char::from_u32(combined).ok_or_else(|| {
                                format!("invalid unicode scalar from surrogate pair: {combined:#X}")
                            })?;
                            out.push(ch);
                        } else if (0xDC00..=0xDFFF).contains(&code) {
                            return Err(format!("unpaired low surrogate \\u{code:04X}"));
                        } else {
                            let ch = char::from_u32(u32::from(code))
                                .ok_or_else(|| format!("invalid unicode scalar: {code:04X}"))?;
                            out.push(ch);
                        }
                    }
                    other => return Err(format!("invalid escape '\\{}'", other as char)),
                }
            } else {
                let tail =
                    std::str::from_utf8(&self.bytes[self.pos..]).map_err(|e| e.to_string())?;
                let ch = tail
                    .chars()
                    .next()
                    .ok_or_else(|| "unexpected EOF".to_string())?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        Err("unterminated string".to_string())
    }

    fn parse_array(&mut self) -> Result<JsonValue, String> {
        self.depth += 1;
        if self.depth > MAX_JSON_DEPTH {
            return Err(format!("JSON nesting depth exceeds {MAX_JSON_DEPTH}"));
        }
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => return Err(format!("expected ',' or ']' at {}", self.pos)),
            }
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, String> {
        self.depth += 1;
        if self.depth > MAX_JSON_DEPTH {
            return Err(format!("JSON nesting depth exceeds {MAX_JSON_DEPTH}"));
        }
        self.pos += 1;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Object(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("expected ':' after key {key:?} at {}", self.pos));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            if map.contains_key(&key) {
                return Err(format!("duplicate key {key:?} at {}", self.pos));
            }
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(JsonValue::Object(map));
                }
                _ => return Err(format!("expected ',' or '}}' at {}", self.pos)),
            }
        }
    }
}

fn parse_agent_frontmatter(text: &str) -> Option<BTreeMap<String, String>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))?;
    let end = rest.find("\n---")?;
    let front = &rest[..end];
    let mut map = BTreeMap::new();
    for line in front.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim();
        if key.is_empty() || key.starts_with('#') {
            continue;
        }
        map.insert(key.to_string(), v.trim().to_string());
    }
    Some(map)
}

fn check_permission_rules(
    class_name: &str,
    rules: &[JsonValue],
    required_deny_actions: &[&str],
    report: &mut CheckReport,
) {
    let mut saw_wildcard_deny: BTreeSet<&str> = BTreeSet::new();
    let mut saw_non_deny: BTreeSet<&str> = BTreeSet::new();

    for (idx, rule) in rules.iter().enumerate() {
        let Some(obj) = rule.as_object() else {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] accessPermissions.{class_name}[{idx}] must be an object"
            ));
            continue;
        };
        for key in obj.keys() {
            if !OPENCODE_RULE_KEYS.contains(&key.as_str()) {
                report.errors.push(format!(
                    "NG [OVERLAY-JSON] accessPermissions.{class_name}[{idx}] has unexpected key {key:?}"
                ));
            }
        }
        let action = obj.get("action").and_then(JsonValue::as_str);
        let resource = obj.get("resource").and_then(JsonValue::as_str);
        let effect = obj.get("effect").and_then(JsonValue::as_str);

        let Some(action) = action else {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] accessPermissions.{class_name}[{idx}] missing string `action`"
            ));
            continue;
        };
        if !OPENCODE_ALLOWED_ACTIONS.contains(&action) {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] accessPermissions.{class_name}[{idx}] has disallowed action {action:?}"
            ));
            continue;
        }
        let Some(resource) = resource.filter(|r| !r.is_empty()) else {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] accessPermissions.{class_name}[{idx}] missing non-empty string `resource`"
            ));
            continue;
        };
        let Some(effect) = effect else {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] accessPermissions.{class_name}[{idx}] missing string `effect`"
            ));
            continue;
        };
        if !OPENCODE_ALLOWED_EFFECTS.contains(&effect) {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] accessPermissions.{class_name}[{idx}] has disallowed effect {effect:?}"
            ));
            continue;
        }

        if let Some(&req_action) = required_deny_actions.iter().find(|&&a| a == action) {
            if effect == "deny" {
                if resource == "*" {
                    saw_wildcard_deny.insert(req_action);
                }
            } else {
                saw_non_deny.insert(req_action);
            }
        }
    }

    for req_action in required_deny_actions {
        if !saw_wildcard_deny.contains(req_action) || saw_non_deny.contains(req_action) {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] accessPermissions.{class_name} must enforce `{req_action}: deny` on resource `*` without non-deny overrides"
            ));
        }
    }
}

fn check_opencode_agents_overlay(agents_home: &Path, report: &mut CheckReport) {
    let agents_dir = agents_home.join("agents");
    let overlay_path = agents_home.join("harness/opencode/agents.json");
    if !agents_dir.is_dir() {
        report.errors.push(format!(
            "NG [OVERLAY-JSON] missing required agents directory: {}",
            agents_dir.display()
        ));
        return;
    }
    if !overlay_path.is_file() {
        report.errors.push(format!(
            "NG [OVERLAY-JSON] missing required overlay file: {}",
            overlay_path.display()
        ));
        return;
    }

    let mut core_agents = BTreeSet::new();
    let mut used_access_classes = BTreeSet::new();
    let Ok(entries) = fs::read_dir(&agents_dir) else {
        report.errors.push(format!(
            "NG [OVERLAY-JSON] failed reading {}",
            agents_dir.display()
        ));
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("md")
            && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
        {
            core_agents.insert(stem.to_string());
            match fs::read_to_string(&p) {
                Ok(text) => match parse_agent_frontmatter(&text) {
                    Some(fm) => {
                        if let Some(name) = fm.get("name") {
                            if name != stem {
                                report.errors.push(format!(
                                    "NG [OVERLAY-JSON] agents/{stem}.md frontmatter name {name:?} mismatches filename"
                                ));
                            }
                        } else {
                            report.errors.push(format!(
                                "NG [OVERLAY-JSON] agents/{stem}.md missing frontmatter `name`"
                            ));
                        }
                        let access = fm.get("access").map(String::as_str).unwrap_or("read-only");
                        if !OPENCODE_ACCESS_CLASSES.contains(&access) {
                            report.errors.push(format!(
                                "NG [OVERLAY-JSON] agents/{stem}.md has unknown access {access:?}"
                            ));
                        } else {
                            used_access_classes.insert(access.to_string());
                        }
                    }
                    None => {
                        report.errors.push(format!(
                            "NG [OVERLAY-JSON] agents/{stem}.md missing YAML frontmatter"
                        ));
                    }
                },
                Err(e) => {
                    report.errors.push(format!(
                        "NG [OVERLAY-JSON] failed reading {}: {e}",
                        p.display()
                    ));
                }
            }
        }
    }

    let raw = match fs::read_to_string(&overlay_path) {
        Ok(s) => s,
        Err(e) => {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] failed reading {}: {e}",
                overlay_path.display()
            ));
            return;
        }
    };
    let doc = match JsonParser::parse(&raw) {
        Ok(v) => v,
        Err(e) => {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] invalid JSON in {}: {e}",
                overlay_path.display()
            ));
            return;
        }
    };
    let Some(root) = doc.as_object() else {
        report.errors.push(
            "NG [OVERLAY-JSON] harness/opencode/agents.json root must be an object".to_string(),
        );
        return;
    };

    let errors_before = report.errors.len();
    for key in root.keys() {
        if !OPENCODE_OVERLAY_TOP_KEYS.contains(&key.as_str()) {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] disallowed top-level key {key:?} in harness/opencode/agents.json"
            ));
        }
    }

    if let Some(agents_obj) = root.get("agents").and_then(JsonValue::as_object) {
        let overlay_names: BTreeSet<String> = agents_obj.keys().cloned().collect();
        for missing in core_agents.difference(&overlay_names) {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] missing opencode override entry for agents/{missing}.md"
            ));
        }
        for orphan in overlay_names.difference(&core_agents) {
            report.errors.push(format!(
                "NG [OVERLAY-JSON] orphan opencode override entry {orphan:?} has no matching agents/*.md"
            ));
        }
        for (name, cfg) in agents_obj {
            let Some(cfg_obj) = cfg.as_object() else {
                report.errors.push(format!(
                    "NG [OVERLAY-JSON] agents.{name:?} must be an object"
                ));
                continue;
            };
            for field in cfg_obj.keys() {
                if !OPENCODE_OVERLAY_AGENT_KEYS.contains(&field.as_str()) {
                    report.errors.push(format!(
                        "NG [OVERLAY-JSON] agents.{name:?}.{field:?} violates field-replace allowlist (allowed: model, fallbackModels)"
                    ));
                }
            }
        }
    } else {
        report.errors.push(
            "NG [OVERLAY-JSON] harness/opencode/agents.json missing `agents` object".to_string(),
        );
    }

    if let Some(ap_obj) = root.get("accessPermissions").and_then(JsonValue::as_object) {
        for class_key in ap_obj.keys() {
            if !OPENCODE_ACCESS_CLASSES.contains(&class_key.as_str()) {
                report.errors.push(format!(
                    "NG [OVERLAY-JSON] accessPermissions has unexpected class {class_key:?}"
                ));
            }
        }

        if let Some(ro_rules) = ap_obj.get("read-only").and_then(JsonValue::as_array) {
            check_permission_rules("read-only", ro_rules, READ_ONLY_DENY_ACTIONS, report);
        } else {
            report.errors.push(
                "NG [OVERLAY-JSON] harness/opencode/agents.json missing `accessPermissions.read-only`"
                    .to_string(),
            );
        }

        match ap_obj.get("tests-only") {
            Some(v) => {
                if let Some(to_rules) = v.as_array() {
                    check_permission_rules("tests-only", to_rules, TESTS_ONLY_DENY_ACTIONS, report);
                } else {
                    report.errors.push(
                        "NG [OVERLAY-JSON] accessPermissions.tests-only must be an array"
                            .to_string(),
                    );
                }
            }
            None if used_access_classes.contains("tests-only") => {
                report.errors.push(
                    "NG [OVERLAY-JSON] harness/opencode/agents.json missing `accessPermissions.tests-only` required by agents/*.md"
                        .to_string(),
                );
            }
            None => {}
        }
    } else {
        report.errors.push(
            "NG [OVERLAY-JSON] harness/opencode/agents.json missing `accessPermissions` object"
                .to_string(),
        );
    }

    if report.errors.len() == errors_before {
        report.infos.push(format!(
            "OK [OVERLAY-JSON] harness/opencode/agents.json: {} agent(s) match agents/*.md; field-replace & accessPermissions invariants valid",
            core_agents.len()
        ));
    }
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

    let mut gemini_loaded: Option<(PathBuf, String)> = None;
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
        gemini_loaded = Some((gemini_path, gemini_text));
    }

    if !cfg.no_overlay_checks {
        let contains_slot_marker = |text: &str, marker: &str| {
            text.contains(marker)
                || (marker == "Policy_discussion_casualconversation"
                    && text.contains("<private-notes-repo>"))
        };

        let mut missing_agents = 0usize;
        for marker in APPEND_ONLY_SLOT_MARKERS {
            if !contains_slot_marker(&agents_text, marker) {
                report.errors.push(format!(
                    "NG [OVERLAY-SLOT] AGENTS.md omits required append-only slot marker: {marker}"
                ));
                missing_agents += 1;
            }
        }

        let mut missing_gemini = 0usize;
        if let Some((ref gemini_path, ref gemini_text)) = gemini_loaded {
            for marker in APPEND_ONLY_SLOT_MARKERS {
                if !contains_slot_marker(gemini_text, marker) {
                    report.errors.push(format!(
                        "NG [OVERLAY-SLOT] {} omits required append-only slot marker: {marker}",
                        gemini_path.display()
                    ));
                    missing_gemini += 1;
                }
            }
        }

        if missing_agents == 0 && missing_gemini == 0 {
            let scope = match gemini_loaded {
                Some((ref p, _)) => format!("AGENTS.md & {}", p.display()),
                None => "AGENTS.md".to_string(),
            };
            report.infos.push(format!(
                "OK [OVERLAY-SLOT] {scope}: {}/{} append-only slot marker(s) preserved",
                APPEND_ONLY_SLOT_MARKERS.len(),
                APPEND_ONLY_SLOT_MARKERS.len()
            ));
        }

        check_opencode_agents_overlay(&agents_home, &mut report);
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

    fn all_slot_markers_doc() -> String {
        let mut s = String::from("# Doc\n");
        for m in APPEND_ONLY_SLOT_MARKERS {
            s.push_str("- ");
            s.push_str(m);
            s.push('\n');
        }
        s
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
            no_overlay_checks: true,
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
            no_overlay_checks: true,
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
            no_overlay_checks: true,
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
            no_overlay_checks: true,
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
            no_overlay_checks: true,
            max_chars: 10,
            warn_lines: 100,
            ..Config::default()
        };
        let char_rep = run_checks(&char_cfg).unwrap();
        assert!(!char_rep.ok());
        assert!(char_rep.errors.iter().any(|e| e.contains("NG [BUDGET]")));
    }

    #[test]
    fn append_only_slot_markers_match_check_rs_harness_invariants() {
        let check_rs = include_str!("check.rs");
        let start_marker = "const HARNESS_INVARIANTS: &[&str] = &[";
        let start = check_rs
            .find(start_marker)
            .expect("HARNESS_INVARIANTS not found in bin/check.rs")
            + start_marker.len();
        let rest = &check_rs[start..];
        let end = rest
            .find("];")
            .expect("closing ]; for HARNESS_INVARIANTS not found");
        let block = &rest[..end];
        let mut parsed = Vec::new();
        for line in block.lines() {
            let trimmed = line.trim();
            if let Some(inner) = trimmed
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix("\","))
            {
                parsed.push(inner);
            }
        }
        assert_eq!(
            parsed.as_slice(),
            APPEND_ONLY_SLOT_MARKERS,
            "APPEND_ONLY_SLOT_MARKERS in check-routes.rs drifted from HARNESS_INVARIANTS in check.rs"
        );
    }

    #[test]
    fn detects_missing_append_only_slot_in_agents_md_and_gemini() {
        let tmp = TempDir::new("overlay-slot");
        let full = all_slot_markers_doc();
        let agents_missing = full.replace("hub-sync", "");
        let gemini_missing = full.replace("PR 自己承認・自己マージ禁止", "");
        tmp.write("AGENTS.md", &agents_missing);
        tmp.write("GEMINI.md", &gemini_missing);

        let cfg = Config {
            agents_home: Some(tmp.path().to_path_buf()),
            gemini_md: Some(tmp.path().join("GEMINI.md")),
            ..Config::default()
        };
        let report = run_checks(&cfg).unwrap();
        assert!(!report.ok());
        assert!(
            report.errors.iter().any(|e| {
                e.contains(
                    "NG [OVERLAY-SLOT] AGENTS.md omits required append-only slot marker: hub-sync",
                )
            }),
            "expected AGENTS.md missing slot error, got {:?}",
            report.errors
        );
        assert!(
            report.errors.iter().any(|e| {
                e.contains("NG [OVERLAY-SLOT]") && e.contains("PR 自己承認・自己マージ禁止")
            }),
            "expected GEMINI.md missing slot error, got {:?}",
            report.errors
        );
    }

    #[test]
    fn fails_closed_when_overlay_files_missing() {
        let tmp = TempDir::new("overlay-missing");
        tmp.write("AGENTS.md", &all_slot_markers_doc());
        tmp.write("references/knowledge-management.md", "# KM\n");

        let strict_cfg = Config {
            agents_home: Some(tmp.path().to_path_buf()),
            no_gemini: true,
            ..Config::default()
        };
        let strict_rep = run_checks(&strict_cfg).unwrap();
        assert!(
            !strict_rep.ok(),
            "missing agents/ and overlay must fail closed"
        );
        assert!(
            strict_rep
                .errors
                .iter()
                .any(|e| e.contains("NG [OVERLAY-JSON] missing required")),
            "expected missing overlay error, got {:?}",
            strict_rep.errors
        );

        let opt_out_cfg = Config {
            no_overlay_checks: true,
            ..strict_cfg
        };
        let opt_out_rep = run_checks(&opt_out_cfg).unwrap();
        assert!(
            opt_out_rep.ok(),
            "opt-out should pass when overlay files absent: {:?}",
            opt_out_rep.errors
        );
    }

    #[test]
    fn validates_opencode_agents_json_field_replace_contract() {
        let tmp = TempDir::new("overlay-json-ok");
        tmp.write("AGENTS.md", &all_slot_markers_doc());
        tmp.write("references/knowledge-management.md", "# KM\n");
        tmp.write(
            "agents/arch-reviewer.md",
            "---\nname: arch-reviewer\naccess: read-only\n---\nbody\n",
        );
        tmp.write(
            "agents/test-author.md",
            "---\nname: test-author\naccess: tests-only\n---\nbody\n",
        );
        tmp.write(
            "harness/opencode/agents.json",
            r#"{
  "$comment": "ok",
  "version": 1,
  "accessPermissions": {
    "read-only": [
      { "action": "read", "resource": "*", "effect": "allow" },
      { "action": "edit", "resource": "*", "effect": "deny" },
      { "action": "shell", "resource": "*", "effect": "deny" },
      { "action": "subagent", "resource": "*", "effect": "deny" }
    ],
    "tests-only": [
      { "action": "edit", "resource": "*", "effect": "allow" },
      { "action": "shell", "resource": "*", "effect": "deny" },
      { "action": "subagent", "resource": "*", "effect": "deny" }
    ]
  },
  "agents": {
    "arch-reviewer": {
      "model": "m1",
      "fallbackModels": ["m2"]
    },
    "test-author": {
      "model": "m1"
    }
  }
}"#,
        );

        let cfg = Config {
            agents_home: Some(tmp.path().to_path_buf()),
            no_gemini: true,
            ..Config::default()
        };
        let report = run_checks(&cfg).unwrap();
        assert!(report.ok(), "unexpected errors: {:?}", report.errors);
        assert!(
            report.infos.iter().any(|i| i.contains("OK [OVERLAY-JSON]")),
            "expected OK [OVERLAY-JSON], got {:?}",
            report.infos
        );
    }

    #[test]
    fn rejects_opencode_agents_json_contract_violations() {
        let tmp = TempDir::new("overlay-json-bad");
        tmp.write("AGENTS.md", &all_slot_markers_doc());
        tmp.write(
            "agents/arch-reviewer.md",
            "---\nname: arch-reviewer\naccess: read-only\n---\nbody\n",
        );
        tmp.write(
            "agents/test-author.md",
            "---\nname: test-author\naccess: tests-only\n---\nbody\n",
        );
        tmp.write(
            "harness/opencode/agents.json",
            r#"{
  "version": 1,
  "accessPermissions": {
    "read-only": [
      "not-an-object",
      { "action": "*", "resource": "*", "effect": "allow" },
      { "resource": "*", "effect": "allow" },
      { "action": "edit", "resource": "/tmp", "effect": "deny" },
      { "action": "shell", "resource": "*", "effect": "deny" }
    ],
    "tests-only": [
      { "action": "shell", "resource": "*", "effect": "allow" },
      { "action": "subagent", "resource": "*", "effect": "deny" }
    ]
  },
  "agents": {
    "arch-reviewer": {
      "model": "m1",
      "prompt": "override core body"
    },
    "test-author": {
      "model": "m1"
    },
    "ghost-agent": {
      "model": "m2"
    }
  }
}"#,
        );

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
                .any(|e| e.contains("agents.\"arch-reviewer\".\"prompt\"")),
            "expected forbidden field error, got {:?}",
            report.errors
        );
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.contains("orphan opencode override entry \"ghost-agent\"")),
            "expected orphan agent error, got {:?}",
            report.errors
        );
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.contains("accessPermissions.read-only[0] must be an object")),
            "expected non-object rule error, got {:?}",
            report.errors
        );
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.contains("has disallowed action \"*\"")),
            "expected wildcard action error, got {:?}",
            report.errors
        );
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.contains("missing string `action`")),
            "expected missing action error, got {:?}",
            report.errors
        );
        assert!(
            report.errors.iter().any(|e| e
                .contains("accessPermissions.read-only must enforce `edit: deny` on resource `*`")),
            "expected scoped-resource deny rejection for edit, got {:?}",
            report.errors
        );
        assert!(
            report.errors.iter().any(|e| e.contains(
                "accessPermissions.read-only must enforce `subagent: deny` on resource `*`"
            )),
            "expected missing subagent deny error, got {:?}",
            report.errors
        );
        assert!(
            report.errors.iter().any(|e| e.contains(
                "accessPermissions.tests-only must enforce `shell: deny` on resource `*`"
            )),
            "expected tests-only shell allow rejection, got {:?}",
            report.errors
        );
    }

    #[test]
    fn json_parser_strict_rfc8259_cases() {
        assert_eq!(
            JsonParser::parse(r#""\uD83D\uDE00""#),
            Ok(JsonValue::String("😀".to_string()))
        );
        assert!(JsonParser::parse(r#""\uD83D""#).is_err());
        assert!(JsonParser::parse(r#""\uDE00""#).is_err());
        assert!(JsonParser::parse("\"raw\nnewline\"").is_err());
        assert!(JsonParser::parse("-").is_err());
        assert!(JsonParser::parse("1e").is_err());
        assert!(JsonParser::parse("01").is_err());
        assert!(JsonParser::parse("1.").is_err());
        assert!(JsonParser::parse("-0.5e+2").is_ok());
        assert!(JsonParser::parse(r#"{"a":1,"a":2}"#).is_err());

        let deep = "[".repeat(MAX_JSON_DEPTH + 1) + &"]".repeat(MAX_JSON_DEPTH + 1);
        assert!(JsonParser::parse(&deep).is_err());
    }
}
