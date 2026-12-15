#!/usr/bin/env bash
# pre-push フックを指定リポジトリの .git/hooks へ設置する。
# 使い方: install.sh <repository> [<repository> ...]
#   - 設置先は .git/hooks/pre-push のみ（追跡ファイルは変更しない）。
#   - 既存の pre-push がある場合は上書きせず .bak へ退避する。
#   - core.hooksPath が設定されている場合は .git/hooks が使われない旨を警告する。
set -u

hook_src_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
hook_src="$hook_src_dir/pre-push"

if (( $# < 1 )); then
  printf '使い方: %s <repository> [<repository> ...]\n' "${0##*/}" >&2
  exit 2
fi

if [[ ! -f $hook_src ]]; then
  printf 'install: フック本体が見つかりません: %s\n' "$hook_src" >&2
  exit 1
fi

rc=0
for repo in "$@"; do
  if [[ ! -d $repo ]]; then
    printf 'install: スキップ（ディレクトリではありません）: %s\n' "$repo" >&2
    rc=1
    continue
  fi

  # 実体の .git ディレクトリ（worktree では共通ディレクトリ）を解決する
  git_dir=$(git -C "$repo" rev-parse --path-format=absolute --git-common-dir 2>/dev/null) || git_dir=
  if [[ -z $git_dir || $git_dir == "." ]]; then
    git_dir=$(git -C "$repo" rev-parse --absolute-git-dir 2>/dev/null) || git_dir=
  fi
  if [[ -z $git_dir || ! -d $git_dir ]]; then
    printf 'install: スキップ（git リポジトリではありません）: %s\n' "$repo" >&2
    rc=1
    continue
  fi

  hooks_dir="$git_dir/hooks"
  if ! mkdir -p -- "$hooks_dir"; then
    printf 'install: 失敗（hooks ディレクトリを作成できません）: %s\n' "$hooks_dir" >&2
    rc=1
    continue
  fi

  dest="$hooks_dir/pre-push"
  if [[ -e $dest ]] && ! cmp -s -- "$hook_src" "$dest"; then
    backup="$dest.bak"
    if [[ -e $backup ]]; then
      backup="$dest.bak.$(date +%Y%m%d%H%M%S)"
    fi
    if cp -p -- "$dest" "$backup"; then
      printf 'install: 既存の pre-push を退避: %s\n' "$backup"
    else
      printf 'install: 失敗（既存の pre-push を退避できません）: %s\n' "$dest" >&2
      rc=1
      continue
    fi
  fi

  if install -m 0755 -- "$hook_src" "$dest"; then
    printf 'install: 設置: %s\n' "$dest"
  else
    printf 'install: 失敗（設置できません）: %s\n' "$dest" >&2
    rc=1
    continue
  fi

  hooks_path=$(git -C "$repo" config --get core.hooksPath 2>/dev/null) || hooks_path=
  if [[ -n $hooks_path ]]; then
    printf 'install: 警告: %s は core.hooksPath=%s のため .git/hooks/pre-push は実行されません\n' \
      "$repo" "$hooks_path" >&2
  fi
done

exit "$rc"
