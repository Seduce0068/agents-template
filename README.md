# agents-template

複数ハーネス（DSH / OpenCode / Claude Code / Gemini CLI / Codex 等）で共有するエージェント設定・スキル・規約の汎用テンプレートです。

本リポジトリはサニタイズ済みの配布用テンプレート（Tier 0 SSOT）です。秘密情報は含まれていませんが、作者環境の例示（パス・ツール名・モデル名等）は含まれます。

## 正本と同期

| 項目 | 内容 |
| --- | --- |
| 正本（Canonical） | `<private-canonical-repo>`（private リポジトリ） |
| 本リポジトリの位置づけ | 正本からホワイトリスト抽出・決定論的サニタイズを行った配布用スナップショット |
| 最終同期日 | `2026-12-28`（正本 `AGENTS.md` 突合済み、自動同期ベース: `399aaab` / `2026-12-27`） |

### 同期手順と差分チェック

通常は自動同期パイプライン（`sync/public-update` PR）で正本からサニタイズ済み差分を取り込み、
禁止パターン 0 件確認と `betterleaks` スキャンを通過させて反映します。
手動で正本との差分確認・再生成を行う手順は次のとおりです
（`CANONICAL_AGENTS_DIR` は正本リポジトリのローカルパスを指す環境変数です）。

```bash
# 1. 正本 AGENTS.md との差分を確認（環境変数 CANONICAL_AGENTS_DIR を指定し、意図的サニタイズ差分のみであることを確認）
diff -u "${CANONICAL_AGENTS_DIR}/AGENTS.md" ./AGENTS.md

# 2. AGENTS.md 更新時は harness/agy/GEMINI.md・Copilot 指示テンプレート・構成図を再生成
rust-script bin/build-gemini-md.rs --agents-home .
rust-script bin/build-copilot.rs --agents-home .
rust-script bin/gen-arch.rs --agents-home .

# 3. 整合性・鮮度を検証（--check）
rust-script bin/build-gemini-md.rs --agents-home . --check
rust-script bin/build-copilot.rs --agents-home . --check
rust-script bin/check-routes.rs --agents-home . --gemini-md harness/agy/GEMINI.md
rust-script bin/gen-arch.rs --agents-home . --check

# 4. 秘密情報スキャン（.github/workflows/secret-scan.yml と同一設定）
betterleaks git --no-banner --redact --config .betterleaks.toml .
```

> **意図的なサニタイズ差分（正本 `AGENTS.md` との差異）**:
>
> - 非同梱の `archive/skills/index.md` ルーティング行を除外（公開テンプレートには退避アーカイブを含めないため）
> - プライベートリポジトリ名を `<private-notes-repo>` へ置換
> - `references/index.md` 等の索引表記を `bin/check-routes.rs` の 1 ホップ検証に合わせて明示化

## アーキテクチャ概要

共通規約（`AGENTS.md`）・スキル（`skills/`）・リファレンス（`references/`）・MCP 定義例を単一正本として管理し、`bin/` の同期スクリプトで各ハーネスへ展開します。

```mermaid
flowchart LR
  SSOT["Tier 0 SSOT\nAGENTS.md / skills / references / mcp.example.json"]
  SYNC["同期・検証スクリプト (bin/)\nagents-sync.rs / mcp-sync.rs / check-routes.rs / gen-arch.rs"]
  HARNESS["各 AI ハーネス\nDSH / OpenCode / Claude Code / Gemini CLI / Codex"]
  ARCH["決定論的構成図\ndocs/architecture/ (D2 / JSON / HTML)"]

  SSOT --> SYNC
  SYNC --> HARNESS
  SSOT --> ARCH
```

詳細な 5 層構成図・フロー図・依存グラフは [`docs/architecture/README.md`](./docs/architecture/README.md) を参照してください。

## クイックスタート

```bash
git clone https://github.com/Seduce0068/agents-template ~/.agents
```

既存の `~/.agents` がある場合は、スターター（`examples/starter/bootstrap-minimal.sh`）で安全に導入できます（既存ファイルは自動退避されます）。

コーディング用途に限らず、Markdown 文書管理や Git 履歴運用の対話パートナーとして **一般層にも OpenCode 導入を推奨**しています。独自ドメイン不要の Tailscale 接続や任意のスマホ連携（AdGuard 競合回避・Termux）も含め、導入手順は以下を参照してください。

- 3 段階導入ガイド（Track A: 最小 / Track B: 標準 / Track C: フル ＋ Tailscale / Termux 導線）: [`docs/SHARING-QUICKSTART.md`](./docs/SHARING-QUICKSTART.md)
- AI に構成を読み込ませるオンボーディング用プロンプト: [`docs/ai-onboarding-prompt.md`](./docs/ai-onboarding-prompt.md)

### Windows 推奨前提（導入導線）

Windows 環境では、軽量ヘルスチェック（`examples/starter/doctor.sh`、Rust 不要）や同期・検証スクリプト（`bin/*.rs`、Linux 専用の `bin/gui-stage2-capture.rs` 等を除く）を安定して動かすため、以下 3 点を前提として導入することを推奨します。

- **Git Bash**（Git for Windows 同梱の `bash` / GNU ユーティリティ）
- **Rust ツールチェーン**（`rustup` 経由の `cargo` / `rustc` — `bin/*.rs` 実行時に必要）
- **`rust-script`**（`cargo install rust-script` — `bin/*.rs` 実行時に必要）

`bin/link-skills.rs` 等でシンボリックリンクを作成するには、Windows の **開発者モード（Developer Mode）** を有効化するか管理者権限で実行してください（権限不足で中断した場合は開発者モード有効化後に再実行できます）。

Git Bash のログインシェルで `~/.cargo/bin` や `~/.local/bin` が見えない場合は、`~/.bashrc` に冪等な PATH 追加を入れてください。

```bash
for d in "$HOME/.cargo/bin" "$HOME/.local/bin"; do
  case ":$PATH:" in *":$d:"*) ;; *) export PATH="$d:$PATH" ;; esac
done
```

## 主要コマンド

`rust-script` 導入環境では、同期・整合性検証を以下のコマンドで実行できます。

| 用途 | コマンド |
| --- | --- |
| ルーティング・リンク・文字数予算の検証 | `rust-script bin/check-routes.rs` |
| Copilot テンプレートの鮮度・雛形検証 | `rust-script bin/build-copilot.rs --agents-home . --check` |
| 展開先 `managed-settings.json` の厳格検証 | `rust-script bin/build-copilot.rs --managed-settings <path>` |
| アーキテクチャ図（`docs/architecture/`）の鮮度確認 | `rust-script bin/gen-arch.rs --agents-home . --check` |
| エージェント設定の同期確認（dry-run） | `rust-script bin/agents-sync.rs --check` |
| MCP 設定の同期確認（dry-run） | `rust-script bin/mcp-sync.rs --check` |
| 環境・依存の一括ヘルスチェック | `rust-script bin/check.rs` |

## 構成

| パス | 内容 |
| --- | --- |
| `AGENTS.md` | 全ハーネス共通の指示・ルーティング表 |
| `skills/` | Agent Skills 形式のスキル群 |
| `references/` | 設計・セキュリティ・運用リファレンス |
| `examples/starter/` | 個人依存ゼロの最小スターター群 |
| `docs/SHARING-QUICKSTART.md` | 3 段階導入ガイド（Track A / B / C） |
| `docs/architecture/` | `bin/gen-arch.rs` が生成する構成図群（D2 / JSON / HTML） |
| `bin/` | 同期・検証・構成図生成スクリプト群 |
| `mcp.example.json` | MCP サーバ定義のテンプレート例 |
| `git-hooks/` | 秘密漏洩防止等のローカルフック |

## ライセンス

- 本リポジトリのコード・設定ファイルは [MIT](./LICENSE) で提供しています。
- 同梱する外部スキル・サードパーティ資産のライセンス表記は [`THIRD_PARTY_LICENSES.md`](./THIRD_PARTY_LICENSES.md) を参照してください。
- ディレクトリ構成や運用ルールなどの一般的な設計アイデアを参考に独自に再構成する利用は、MIT ライセンスの条件下で自由に行えます。
