#!/usr/bin/env bash
# AI 環境の新規セットアップ（dry-run 既定）
#
# 目的: 新しい Kubuntu / Termux / macOS に、AI 環境の正本と実行基盤を
# できるだけ 1 コマンドで復元する。秘密情報は扱わない。
#
# 使い方:
#   bash ~/.agents/bin/bootstrap.sh --dry-run
#   bash ~/.agents/bin/bootstrap.sh --apply --profile minimal
#   bash ~/.agents/bin/bootstrap.sh --apply --profile full
#
# 設計:
#   - 既定は dry-run。--apply を明示したときだけ環境を変更する。
#     dry-run でもローカルにレポートだけ書き出す。
#   - 既存のインストーラ（dsh-config/tools/install.sh）を再利用する。
#   - 既存の設定ディレクトリは上書きしない。git repo なら pull だけ。
#   - 秘密は環境変数 / ファイル参照の「不足名」だけを報告する。
#   - 失敗しても各フェーズを続け、最後にレポートする（--strict で失敗終了）。
set -euo pipefail

APPLY=0
STRICT=0
PROFILE="minimal"
SKIP_PACKAGES=0
SKIP_RUST=0
SKIP_NODE=0
SKIP_DSH=0
SKIP_OPENCODE=0
SKIP_CONFIG=0
SKIP_SYNC=0
SKIP_VALIDATE=0
FORCE_CONFIG=0
DSH_VERSION="${DSH_VERSION:-alpha}"
OPENCODE_VERSION="${OPENCODE_VERSION:-}"
AGENTS_HOME="${AGENTS_HOME:-$HOME/.agents}"
BOOTSTRAP_HOME="${BOOTSTRAP_HOME:-$HOME/.local/share/ai-bootstrap}"
OPENCODE_CONFIG="${OPENCODE_CONFIG:-$HOME/.config/opencode}"
DSH_CONFIG_REPO="${DSH_CONFIG_REPO:-https://github.com/Seduce0068/dsh-config}"
OPENCODE_CONFIG_REPO="${OPENCODE_CONFIG_REPO:-https://github.com/Seduce0068/opencode-settings-template}"
AGENTS_REPO="${AGENTS_REPO:-https://github.com/<owner>/agents-template}"
RAG_REPO="${RAG_REPO:-https://github.com/Seduce0068/rag-poc}"
KNOWLEDGE_REPO="${KNOWLEDGE_REPO:-https://github.com/Seduce0068/knowledge}"
QDRANT_URL="${QDRANT_URL:-http://127.0.0.1:6333}"
LLAMA_SERVER_URL="${LLAMA_SERVER_URL:-http://127.0.0.1:8090}"

FAILED=()
MISSING_SECRETS=()

usage() {
  cat <<'EOF'
Usage: bootstrap.sh [options]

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
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run) APPLY=0 ;;
    --apply) APPLY=1 ;;
    --profile)
      if [[ $# -lt 2 || -z "${2:-}" ]]; then echo "error: --profile requires a value" >&2; exit 2; fi
      PROFILE="$2"; shift ;;
    --dsh-version)
      if [[ $# -lt 2 || -z "${2:-}" ]]; then echo "error: --dsh-version requires a value" >&2; exit 2; fi
      DSH_VERSION="$2"; shift ;;
    --opencode-version)
      if [[ $# -lt 2 || -z "${2:-}" ]]; then echo "error: --opencode-version requires a value" >&2; exit 2; fi
      OPENCODE_VERSION="$2"; shift ;;
    --skip-packages) SKIP_PACKAGES=1 ;;
    --skip-rust) SKIP_RUST=1 ;;
    --skip-node) SKIP_NODE=1 ;;
    --skip-dsh) SKIP_DSH=1 ;;
    --skip-opencode) SKIP_OPENCODE=1 ;;
    --skip-config) SKIP_CONFIG=1 ;;
    --skip-sync) SKIP_SYNC=1 ;;
    --skip-validate) SKIP_VALIDATE=1 ;;
    --force-config) FORCE_CONFIG=1 ;;
    --strict) STRICT=1 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown option: $1" >&2; usage >&2; exit 2 ;;
  esac
  shift
done

case "$PROFILE" in
  minimal|full) ;;
  *) echo "invalid profile: $PROFILE" >&2; exit 2 ;;
esac

log() { printf '%s\n' "$*"; }
phase() { printf '\n== %s ==\n' "$*"; }
fail() { FAILED+=("$*"); log "WARN: $*"; }

run() {
  if [[ "$APPLY" -eq 1 ]]; then
    "$@"
  else
    log "[dry-run] $*"
  fi
}

have() { command -v "$1" >/dev/null 2>&1; }

first_line() {
  local line=""
  IFS= read -r line < <("$@" 2>/dev/null) || true
  printf '%s' "$line"
}

detect_os() {
  case "$(uname -s)" in
    Linux)
      if have apt-get; then echo debian
      elif have pkg && [[ -n "${TERMUX_VERSION:-}" ]]; then echo termux
      else echo linux-other; fi
      ;;
    Darwin) echo macos ;;
    *) echo unsupported ;;
  esac
}

OS="$(detect_os)"
log "AI environment bootstrap"
log "  profile: $PROFILE"
log "  mode:    $([[ "$APPLY" -eq 1 ]] && echo apply || echo dry-run)"
log "  os:      $OS"
log "  agents:  $AGENTS_HOME"
log "  data:    $BOOTSTRAP_HOME"

phase "1. Preflight"
for cmd in git curl; do
  if ! have "$cmd"; then
    fail "$cmd がありません。先に導入してください"
  fi
done
if [[ ! -d "$AGENTS_HOME/.git" && ! -d "$AGENTS_HOME/skills" ]]; then
  fail "$AGENTS_HOME がありません。先に agents リポジトリを clone してください"
  log "  git clone $AGENTS_REPO $AGENTS_HOME"
fi
case ":$PATH:" in
  *":$HOME/.local/bin:"*) ;;
  *) fail "$HOME/.local/bin が PATH にありません（Node / opencode の symlink 先）" ;;
esac
if have npm; then
  NPM_PREFIX="$(npm config get prefix 2>/dev/null || true)"
  if [[ -n "$NPM_PREFIX" && ":$PATH:" != *":$NPM_PREFIX/bin:"* ]]; then
    fail "$NPM_PREFIX/bin が PATH にありません（グローバル CLI の symlink 先）"
  fi
fi
mkdir -p "$BOOTSTRAP_HOME" 2>/dev/null || true

phase "2. OS packages"
if [[ "$SKIP_PACKAGES" -eq 1 ]]; then
  log "skip"
else
  case "$OS" in
    debian)
      PKGS=(git curl ca-certificates jq ripgrep build-essential python3 python3-venv unzip xz-utils)
      if have sudo; then
        run sudo apt-get update
        run sudo apt-get install -y "${PKGS[@]}"
      else
        fail "sudo がないため apt を実行できません"
      fi
      ;;
    termux)
      PKGS=(git curl jq ripgrep build-essential python)
      run pkg install -y "${PKGS[@]}"
      ;;
    macos)
      if have brew; then
        run brew install git curl jq ripgrep python
      else
        fail "Homebrew がありません"
      fi
      ;;
    *)
      fail "未対応 OS: $(uname -s)"
      ;;
  esac
fi

phase "3. Rust / rust-script"
if [[ -d "$HOME/.cargo/bin" && ":$PATH:" != *":$HOME/.cargo/bin:"* ]]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi
if [[ "$SKIP_RUST" -eq 1 || "$PROFILE" != "full" ]]; then
  log "skip（full プロファイルで導入）"
else
  if have rust-script; then
    log "rust-script: $(first_line rust-script --version)"
  else
    if have rustup; then
      run rustup toolchain install stable --profile minimal
    else
      log "rustup を導入します"
      if [[ "$APPLY" -eq 1 ]]; then
        TMP_RUSTUP="$(mktemp)"
        chmod 0600 "$TMP_RUSTUP"
        rustup_rc=0
        if curl --proto '=https' --tlsv1.2 --connect-timeout 15 --max-time 120 -fsSL https://sh.rustup.rs -o "$TMP_RUSTUP"; then
          sh "$TMP_RUSTUP" -y --profile minimal || rustup_rc=$?
        else
          rustup_rc=$?
        fi
        rm -f -- "$TMP_RUSTUP"
        if [[ "$rustup_rc" -ne 0 ]]; then
          exit "$rustup_rc"
        fi
        export PATH="$HOME/.cargo/bin:$PATH"
      else
        log "[dry-run] rustup installer"
      fi
    fi
    run cargo install rust-script --locked
  fi
fi

phase "3.5 RAG prerequisites"
if [[ "$PROFILE" != "full" ]]; then
  log "skip（full プロファイルで確認）"
else
  if curl -fsS --max-time 3 "$QDRANT_URL/" >/dev/null 2>&1; then
    log "OK   Qdrant: $QDRANT_URL"
  else
    fail "Qdrant に接続できない: $QDRANT_URL"
  fi
  if curl -fsS --max-time 3 "$LLAMA_SERVER_URL/health" >/dev/null 2>&1; then
    log "OK   llama-server: $LLAMA_SERVER_URL"
  else
    fail "llama-server に接続できない: $LLAMA_SERVER_URL"
  fi
  RAG_DIR="$BOOTSTRAP_HOME/rag-poc"
  if [[ -d "$RAG_DIR/.git" ]]; then
    run git -C "$RAG_DIR" fetch --depth 1 origin
    run git -C "$RAG_DIR" pull --ff-only
  else
    run git clone --depth 1 "$RAG_REPO" "$RAG_DIR"
  fi
  KNOW_DIR="$BOOTSTRAP_HOME/knowledge"
  if [[ -d "$KNOW_DIR/.git" ]]; then
    run git -C "$KNOW_DIR" fetch --depth 1 origin
    run git -C "$KNOW_DIR" pull --ff-only
  else
    run git clone --depth 1 "$KNOWLEDGE_REPO" "$KNOW_DIR"
  fi
  log "RAG のコーパス投入は手動: $RAG_DIR/README.md"
fi

phase "4. Node.js / DSH"
if [[ "$SKIP_NODE" -eq 0 || "$SKIP_DSH" -eq 0 ]]; then
  DSH_REPO_DIR="$BOOTSTRAP_HOME/dsh-config"
  if [[ -d "$DSH_REPO_DIR/.git" ]]; then
    run git -C "$DSH_REPO_DIR" fetch --depth 1 origin
    run git -C "$DSH_REPO_DIR" pull --ff-only
  else
    run git clone --depth 1 "$DSH_CONFIG_REPO" "$DSH_REPO_DIR"
  fi
  INSTALL_ARGS=(--dsh-version "$DSH_VERSION")
  [[ "$SKIP_NODE" -eq 1 ]] && INSTALL_ARGS+=(--dsh-only)
  [[ "$SKIP_DSH" -eq 1 ]] && INSTALL_ARGS+=(--node-only)
  if [[ "$APPLY" -eq 1 ]]; then
    bash "$DSH_REPO_DIR/tools/install.sh" --apply "${INSTALL_ARGS[@]}"
  elif [[ -d "$DSH_REPO_DIR" ]]; then
    bash "$DSH_REPO_DIR/tools/install.sh" "${INSTALL_ARGS[@]}" || true
  else
    log "[dry-run] bash $DSH_REPO_DIR/tools/install.sh ${INSTALL_ARGS[*]}"
  fi
else
  log "skip"
fi

phase "5. opencode"
if [[ "$SKIP_OPENCODE" -eq 1 ]]; then
  log "skip"
elif have opencode; then
  log "opencode: $(first_line opencode --version)"
else
  if [[ "$APPLY" -eq 1 ]]; then
    TMP_INSTALL="$(mktemp)"
    chmod 0600 "$TMP_INSTALL"
    install_rc=0
    if curl --proto '=https' --tlsv1.2 --connect-timeout 15 --max-time 120 -fsSL https://opencode.ai/install -o "$TMP_INSTALL"; then
      if [[ -n "$OPENCODE_VERSION" ]]; then
        bash "$TMP_INSTALL" --no-modify-path --version "$OPENCODE_VERSION" || install_rc=$?
      else
        bash "$TMP_INSTALL" --no-modify-path || install_rc=$?
      fi
    else
      install_rc=$?
    fi
    rm -f -- "$TMP_INSTALL"
    if [[ "$install_rc" -ne 0 ]]; then
      exit "$install_rc"
    fi
  else
    log "[dry-run] curl https://opencode.ai/install -> bash --no-modify-path"
  fi
fi

phase "6. opencode config"
if [[ "$SKIP_CONFIG" -eq 1 ]]; then
  log "skip"
elif [[ -d "$OPENCODE_CONFIG/.git" ]]; then
  run git -C "$OPENCODE_CONFIG" fetch --depth 1 origin
  run git -C "$OPENCODE_CONFIG" pull --ff-only
elif [[ -e "$OPENCODE_CONFIG" && "$FORCE_CONFIG" -eq 0 ]]; then
  fail "$OPENCODE_CONFIG が既にあり、git repo ではありません（--force-config で退避）"
else
  if [[ -e "$OPENCODE_CONFIG" && "$FORCE_CONFIG" -eq 1 ]]; then
    BACKUP="$OPENCODE_CONFIG.bak-$(date +%Y%m%d-%H%M%S)"
    run mv "$OPENCODE_CONFIG" "$BACKUP"
  fi
  run git clone --depth 1 "$OPENCODE_CONFIG_REPO" "$OPENCODE_CONFIG"
fi

phase "7. MCP / agents sync"
if [[ "$SKIP_SYNC" -eq 1 ]]; then
  log "skip"
elif ! have rust-script; then
  if [[ "$PROFILE" == "minimal" || "$SKIP_RUST" -eq 1 ]]; then
    log "SKIP rust-script 未導入のため mcp-sync / agents-sync をスキップしました（同期するには --profile full または rust-script 導入後に再実行）"
  else
    fail "rust-script がないため mcp-sync / agents-sync を実行できません"
  fi
  if [[ -f "$AGENTS_HOME/bin/link-skills.rs" ]]; then
    log "SKIP rust-script 未導入のため link-skills をスキップしました"
  fi
else
  if [[ ! -f "$AGENTS_HOME/mcp.json" ]]; then
    if [[ -f "$AGENTS_HOME/mcp.example.json" ]]; then
      log "SKIP $AGENTS_HOME/mcp.json が未配置のため mcp-sync をスキップしました"
      log "  初期配置: cp \"$AGENTS_HOME/mcp.example.json\" \"$AGENTS_HOME/mcp.json\""
    else
      log "SKIP $AGENTS_HOME/mcp.json が見つからないため mcp-sync をスキップしました"
    fi
  else
    run rust-script "$AGENTS_HOME/bin/mcp-sync.rs" --check || fail "mcp-sync --check"
    run rust-script "$AGENTS_HOME/bin/mcp-sync.rs" --apply
  fi
  run rust-script "$AGENTS_HOME/bin/agents-sync.rs" --check || fail "agents-sync --check"
  run rust-script "$AGENTS_HOME/bin/agents-sync.rs" --apply
  if [[ -f "$AGENTS_HOME/bin/link-skills.rs" ]]; then
    run rust-script "$AGENTS_HOME/bin/link-skills.rs"
  fi
fi

phase "8. Secret checklist"
if [[ ! -f "$AGENTS_HOME/mcp.json" ]]; then
  if [[ -f "$AGENTS_HOME/mcp.example.json" ]]; then
    log "SKIP $AGENTS_HOME/mcp.json が未配置のため秘密チェックをスキップしました"
    log "  初期配置: cp \"$AGENTS_HOME/mcp.example.json\" \"$AGENTS_HOME/mcp.json\""
  else
    log "SKIP $AGENTS_HOME/mcp.json が見つからないため秘密チェックをスキップしました"
  fi
else
  while IFS= read -r name; do
    [[ -n "$name" ]] || continue
    if ! printenv "$name" >/dev/null 2>&1; then
      MISSING_SECRETS+=("$name")
    fi
  done < <(grep -oE '\{env:[A-Z0-9_]+\}' "$AGENTS_HOME/mcp.json" | sed 's/{env://; s/}//' | sort -u)
  if [[ ${#MISSING_SECRETS[@]} -eq 0 ]]; then
    log "env 参照の不足なし"
  else
    log "不足している環境変数（値は表示しない）:"
    for name in "${MISSING_SECRETS[@]}"; do log "  - $name"; done
  fi
fi

phase "9. Validate"
if [[ "$SKIP_VALIDATE" -eq 1 ]]; then
  log "skip"
else
  for cmd in git curl jq rg node npm; do
    if have "$cmd"; then log "OK   $cmd"; else fail "$cmd がない"; fi
  done
  for cmd in dsh opencode; do
    if have "$cmd"; then log "OK   $cmd: $(first_line "$cmd" --version)"; else fail "$cmd がない"; fi
  done
  if have rust-script; then
    log "OK   rust-script: $(first_line rust-script --version)"
  elif [[ "$PROFILE" == "minimal" || "$SKIP_RUST" -eq 1 ]]; then
    log "SKIP rust-script 未導入（--profile minimal / --skip-rust のため対象外）"
  else
    fail "rust-script がない"
  fi
  if have opencode; then
    run opencode mcp list >/dev/null 2>&1 || fail "opencode mcp list"
  fi
  if [[ -x "$AGENTS_HOME/bin/check.rs" ]]; then
    if have rust-script; then
      run "$AGENTS_HOME/bin/check.rs" --quiet || fail "agents check.rs"
    elif [[ "$PROFILE" == "minimal" || "$SKIP_RUST" -eq 1 ]]; then
      log "SKIP check.rs（rust-script 未導入のためスキップ）"
    else
      fail "rust-script がないため check.rs を実行できません"
    fi
  fi
fi

phase "10. Report"
REPORT_DIR="$BOOTSTRAP_HOME/reports"
mkdir -p "$REPORT_DIR" 2>/dev/null || true
REPORT="$REPORT_DIR/$(date +%Y-%m-%d-%H%M%S).md"
{
  echo "# AI environment bootstrap"
  echo
  echo "- Generated: $(date --iso-8601=seconds 2>/dev/null || date)"
  echo "- Mode: $([[ "$APPLY" -eq 1 ]] && echo apply || echo dry-run)"
  echo "- Profile: $PROFILE"
  echo "- OS: $OS"
  echo "- Agents: $AGENTS_HOME"
  echo "- DSH version: $DSH_VERSION"
  echo
  echo "## Missing env names"
  echo
  if [[ ${#MISSING_SECRETS[@]} -eq 0 ]]; then echo "- none"; else
    for name in "${MISSING_SECRETS[@]}"; do echo "- $name"; done
  fi
  echo
  echo "## Failures"
  echo
  if [[ ${#FAILED[@]} -eq 0 ]]; then echo "- none"; else
    for item in "${FAILED[@]}"; do echo "- $item"; done
  fi
  echo
  echo "## Next steps"
  echo
  if [[ ! -f "$AGENTS_HOME/mcp.json" && -f "$AGENTS_HOME/mcp.example.json" ]]; then
    echo "- [ ] \`cp $AGENTS_HOME/mcp.example.json $AGENTS_HOME/mcp.json\` で MCP 正本を初期配置する"
  fi
  echo "- [ ] 不足している環境変数を秘密管理から設定する"
  echo "- [ ] \`opencode mcp list\` と \`dsh --profile web --dump-config\` を確認する"
  echo "- [ ] \`~/.agents/bin/check.rs\` を通す"
  echo "- [ ] \`gh auth status\` / \`gcloud auth list\` を確認する"
  echo "- [ ] DSH の profile / plugin を復元する場合は dsh-config の README に従う"
  echo "- [ ] RAG を使う場合は Qdrant / llama-server / コーパスを用意する"
} > "$REPORT" 2>/dev/null || true
log "report: $REPORT"

if [[ "$STRICT" -eq 1 && ${#FAILED[@]} -gt 0 ]]; then
  exit 1
fi
log "完了: $([[ "$APPLY" -eq 1 ]] && echo apply || echo dry-run)"
