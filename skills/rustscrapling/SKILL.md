---
name: rustscrapling
description: RustScrapling (rscr) CLI を使い、JS/SPA・WAF保護ページ、ログイン不要の X/Reddit 等の垂直検索、隠し XHR/GraphQL API 抽出、認証済みセッション再利用、プロンプトインジェクション除去付き抽出を行う。通常の検索・技術ドキュメント取得は既存の RustXNG MCP を優先し、RustXNG で届かない取得に使う。
---
# RustScrapling (`rscr`) v0.3.0 — Web Acquisition CLI

普段の Web 検索・技術ドキュメント取得・引用付き調査は既存の **RustXNG MCP** を優先し、`rscr` は以下の補完用途で CLI から呼び出す（16ツールの `rscr mcp` は常時接続しない）。

## 使いどころ（RustXNG との棲み分け）

- **JS / SPA / WAF 保護ページ・隠し文字除去**: `rscr auto <URL|FILE> --md --max-chars 2000`
- **ログイン不要の X / Reddit / 公式情報検索**: `rscr source <x|reddit|social|media|images|official> ...`
- **XHR / GraphQL の純 HTTP/2 API 化**: `rscr playbook distill <URL>`
- **認証済みページの安全な再利用**: `rscr auth login` / `rscr auth handoff`
- **構造変化に強い定期抽出**: `rscr select` → `rscr select relocate --id <ID>`

## 公式コンパクトリファレンス (`rscr skills get --compact`)

1. Research: `rscr research "<q>" --max-urls 6 --max-chars 4000 --md` (uses `$RUSTXNG_ENDPOINT`, e.g. `http://127.0.0.1:29483`, or swarm; cited Markdown).
2. Single URL/file: `rscr auto <URL|FILE> --md --max-chars 2000` (`--query "<terms>"`, `--tier auto|http|browser|stealth`; shorthand `rscr <URL> --md`).
3. Vertical (no login): `rscr source <x|reddit|social|media|images|official> ...`
   - X bulk: `rscr source x search "<q>" --broad --posts-only --limit 25 --sort likes --md`
4. Batch/long: `printf '%s\n' U1 U2 | rscr auto --stdin --query "<terms>" --md --max-chars 1500` (NDJSON); `--outline --md` -> `--section s1,s2 --md`.
5. Crawl/DOM/Playbook: `rscr crawl <spec|map|replay>`, `rscr select`, `rscr playbook <distill|adapter|list|run>`, `rscr auth [vault]`, `rscr daemon`.
6. Discipline: `--md --max-chars N` caps stdout cleanly (`-o FILE`); NEVER append `2>&1 | head`/`tail`/`grep`/`jq`; `rscr <cmd> --help-json`.

## 環境メモ（Kubuntu PC）

- バイナリ: `~/.local/bin/rustscrapling`（短名 `rscr`）
- ブラウザ層: `/usr/bin/google-chrome` 導入済み（`rscr doctor` は `ok: true`、sandbox 有効）。軽量ブラウザ Obscura は未導入（必要時のみ `rscr install obscura`）。
- 出力抑制: 長文は `--out /tmp/out.json` でファイル保存し、stdout のコンパクトレシートだけ読む。
