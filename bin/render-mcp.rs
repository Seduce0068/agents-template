#!/usr/bin/env rust-script
//! `~/.agents/mcp.json` を正本として各ハーネスの MCP 設定を生成する。
//!
//! 対象:
//!   - Antigravity（App / IDE / CLI=agy）: `~/.gemini/config/mcp_config.json` (mcpServers, remote=serverUrl)
//!   - opencode            : `~/.config/opencode/opencode.jsonc` (mcp.servers, remote=url)
//! DSH は cordis.patch.yml が独自形式のため、スニペットを表示するだけ。
//!
//! ポータブルでないサーバ（opencode 専用ランチャー、LD_PRELOAD 依存）は対象外。
//! 秘密の値は出力しない。
//!
//! 元実装: `render-mcp.py`（同じ挙動を std のみで再現）。
//!
//! ```cargo
//! [package]
//! edition = "2021"
//! ```

#![forbid(unsafe_code)]
#![deny(warnings)]

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

fn fail(msg: &str) -> ! {
    eprintln!("{}", msg);
    std::process::exit(1);
}

fn home() -> PathBuf {
    match env::var_os("HOME") {
        Some(v) => PathBuf::from(v),
        None => fail("render-mcp.rs: HOME is not set"),
    }
}

// ---- minimal JSON (std only) ------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    /// 数値は元の表記を保持して再出力する。
    Number(String),
    Str(String),
    Array(Vec<Json>),
    /// 挿入順を保つ（Python の dict と同じ）。
    Object(Vec<(String, Json)>),
}

impl Json {
    /// Python の真偽値評価。
    fn truthy(&self) -> bool {
        match self {
            Json::Null => false,
            Json::Bool(b) => *b,
            Json::Number(raw) => raw.parse::<f64>().map(|v| v != 0.0).unwrap_or(true),
            Json::Str(s) => !s.is_empty(),
            Json::Array(a) => !a.is_empty(),
            Json::Object(o) => !o.is_empty(),
        }
    }

    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn get_mut(&mut self, key: &str) -> Option<&mut Json> {
        match self {
            Json::Object(o) => o.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// Python の `d[key] = value`（既存キーは位置を保って上書き、新規は末尾）。
    fn object_insert(&mut self, key: &str, value: Json) {
        if let Json::Object(o) = self {
            if let Some(slot) = o.iter_mut().find(|(k, _)| k == key) {
                slot.1 = value;
            } else {
                o.push((key.to_string(), value));
            }
        }
    }
}

struct Parser<'a> {
    src: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            src: s.as_bytes(),
            pos: 0,
        }
    }

    fn parse_document(&mut self) -> Result<Json, String> {
        self.skip_ws();
        let v = self.parse_value()?;
        self.skip_ws();
        if self.pos != self.src.len() {
            return Err(format!("extra data at byte {}", self.pos));
        }
        Ok(v)
    }

    fn skip_ws(&mut self) {
        while matches!(self.src.get(self.pos), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn parse_value(&mut self) -> Result<Json, String> {
        self.skip_ws();
        match self.src.get(self.pos).copied() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(Json::Str),
            Some(b't') => self.parse_literal("true", Json::Bool(true)),
            Some(b'f') => self.parse_literal("false", Json::Bool(false)),
            Some(b'n') => self.parse_literal("null", Json::Null),
            Some(c) if c == b'-' || c.is_ascii_digit() => self.parse_number(),
            Some(c) => Err(format!(
                "unexpected character '{}' at byte {}",
                c as char, self.pos
            )),
            None => Err("expecting value".to_string()),
        }
    }

    fn parse_literal(&mut self, lit: &str, value: Json) -> Result<Json, String> {
        if self.src[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Ok(value)
        } else {
            Err(format!("invalid literal at byte {}", self.pos))
        }
    }

    fn parse_object(&mut self) -> Result<Json, String> {
        self.pos += 1; // {
        let mut items: Vec<(String, Json)> = Vec::new();
        self.skip_ws();
        if self.src.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Ok(Json::Object(items));
        }
        loop {
            self.skip_ws();
            if self.src.get(self.pos) != Some(&b'"') {
                return Err(format!("expecting property name at byte {}", self.pos));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.src.get(self.pos) != Some(&b':') {
                return Err(format!("expecting ':' at byte {}", self.pos));
            }
            self.pos += 1;
            let value = self.parse_value()?;
            // Python の dict と同じく、重複キーは最初の位置を保って値を上書きする。
            if let Some(slot) = items.iter_mut().find(|(k, _)| *k == key) {
                slot.1 = value;
            } else {
                items.push((key, value));
            }
            self.skip_ws();
            match self.src.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Object(items));
                }
                _ => return Err(format!("expecting ',' or '}}' at byte {}", self.pos)),
            }
        }
    }

    fn parse_array(&mut self) -> Result<Json, String> {
        self.pos += 1; // [
        let mut items: Vec<Json> = Vec::new();
        self.skip_ws();
        if self.src.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.src.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Array(items));
                }
                _ => return Err(format!("expecting ',' or ']' at byte {}", self.pos)),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.pos += 1; // opening quote
        let mut out: Vec<u8> = Vec::new();
        loop {
            let b = match self.src.get(self.pos) {
                Some(b) => *b,
                None => return Err("unterminated string".to_string()),
            };
            match b {
                b'"' => {
                    self.pos += 1;
                    return String::from_utf8(out)
                        .map_err(|_| "invalid UTF-8 in string".to_string());
                }
                b'\\' => {
                    self.pos += 1;
                    let esc = match self.src.get(self.pos) {
                        Some(e) => *e,
                        None => return Err("unterminated escape".to_string()),
                    };
                    if esc == b'u' {
                        self.pos += 1;
                        let cp = self.parse_unicode_escape()?;
                        let ch = char::from_u32(cp).unwrap_or('\u{FFFD}');
                        let mut buf = [0u8; 4];
                        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        continue;
                    }
                    match esc {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'/' => out.push(b'/'),
                        b'b' => out.push(0x08),
                        b'f' => out.push(0x0c),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        other => {
                            return Err(format!("invalid escape '\\{}'", other as char));
                        }
                    }
                    self.pos += 1;
                }
                c if c < 0x20 => {
                    return Err("invalid control character in string".to_string());
                }
                c => {
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }

    fn parse_hex4(&mut self) -> Result<u32, String> {
        if self.pos + 4 > self.src.len() {
            return Err("invalid \\u escape".to_string());
        }
        let raw = std::str::from_utf8(&self.src[self.pos..self.pos + 4])
            .map_err(|_| "invalid \\u escape".to_string())?;
        let v = u32::from_str_radix(raw, 16).map_err(|_| "invalid \\u escape".to_string())?;
        self.pos += 4;
        Ok(v)
    }

    fn parse_unicode_escape(&mut self) -> Result<u32, String> {
        let hi = self.parse_hex4()?;
        if (0xD800..=0xDBFF).contains(&hi) {
            // サロゲートペアなら結合する。
            if self.src.get(self.pos) == Some(&b'\\') && self.src.get(self.pos + 1) == Some(&b'u') {
                let save = self.pos;
                self.pos += 2;
                let lo = self.parse_hex4()?;
                if (0xDC00..=0xDFFF).contains(&lo) {
                    return Ok(0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00));
                }
                self.pos = save;
            }
            return Ok(0xFFFD);
        }
        if (0xDC00..=0xDFFF).contains(&hi) {
            return Ok(0xFFFD);
        }
        Ok(hi)
    }

    fn parse_number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        if self.src.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        match self.src.get(self.pos).copied() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.src.get(self.pos), Some(c) if c.is_ascii_digit()) {
                    return Err(format!("invalid number at byte {}", start));
                }
            }
            Some(c) if c.is_ascii_digit() => {
                while matches!(self.src.get(self.pos), Some(c) if c.is_ascii_digit()) {
                    self.pos += 1;
                }
            }
            _ => return Err(format!("invalid number at byte {}", start)),
        }
        if self.src.get(self.pos) == Some(&b'.') {
            self.pos += 1;
            if !matches!(self.src.get(self.pos), Some(c) if c.is_ascii_digit()) {
                return Err(format!("invalid number at byte {}", start));
            }
            while matches!(self.src.get(self.pos), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        if matches!(self.src.get(self.pos), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.src.get(self.pos), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.src.get(self.pos), Some(c) if c.is_ascii_digit()) {
                return Err(format!("invalid number at byte {}", start));
            }
            while matches!(self.src.get(self.pos), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        let raw = std::str::from_utf8(&self.src[start..self.pos])
            .map_err(|_| "invalid number".to_string())?
            .to_string();
        Ok(Json::Number(raw))
    }
}

fn parse_json(text: &str) -> Result<Json, String> {
    Parser::new(text).parse_document()
}

fn parse_or_fail(text: &str, path: &Path) -> Json {
    match parse_json(text) {
        Ok(v) => v,
        Err(e) => fail(&format!(
            "render-mcp.rs: invalid JSON in {}: {}",
            path.display(),
            e
        )),
    }
}

fn quote_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Python の `json.dumps(value, indent=2, ensure_ascii=False)` 相当。
fn dump_json(value: &Json) -> String {
    dump_value(value, 0)
}

fn dump_value(value: &Json, level: usize) -> String {
    match value {
        Json::Null => "null".to_string(),
        Json::Bool(true) => "true".to_string(),
        Json::Bool(false) => "false".to_string(),
        Json::Number(raw) => raw.clone(),
        Json::Str(s) => quote_json(s),
        Json::Array(items) => {
            if items.is_empty() {
                return "[]".to_string();
            }
            let pad = "  ".repeat(level + 1);
            let close = "  ".repeat(level);
            let body: Vec<String> = items
                .iter()
                .map(|it| format!("{}{}", pad, dump_value(it, level + 1)))
                .collect();
            format!("[\n{}\n{}]", body.join(",\n"), close)
        }
        Json::Object(items) => {
            if items.is_empty() {
                return "{}".to_string();
            }
            let pad = "  ".repeat(level + 1);
            let close = "  ".repeat(level);
            let body: Vec<String> = items
                .iter()
                .map(|(k, v)| format!("{}{}: {}", pad, quote_json(k), dump_value(v, level + 1)))
                .collect();
            format!("{{\n{}\n{}}}", body.join(",\n"), close)
        }
    }
}

// ---- registry ---------------------------------------------------------------

#[derive(Debug, Clone)]
enum Spec {
    Remote {
        url: String,
        headers: Vec<(String, String)>,
    },
    Local {
        command: Vec<String>,
        env: Vec<(String, String)>,
    },
}

struct Paths {
    registry: PathBuf,
    antigravity: PathBuf,
    opencode: PathBuf,
}

/// `{env:NAME}` を環境変数で展開する。未設定なら元の表記を残す。
fn expand(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        if value[i..].starts_with("{env:") {
            let name_start = i + 5;
            let bytes = value.as_bytes();
            let mut j = name_start;
            if j < bytes.len() && (bytes[j].is_ascii_alphabetic() || bytes[j] == b'_') {
                j += 1;
                while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'}' {
                    let name = &value[name_start..j];
                    match env::var_os(name) {
                        Some(v) => out.push_str(&v.to_string_lossy()),
                        None => out.push_str(&value[i..=j]),
                    }
                    i = j + 1;
                    continue;
                }
            }
        }
        let ch = value[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn object_entries(value: &Json) -> &[(String, Json)] {
    match value {
        Json::Object(o) => o,
        _ => fail("render-mcp.rs: expected an object in mcp.json"),
    }
}

fn string_value(value: &Json) -> &str {
    match value {
        Json::Str(s) => s,
        _ => fail("render-mcp.rs: expected a string in mcp.json"),
    }
}

fn targets_include_antigravity(targets: &Json) -> bool {
    match targets {
        Json::Array(a) => a
            .iter()
            .any(|v| matches!(v, Json::Str(s) if s == "antigravity")),
        Json::Object(o) => o.iter().any(|(k, _)| k == "antigravity"),
        Json::Str(s) => s.contains("antigravity"),
        _ => false,
    }
}

fn load_registry(paths: &Paths) -> (Vec<(String, Spec)>, Vec<String>) {
    let text = fs::read_to_string(&paths.registry).unwrap_or_else(|e| {
        fail(&format!(
            "render-mcp.rs: {}: {}",
            paths.registry.display(),
            e
        ))
    });
    let cfg = parse_or_fail(&text, &paths.registry);
    let mut out: Vec<(String, Spec)> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let servers: &[(String, Json)] = match cfg.get("servers") {
        Some(v) if v.truthy() => object_entries(v),
        _ => &[],
    };
    for (name, entry) in servers {
        if !entry.get("enabled").map(|v| v.truthy()).unwrap_or(false) {
            continue;
        }
        let harnesses = entry.get("harnesses").filter(|v| v.truthy());
        let harness = match harnesses.and_then(|h| h.get("opencode")) {
            Some(v) if v.truthy() => Some(v),
            _ => harnesses.and_then(|h| h.get("dsh")),
        };
        let Some(d) = harness else {
            continue;
        };
        if matches!(d.get("supported"), Some(Json::Bool(false))) {
            continue;
        }
        // targets があれば明示的に選択（antigravity へ配布）。JSON null は Python の None と同じ扱い。
        let targets = entry.get("targets").filter(|v| !matches!(v, Json::Null));
        let selected = targets.map(targets_include_antigravity).unwrap_or(false);
        if targets.is_some() && !selected {
            continue;
        }
        if let Some(url) = d.get("url").filter(|v| v.truthy()) {
            let url = expand(string_value(url));
            let mut headers: Vec<(String, String)> = Vec::new();
            if let Some(hs) = d.get("headers").filter(|v| v.truthy()) {
                for (k, v) in object_entries(hs) {
                    headers.push((k.clone(), expand(string_value(v))));
                }
            }
            out.push((name.clone(), Spec::Remote { url, headers }));
            continue;
        }
        let mut cmd_values: Vec<&Json> = Vec::new();
        match d.get("command") {
            Some(Json::Array(a)) => cmd_values.extend(a.iter()),
            Some(v) => cmd_values.push(v),
            None => {}
        }
        let command: Vec<String> = cmd_values
            .into_iter()
            .filter(|v| v.truthy())
            .map(|v| expand(string_value(v)))
            .collect();
        let env_source = d
            .get("environment")
            .filter(|v| v.truthy())
            .or_else(|| d.get("env").filter(|v| v.truthy()));
        let mut env_pairs: Vec<(String, String)> = Vec::new();
        if let Some(ev) = env_source {
            for (k, v) in object_entries(ev) {
                env_pairs.push((k.clone(), expand(string_value(v))));
            }
        }
        let portable = selected
            || (!command.iter().any(|c| c.contains("opencode"))
                && !env_pairs.iter().any(|(k, _)| k == "LD_PRELOAD"));
        if !portable {
            skipped.push(name.clone());
            continue;
        }
        out.push((
            name.clone(),
            Spec::Local {
                command,
                env: env_pairs,
            },
        ));
    }
    (out, skipped)
}

// ---- opencode (JSONC) -------------------------------------------------------

fn strip_jsonc(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut in_str = false;
    let mut esc = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_str = true;
            out.push(c);
            i += 1;
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i += 2;
            continue;
        }
        out.push(c);
        i += 1;
    }
    // 末尾カンマ `,(\s*[}\]])` の除去。
    let chars: Vec<char> = out.chars().collect();
    let mut cleaned = String::with_capacity(out.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == ',' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && (chars[j] == '}' || chars[j] == ']') {
                i += 1;
                continue;
            }
        }
        cleaned.push(chars[i]);
        i += 1;
    }
    cleaned
}

/// `"servers"` の直後の `{ ... }` の範囲（開始 `{` と対応する `}`）を返す。
fn servers_object(text: &str) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let a = text.find("\"servers\"")?;
    let b = a + text[a..].find('{')?;
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    let mut i = b;
    while i < bytes.len() {
        let ch = bytes[i];
        if in_str {
            if esc {
                esc = false;
            } else if ch == b'\\' {
                esc = true;
            } else if ch == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if ch == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        if ch == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if ch == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i += 2;
            continue;
        }
        if ch == b'{' {
            depth += 1;
        } else if ch == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some((b, i));
            }
        }
        i += 1;
    }
    None
}

/// トップレベルの `"name": { ... }` ブロックの範囲を返す。
fn key_block(text: &str, name: &str) -> Option<(usize, usize)> {
    let pat = format!("\"{}\"", name);
    let bytes = text.as_bytes();
    let mut search = 0;
    while let Some(rel) = text[search..].find(&pat) {
        let idx = search + rel;
        let mut j = idx + pat.len();
        while j < bytes.len() && matches!(bytes[j], b' ' | b'\t' | b'\r' | b'\n') {
            j += 1;
        }
        if j < bytes.len() && bytes[j] == b':' {
            let mut k = j + 1;
            while k < bytes.len() && matches!(bytes[k], b' ' | b'\t' | b'\r' | b'\n') {
                k += 1;
            }
            if k < bytes.len() && bytes[k] == b'{' {
                let mut depth = 0i32;
                let mut in_str = false;
                let mut esc = false;
                let mut m = k;
                while m < bytes.len() {
                    let ch = bytes[m];
                    if in_str {
                        if esc {
                            esc = false;
                        } else if ch == b'\\' {
                            esc = true;
                        } else if ch == b'"' {
                            in_str = false;
                        }
                        m += 1;
                        continue;
                    }
                    if ch == b'"' {
                        in_str = true;
                        m += 1;
                        continue;
                    }
                    if ch == b'/' && m + 1 < bytes.len() && bytes[m + 1] == b'/' {
                        while m < bytes.len() && bytes[m] != b'\n' {
                            m += 1;
                        }
                        continue;
                    }
                    if ch == b'/' && m + 1 < bytes.len() && bytes[m + 1] == b'*' {
                        m += 2;
                        while m + 1 < bytes.len() && !(bytes[m] == b'*' && bytes[m + 1] == b'/') {
                            m += 1;
                        }
                        m += 2;
                        continue;
                    }
                    if ch == b'{' {
                        depth += 1;
                    } else if ch == b'}' {
                        depth -= 1;
                        if depth == 0 {
                            return Some((idx, m + 1));
                        }
                    }
                    m += 1;
                }
            }
        }
        search = idx + 1;
    }
    None
}

fn opencode_value(spec: &Spec) -> Json {
    match spec {
        Spec::Remote { url, headers } => {
            let mut o: Vec<(String, Json)> = vec![
                ("type".to_string(), Json::Str("remote".to_string())),
                ("url".to_string(), Json::Str(url.clone())),
            ];
            if !headers.is_empty() {
                o.push((
                    "headers".to_string(),
                    Json::Object(
                        headers
                            .iter()
                            .map(|(k, v)| (k.clone(), Json::Str(v.clone())))
                            .collect(),
                    ),
                ));
            }
            Json::Object(o)
        }
        Spec::Local { command, env } => {
            let mut o: Vec<(String, Json)> = vec![
                ("type".to_string(), Json::Str("local".to_string())),
                (
                    "command".to_string(),
                    Json::Array(command.iter().map(|c| Json::Str(c.clone())).collect()),
                ),
            ];
            if !env.is_empty() {
                o.push((
                    "environment".to_string(),
                    Json::Object(
                        env.iter()
                            .map(|(k, v)| (k.clone(), Json::Str(v.clone())))
                            .collect(),
                    ),
                ));
            }
            Json::Object(o)
        }
    }
}

fn write_opencode(paths: &Paths, servers: &[(String, Spec)]) -> String {
    let mut text = fs::read_to_string(&paths.opencode).unwrap_or_else(|e| {
        fail(&format!(
            "render-mcp.rs: {}: {}",
            paths.opencode.display(),
            e
        ))
    });
    let mut close = match servers_object(&text) {
        Some((_, close)) => close,
        None => return "opencode: servers object not found (skipped)".to_string(),
    };
    let mut changed = 0usize;
    for (name, spec) in servers {
        let mut block = dump_json(&opencode_value(spec));
        block = block.replace('\n', "\n      ");
        block = format!("      \"{}\": {}", name, block);
        if let Some((start, end)) = key_block(&text, name) {
            let replacement = block.trim_start();
            text = format!("{}{}{}", &text[..start], replacement, &text[end..]);
        } else {
            let mut before = text[..close].trim_end().to_string();
            if !before.ends_with(',') {
                before.push(',');
            }
            text = format!("{}\n{}\n    {}", before, block, &text[close..]);
        }
        close = match servers_object(&text) {
            Some((_, close)) => close,
            None => fail("render-mcp.rs: servers object lost while merging"),
        };
        changed += 1;
    }
    // 検証してから書き込む（壊れた JSONC を残さない）。
    if let Err(e) = parse_json(&strip_jsonc(&text)) {
        fail(&format!(
            "render-mcp.rs: opencode.jsonc would be invalid: {}",
            e
        ));
    }
    backup_private_file(&paths.opencode).unwrap_or_else(|e| {
        fail(&format!(
            "render-mcp.rs: backup {}: {}",
            paths.opencode.display(),
            e
        ))
    });
    fs::write(&paths.opencode, &text).unwrap_or_else(|e| {
        fail(&format!(
            "render-mcp.rs: {}: {}",
            paths.opencode.display(),
            e
        ))
    });
    // INVARIANT: opencode.jsonc は expanded な秘密値を含み得るため常に 0600 とする。
    fs::set_permissions(&paths.opencode, fs::Permissions::from_mode(0o600)).unwrap_or_else(|e| {
        fail(&format!(
            "render-mcp.rs: chmod {}: {}",
            paths.opencode.display(),
            e
        ))
    });
    format!("opencode: {} servers merged", changed)
}

fn write_antigravity(paths: &Paths, servers: &[(String, Spec)]) -> String {
    let mut data = if paths.antigravity.exists() {
        let text = fs::read_to_string(&paths.antigravity).unwrap_or_else(|e| {
            fail(&format!(
                "render-mcp.rs: {}: {}",
                paths.antigravity.display(),
                e
            ))
        });
        parse_or_fail(&text, &paths.antigravity)
    } else {
        Json::Object(Vec::new())
    };
    if !matches!(data, Json::Object(_)) {
        fail("render-mcp.rs: mcp_config.json is not an object");
    }
    if data.get("mcpServers").is_none() {
        data.object_insert("mcpServers", Json::Object(Vec::new()));
    }
    for (name, spec) in servers {
        let value = match spec {
            Spec::Remote { url, headers } => {
                let mut o: Vec<(String, Json)> =
                    vec![("serverUrl".to_string(), Json::Str(url.clone()))];
                if !headers.is_empty() {
                    o.push((
                        "headers".to_string(),
                        Json::Object(
                            headers
                                .iter()
                                .map(|(k, v)| (k.clone(), Json::Str(v.clone())))
                                .collect(),
                        ),
                    ));
                }
                Json::Object(o)
            }
            Spec::Local { command, env } => {
                let Some(first) = command.first() else {
                    fail(&format!(
                        "render-mcp.rs: server '{}' has an empty command",
                        name
                    ));
                };
                let mut o: Vec<(String, Json)> = vec![
                    ("command".to_string(), Json::Str(first.clone())),
                    (
                        "args".to_string(),
                        Json::Array(command[1..].iter().map(|c| Json::Str(c.clone())).collect()),
                    ),
                ];
                if !env.is_empty() {
                    o.push((
                        "env".to_string(),
                        Json::Object(
                            env.iter()
                                .map(|(k, v)| (k.clone(), Json::Str(v.clone())))
                                .collect(),
                        ),
                    ));
                }
                Json::Object(o)
            }
        };
        match data.get_mut("mcpServers") {
            Some(cur @ Json::Object(_)) => cur.object_insert(name, value),
            _ => fail("render-mcp.rs: mcpServers is not an object"),
        }
    }
    let count = match data.get("mcpServers") {
        Some(Json::Object(o)) => o.len(),
        _ => 0,
    };
    let rendered = format!("{}\n", dump_json(&data));
    fs::write(&paths.antigravity, rendered).unwrap_or_else(|e| {
        fail(&format!(
            "render-mcp.rs: {}: {}",
            paths.antigravity.display(),
            e
        ))
    });
    fs::set_permissions(&paths.antigravity, fs::Permissions::from_mode(0o600)).unwrap_or_else(
        |e| {
            fail(&format!(
                "render-mcp.rs: chmod {}: {}",
                paths.antigravity.display(),
                e
            ))
        },
    );
    format!("antigravity: {} servers", count)
}

fn dsh_snippet(servers: &[(String, Spec)]) -> String {
    let mut lines: Vec<String> = vec!["# DSH 用（cordis.patch.yml に手動で追記）".to_string()];
    for (name, spec) in servers {
        match spec {
            Spec::Remote { url, .. } => {
                lines.push(format!("- id: mcp-{}", name));
                lines.push("  name: '@deepseek-ai/dsh-mcp-client'".to_string());
                lines.push("  config:".to_string());
                lines.push(format!("    serverName: {}", name));
                lines.push(format!("    url: {}", url));
            }
            Spec::Local { .. } => lines.push(format!("# {}: local (DSH では未対応)", name)),
        }
    }
    lines.join("\n")
}

fn main() -> ExitCode {
    let home = home();
    let paths = Paths {
        registry: home.join(".agents/mcp.json"),
        antigravity: home.join(".gemini/config/mcp_config.json"),
        opencode: home.join(".config/opencode/opencode.jsonc"),
    };
    let (servers, skipped) = load_registry(&paths);
    let mut names: Vec<&str> = servers.iter().map(|(n, _)| n.as_str()).collect();
    names.sort_unstable();
    println!("registry: {}", names.join(", "));
    if !skipped.is_empty() {
        let mut s = skipped.clone();
        s.sort_unstable();
        println!("skipped (opencode-only): {}", s.join(", "));
    }
    println!("{}", write_antigravity(&paths, &servers));
    if !env::args().any(|a| a == "--no-opencode") {
        println!("{}", write_opencode(&paths, &servers));
    }
    println!();
    println!("{}", dsh_snippet(&servers));
    ExitCode::SUCCESS
}

/// Create a unique, owner-only (0600) backup alongside `src` instead of a
/// predictable world-accessible `/tmp` path (avoids symlink/clobber and
/// permission-leak risks).
fn backup_private_file(src: &Path) -> Result<PathBuf, std::io::Error> {
    let bytes = fs::read(src)?;
    let parent = src
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = src
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "config".to_string());
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    for attempt in 0u32..16 {
        let candidate = if attempt == 0 {
            parent.join(format!("{}.bak.{}.{}", file_name, pid, nanos))
        } else {
            parent.join(format!("{}.bak.{}.{}.{}", file_name, pid, nanos, attempt))
        };
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&candidate)
        {
            Ok(mut file) => {
                file.write_all(&bytes)?;
                file.sync_all()?;
                // Ensure 0600 even if umask was unusual.
                fs::set_permissions(&candidate, fs::Permissions::from_mode(0o600))?;
                return Ok(candidate);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "could not allocate unique backup filename",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_private_file_uses_parent_dir_mode_0600_and_unique_names() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!(
            "render_mcp_backup_test_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).unwrap();
        let cfg = dir.join("opencode.jsonc");
        let original = "{\n  \"mcp\": { \"servers\": {} }\n}\n";
        fs::write(&cfg, original).unwrap();

        let bak1 = backup_private_file(&cfg).unwrap();
        let bak2 = backup_private_file(&cfg).unwrap();

        assert_eq!(bak1.parent(), Some(dir.as_path()));
        assert_eq!(bak2.parent(), Some(dir.as_path()));
        assert_ne!(bak1, bak2);
        assert_eq!(fs::read_to_string(&bak1).unwrap(), original);
        assert_eq!(fs::read_to_string(&bak2).unwrap(), original);
        assert_eq!(fs::metadata(&bak1).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(fs::metadata(&bak2).unwrap().permissions().mode() & 0o777, 0o600);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_opencode_forces_mode_0600_on_existing_world_readable_file() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let fake_home = env::temp_dir().join(format!(
            "render_mcp_opencode_perm_test_{}_{}",
            std::process::id(),
            nanos
        ));
        let registry_dir = fake_home.join(".agents");
        let opencode_dir = fake_home.join(".config/opencode");
        fs::create_dir_all(&registry_dir).unwrap();
        fs::create_dir_all(&opencode_dir).unwrap();

        let var = format!("RENDER_MCP_TEST_TOKEN_{}_{}", std::process::id(), nanos);
        let secret = format!("test-secret-{}", nanos);
        env::set_var(&var, &secret);

        let registry = registry_dir.join("mcp.json");
        fs::write(
            &registry,
            format!(
                "{{\n  \"servers\": {{\n    \"demo\": {{\n      \"enabled\": true,\n      \"harnesses\": {{\n        \"opencode\": {{ \"url\": \"https://example.invalid/mcp?token={{env:{var}}}\" }}\n      }}\n    }}\n  }}\n}}\n"
            ),
        )
        .unwrap();

        let opencode = opencode_dir.join("opencode.jsonc");
        fs::write(
            &opencode,
            "{\n  \"mcp\": {\n    \"servers\": {\n      \"existing\": {\n        \"type\": \"remote\",\n        \"url\": \"https://example.invalid/existing\"\n      }\n    }\n  }\n}\n",
        )
        .unwrap();
        fs::set_permissions(&opencode, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            fs::metadata(&opencode).unwrap().permissions().mode() & 0o777,
            0o644
        );

        let paths = Paths {
            registry,
            antigravity: fake_home.join(".gemini/config/mcp_config.json"),
            opencode: opencode.clone(),
        };
        let (servers, _skipped) = load_registry(&paths);
        let summary = write_opencode(&paths, &servers);
        assert!(summary.contains("1 servers merged"), "{}", summary);

        let mode = fs::metadata(&opencode).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let text = fs::read_to_string(&opencode).unwrap();
        assert!(
            text.contains(&secret),
            "expanded value missing from opencode.jsonc"
        );

        env::remove_var(&var);
        let _ = fs::remove_dir_all(&fake_home);
    }
}
