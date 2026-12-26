---
name: pc-cli
description: 自宅 PC と Android スマホの状態確認・通知・読み取り専用操作を pc-cli で行う。Use when PC やスマホの状態、ファイル、git 状態を確認したいとき、または通知を送りたいとき。
---
# pc-cli（PC / スマホのリモート操作）

正本は `<private-hub-repo>` の `scripts/pc-cli.rs`（Rust、`rust-script` 経由で実行）。

- ローカル（PC）: `~/.local/bin/pc-cli` → `~/<private-hub-repo>/scripts/pc-cli.rs` への symlink。
- VM: `<private-hub-repo>` の `scripts/pc-cli-bootstrap` を実行し、`~/.cargo/bin/pc-cli` へ導入する（rustup minimal + rust-script を同梱導入、冪等、トークンは表示しない）。
- Python 版 `scripts/pc-cli` は参照用として残置する（正本ではない）。

接続先は `https://<YOUR_PC_GW_HOST>` の `/cli/*`。

## 認証

- `PC_CLI_TOKEN` 環境変数、または `~/.config/cloudflare/pc-bridge-cli.env` の `CLI_TOKEN=` を読む。
- 供給順: `PC_CLI_TOKEN` 環境変数があればそれを優先し、無ければ `~/.config/cloudflare/pc-bridge-cli.env` の `CLI_TOKEN=` を使う。
- トークン値は絶対に表示しない（`grep` で見つけても画面に出さない）。

## いつ使うか

- 自宅 PC の稼働状況・負荷・ディスク・サービス状態を知りたい
- スマホ（Galaxy）のバッテリー・画面・前面アプリ・HA/Muse 状態を知りたい
- PC/スマホへ通知を送りたい
- 許可ルート内のファイル一覧・テキスト読み取り・git status/diff を確認したい
- ローカル DSH（読み取り専用）へ調査を委譲したい

## 主なコマンド

```bash
pc-cli tools                 # 利用可能な 10 ツール一覧
pc-cli status                # PC の稼働・負荷・メモリ・ディスク・主要サービス
pc-cli phone-status          # スマホのバッテリー・画面・フォアグラウンド・HA/Muse 状態
pc-cli phone-files Download  # スマホ内ファイル一覧（Download / Documents）
pc-cli phone-notify "題名" "本文"
pc-cli ls                    # PC の許可ルート一覧
pc-cli read "<path>"         # テキスト閲覧（最大 64KB、秘密ファイル・バイナリは拒否）
pc-cli git-status "<repo>"   # git status と直近コミット
pc-cli git-diff "<repo>"     # 差分（64KB 上限）
pc-cli ask "<質問>"          # ローカル DSH（--permission-mode read-only）へ委譲
pc-cli notify "題名" "本文"
```

## 境界

- Phase 1 は読み取りと通知のみ。任意コマンド実行や秘密ファイルの読み取りはゲート側で拒否される。
- 失敗時は HTTP コードを確認する（401 = トークン、403 = 未許可ツール、404 = CLI 無効）。
