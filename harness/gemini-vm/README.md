# Gemini Task VM Guards

Zero-dependency Rust guards installed inside a cloud VM to catch recurring mistakes early
(primary guardrail). Repository CI (`docs.yml`, `pr-harness-guard.yml`, `betterleaks`) and
server-side MCP gates remain the non-bypassable final line of defense.

## Components

- `gh-guard.rs`: thin wrapper ahead of `/usr/bin/gh` in `PATH` (`~/.cargo/bin/gh`).
  - Blocks `gh pr create` when `--body` / `--body-file` lacks a standalone `Author-Harness: <token>` line
    or when `--fill*` skips body verification, and fails closed when `--body-file -` uses stdin or
    the file cannot be read. Optional `Co-Author-Harness: <token>` lines
    (comma-separated or repeated, outside fenced code blocks) are validated with the same canonical
    token allowlist as repository PR harness guards.
  - Blocks `gh pr merge`, `gh pr review --approve`, and `gh api` PR merge/review-approve calls when
    `gemini` is listed in `Author-Harness:` or `Co-Author-Harness:` (fail-closed when PR harness
    metadata cannot be verified). Read-only `GET` requests pass through.
- `pre-push.rs`: global Git `pre-push` hook (`~/.githooks/pre-push`) using an absolute `core.hooksPath`.
  - Enforces noreply author/committer emails (`*@users.noreply.github.com`, `noreply@github.com`, `*@localhost`).
  - Blocks newly added `.py`/`.sh`/`.ps1`/`.bat`/`.cmd` files unless listed in `.github/non-rust-allowlist.txt`.
  - Runs `betterleaks` on the pushed commit range when available in `PATH` or `~/.cargo/bin`.

## Install

```bash
mkdir -p "$HOME/.cargo/bin" "$HOME/.githooks"
rustc --edition 2024 -O harness/gemini-vm/gh-guard.rs -o "$HOME/.cargo/bin/gh"
rustc --edition 2024 -O harness/gemini-vm/pre-push.rs -o "$HOME/.githooks/pre-push"
chmod 0755 "$HOME/.cargo/bin/gh" "$HOME/.githooks/pre-push"
git config --global core.hooksPath "$HOME/.githooks"
```
