#!/usr/bin/env bash
# Track A / Track B 向け軽量ヘルスチェック（Rust / rust-script 不要、bash のみで動作）
#
# 目的:
#   examples/starter/bootstrap-minimal.sh の相棒として、~/.agents の必須ファイル・
#   各コーディングエージェントへのシンボリックリンク状態・Track B 設定・任意ツールの導入状況を
#   1 コマンドで診断する。
#
# 使い方:
#   bash examples/starter/doctor.sh
#   bash examples/starter/doctor.sh --json
#   bash examples/starter/doctor.sh --agents-home /path/to/.agents

set -euo pipefail

AGENTS_HOME="${AGENTS_HOME:-$HOME/.agents}"
JSON_MODE=0

usage() {
  cat <<'EOF'
Usage: doctor.sh [options]

Options:
  --agents-home <dir>      正本ディレクトリ（既定: ${AGENTS_HOME:-$HOME/.agents}）
  --json                   診断結果を JSON 形式で出力する
  -h, --help               このヘルプを表示

Exit codes:
  0  必須項目（AGENTS.md / skills/）が存在し、リンク切れが無い
  1  必須項目の欠落、またはシンボリックリンク切れを検出
  2  不正なコマンドライン引数
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --agents-home)
      if [[ $# -lt 2 || -z "${2:-}" ]]; then
        printf 'error: --agents-home requires a non-empty value\n' >&2
        exit 2
      fi
      AGENTS_HOME="$2"
      shift 2
      ;;
    --json)
      JSON_MODE=1
      shift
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

if [[ -d "$AGENTS_HOME" ]]; then
  AGENTS_HOME="$(cd -- "$AGENTS_HOME" && pwd)"
fi

OK_COUNT=0
INFO_COUNT=0
WARN_COUNT=0
ERROR_COUNT=0

declare -a CHECK_CATEGORIES=()
declare -a CHECK_NAMES=()
declare -a CHECK_STATUSES=()
declare -a CHECK_STATES=()
declare -a CHECK_PATHS=()
declare -a CHECK_DETAILS=()
declare -a CHECK_NEXT_CMDS=()

AGENTS_MD_LINES=0
AGENTS_MD_CHARS=0
AGENTS_MD_BYTES=0
SKILLS_COUNT=0

add_check() {
  local category="$1"
  local name="$2"
  local status="$3"
  local state="$4"
  local path="$5"
  local detail="$6"
  local next_cmd="${7:-}"

  CHECK_CATEGORIES+=("$category")
  CHECK_NAMES+=("$name")
  CHECK_STATUSES+=("$status")
  CHECK_STATES+=("$state")
  CHECK_PATHS+=("$path")
  CHECK_DETAILS+=("$detail")
  CHECK_NEXT_CMDS+=("$next_cmd")

  case "$status" in
    ok)    OK_COUNT=$((OK_COUNT + 1)) ;;
    info)  INFO_COUNT=$((INFO_COUNT + 1)) ;;
    warn)  WARN_COUNT=$((WARN_COUNT + 1)) ;;
    error) ERROR_COUNT=$((ERROR_COUNT + 1)) ;;
  esac
}

resolve_existing_path() {
  local target="$1"
  if [[ -d "$target" ]]; then
    (cd -- "$target" 2>/dev/null && pwd -P) || printf '%s' "$target"
  elif [[ -e "$target" ]]; then
    local dir base
    dir="$(dirname -- "$target")"
    base="$(basename -- "$target")"
    dir="$(cd -- "$dir" 2>/dev/null && pwd -P)" || dir="$(dirname -- "$target")"
    printf '%s/%s' "$dir" "$base"
  else
    printf '%s' "$target"
  fi
}

check_required() {
  local agents_md="$AGENTS_HOME/AGENTS.md"
  local skills_dir="$AGENTS_HOME/skills"

  if [[ ! -f "$agents_md" || ! -r "$agents_md" ]]; then
    add_check \
      "required" \
      "AGENTS.md" \
      "error" \
      "missing" \
      "$agents_md" \
      "必須ファイルが見つかりません" \
      "git clone https://github.com/<owner>/agents-template \"$AGENTS_HOME\""
  else
    AGENTS_MD_LINES="$(wc -l < "$agents_md" | tr -d '[:space:]')"
    AGENTS_MD_BYTES="$(wc -c < "$agents_md" | tr -d '[:space:]')"
    AGENTS_MD_CHARS="$(wc -m < "$agents_md" 2>/dev/null | tr -d '[:space:]' || printf '%s' "$AGENTS_MD_BYTES")"

    if [[ "$AGENTS_MD_BYTES" -eq 0 ]]; then
      add_check \
        "required" \
        "AGENTS.md" \
        "error" \
        "empty" \
        "$agents_md" \
        "ファイルが空です (0 bytes)" \
        "git -C \"$AGENTS_HOME\" status"
    elif [[ "$AGENTS_MD_CHARS" -gt 10000 ]]; then
      add_check \
        "required" \
        "AGENTS.md" \
        "warn" \
        "present" \
        "$agents_md" \
        "${AGENTS_MD_LINES} lines, ${AGENTS_MD_CHARS} chars, ${AGENTS_MD_BYTES} bytes (目安 10,000 文字超過)" \
        "rust-script \"$AGENTS_HOME/bin/check-routes.rs\" --agents-home \"$AGENTS_HOME\" --gemini-md \"$AGENTS_HOME/harness/agy/GEMINI.md\""
    else
      add_check \
        "required" \
        "AGENTS.md" \
        "ok" \
        "present" \
        "$agents_md" \
        "${AGENTS_MD_LINES} lines, ${AGENTS_MD_CHARS} chars, ${AGENTS_MD_BYTES} bytes" \
        ""
    fi
  fi

  if [[ ! -d "$skills_dir" ]]; then
    add_check \
      "required" \
      "skills/" \
      "error" \
      "missing" \
      "$skills_dir" \
      "必須ディレクトリが見つかりません" \
      "git clone https://github.com/<owner>/agents-template \"$AGENTS_HOME\""
  else
    local count=0
    local entry
    shopt -s nullglob
    for entry in "$skills_dir"/*; do
      if [[ -d "$entry" ]]; then
        count=$((count + 1))
      fi
    done
    shopt -u nullglob
    SKILLS_COUNT="$count"

    if [[ "$SKILLS_COUNT" -eq 0 ]]; then
      add_check \
        "required" \
        "skills/" \
        "warn" \
        "empty" \
        "$skills_dir" \
        "スキルディレクトリが空です (0 skills)" \
        "git -C \"$AGENTS_HOME\" status"
    else
      add_check \
        "required" \
        "skills/" \
        "ok" \
        "present" \
        "$skills_dir" \
        "${SKILLS_COUNT} skills" \
        ""
    fi
  fi
}

check_link() {
  local tool="$1"
  local label="$2"
  local expected_src="$3"
  local dst="$4"
  local next_cmd="bash \"$AGENTS_HOME/examples/starter/bootstrap-minimal.sh\" --apply --target $tool"

  if [[ -L "$dst" ]]; then
    local link_target
    link_target="$(readlink "$dst" || true)"

    if [[ ! -e "$dst" ]]; then
      add_check \
        "links" \
        "$label" \
        "error" \
        "broken_link" \
        "$dst" \
        "リンク切れ (-> ${link_target})" \
        "$next_cmd"
      return
    fi

    if [[ "$link_target" == "$expected_src" ]]; then
      add_check \
        "links" \
        "$label" \
        "ok" \
        "linked" \
        "$dst" \
        "-> ${link_target}" \
        ""
      return
    fi

    local resolved_dst resolved_expected
    resolved_dst="$(resolve_existing_path "$dst")"
    resolved_expected="$(resolve_existing_path "$expected_src")"
    if [[ -e "$expected_src" && "$resolved_dst" == "$resolved_expected" ]]; then
      add_check \
        "links" \
        "$label" \
        "ok" \
        "linked" \
        "$dst" \
        "-> ${link_target}" \
        ""
      return
    fi

    add_check \
      "links" \
      "$label" \
      "warn" \
      "other_link" \
      "$dst" \
      "別先へリンク中 (-> ${link_target}; 期待: ${expected_src})" \
      "$next_cmd"
    return
  fi

  if [[ -e "$dst" ]]; then
    add_check \
      "links" \
      "$label" \
      "warn" \
      "conflict" \
      "$dst" \
      "通常ファイル/ディレクトリと競合（--apply 時に *.bak.<timestamp> へ自動退避）" \
      "$next_cmd"
    return
  fi

  add_check \
    "links" \
    "$label" \
    "info" \
    "unlinked" \
    "$dst" \
    "未接続" \
    "$next_cmd"
}

check_all_links() {
  check_link "claude"   "Claude Code (CLAUDE.md)"    "$AGENTS_HOME/AGENTS.md" "$HOME/.claude/CLAUDE.md"
  check_link "claude"   "Claude Code (skills)"       "$AGENTS_HOME/skills"    "$HOME/.claude/skills"
  check_link "opencode" "OpenCode (AGENTS.md)"       "$AGENTS_HOME/AGENTS.md" "$HOME/.config/opencode/AGENTS.md"
  check_link "gemini"   "Gemini CLI (GEMINI.md)"     "$AGENTS_HOME/AGENTS.md" "$HOME/.gemini/GEMINI.md"
  check_link "gemini"   "Gemini CLI (skills)"        "$AGENTS_HOME/skills"    "$HOME/.gemini/skills"
  check_link "codex"    "Codex (AGENTS.md)"          "$AGENTS_HOME/AGENTS.md" "$HOME/.codex/AGENTS.md"
  check_link "codex"    "Codex (skills)"             "$AGENTS_HOME/skills"    "$HOME/.codex/skills"
}

check_track_b() {
  local local_md="$AGENTS_HOME/AGENTS.local.md"
  local agents_md="$AGENTS_HOME/AGENTS.md"
  local copy_local_cmd="cp \"$AGENTS_HOME/examples/starter/AGENTS.local.example.md\" \"$AGENTS_HOME/AGENTS.local.md\""

  if [[ -f "$local_md" ]]; then
    add_check \
      "track_b" \
      "AGENTS.local.md" \
      "ok" \
      "present" \
      "$local_md" \
      "個人差分ファイルあり" \
      ""

    local placeholder_hits=0
    placeholder_hits="$(grep -Ec '<YOUR_GITHUB_USER_OR_ORG>|<例:|<owner>' "$local_md" 2>/dev/null || true)"
    if [[ "${placeholder_hits:-0}" -gt 0 ]]; then
      add_check \
        "track_b" \
        "AGENTS.local.md placeholders" \
        "warn" \
        "placeholders_remaining" \
        "$local_md" \
        "未置換のテンプレートプレースホルダを ${placeholder_hits} 行検出しました" \
        "grep -En '<YOUR_GITHUB_USER_OR_ORG>|<例:|<owner>' \"$local_md\""
    else
      add_check \
        "track_b" \
        "AGENTS.local.md placeholders" \
        "ok" \
        "clean" \
        "$local_md" \
        "未置換プレースホルダなし" \
        ""
    fi
  else
    add_check \
      "track_b" \
      "AGENTS.local.md" \
      "info" \
      "missing" \
      "$local_md" \
      "未作成（任意・個人差分を分離する場合に作成）" \
      "$copy_local_cmd"

    if [[ -f "$agents_md" && -r "$agents_md" ]]; then
      local author_example_hits=0
      author_example_hits="$(grep -Ec 'Seduce0068/workflows|<private-notes-repo>' "$agents_md" 2>/dev/null || true)"
      if [[ "${author_example_hits:-0}" -gt 0 ]]; then
        add_check \
          "track_b" \
          "template examples" \
          "warn" \
          "author_examples_unoverridden" \
          "$agents_md" \
          "AGENTS.md に作者環境の例示 (${author_example_hits} 行) があり AGENTS.local.md が未作成です" \
          "$copy_local_cmd"
      fi
    fi
  fi

  local hooks_install_cmd="bash \"$AGENTS_HOME/git-hooks/install.sh\" \"$AGENTS_HOME\""
  if ! command -v git >/dev/null 2>&1; then
    add_check \
      "track_b" \
      "git-hooks" \
      "warn" \
      "not_installed" \
      "$AGENTS_HOME" \
      "git コマンドが見つかりません" \
      ""
    return
  fi

  if [[ -d "$AGENTS_HOME" ]] && git -C "$AGENTS_HOME" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    local hooks_path git_dir pre_push
    hooks_path="$(git -C "$AGENTS_HOME" config --get core.hooksPath 2>/dev/null || true)"
    git_dir="$(git -C "$AGENTS_HOME" rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)"
    if [[ -z "$git_dir" || "$git_dir" == "." ]]; then
      git_dir="$(git -C "$AGENTS_HOME" rev-parse --absolute-git-dir 2>/dev/null || true)"
    fi
    pre_push="${git_dir}/hooks/pre-push"

    if [[ -n "$hooks_path" ]]; then
      add_check \
        "track_b" \
        "git-hooks" \
        "ok" \
        "configured" \
        "$hooks_path" \
        "core.hooksPath 設定済み" \
        ""
    elif [[ -n "$git_dir" && -x "$pre_push" ]]; then
      add_check \
        "track_b" \
        "git-hooks" \
        "ok" \
        "configured" \
        "$pre_push" \
        "pre-push フック設置済み" \
        ""
    else
      add_check \
        "track_b" \
        "git-hooks" \
        "warn" \
        "not_configured" \
        "$AGENTS_HOME" \
        "core.hooksPath 未設定・.git/hooks/pre-push 未設置" \
        "$hooks_install_cmd"
    fi
  else
    local global_hooks_path
    global_hooks_path="$(git config --global --get core.hooksPath 2>/dev/null || true)"
    if [[ -n "$global_hooks_path" ]]; then
      add_check \
        "track_b" \
        "git-hooks" \
        "ok" \
        "configured" \
        "$global_hooks_path" \
        "global core.hooksPath 設定済み" \
        ""
    else
      add_check \
        "track_b" \
        "git-hooks" \
        "info" \
        "not_configured" \
        "$AGENTS_HOME" \
        "git リポジトリ未検出・core.hooksPath 未設定" \
        "$hooks_install_cmd"
    fi
  fi
}

check_optional_tool() {
  local tool="$1"
  local missing_status="$2"
  local missing_detail="$3"
  local next_cmd="$4"

  local tool_path
  tool_path="$(command -v "$tool" 2>/dev/null || true)"
  if [[ -n "$tool_path" ]]; then
    add_check \
      "tools" \
      "$tool" \
      "ok" \
      "installed" \
      "$tool_path" \
      "導入済み" \
      ""
  else
    add_check \
      "tools" \
      "$tool" \
      "$missing_status" \
      "not_installed" \
      "" \
      "$missing_detail" \
      "$next_cmd"
  fi
}

check_optional_tools() {
  check_optional_tool \
    "jq" \
    "info" \
    "未導入（任意・--json 出力の加工に便利）" \
    "sudo apt-get install -y jq  # macOS: brew install jq"
  check_optional_tool \
    "betterleaks" \
    "warn" \
    "未導入（Track B 推奨・pre-push 秘密スキャン用）" \
    "go install github.com/betterleaks/betterleaks@v1.10.1"
  check_optional_tool \
    "rust-script" \
    "info" \
    "未導入（任意・bin/*.rs 実行用。本 doctor.sh には不要）" \
    "cargo install rust-script"
}

json_escape() {
  local s="$1"
  s="${s//\\/\\\\}"
  s="${s//\"/\\\"}"
  s="${s//$'\n'/\\n}"
  s="${s//$'\r'/\\r}"
  s="${s//$'\t'/\\t}"
  printf '%s' "$s"
}

render_json() {
  local exit_code="$1"
  local overall="ok"
  if (( exit_code != 0 )); then
    overall="error"
  fi

  printf '{\n'
  printf '  "status": "%s",\n' "$overall"
  printf '  "exit_code": %d,\n' "$exit_code"
  printf '  "agents_home": "%s",\n' "$(json_escape "$AGENTS_HOME")"
  printf '  "metrics": {\n'
  printf '    "agents_md_lines": %d,\n' "$AGENTS_MD_LINES"
  printf '    "agents_md_chars": %d,\n' "$AGENTS_MD_CHARS"
  printf '    "agents_md_bytes": %d,\n' "$AGENTS_MD_BYTES"
  printf '    "skills_count": %d\n' "$SKILLS_COUNT"
  printf '  },\n'
  printf '  "summary": {\n'
  printf '    "ok": %d,\n' "$OK_COUNT"
  printf '    "info": %d,\n' "$INFO_COUNT"
  printf '    "warn": %d,\n' "$WARN_COUNT"
  printf '    "error": %d\n' "$ERROR_COUNT"
  printf '  },\n'
  printf '  "checks": [\n'

  local i total="${#CHECK_NAMES[@]}"
  for (( i = 0; i < total; i++ )); do
    local comma=","
    if (( i == total - 1 )); then
      comma=""
    fi
    printf '    {\n'
    printf '      "category": "%s",\n' "$(json_escape "${CHECK_CATEGORIES[$i]}")"
    printf '      "name": "%s",\n' "$(json_escape "${CHECK_NAMES[$i]}")"
    printf '      "status": "%s",\n' "$(json_escape "${CHECK_STATUSES[$i]}")"
    printf '      "state": "%s",\n' "$(json_escape "${CHECK_STATES[$i]}")"
    printf '      "path": "%s",\n' "$(json_escape "${CHECK_PATHS[$i]}")"
    printf '      "detail": "%s",\n' "$(json_escape "${CHECK_DETAILS[$i]}")"
    printf '      "next_command": "%s"\n' "$(json_escape "${CHECK_NEXT_CMDS[$i]}")"
    printf '    }%s\n' "$comma"
  done

  printf '  ]\n'
  printf '}\n'
}

status_tag() {
  case "$1" in
    ok)    printf 'OK   ' ;;
    info)  printf 'INFO ' ;;
    warn)  printf 'WARN ' ;;
    error) printf 'ERROR' ;;
    *)     printf '%-5s' "$1" ;;
  esac
}

category_header() {
  case "$1" in
    required) printf '== 必須ファイル (%s) ==\n' "$AGENTS_HOME" ;;
    links)    printf '== ツール接続先（シンボリックリンク） ==\n' ;;
    track_b)  printf '== Track B 設定（任意・推奨） ==\n' ;;
    tools)    printf '== 任意ツール ==\n' ;;
  esac
}

render_text() {
  local exit_code="$1"
  printf 'starter doctor (agents_home=%s)\n' "$AGENTS_HOME"

  local prev_cat=""
  local i total="${#CHECK_NAMES[@]}"
  for (( i = 0; i < total; i++ )); do
    local cat="${CHECK_CATEGORIES[$i]}"
    if [[ "$cat" != "$prev_cat" ]]; then
      printf '\n'
      category_header "$cat"
      prev_cat="$cat"
    fi

    local tag
    tag="$(status_tag "${CHECK_STATUSES[$i]}")"
    if [[ -n "${CHECK_PATHS[$i]}" ]]; then
      printf '%s  %-26s %s (%s)\n' "$tag" "${CHECK_NAMES[$i]}" "${CHECK_DETAILS[$i]}" "${CHECK_PATHS[$i]}"
    else
      printf '%s  %-26s %s\n' "$tag" "${CHECK_NAMES[$i]}" "${CHECK_DETAILS[$i]}"
    fi

    if [[ -n "${CHECK_NEXT_CMDS[$i]}" ]]; then
      printf '       -> next: %s\n' "${CHECK_NEXT_CMDS[$i]}"
    fi
  done

  printf '\nINFO   OpenCode の skills および DSH は ~/.agents を既定で自動読込するため追加リンク不要です。\n'
  printf '\nSummary: ok=%d info=%d warn=%d error=%d\n' "$OK_COUNT" "$INFO_COUNT" "$WARN_COUNT" "$ERROR_COUNT"
  if (( exit_code == 0 )); then
    printf 'Result: PASS (exit 0)\n'
  else
    printf 'Result: FAIL (exit %d) — 必須項目の欠落またはリンク切れを解消してください。\n' "$exit_code"
  fi
}

check_required
check_all_links
check_track_b
check_optional_tools

EXIT_CODE=0
if (( ERROR_COUNT > 0 )); then
  EXIT_CODE=1
fi

if (( JSON_MODE )); then
  render_json "$EXIT_CODE"
else
  render_text "$EXIT_CODE"
fi

exit "$EXIT_CODE"
