#!/usr/bin/env python3
"""~/.agents/mcp.json を正本として各ハーネスの MCP 設定を生成する。

対象:
  - Antigravity（App / IDE / CLI=agy）: ~/.gemini/config/mcp_config.json (mcpServers, remote=serverUrl)
  - opencode            : ~/.config/opencode/opencode.jsonc (mcp.servers, remote=url)
DSH は cordis.patch.yml が独自形式のため、スニペットを表示するだけ。

ポータブルでないサーバ（opencode 専用ランチャー、LD_PRELOAD 依存）は対象外。
秘密の値は出力しない。
"""

from __future__ import annotations

import json
import os
import re
import shutil
import sys
from pathlib import Path

REGISTRY = Path.home() / ".agents/mcp.json"
ANTIGRAVITY = Path.home() / ".gemini/config/mcp_config.json"
OPENCODE = Path.home() / ".config/opencode/opencode.jsonc"

ENV_RE = re.compile(r"\{env:([A-Za-z_][A-Za-z0-9_]*)\}")


def expand(value: str) -> str:
    return ENV_RE.sub(lambda m: os.environ.get(m.group(1), m.group(0)), value)


def load_registry() -> dict:
    cfg = json.loads(REGISTRY.read_text())
    out = {}
    skipped = []
    for name, entry in (cfg.get("servers") or {}).items():
        if not entry.get("enabled"):
            continue
        h = (entry.get("harnesses") or {})
        d = h.get("opencode") or h.get("dsh")
        if not d or d.get("supported") is False:
            continue
        # targets があれば明示的に選択（antigravity へ配布）
        targets = entry.get("targets")
        selected = targets is not None and "antigravity" in targets
        if targets is not None and not selected:
            continue
        if d.get("url"):
            out[name] = {
                "kind": "remote",
                "url": expand(d["url"]),
                "headers": {k: expand(v) for k, v in (d.get("headers") or {}).items()},
            }
            continue
        cmd = d.get("command")
        cmd = cmd if isinstance(cmd, list) else [cmd]
        cmd = [expand(c) for c in cmd if c]
        env = {k: expand(v) for k, v in (d.get("environment") or d.get("env") or {}).items()}
        portable = selected or (
            not any("opencode" in c for c in cmd) and "LD_PRELOAD" not in env
        )
        if not portable:
            skipped.append(name)
            continue
        out[name] = {"kind": "local", "command": cmd, "env": env}
    return out, skipped


# ---- opencode (JSONC) -------------------------------------------------------

def strip_jsonc(s: str) -> str:
    out = []
    in_str = False
    esc = False
    i = 0
    while i < len(s):
        c = s[i]
        if in_str:
            out.append(c)
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == '"':
                in_str = False
            i += 1
            continue
        if c == '"':
            in_str = True
            out.append(c)
            i += 1
            continue
        if c == "/" and i + 1 < len(s) and s[i + 1] == "/":
            while i < len(s) and s[i] != "\n":
                i += 1
            continue
        if c == "/" and i + 1 < len(s) and s[i + 1] == "*":
            i += 2
            while i + 1 < len(s) and not (s[i] == "*" and s[i + 1] == "/"):
                i += 1
            i += 2
            continue
        out.append(c)
        i += 1
    return re.sub(r",(\s*[}\]])", r"\1", "".join(out))


def servers_object(text: str):
    a = text.find('"servers"')
    if a == -1:
        return None
    b = text.find("{", a)
    if b == -1:
        return None
    depth = 0
    in_str = False
    esc = False
    i = b
    while i < len(text):
        ch = text[i]
        if in_str:
            if esc:
                esc = False
            elif ch == "\\":
                esc = True
            elif ch == '"':
                in_str = False
            i += 1
            continue
        if ch == '"':
            in_str = True
            i += 1
            continue
        if ch == "/" and i + 1 < len(text) and text[i + 1] == "/":
            while i < len(text) and text[i] != "\n":
                i += 1
            continue
        if ch == "/" and i + 1 < len(text) and text[i + 1] == "*":
            i += 2
            while i + 1 < len(text) and not (text[i] == "*" and text[i + 1] == "/"):
                i += 1
            i += 2
            continue
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return b, i
        i += 1
    return None


def key_block(text: str, name: str, start_pos: int = 0, end_pos: int | None = None):
    pat = f'"{name}"'
    limit = len(text) if end_pos is None else end_pos
    idx = text.find(pat, start_pos, limit)
    while idx != -1:
        j = idx + len(pat)
        while j < len(text) and text[j] in " \t\r\n":
            j += 1
        if j < len(text) and text[j] == ":":
            k = j + 1
            while k < len(text) and text[k] in " \t\r\n":
                k += 1
            if k < len(text) and text[k] == "{":
                depth = 0
                in_str = False
                esc = False
                m = k
                while m < len(text):
                    ch = text[m]
                    if in_str:
                        if esc:
                            esc = False
                        elif ch == "\\":
                            esc = True
                        elif ch == '"':
                            in_str = False
                        m += 1
                        continue
                    if ch == '"':
                        in_str = True
                        m += 1
                        continue
                    if ch == "/" and m + 1 < len(text) and text[m + 1] == "/":
                        while m < len(text) and text[m] != "\n":
                            m += 1
                        continue
                    if ch == "/" and m + 1 < len(text) and text[m + 1] == "*":
                        m += 2
                        while m + 1 < len(text) and not (text[m] == "*" and text[m + 1] == "/"):
                            m += 1
                        m += 2
                        continue
                    if ch == "{":
                        depth += 1
                    elif ch == "}":
                        depth -= 1
                        if depth == 0:
                            return idx, m + 1
                    m += 1
        idx = text.find(pat, idx + 1, limit)
    return None


def opencode_value(spec: dict) -> dict:
    if spec["kind"] == "remote":
        v = {"type": "remote", "url": spec["url"]}
        if spec["headers"]:
            v["headers"] = spec["headers"]
        return v
    v = {"type": "local", "command": spec["command"]}
    if spec["env"]:
        v["environment"] = spec["env"]
    return v


def write_opencode(servers: dict) -> str:
    if not OPENCODE.exists():
        return "opencode: config not found (skipped)"
    text = OPENCODE.read_text()
    bounds = servers_object(text)
    if not bounds:
        return "opencode: servers object not found (skipped)"
    open_idx, close = bounds
    changed = 0
    for name, spec in servers.items():
        block = json.dumps(opencode_value(spec), indent=2, ensure_ascii=False)
        block = block.replace("\n", "\n      ")
        block = f'      "{name}": {block}'
        found = key_block(text, name, open_idx + 1, close)
        if found:
            start, end = found
            text = text[:start] + block.lstrip() + text[end:]
        else:
            before = text[:close].rstrip()
            if not before.endswith(("{", ",")):
                before += ","
            text = before + "\n" + block + "\n    " + text[close:]
        bounds = servers_object(text)
        if not bounds:
            raise RuntimeError("opencode: servers object lost while merging")
        open_idx, close = bounds
        changed += 1
    # 検証
    json.loads(strip_jsonc(text))
    backup = OPENCODE.with_name(f"{OPENCODE.name}.bak")
    shutil.copy2(OPENCODE, backup)
    backup.chmod(0o600)
    OPENCODE.write_text(text)
    return f"opencode: {changed} servers merged"


def write_antigravity(servers: dict) -> str:
    data = json.loads(ANTIGRAVITY.read_text()) if ANTIGRAVITY.exists() else {}
    cur = data.setdefault("mcpServers", {})
    for name, spec in servers.items():
        if spec["kind"] == "remote":
            v = {"serverUrl": spec["url"]}
            if spec["headers"]:
                v["headers"] = spec["headers"]
        else:
            if not spec["command"]:
                raise ValueError(f"server '{name}' has an empty command")
            v = {"command": spec["command"][0], "args": spec["command"][1:]}
            if spec["env"]:
                v["env"] = spec["env"]
        cur[name] = v
    ANTIGRAVITY.parent.mkdir(parents=True, exist_ok=True)
    ANTIGRAVITY.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n")
    ANTIGRAVITY.chmod(0o600)
    return f"antigravity: {len(cur)} servers"


def dsh_snippet(servers: dict) -> str:
    lines = ["# DSH 用（cordis.patch.yml に手動で追記）"]
    for name, spec in servers.items():
        if spec["kind"] == "remote":
            lines.append(f"- id: mcp-{name}")
            lines.append("  name: '@deepseek-ai/dsh-mcp-client'")
            lines.append("  config:")
            lines.append(f"    serverName: {name}")
            lines.append(f"    url: {spec['url']}")
        else:
            lines.append(f"# {name}: local (DSH では未対応)")
    return "\n".join(lines)


def main() -> int:
    servers, skipped = load_registry()
    print("registry:", ", ".join(sorted(servers)))
    if skipped:
        print("skipped (opencode-only):", ", ".join(sorted(skipped)))
    print(write_antigravity(servers))
    if "--no-opencode" not in sys.argv:
        print(write_opencode(servers))
    print()
    print(dsh_snippet(servers))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
