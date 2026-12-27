//! Zero-dependency deterministic YAML snapshot tests for `bin/gen-arch.rs`
//! HTML architecture viewer, D2 diagrams, and JSON contract outputs.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use super::*;

fn yaml_quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn extract_tag_texts(html: &str, open: &str, close: &str) -> Vec<String> {
    let mut results = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find(open) {
        let after_open = &rest[start + open.len()..];
        let Some(end) = after_open.find(close) else {
            break;
        };
        results.push(after_open[..end].trim().to_string());
        rest = &after_open[end + close.len()..];
    }
    results
}

fn extract_attr_values(html: &str, attr_prefix: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut ordered = Vec::new();
    let mut rest = html;
    while let Some(pos) = rest.find(attr_prefix) {
        let after = &rest[pos + attr_prefix.len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        let value = after[..end].to_string();
        if seen.insert(value.clone()) {
            ordered.push(value);
        }
        rest = &after[end + 1..];
    }
    ordered
}

fn fixture_metrics() -> RepoMetrics {
    RepoMetrics {
        agents_md_lines: 180,
        agents_md_chars: 8500,
        skills: vec!["alpha".into(), "beta".into()],
        harnesses: vec!["agy".into(), "opencode".into()],
        bin_scripts: vec!["check.rs".into(), "gen-arch.rs".into()],
        mcp_template_servers: vec!["context7".into(), "memory".into()],
    }
}

fn capture_gen_arch_snapshot(m: &RepoMetrics) -> String {
    let files = generate_all(m);
    let html = &files["index.html"];
    let d2_arch = &files["01-architecture.d2"];
    let d2_flows = &files["02-flows.d2"];
    let d2_deps = &files["03-dependencies.d2"];
    let arch_json = &files["architecture.json"];

    let title = extract_tag_texts(html, "<title>", "</title>")
        .into_iter()
        .next()
        .unwrap_or_default();
    let button_ids: Vec<String> = extract_attr_values(html, "id=\"mode")
        .into_iter()
        .map(|s| format!("mode{s}"))
        .collect();

    let mut out = String::new();
    let _ = writeln!(out, "generated_files:");
    for k in files.keys() {
        let _ = writeln!(out, "  - {}", yaml_quote(k));
    }
    let _ = writeln!(out, "html_security:");
    let _ = writeln!(out, "  has_inner_html: {}", html.contains(".innerHTML"));
    let _ = writeln!(out, "  has_eval: {}", html.contains("eval("));
    let _ = writeln!(
        out,
        "  has_external_asset_tag: {}",
        html.contains("src=\"http") || html.contains("href=\"http")
    );
    let _ = writeln!(
        out,
        "  has_csp_meta: {}",
        html.contains("Content-Security-Policy")
    );
    let _ = writeln!(
        out,
        "  uses_create_element_ns: {}",
        html.contains("createElementNS")
    );
    let _ = writeln!(
        out,
        "  has_viewport_fit_cover: {}",
        html.contains("viewport-fit=cover")
    );
    let _ = writeln!(out, "html_structure:");
    let _ = writeln!(out, "  title: {}", yaml_quote(&title));
    let _ = writeln!(out, "  mode_buttons:");
    for b in &button_ids {
        let _ = writeln!(out, "    - {}", yaml_quote(b));
    }
    let _ = writeln!(out, "d2_contract:");
    let _ = writeln!(
        out,
        "  arch_has_metrics_label: {}",
        d2_arch.contains(&format!(
            "{} skills / {} UTF-8 chars",
            m.skills.len(),
            m.agents_md_chars
        ))
    );
    let _ = writeln!(
        out,
        "  arch_has_gemini_edge: {}",
        d2_arch.contains("control.gemini -> hub.pc_gw")
    );
    let _ = writeln!(out, "  flows_non_empty: {}", !d2_flows.trim().is_empty());
    let _ = writeln!(out, "  deps_non_empty: {}", !d2_deps.trim().is_empty());
    let _ = writeln!(out, "json_contract:");
    let _ = writeln!(
        out,
        "  has_active_skills: {}",
        arch_json.contains(&format!("\"skillsCount\": {}", m.skills.len()))
            || arch_json.contains(&format!("\"skills\": ["))
    );
    let _ = writeln!(
        out,
        "  has_mcp_servers: {}",
        m.mcp_template_servers
            .iter()
            .all(|s| arch_json.contains(s.as_str()))
    );
    out
}

fn snapshot_path(name: &str) -> PathBuf {
    let base = std::env::current_dir().expect("current_dir");
    base.join("tests")
        .join("snapshots")
        .join(format!("{name}.snap.yaml"))
}

fn assert_semantic_snapshot(name: &str, actual: &str) {
    let path = snapshot_path(name);
    if std::env::var("UPDATE_SNAPSHOTS").ok().as_deref() == Some("1") {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create snapshot directory");
        }
        fs::write(&path, actual).expect("write golden snapshot");
        return;
    }

    let expected = fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "missing golden snapshot {} ({err}); run with UPDATE_SNAPSHOTS=1 to generate",
            path.display()
        )
    });
    assert_eq!(
        actual, expected,
        "semantic gen-arch snapshot mismatch for {name} (run with UPDATE_SNAPSHOTS=1 to update)"
    );
}

#[test]
fn semantic_snapshot_gen_arch_viewer_and_d2_contract() {
    let m = fixture_metrics();
    let yaml = capture_gen_arch_snapshot(&m);
    assert!(
        yaml.contains("has_inner_html: false")
            && yaml.contains("has_eval: false")
            && yaml.contains("has_external_asset_tag: false")
            && yaml.contains("has_csp_meta: true"),
        "gen-arch HTML security invariants violated:\n{yaml}"
    );
    assert_semantic_snapshot("gen_arch_viewer_and_d2_contract", &yaml);
}

#[test]
fn semantic_snapshot_detects_xss_escape_and_metrics_drift() {
    let mut m = fixture_metrics();
    m.skills.push("gamma</script><img src=x>".into());
    let files = generate_all(&m);
    let html = &files["index.html"];
    assert!(!html.contains("</script><img"));
    assert!(html.contains("\\u003c/script\\u003e"));

    let mut m2 = fixture_metrics();
    m2.agents_md_chars = 9999;
    let d2_a = build_d2_architecture(&fixture_metrics());
    let d2_b = build_d2_architecture(&m2);
    assert_ne!(d2_a, d2_b);
}
