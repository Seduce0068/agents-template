#!/usr/bin/env bash
# Track A 向け軽量ブートストラップ（Rust / rust-script 不要、bash のみで動作）
#
# 目的:
#   ~/.agents の AGENTS.md と skills/ を、既存のコーディングエージェント
#   （Claude Code / OpenCode / Gemini CLI / Codex）へ安全にシンボリックリンク接続する。
#   --with-opencode / --assist 指定時は、OpenCode 2 を未導入環境のみ自動導入し、
#   無料モデル（ゼロ保持・学習なし推奨）で初期設定（Track A / AGENTS.local.md /
#   Gemini アプリ・Task・Task VM・NotebookLM ガイド）を対話アシストする。
#   既定は --dry-run。--apply 指定時のみ変更を行い、既存ファイル・導入済みツールは壊さずスキップする。
#
# 使い方:
#   bash examples/starter/bootstrap-minimal.sh --dry-run
#   bash examples/starter/bootstrap-minimal.sh --apply
#   bash examples/starter/bootstrap-minimal.sh --with-opencode --assist --dry-run
#   bash examples/starter/bootstrap-minimal.sh --with-opencode --assist --apply
#   bash examples/starter/bootstrap-minimal.sh --apply --target claude,gemini

set -euo pipefail

APPLY=0
WITH_OPENCODE=0
LAUNCH_ASSIST=0
AGENTS_HOME="${AGENTS_HOME:-$HOME/.agents}"
TARGETS="all"
ASSIST_MODEL="${OPENCODE_ASSIST_MODEL:-opencode/deepseek-v4.1-flash-free}"
STAMP="$(date +%Y%m%d-%H%M%S)"
WARN_COUNT=0
LINK_FAIL_COUNT=0

ASSIST_PROMPT="あなたはライトユーザー向けの導入アシスタントです。まず docs/SHARING-QUICKSTART.md を読み、現在のOSと既存ツールを確認したうえで、既存設定を壊さない Track A の手順・AGENTS.local.md の作成、および希望に応じて Gemini アプリ設定・Gemini Task・Task VM・Gemini NotebookLM の導入を日本語で1ステップずつ確認しながら案内してください。すでに導入・設定済みの項目は必ずスキップしてください。APIキー・パスワード・トークン・個人情報は絶対に入力させないでください。"

usage() {
  cat <<'EOF'
Usage: bootstrap-minimal.sh [options]

Options:
  --dry-run                変更内容を表示するだけ（既定）
  --apply                  実際にインストール・シンボリックリンク作成を行う
  --with-opencode          OpenCode 2 が未導入の場合のみインストールする（導入済みはスキップ）
  --assist                 OpenCode の無料モデル対話セットアップを起動する（--with-opencode を含む）
  --assist-model <id>      推奨するゼロ保持無料モデル名の表示用（既定: opencode/deepseek-v4.1-flash-free）
  --agents-home <dir>      正本ディレクトリ（既定: ~/.agents）
  --target <list>          接続先をカンマ区切りで指定（既定: all）
                           候補: all, claude, opencode, gemini, codex
  -h, --help               このヘルプを表示

Notes:
  - DSH は ~/.agents/AGENTS.md と ~/.agents/skills を既定で自動読込するため追加リンク不要です。
  - 既存のファイルや別リンク先は上書きせず `<path>.bak.<timestamp>` へ退避し、リンク失敗時は自動復元します。
  - すでに同じリンク先や導入済みツール（opencode 等）がある箇所はスキップします。
  - --assist は安全のため --auto を付けず、OpenCode TUI 上で 1 操作ずつ承認しながら進めます。
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)
      APPLY=0
      shift
      ;;
    --apply)
      APPLY=1
      shift
      ;;
    --with-opencode)
      WITH_OPENCODE=1
      shift
      ;;
    --assist)
      WITH_OPENCODE=1
      LAUNCH_ASSIST=1
      shift
      ;;
    --assist-model)
      if [[ $# -lt 2 || -z "${2:-}" ]]; then
        printf 'error: --assist-model requires a non-empty value\n' >&2
        exit 2
      fi
      ASSIST_MODEL="$2"
      shift 2
      ;;
    --agents-home)
      if [[ $# -lt 2 || -z "${2:-}" ]]; then
        printf 'error: --agents-home requires a non-empty value\n' >&2
        exit 2
      fi
      AGENTS_HOME="$2"
      shift 2
      ;;
    --target)
      if [[ $# -lt 2 || -z "${2:-}" ]]; then
        printf 'error: --target requires a non-empty value\n' >&2
        exit 2
      fi
      TARGETS="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      printf 'error: unknown option: %s\n' "$1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [[ ! -f "$AGENTS_HOME/AGENTS.md" ]]; then
  printf 'error: AGENTS.md が見つかりません: %s/AGENTS.md\n' "$AGENTS_HOME" >&2
  printf '先に本リポジトリを clone してください:\n' >&2
  printf '  git clone https://github.com/<owner>/agents-template "%s"\n' "$AGENTS_HOME" >&2
  exit 1
fi

if [[ ! -d "$AGENTS_HOME/skills" ]]; then
  printf 'error: skills/ ディレクトリが見つかりません: %s/skills\n' "$AGENTS_HOME" >&2
  exit 1
fi

AGENTS_HOME="$(cd -- "$AGENTS_HOME" && pwd)"

is_windows_shell() {
  case "$(uname -s 2>/dev/null || echo unknown)" in
    MINGW*|MSYS*|CYGWIN*) return 0 ;;
    *) return 1 ;;
  esac
}

find_opencode_bin() {
  if command -v opencode >/dev/null 2>&1; then
    command -v opencode
    return 0
  fi
  if [[ -x "$HOME/.opencode/bin/opencode" ]]; then
    printf '%s\n' "$HOME/.opencode/bin/opencode"
    return 0
  fi
  return 1
}

ensure_opencode() {
  printf '\n== OpenCode 2 ==\n'
  local existing
  if existing="$(find_opencode_bin)"; then
    local ver=""
    IFS= read -r ver < <("$existing" --version 2>/dev/null) || true
    [[ -n "$ver" ]] || ver="version unknown"
    printf 'SKIP     opencode は導入済みです: %s (%s)\n' "$existing" "$ver"
    return 0
  fi

  if is_windows_shell; then
    if ! command -v npm >/dev/null 2>&1; then
      printf 'WARN     npm が見つからないため OpenCode 2 の自動導入をスキップします（リンク処理は継続します）。\n' >&2
      printf '         Node.js 導入後に `npm install -g @opencode/cli` を実行するか、OpenCode Desktop を導入してください。\n' >&2
      WARN_COUNT=$((WARN_COUNT + 1))
      return 0
    fi
    if (( APPLY )); then
      printf 'INSTALL  npm install -g @opencode/cli\n'
      if ! npm install -g @opencode/cli; then
        printf 'WARN     OpenCode 2 の npm インストールに失敗しました（リンク処理は継続します）。\n' >&2
        printf '         権限やネットワークを確認のうえ手動で `npm install -g @opencode/cli` または OpenCode Desktop を導入してください。\n' >&2
        WARN_COUNT=$((WARN_COUNT + 1))
        return 0
      fi
    else
      printf '[dry-run] npm install -g @opencode/cli\n'
      return 0
    fi
  else
    if ! command -v curl >/dev/null 2>&1; then
      printf 'WARN     curl が見つからないため OpenCode 2 の自動導入をスキップします（リンク処理は継続します）。\n' >&2
      printf '         curl 導入後、または `npm install -g @opencode/cli` で導入してください。\n' >&2
      WARN_COUNT=$((WARN_COUNT + 1))
      return 0
    fi
    if (( APPLY )); then
      local tmp_installer
      if ! tmp_installer="$(mktemp)"; then
        printf 'WARN     一時ファイルの作成に失敗したため OpenCode 2 の自動導入をスキップします（リンク処理は継続します）。\n' >&2
        printf '         空き容量や TMPDIR を確認のうえ、手動で `npm install -g @opencode/cli` 等を試してください。\n' >&2
        WARN_COUNT=$((WARN_COUNT + 1))
        return 0
      fi
      chmod 0600 "$tmp_installer"
      printf 'INSTALL  curl --proto =https --tlsv1.2 -fsSL https://opencode.ai/v2/install -> tempfile -> bash\n'
      if ! curl --proto '=https' --tlsv1.2 --connect-timeout 15 --max-time 120 -fsSL https://opencode.ai/v2/install -o "$tmp_installer" || ! bash "$tmp_installer"; then
        rm -f -- "$tmp_installer" || true
        printf 'WARN     OpenCode 2 のインストールに失敗しました（リンク処理は継続します）。\n' >&2
        printf '         ネットワーク確認後に手動で導入するか、`npm install -g @opencode/cli` を試してください。\n' >&2
        WARN_COUNT=$((WARN_COUNT + 1))
        return 0
      fi
      rm -f -- "$tmp_installer" || true
      if [[ -d "$HOME/.opencode/bin" ]]; then
        export PATH="$HOME/.opencode/bin:$PATH"
      fi
    else
      printf '[dry-run] curl -fsSL https://opencode.ai/v2/install -o <tempfile> && bash <tempfile>\n'
      return 0
    fi
  fi

  if existing="$(find_opencode_bin)"; then
    printf 'OK       opencode を検出しました: %s\n' "$existing"
  else
    printf 'WARN     インストール後に opencode を PATH 上で検出できませんでした。新しいシェルを開き直してください。\n' >&2
    WARN_COUNT=$((WARN_COUNT + 1))
  fi
}

run_opencode_assist() {
  printf '\n== OpenCode 無料モデル対話アシスト ==\n'
  local oc_bin
  if ! oc_bin="$(find_opencode_bin)"; then
    if (( APPLY )); then
      printf 'WARN     opencode 実行ファイルが見つからないため対話アシストをスキップします。\n' >&2
      printf '         新しいシェルを開き直すか OpenCode 導入後に `%s "%s"` を実行してください。\n' "opencode" "$AGENTS_HOME" >&2
      WARN_COUNT=$((WARN_COUNT + 1))
      return 0
    else
      oc_bin="opencode"
    fi
  fi

  printf 'INFO     推奨ゼロ保持無料モデル: %s / opencode/mimo-v2.6-flash-free\n' "$ASSIST_MODEL"
  printf 'INFO     学習利用ありの無料モデル（big-pickle / iceman-free 等）は選ばないでください。\n'
  printf 'INFO     権限確認は自動承認しません（--auto 不使用）。パス・外部送信・秘密ファイルを毎回確認してください。\n'

  if (( APPLY )); then
    printf '\n--- OpenCode 起動後に貼り付けるアシストプロンプト ---\n%s\n------------------------------------------------------\n\n' "$ASSIST_PROMPT"
    printf 'LAUNCH   %s "%s"（TUI 内で `/models` から上記ゼロ保持無料モデルを選択してください）\n' "$oc_bin" "$AGENTS_HOME"
    if ! "$oc_bin" "$AGENTS_HOME"; then
      printf 'WARN     OpenCode TUI の起動が非 0 で終了しました。手動で `%s "%s"` を実行してください。\n' "$oc_bin" "$AGENTS_HOME" >&2
      WARN_COUNT=$((WARN_COUNT + 1))
    fi
  else
    printf '[dry-run] %s %s（TUI 起動後、`/models` で %s を選択してプロンプトを貼り付け）\n' "$oc_bin" "$AGENTS_HOME" "$ASSIST_MODEL"
  fi
}

should_run_target() {
  local want="$1"
  if [[ "$TARGETS" == "all" ]]; then
    return 0
  fi
  local IFS=','
  local item
  for item in $TARGETS; do
    if [[ "$item" == "$want" ]]; then
      return 0
    fi
  done
  return 1
}

validate_targets() {
  if [[ "$TARGETS" == "all" ]]; then
    return 0
  fi
  local IFS=','
  local item
  for item in $TARGETS; do
    case "$item" in
      claude|opencode|gemini|codex) ;;
      *)
        printf 'error: 不正な --target 値です: %s（候補: all, claude, opencode, gemini, codex）\n' "$item" >&2
        exit 2
        ;;
    esac
  done
}

safe_link() {
  local src="$1"
  local dst="$2"
  local parent
  parent="$(dirname -- "$dst")"
  local backup=""

  if [[ -L "$dst" ]]; then
    local cur
    cur="$(readlink "$dst" || true)"
    if [[ "$cur" == "$src" ]]; then
      printf 'SKIP     %s -> %s (already linked)\n' "$dst" "$src"
      return 0
    fi
  fi

  if [[ ! -d "$parent" ]]; then
    if (( APPLY )); then
      if ! mkdir -p -- "$parent"; then
        printf 'WARN     親ディレクトリの作成に失敗しました: %s（対象をスキップして継続します）\n' "$parent" >&2
        LINK_FAIL_COUNT=$((LINK_FAIL_COUNT + 1))
        return 0
      fi
      printf 'MKDIR    %s\n' "$parent"
    else
      printf '[dry-run] mkdir -p %s\n' "$parent"
    fi
  fi

  if [[ -e "$dst" || -L "$dst" ]]; then
    backup="${dst}.bak.${STAMP}"
    local idx=1
    while [[ -e "$backup" || -L "$backup" ]]; do
      backup="${dst}.bak.${STAMP}.${idx}"
      idx=$((idx + 1))
    done
    if (( APPLY )); then
      if ! mv -- "$dst" "$backup"; then
        printf 'WARN     既存ファイルの退避に失敗しました: %s -> %s（対象をスキップして継続します）\n' "$dst" "$backup" >&2
        LINK_FAIL_COUNT=$((LINK_FAIL_COUNT + 1))
        return 0
      fi
      printf 'BACKUP   %s -> %s\n' "$dst" "$backup"
    else
      printf '[dry-run] mv %s %s\n' "$dst" "$backup"
    fi
  fi

  if (( APPLY )); then
    if ln -s -- "$src" "$dst"; then
      printf 'LINK     %s -> %s\n' "$dst" "$src"
    else
      printf 'WARN     シンボリックリンク作成に失敗しました: %s -> %s\n' "$dst" "$src" >&2
      if [[ -n "$backup" && ( -e "$backup" || -L "$backup" ) ]]; then
        if mv -- "$backup" "$dst"; then
          printf 'RESTORE  退避ファイルを復元しました: %s -> %s\n' "$backup" "$dst" >&2
        else
          printf 'WARN     退避ファイルの自動復元に失敗しました。手動で復元してください: mv "%s" "%s"\n' "$backup" "$dst" >&2
        fi
      fi
      if [[ -d "$src" ]]; then
        printf '         ディレクトリ（skills/ 等）は権限または Windows 開発者モードを確認してください（`cp -R` は自動同期されません）。\n' >&2
      else
        printf '         Windows では開発者モードを有効化するか、単体ファイルなら手動で `cp "%s" "%s"` してください。\n' "$src" "$dst" >&2
      fi
      LINK_FAIL_COUNT=$((LINK_FAIL_COUNT + 1))
    fi
  else
    printf '[dry-run] ln -s %s %s\n' "$src" "$dst"
  fi
}

validate_targets

printf 'bootstrap-minimal (mode=%s, agents_home=%s, target=%s, with_opencode=%s, assist=%s)\n' \
  "$( (( APPLY )) && echo apply || echo dry-run )" \
  "$AGENTS_HOME" \
  "$TARGETS" \
  "$( (( WITH_OPENCODE )) && echo yes || echo no )" \
  "$( (( LAUNCH_ASSIST )) && echo yes || echo no )"

if (( WITH_OPENCODE )); then
  ensure_opencode
fi

if should_run_target "claude"; then
  printf '\n== Claude Code ==\n'
  safe_link "$AGENTS_HOME/AGENTS.md" "$HOME/.claude/CLAUDE.md"
  safe_link "$AGENTS_HOME/skills" "$HOME/.claude/skills"
fi

if should_run_target "opencode"; then
  printf '\n== OpenCode ==\n'
  safe_link "$AGENTS_HOME/AGENTS.md" "$HOME/.config/opencode/AGENTS.md"
  printf 'INFO     OpenCode は ~/.agents/skills を既定で認識します（追加リンク不要）。\n'
fi

if should_run_target "gemini"; then
  printf '\n== Gemini CLI / Antigravity ==\n'
  safe_link "$AGENTS_HOME/AGENTS.md" "$HOME/.gemini/GEMINI.md"
  safe_link "$AGENTS_HOME/skills" "$HOME/.gemini/skills"
fi

if should_run_target "codex"; then
  printf '\n== Codex ==\n'
  safe_link "$AGENTS_HOME/AGENTS.md" "$HOME/.codex/AGENTS.md"
  safe_link "$AGENTS_HOME/skills" "$HOME/.codex/skills"
fi

printf '\n== DSH ==\n'
printf 'INFO     DSH は ~/.agents/AGENTS.md と ~/.agents/skills を既定で自動読込します。\n'

if (( LAUNCH_ASSIST )); then
  run_opencode_assist
fi

if (( APPLY )); then
  printf '\n完了: Track A の処理を終了しました（link_failures=%d, warnings=%d）。\n' "$LINK_FAIL_COUNT" "$WARN_COUNT"
  printf '次のステップ（任意）: examples/starter/AGENTS.local.example.md と docs/SHARING-QUICKSTART.md（Gemini ガイド含む）を参照してください。\n'
else
  printf '\n完了: dry-run のため変更は行っていません（warnings=%d）。適用するには --apply を付けて再実行してください。\n' "$WARN_COUNT"
fi

if (( LINK_FAIL_COUNT > 0 )); then
  exit 1
fi
