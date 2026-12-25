//! ```cargo
//! [dependencies]
//! serde_json = "1"
//! serde_yaml = "0.9"
//! ```
//!
//! MCP 設定の同期・検証ツール。
//!
//! 正本: `~/.agents/mcp.json`
//!   servers.<name>.harnesses.<harness> が各ハーネスのネイティブ表現を持つ。
//!   ハーネス側が `{"supported": false}` の場合は「そのハーネスでは使わない」を意味する。
//!
//! 使い方:
//!   mcp-sync.rs --check           opencode.jsonc と mcp.json の一致を検査（差分があれば exit 1）
//!   mcp-sync.rs --check-dsh       DSH プロファイルの MCP 行と mcp.json の一致を検査
//!   mcp-sync.rs --emit-opencode   opencode 用の MCP ブロック断片を generated/ へ出力
//!   mcp-sync.rs --emit-dsh        DSH 用の MCP パッチ断片を generated/ へ出力
//!   mcp-sync.rs --list            正本のサーバ一覧を表示

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn home() -> PathBuf {
    env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .or_else(|| env::var_os("USERPROFILE").filter(|v| !v.is_empty()))
        .map(PathBuf::from)
        .expect("HOME or USERPROFILE is required")
}

fn agents_root() -> PathBuf {
    match env::var("DSH_AGENTS_HOME") {
        Ok(v) if !v.trim().is_empty() => PathBuf::from(v),
        _ => home().join(".agents"),
    }
}

/// JSONC（コメントと末尾カンマ）を素の JSON へ落とす。
fn strip_jsonc(src: &str) -> String {
    let bytes: Vec<char> = src.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    let mut in_str = false;
    let mut esc = false;
    while i < bytes.len() {
        let c = bytes[i];
        let n = if i + 1 < bytes.len() { bytes[i + 1] } else { '\0' };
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
        if c == '/' && n == '/' {
            while i < bytes.len() && bytes[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && n == '*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == '*' && bytes[i + 1] == '/') {
                i += 1;
            }
            i += 2;
            continue;
        }
        out.push(c);
        i += 1;
    }
    // 末尾カンマを除去
    let mut res: Vec<char> = Vec::with_capacity(out.len());
    let mut s2 = false;
    let mut e2 = false;
    let mut j = 0usize;
    while j < out.len() {
        let c = out[j];
        if s2 {
            res.push(c);
            if e2 {
                e2 = false;
            } else if c == '\\' {
                e2 = true;
            } else if c == '"' {
                s2 = false;
            }
            j += 1;
            continue;
        }
        if c == '"' {
            s2 = true;
            res.push(c);
            j += 1;
            continue;
        }
        if c == ',' {
            let mut k = j + 1;
            while k < out.len() && out[k].is_whitespace() {
                k += 1;
            }
            if k < out.len() && (out[k] == '}' || out[k] == ']') {
                j += 1;
                continue;
            }
        }
        res.push(c);
        j += 1;
    }
    res.into_iter().collect()
}

/// 正本のエントリ。
#[derive(Debug, Clone)]
struct Server {
    name: String,
    description: String,
    /// 正本の `$comment`（元設定の詳細コメント。生成時にそのまま出力する）。
    comment: Option<String>,
    enabled: bool,
    opencode: Option<serde_json::Value>,
    opencode_unsupported: Option<String>,
    dsh: Option<serde_json::Value>,
    dsh_unsupported: Option<String>,
    /// 比較時に値を無視するヘッダ名（秘密を正本に置かないため）。
    redact: Vec<String>,
}

fn load_servers() -> Result<Vec<Server>, String> {
    let path = agents_root().join("mcp.json");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let doc: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("{}: {e}", path.display()))?;
    let servers = doc
        .get("servers")
        .and_then(|v| v.as_object())
        .ok_or_else(|| "servers オブジェクトがありません".to_string())?;
    let mut out = Vec::new();
    for (name, entry) in servers {
        let harnesses = entry.get("harnesses").and_then(|v| v.as_object());
        let pick = |key: &str| -> (Option<serde_json::Value>, Option<String>) {
            let Some(h) = harnesses.and_then(|h| h.get(key)) else {
                return (None, None);
            };
            if h.get("supported").and_then(|v| v.as_bool()) == Some(false) {
                let reason = h
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unsupported")
                    .to_string();
                return (None, Some(reason));
            }
            if let Some(reason) = h.get("reason").and_then(|v| v.as_str()) {
                return (None, Some(reason.to_string()));
            }
            (Some(h.clone()), None)
        };
        let (opencode, opencode_unsupported) = pick("opencode");
        let (dsh, dsh_unsupported) = pick("dsh");
        out.push(Server {
            name: name.clone(),
            description: entry
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            enabled: entry.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true),
            comment: entry.get("$comment").and_then(|c| c.as_array()).map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            }),
            opencode,
            opencode_unsupported,
            dsh,
            dsh_unsupported,
            redact: entry
                .get("redact")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                .unwrap_or_default(),
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// 正本の opencode 表現を実際の opencode.jsonc の表現へ正規化する。
fn normalize_opencode(v: &serde_json::Value) -> serde_json::Value {
    let mut obj = v.as_object().cloned().unwrap_or_default();
    // 正本側の付帯キーは比較対象から外す
    obj.remove("profiles");
    obj.remove("supported");
    obj.remove("reason");
    obj.remove("$comment");
    // disabled はサーバ単位の enabled から導出するため、定義側の値は使わない
    obj.remove("disabled");
    serde_json::Value::Object(obj)
}

fn normalize_actual_opencode(v: &serde_json::Value) -> serde_json::Value {
    let mut obj = v.as_object().cloned().unwrap_or_default();
    obj.remove("disabled");
    serde_json::Value::Object(obj)
}

/// 比較対象から秘密ヘッダを取り除く（値の一致は求めない）。
fn drop_redacted(v: &mut serde_json::Value, keys: &[String]) {
    if let Some(h) = v.get_mut("headers").and_then(|h| h.as_object_mut()) {
        for k in keys {
            h.remove(k);
        }
    }
}

/// 出力に秘密が混ざらないよう `Bearer ...` を伏せる。
fn mask_secrets(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(pos) = rest.find("Bearer ") {
        let (head, tail) = rest.split_at(pos + "Bearer ".len());
        out.push_str(head);
        match tail.find('"') {
            Some(end) => {
                out.push_str("<redacted>");
                rest = &tail[end..];
            }
            None => {
                out.push_str("<redacted>");
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

const REDACTED: &str = "<redacted>";

/// 秘密を含みうる鍵名か（大文字小文字・区切り文字の違いを吸収して判定する）。
fn is_secret_key_name(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    [
        "token",
        "secret",
        "password",
        "passwd",
        "key",
        "credential",
        "authorization",
        "cookie",
        "session",
        "bearer",
        "jwt",
        "signature",
    ]
    .iter()
    .any(|needle| k.contains(needle))
}

/// 値そのものではなく鍵名で「配下の値をすべて伏せる」対象を判定する。
fn is_always_masked_container(key: &str) -> bool {
    matches!(
        key.to_ascii_lowercase().as_str(),
        "headers" | "environment" | "env"
    )
}

/// 差分表示専用のマスク。headers / environment の全値と、秘密らしい鍵の配下を再帰的に伏せる。
fn mask_for_diff(v: &serde_json::Value) -> serde_json::Value {
    mask_value(v, false)
}

fn mask_value(v: &serde_json::Value, force: bool) -> serde_json::Value {
    match v {
        serde_json::Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (key, child) in map {
                let forced = force || is_always_masked_container(key) || is_secret_key_name(key);
                let masked = if !force
                    && (key.eq_ignore_ascii_case("args") || key.eq_ignore_ascii_case("command"))
                {
                    mask_command_value(child)
                } else {
                    mask_value(child, forced)
                };
                out.insert(key.clone(), masked);
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.iter().map(|item| mask_value(item, force)).collect())
        }
        serde_json::Value::String(_)
        | serde_json::Value::Number(_)
        | serde_json::Value::Bool(_) => {
            if force {
                serde_json::Value::String(REDACTED.to_string())
            } else {
                v.clone()
            }
        }
        other => other.clone(),
    }
}

/// command / args は鍵を持たない配列なので、フラグ名・`KEY=value`・既知のトークン形で秘密を伏せる。
fn mask_command_value(v: &serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Array(items) => {
            let mut mask_next = false;
            serde_json::Value::Array(
                items
                    .iter()
                    .map(|item| match item.as_str() {
                        Some(s) => serde_json::Value::String(mask_arg(s, &mut mask_next)),
                        None => mask_value(item, false),
                    })
                    .collect(),
            )
        }
        serde_json::Value::String(s) => {
            let mut mask_next = false;
            serde_json::Value::String(
                s.split(' ')
                    .map(|part| mask_arg(part, &mut mask_next))
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        }
        other => mask_value(other, false),
    }
}

fn mask_arg(arg: &str, mask_next: &mut bool) -> String {
    let is_flag = arg.starts_with('-') && arg.len() > 1;
    if *mask_next && !is_flag {
        *mask_next = false;
        return REDACTED.to_string();
    }
    *mask_next = false;

    if let Some((head, _)) = arg.split_once('=') {
        if is_secret_key_name(head.trim_start_matches('-')) {
            return format!("{head}={REDACTED}");
        }
    }
    if let Some(flag) = arg.strip_prefix('-') {
        if is_secret_key_name(flag.trim_start_matches('-')) {
            *mask_next = true;
            return arg.to_string();
        }
    }
    if looks_like_secret(arg) {
        REDACTED.to_string()
    } else {
        arg.to_string()
    }
}

/// 鍵名が分からない文字列向けの保険。代表的なトークン接頭辞と長い不透明文字列だけを対象にする。
fn looks_like_secret(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    if [
        "bearer ",
        "sk-",
        "sk_",
        "ghp_",
        "gho_",
        "ghs_",
        "github_pat_",
        "xoxb-",
        "xoxp-",
        "xoxa-",
        "akia",
        "asia",
        "-----begin",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix) || lower.contains(&format!(" {prefix}")))
    {
        return true;
    }
    s.len() >= 32
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "+/=_-.".contains(c))
}

fn check_opencode(servers: &[Server], jsonc_path: &Path) -> Result<usize, String> {
    let text = fs::read_to_string(jsonc_path).map_err(|e| format!("{}: {e}", jsonc_path.display()))?;
    let doc: serde_json::Value = serde_json::from_str(&strip_jsonc(&text))
        .map_err(|e| format!("{}: JSON として解釈できません: {e}", jsonc_path.display()))?;
    let actual = doc
        .get("mcp")
        .and_then(|v| v.get("servers"))
        .and_then(|v| v.as_object())
        .ok_or_else(|| "mcp.servers がありません".to_string())?;

    let mut problems = 0usize;
    for s in servers {
        match (&s.opencode, actual.get(&s.name)) {
            (Some(expected), Some(found)) => {
                let mut want = normalize_opencode(expected);
                let mut got = normalize_actual_opencode(found);
                drop_redacted(&mut want, &s.redact);
                drop_redacted(&mut got, &s.redact);
                if want != got {
                    println!("diff: {} の定義が正本と一致しません", s.name);
                    let w = mask_secrets(
                        &serde_json::to_string(&mask_for_diff(&want)).unwrap_or_default(),
                    );
                    let g = mask_secrets(
                        &serde_json::to_string(&mask_for_diff(&got)).unwrap_or_default(),
                    );
                    println!("  expected: {}", truncate(&w, 300));
                    println!("  actual  : {}", truncate(&g, 300));
                    problems += 1;
                }
                let want_disabled = !s.enabled;
                let got_disabled = found.get("disabled").and_then(|v| v.as_bool()).unwrap_or(false);
                if want_disabled != got_disabled {
                    println!(
                        "diff: {} の enabled 状態が不一致（正本 enabled={} / 実ファイル disabled={}）",
                        s.name, s.enabled, got_disabled
                    );
                    problems += 1;
                }
            }
            (Some(_), None) => {
                println!("diff: {} が opencode.jsonc にありません", s.name);
                problems += 1;
            }
            (None, Some(_)) => {
                if let Some(reason) = &s.opencode_unsupported {
                    println!("diff: {} は opencode では未対応のはず（{reason}）だが実ファイルにあります", s.name);
                    problems += 1;
                }
            }
            (None, None) => {}
        }
    }
    // mcp.json にないサーバが実ファイルにある場合
    let known: std::collections::BTreeSet<&String> = servers.iter().map(|s| &s.name).collect();
    for name in actual.keys() {
        if !known.contains(name) {
            println!("diff: {} が実ファイルにありますが正本（mcp.json）にありません", name);
            problems += 1;
        }
    }
    Ok(problems)
}

/// DSH プロファイルの cordis.patch.yml から `serverName` を抽出する。
fn dsh_server_names(patch: &Path) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(patch).map_err(|e| format!("{}: {e}", patch.display()))?;
    let doc: serde_yaml::Value = serde_yaml::from_str(&text)
        .map_err(|e| format!("{}: YAML として読めません: {e}", patch.display()))?;
    let mut out = Vec::new();
    collect_server_names(&doc, &mut out);
    Ok(out)
}

fn collect_server_names(value: &serde_yaml::Value, out: &mut Vec<String>) {
    match value {
        serde_yaml::Value::Mapping(map) => {
            for (key, value) in map {
                if key.as_str() == Some("serverName") {
                    if let Some(name) = value.as_str() {
                        out.push(name.to_string());
                    }
                }
                collect_server_names(value, out);
            }
        }
        serde_yaml::Value::Sequence(seq) => {
            for value in seq {
                collect_server_names(value, out);
            }
        }
        _ => {}
    }
}

fn check_dsh(servers: &[Server], profiles: &[(&str, PathBuf)]) -> Result<usize, String> {
    let mut problems = 0usize;
    for (profile, path) in profiles {
        if !path.exists() {
            println!("skip: {profile} の {path:?} が存在しません");
            continue;
        }
        let found = dsh_server_names(path)?;
        for s in servers {
            let expected = match &s.dsh {
                Some(v) => {
                    let scoped = v
                        .get("profiles")
                        .and_then(|p| p.as_array())
                        .map(|a| a.iter().any(|x| x.as_str() == Some(profile)))
                        .unwrap_or(true);
                    if !scoped {
                        continue;
                    }
                    v.get("serverName")
                        .and_then(|x| x.as_str())
                        .map(str::to_string)
                        .unwrap_or_else(|| s.name.clone())
                }
                None => continue,
            };
            if !found.contains(&expected) {
                println!("diff: {profile} に DSH サーバ {expected} がありません（正本: {}）", s.name);
                problems += 1;
            }
        }
        for name in &found {
            let known = servers.iter().any(|s| {
                s.dsh
                    .as_ref()
                    .and_then(|v| v.get("serverName").and_then(|x| x.as_str()))
                    .map(|x| x == name)
                    .unwrap_or(false)
            });
            if !known {
                println!("diff: {profile} に {name} がありますが正本（mcp.json）にありません");
                problems += 1;
            }
        }
    }
    Ok(problems)
}

/// opencode.jsonc の `mcp` ブロック全体を生成する（コメント付き・インデント付き）。
fn render_opencode_block(servers: &[Server]) -> String {
    let mut out = String::new();
    out.push_str("  \"mcp\": {\n");
    out.push_str("    // このブロックは ~/.agents/bin/mcp-sync.rs --apply が生成する。直接編集しない。\n");
    out.push_str("    // 正本: ~/.agents/mcp.json\n");
    out.push_str("    \"servers\": {\n");
    let last_enabled = servers
        .iter()
        .filter(|s| s.opencode.is_some())
        .map(|s| s.name.clone())
        .next_back();
    for s in servers {
        let Some(v) = &s.opencode else { continue };
        let is_last = last_enabled.as_deref() == Some(s.name.as_str());
        // 説明コメント（正本の $comment があればそれを使う）
        let comment = s
            .comment
            .clone()
            .unwrap_or_else(|| s.description.clone());
        // 正本の行構造を尊重する（改行は保持、長い行だけ折り返す）
        for logical in comment.split('\n') {
            for line in wrap_comment(logical, 86) {
                out.push_str(&format!("      // {line}\n"));
            }
        }
        // enabled から disabled を導出して注入する（正本は enabled のみを持つ）
        let mut entry = normalize_opencode(v);
        if let Some(obj) = entry.as_object_mut() {
            obj.insert("disabled".into(), serde_json::Value::Bool(!s.enabled));
        }
        out.push_str(&format!(
            "      \"{}\": {}{}\n",
            s.name,
            render_json_value(&entry),
            if is_last { "" } else { "," }
        ));
    }
    out.push_str("    }\n");
    out.push_str("  }");
    out
}

/// 長いコメントを折り返す（日本語幅は概算2として数える）。
fn wrap_comment(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut w = 0usize;
    for ch in text.chars() {
        let cw = if ch.is_ascii() { 1 } else { 2 };
        if w + cw > width && !current.is_empty() {
            lines.push(current.clone());
            current.clear();
            w = 0;
        }
        current.push(ch);
        w += cw;
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// JSON 値を 6 スペース基準で整形する（サーバ本体）。
fn render_json_value(v: &serde_json::Value) -> String {
    let pretty = serde_json::to_string_pretty(v).unwrap_or_default();
    let mut out = String::new();
    for (i, line) in pretty.lines().enumerate() {
        if i == 0 {
            out.push_str(line);
        } else {
            out.push_str(&format!("\n      {line}"));
        }
    }
    out
}

/// YAML の double-quoted スカラーを生成する。
///
/// JSON 文字列と同じエスケープだけを使う（JSON の文字列エスケープは YAML の
/// double-quoted スカラーの部分集合）。`@` 始まり・`{...}`・` #`・`: ` などを
/// 含む値でも、プレーンスカラーやマッピングとして誤解釈されない。
fn yaml_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            // YAML 1.1 系のパーサは行区切りとして畳み込むため、明示的にエスケープする
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// args 要素を YAML スカラーにする。文字列は quote し、数値は型を保つ。
fn yaml_arg_scalar(value: &serde_json::Value, context: &str) -> Result<String, String> {
    match value {
        serde_json::Value::String(s) => Ok(yaml_quote(s)),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        other => Err(format!(
            "{context}: 文字列か数値が必要です（型エラーを握りつぶさない）: {other}"
        )),
    }
}

/// env / headers の値を YAML 文字列スカラーにする。
fn yaml_string_scalar(value: &serde_json::Value, context: &str) -> Result<String, String> {
    match value {
        serde_json::Value::String(s) => Ok(yaml_quote(s)),
        other => Err(format!("{context}: 文字列が必要です: {other}")),
    }
}

/// 存在するのに文字列でない値を黙って捨てず、明示的なエラーにする。
fn optional_str<'a>(
    v: &'a serde_json::Value,
    key: &str,
    context: &str,
) -> Result<Option<&'a str>, String> {
    match v.get(key) {
        None => Ok(None),
        Some(serde_json::Value::String(s)) => Ok(Some(s.as_str())),
        Some(other) => Err(format!("{context}.{key}: 文字列が必要です: {other}")),
    }
}

/// env / headers のような文字列マップを YAML へ出力する。
fn emit_string_map(
    out: &mut String,
    v: &serde_json::Value,
    key: &str,
    context: &str,
) -> Result<(), String> {
    match v.get(key) {
        None => Ok(()),
        Some(serde_json::Value::Object(map)) => {
            out.push_str(&format!("        {key}:\n"));
            for (k, value) in map {
                let scalar = yaml_string_scalar(value, &format!("{context}: {key}.{k}"))?;
                out.push_str(&format!("          {}: {scalar}\n", yaml_quote(k)));
            }
            Ok(())
        }
        Some(other) => Err(format!(
            "{context}: {key} はオブジェクトが必要です: {other}"
        )),
    }
}

fn emit_dsh(servers: &[Server]) -> Result<String, String> {
    let mut out = String::new();
    out.push_str(
        "# このパッチは ~/.agents/bin/mcp-sync.rs --emit-dsh が生成する。直接編集しない。\n\
         # 正本: ~/.agents/mcp.json\n\n",
    );
    for s in servers {
        let Some(v) = &s.dsh else { continue };
        let context = s.name.as_str();
        let server_name = match v.get("serverName") {
            None => context,
            Some(serde_json::Value::String(name)) => name.as_str(),
            Some(other) => {
                return Err(format!("{context}.serverName: 文字列が必要です: {other}"));
            }
        };
        out.push_str("- insert:\n");
        out.push_str(&format!(
            "    - id: {}\n",
            yaml_quote(&format!("mcp-{server_name}"))
        ));
        out.push_str("      name: '@deepseek-ai/dsh-mcp-client'\n");
        out.push_str("      config:\n");
        out.push_str(&format!(
            "        serverName: {}\n",
            yaml_quote(server_name)
        ));
        let transport = optional_str(v, "transport", context)?.unwrap_or("streamable-http");
        out.push_str(&format!("        transport: {}\n", yaml_quote(transport)));
        if let Some(url) = optional_str(v, "url", context)? {
            out.push_str(&format!("        url: {}\n", yaml_quote(url)));
        }
        if let Some(command) = optional_str(v, "command", context)? {
            out.push_str(&format!("        command: {}\n", yaml_quote(command)));
        }
        match v.get("args") {
            None => {}
            Some(serde_json::Value::Array(args)) => {
                out.push_str("        args:\n");
                for (i, arg) in args.iter().enumerate() {
                    let scalar = yaml_arg_scalar(arg, &format!("{context}.args[{i}]"))?;
                    out.push_str(&format!("          - {scalar}\n"));
                }
            }
            Some(other) => {
                return Err(format!("{context}.args: 配列が必要です: {other}"));
            }
        }
        emit_string_map(&mut out, v, "env", context)?;
        if let Some(cwd) = optional_str(v, "cwd", context)? {
            out.push_str(&format!("        cwd: {}\n", yaml_quote(cwd)));
        }
        emit_string_map(&mut out, v, "headers", context)?;
        if let Some(t) = v.get("toolCallTimeoutMs").and_then(|x| x.as_u64()) {
            out.push_str(&format!("        toolCallTimeoutMs: {t}\n"));
        }
        if v.get("failOnStartupError").and_then(|x| x.as_bool()) == Some(false) {
            out.push_str("        failOnStartupError: false\n");
        }
        out.push('\n');
    }
    // 壊れた patch は全プロファイルの起動に影響するため、書き込み前に必ずパースする。
    serde_yaml::from_str::<serde_yaml::Value>(&out)
        .map_err(|e| format!("生成した DSH パッチが YAML として不正なため書き込みを中止: {e}"))?;
    Ok(out)
}

/// opencode.jsonc の `mcp` ブロックだけを生成物で置換する。他の記述は保持する。
fn apply_opencode(_servers: &[Server], jsonc_path: &Path) -> Result<bool, String> {
    let src = fs::read_to_string(jsonc_path).map_err(|e| format!("{}: {e}", jsonc_path.display()))?;
    let lines: Vec<&str> = src.split('\n').collect();
    let start = lines
        .iter()
        .position(|l| l.trim() == "\"mcp\": {")
        .ok_or_else(|| "opencode.jsonc に \"mcp\": { が見つかりません".to_string())?;
    let mut depth = 0i32;
    let mut end = None;
    for (i, line) in lines.iter().enumerate().skip(start) {
        depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
        if i > start && depth == 0 {
            end = Some(i);
            break;
        }
    }
    let end = end.ok_or_else(|| "mcp ブロックの終端が見つかりません".to_string())?;
    let replacement = render_opencode_block(_servers);
    let mut out_lines: Vec<String> = Vec::new();
    out_lines.extend(lines[..start].iter().map(|s| s.to_string()));
    out_lines.extend(replacement.split('\n').map(|s| s.to_string()));
    // 元の末尾がカンマ付きだった場合は合わせる
    let original_last = lines[end].trim_end();
    if original_last.ends_with(',') {
        if let Some(last) = out_lines.last_mut() {
            if !last.ends_with(',') {
                last.push(',');
            }
        }
    }
    out_lines.extend(lines[end + 1..].iter().map(|s| s.to_string()));
    let updated = out_lines.join("\n");
    if updated == src {
        return Ok(false);
    }
    // 置換前に構文検証（素の JSON として解釈できるか）
    serde_json::from_str::<serde_json::Value>(&strip_jsonc(&updated))
        .map_err(|e| format!("生成した JSONC が不正なため書き込みを中止: {e}"))?;
    fs::write(jsonc_path, updated).map_err(|e| format!("{}: {e}", jsonc_path.display()))?;
    Ok(true)
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let t: String = s.chars().take(n).collect();
        format!("{t}…")
    }
}

fn write_if_changed(path: &Path, content: &str) -> Result<bool, String> {
    if let Ok(existing) = fs::read_to_string(path) {
        if existing == content {
            return Ok(false);
        }
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(path, content).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_for_diff_hides_headers_environment_and_args_secrets() {
        let value = serde_json::json!({
            "url": "https://example.invalid/mcp",
            "headers": { "Authorization": "Basic dXNlcjpwYXNz", "X-Api-Key": "sk-live-value" },
            "environment": { "API_KEY": "sk-real", "MODE": "debug" },
            "args": ["mcp", "--profile", "full", "--api-key", "sk-real", "--token=sk-real"],
            "timeout": { "execution": 120000 }
        });
        let masked = mask_for_diff(&value);
        let text = masked.to_string();
        assert!(!text.contains("dXNlcjpwYXNz"));
        assert!(!text.contains("sk-live-value"));
        assert!(!text.contains("sk-real"));
        assert_eq!(masked["url"], "https://example.invalid/mcp");
        assert_eq!(masked["headers"]["Authorization"], REDACTED);
        assert_eq!(masked["environment"]["API_KEY"], REDACTED);
        assert_eq!(masked["environment"]["MODE"], REDACTED);
        assert_eq!(masked["args"][1], "--profile");
        assert_eq!(masked["args"][2], "full");
        assert_eq!(masked["timeout"]["execution"], 120000);
    }

    #[test]
    fn mask_for_diff_hides_secret_keyed_values_recursively() {
        let value = serde_json::json!({
            "oauth": { "clientSecret": "sec-1", "accessToken": "tok-1", "clientId": "public-id" },
            "nested": [{ "password": "pw-1", "name": "visible" }],
            "api_key": "key-1"
        });
        let text = mask_for_diff(&value).to_string();
        for secret in ["sec-1", "tok-1", "pw-1", "key-1"] {
            assert!(!text.contains(secret), "{secret} leaked: {text}");
        }
        assert!(text.contains("public-id"));
        assert!(text.contains("visible"));
    }

    #[test]
    fn mask_for_diff_hides_command_line_secrets() {
        let value = serde_json::json!({
            "command": ["server", "--password", "pw-real", "--port", "8080"],
            "args": ["--api-key=sk-real", "sk-real", "--mode", "fast"]
        });
        let text = mask_for_diff(&value).to_string();
        assert!(!text.contains("pw-real"));
        assert!(!text.contains("sk-real"));
        assert!(text.contains("--password"));
        assert!(text.contains("--api-key="));
        assert!(text.contains("8080"));
        assert!(text.contains("fast"));
    }

    fn server(name: &str, dsh: serde_json::Value) -> Server {
        Server {
            name: name.to_string(),
            description: String::new(),
            comment: None,
            enabled: true,
            opencode: None,
            opencode_unsupported: None,
            dsh: Some(dsh),
            dsh_unsupported: None,
            redact: Vec::new(),
        }
    }

    #[test]
    fn emit_dsh_round_trips_awkward_scalars_through_yaml() {
        let tricky = [
            "@mozilla/firefox-mcp@latest",
            "{env:GITHUB_TOKEN}",
            "a # b",
            r"C:\downloads\firefox\firefox.exe",
            "say \"hello\"",
            "tab\there",
            "line\nbreak",
            "bell\u{7}!",
            "separator\u{2028}next",
        ];
        let args: Vec<serde_json::Value> = tricky
            .iter()
            .map(|s| serde_json::Value::String((*s).to_string()))
            .collect();
        let dsh = serde_json::json!({
            "serverName": "@weird name: #1",
            "transport": "stdio",
            "command": tricky[3],
            "url": tricky[1],
            "args": args,
            "env": { "TOKEN": "{env:GITHUB_TOKEN}", "ODD # KEY": "a # b" },
            "headers": { "Authorization": "{env:GITHUB_TOKEN}" },
            "cwd": "a # b",
        });
        let yaml = emit_dsh(&[server("firefox", dsh)]).expect("generates valid YAML");
        let doc: serde_yaml::Value = serde_yaml::from_str(&yaml).expect("generated YAML parses");
        let config = &doc[0]["insert"][0]["config"];

        assert_eq!(config["serverName"].as_str(), Some("@weird name: #1"));
        assert_eq!(config["transport"].as_str(), Some("stdio"));
        assert_eq!(config["command"].as_str(), Some(tricky[3]));
        assert_eq!(config["url"].as_str(), Some(tricky[1]));
        assert_eq!(config["cwd"].as_str(), Some("a # b"));
        assert_eq!(config["env"]["TOKEN"].as_str(), Some("{env:GITHUB_TOKEN}"));
        assert_eq!(config["env"]["ODD # KEY"].as_str(), Some("a # b"));
        assert_eq!(
            config["headers"]["Authorization"].as_str(),
            Some("{env:GITHUB_TOKEN}")
        );

        let parsed_args = config["args"].as_sequence().expect("args is a sequence");
        assert_eq!(parsed_args.len(), tricky.len());
        for (i, expected) in tricky.iter().enumerate() {
            assert_eq!(parsed_args[i].as_str(), Some(*expected), "args[{i}]");
        }
    }

    #[test]
    fn emit_dsh_keeps_numeric_args_as_numbers() {
        let dsh = serde_json::json!({ "serverName": "n", "args": [300, "x"] });
        let yaml = emit_dsh(&[server("n", dsh)]).expect("generates valid YAML");
        let doc: serde_yaml::Value = serde_yaml::from_str(&yaml).expect("generated YAML parses");
        let args = doc[0]["insert"][0]["config"]["args"]
            .as_sequence()
            .expect("args is a sequence");
        assert_eq!(args[0].as_i64(), Some(300));
        assert_eq!(args[1].as_str(), Some("x"));
    }

    #[test]
    fn emit_dsh_rejects_non_scalar_values_instead_of_dropping_them() {
        let dsh = serde_json::json!({ "serverName": "n", "args": [{ "nested": true }] });
        let err = emit_dsh(&[server("n", dsh)]).expect_err("object arg is rejected");
        assert!(err.contains("args[0]"), "{err}");

        let dsh = serde_json::json!({ "serverName": "n", "env": { "TOKEN": ["x"] } });
        let err = emit_dsh(&[server("n", dsh)]).expect_err("array env value is rejected");
        assert!(err.contains("env.TOKEN"), "{err}");

        let dsh = serde_json::json!({ "serverName": 42 });
        let err = emit_dsh(&[server("n", dsh)]).expect_err("non-string serverName is rejected");
        assert!(err.contains("serverName"), "{err}");
    }

    #[test]
    fn yaml_quote_survives_yaml_parsing_for_every_control_character() {
        let value: String = (0u32..0x20)
            .chain([0x7f, 0x85])
            .filter_map(char::from_u32)
            .collect();
        let yaml = format!("value: {}\n", yaml_quote(&value));
        let doc: serde_yaml::Value =
            serde_yaml::from_str(&yaml).expect("quoted control chars parse");
        assert_eq!(doc["value"].as_str(), Some(value.as_str()));
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("--check");
    let servers = match load_servers() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("mcp-sync: {e}");
            return ExitCode::FAILURE;
        }
    };

    match mode {
        "--list" => {
            for s in &servers {
                let oc = if s.opencode.is_some() {
                    "opencode:yes"
                } else {
                    "opencode:no "
                };
                let ds = if s.dsh.is_some() { "dsh:yes" } else { "dsh:no " };
                println!("{:<26} {oc} {ds} {}", s.name, s.description);
            }
            ExitCode::SUCCESS
        }
        "--emit-opencode" => {
            let path = agents_root().join("generated/opencode/mcp.servers.json");
            match write_if_changed(&path, &render_opencode_block(&servers)) {
                Ok(c) => {
                    println!("{}: {}", if c { "更新" } else { "変更なし" }, path.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("mcp-sync: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--apply" => {
            let jsonc = home().join(".config/opencode/opencode.jsonc");
            match apply_opencode(&servers, &jsonc) {
                Ok(true) => {
                    println!("更新 {}", jsonc.display());
                    ExitCode::SUCCESS
                }
                Ok(false) => {
                    println!("変更なし {}", jsonc.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("mcp-sync: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--emit-dsh" => {
            let path = agents_root().join("generated/dsh/mcp-servers.patch.yml");
            let content = match emit_dsh(&servers) {
                Ok(content) => content,
                Err(e) => {
                    eprintln!("mcp-sync: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match write_if_changed(&path, &content) {
                Ok(c) => {
                    println!("{}: {}", if c { "更新" } else { "変更なし" }, path.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("mcp-sync: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--check-dsh" => {
            let profiles: Vec<(&str, PathBuf)> = vec![
                ("web", home().join(".dsh/profiles/web/cordis.patch.yml")),
                (
                    "agentrouter",
                    home().join(".dsh-agentrouter/profiles/agentrouter/cordis.patch.yml"),
                ),
            ];
            match check_dsh(&servers, &profiles) {
                Ok(0) => {
                    println!("mcp-sync: DSH プロファイルは正本と一致（{} サーバ）", servers.len());
                    ExitCode::SUCCESS
                }
                Ok(n) => {
                    eprintln!("mcp-sync: DSH に {n} 件の差分があります");
                    ExitCode::FAILURE
                }
                Err(e) => {
                    eprintln!("mcp-sync: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            let jsonc = home().join(".config/opencode/opencode.jsonc");
            match check_opencode(&servers, &jsonc) {
                Ok(0) => {
                    println!("mcp-sync: opencode.jsonc は正本と一致（{} サーバ）", servers.len());
                    ExitCode::SUCCESS
                }
                Ok(n) => {
                    eprintln!("mcp-sync: opencode.jsonc に {n} 件の差分があります");
                    ExitCode::FAILURE
                }
                Err(e) => {
                    eprintln!("mcp-sync: {e}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}
