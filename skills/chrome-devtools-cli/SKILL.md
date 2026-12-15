---
name: chrome-devtools-cli
description: Use when automating or inspecting web pages, capturing viewport screenshots, running console-error smoke tests, or recording repeatable browser workflows via the `chrome-devtools` CLI instead of a persistent MCP server. Enforces workspace path isolation, isolated headless sessions, telemetry opt-out, and clean daemon shutdown. Do NOT use for simple static URL fetches or documentation lookups.
---

# Chrome DevTools CLI (Safe Wrapper)

Use the `chrome-devtools` CLI (from `chrome-devtools-mcp`) for token-efficient, repeatable browser inspection and automation without loading full MCP tool schemas on every turn.

## Mandatory Guardrails

1. **Restrict file access with `--workspace`**: Always start the daemon with one or more `--workspace=<dir>` flags pointing only to the target project or scratch output directory. Do **not** rely on `--allowUnrestrictedPaths=false` alone (known bypass reported in `ChromeDevTools/chrome-devtools-mcp#2909`).
2. **Disable telemetry and CrUX uploads**: Always set `CHROME_DEVTOOLS_MCP_NO_USAGE_STATISTICS=1` and pass `--no-usage-statistics --no-performance-crux`.
3. **Keep browser isolated and headless**: Rely on the default `--headless` and `--isolated` temporary profile. **Never** pass `--autoConnect` / `--auto-connect` or attach to the user's personal Chrome profile unless explicitly requested and approved (exposes cookies, storage, and active tabs; also conflicts with auto-injected `--isolated` in CLI `start`, `#2458`).
4. **Prevent orphan Chrome processes**: Always pass `--idleTimeout 15m` on `start` and run `chrome-devtools stop` when the task finishes (`#2621`).

## Standard Workflow

### 1. Start Daemon Safely

```bash
export CHROME_DEVTOOLS_MCP_NO_USAGE_STATISTICS=1
mkdir -p /tmp/chrome-devtools-out
chrome-devtools start \
  --workspace=/tmp/chrome-devtools-out \
  --no-usage-statistics \
  --no-performance-crux \
  --idleTimeout 15m
```

Add extra `--workspace=/path/to/project` flags when reading or writing inside a repository.

### 2. Inspect, Automate, and Capture

Syntax: `chrome-devtools <tool> [arguments] [flags]` (run `chrome-devtools <tool> --help` for full flags).

```bash
chrome-devtools new_page "http://localhost:3000"
chrome-devtools list_pages --output-format=json
chrome-devtools take_snapshot 1
chrome-devtools fill 1 "<uid>" "value"
chrome-devtools click 1 "<uid>" --includeSnapshot true
chrome-devtools emulate 1 --viewport "1280x800"
chrome-devtools take_screenshot 1 --fullPage true --filePath "/tmp/chrome-devtools-out/page.png"
chrome-devtools list_console_messages 1 --types error --output-format=json
```

### 3. Shut Down Cleanly

```bash
chrome-devtools stop
chrome-devtools status
```

## Notes

- Use `--output-format=json` whenever parsing output in scripts or CI smoke tests.
- For CI Lighthouse scores alone, prefer standalone Lighthouse CLI or GitHub Actions rather than `chrome-devtools`.
- If the full upstream command reference is needed, inspect the installed package's bundled skill at `$(npm root -g)/chrome-devtools-mcp/skills/chrome-devtools-cli/SKILL.md`.
- Primary references:
  - <https://developer.chrome.com/docs/devtools/agents/cli?hl=ja>
  - <https://github.com/ChromeDevTools/chrome-devtools-mcp/blob/main/docs/cli.md>
