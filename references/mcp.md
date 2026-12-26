# MCP 設定の同期とハーネス別の反映

正本は `~/.agents/mcp.json`。`servers.<name>.harnesses.<opencode|dsh>` が各ハーネスのネイティブ表現を持つ。
ハーネス側の変更は、正本と実ファイルの両方を同じ変更で揃える。

## 同期と検証

```bash
rust-script ~/.agents/bin/mcp-sync.rs --check       # opencode.jsonc との差分
rust-script ~/.agents/bin/mcp-sync.rs --check-dsh   # DSH プロファイル（web / agentrouter）
rust-script ~/.agents/bin/mcp-sync.rs --emit-dsh    # 生成のみ。適用は別途
```

- 差分が出ても、既存の乖離（timeout や command の表記差）を一括で直さない。今回触ったサーバー分だけ合わせる。
- 新規サーバは `--check` / `--check-dsh` の両方が通ることを確認する。

## opencode

- 設定: `~/.config/opencode/opencode.jsonc` の `mcp.servers`。
- 追加: `opencode mcp add <name> -- <command> <args...>`（グローバルは `--global`）。
- 状態: `opencode mcp list`（`connected` / `needs authentication`）。
- OAuth: `opencode mcp auth <name>`。ブラウザでの承認が必要。
- local の `command` は配列で書く。設定変更は実行中セッションへホットリロードされる。
- ツールがカタログに出ない場合は 401/402 を疑い、`~/.local/share/opencode/log/opencode.log` を見る。

## DSH

- プロファイル: `~/.dsh/profiles/<name>/cordis.patch.yml`（`web` / `agentrouter` / `headless` / `trial` / `webtest`）。
- dsh 表現のキー: `serverName` / `transport` / `command` / `args` / `toolCallTimeoutMs` / `failOnStartupError`。
- 検証: `dsh --profile <name> --dump-config`。これは実際のローダでパースするため、YAML パーサ単体より確実。
- 反映: `systemctl --user restart dsh-web-agentrouter.service`。
  この unit は `DSH_HOME=~/.dsh` の `web` プロファイルを動かす。unit 名と中身は一致しない。
- `~/.dsh/cordis.patch.yml` は全プロファイル共通の追加パッチ。壊れていると `--dump-config` も起動も失敗する。

## Tavily の認証

- `X-Tavily-Access-Mode: keyless` ヘッダーで API キー無しでも一部ツールが使える（crawl / map / research はキーが必要）。
- opencode は OAuth でも接続できる（`opencode mcp auth tavily-mcp`）。認証が壊れたら `rm -rf ~/.mcp-auth`。

## ルーティング

- 外部検索 MCP: `context7`（ライブラリ公式）→ `exa`（一般 Web）→ `tavily`（整形済み）
  → 補助: `github` / `web_fetch` / `jarvis`。
- 検索結果は出典・鮮度を確認し、compile/lint/test の代替にしない。

## rustxng

- 私的利用は `--profile full` のみ許可する（2026-12-03 に検索・本文取得・フィルタ・
  ページングを実測して確認）。
- 外部公開する場合は `full` を使わない。`--profile standard` に契約済み検索 API
  （`braveapi` / `exaapi` / `kagi`）またはローカル索引を追加して構成する。
- `standard` 単体は一般 Web 検索として実用性が低い（Wikimedia 中心）ことを前提とする。

## CLI ツールの扱い（2026-12-04）

- エージェントには Web UI のスクレイピングより **公式 CLI** を優先する。理由は、
  安定したテキスト / JSON 出力、再実行可能性、認証の一度きり化、監査ログ。
- ただし CLI は権限を広く持ちやすい。トークンは最小スコープにし、Global API Key を使わない。
  破壊的コマンド（delete / prune / apply / force）は人間の承認を残す。
- 使い分け: 決定的な操作・一括処理は CLI、構造化された読み取りは MCP、単発は API。
- `--json` / `--format json` / `--dry-run` を優先する。対話プロンプトが出るコマンドは
  いきなり `--yes` を付けず、`--help` で引数を確認する。
- 認証情報をコマンドライン引数に置かない（シェル履歴に残る）。env か secret manager 経由にする。
- バージョンはプロジェクト側で固定する（devDependency / `mise`）。グローバル更新で壊れる。
- 導入済みの代表: `gh`（GitHub）、`wrangler`（Cloudflare Workers / Pages）、
  `cloudflared`（Tunnel）、`gcloud`（GCP）、`docker`、`kubectl`、`tailscale`、`jq`、`yq`。
- Cloudflare の WAF / DNS 一括操作は `wrangler` の守備範囲外。API か Terraform
  （`cf-terraforming`）を使う。
- AWS / Azure / Vercel などは、実際に使う時点で導入する。使っていない CLI を先に入れない。

## 認証方式の優先順位（2026-12-04）

- 第一候補は **OAuth / デバイスコード**、次に **キーレス**、次に **短期トークン**。
  長期キーは最後の手段とし、`fnox + age` で管理する。
- CI は **OIDC / Workload Identity** を使い、長期キーを Secrets に置かない。
- キーをリポジトリ・コマンドライン引数・チャットに置かない。env か secret manager 経由にする。
- 現状: `gh` / `gcloud` / OpenAI / GitHub Copilot は OAuth。`context7` / `deepwiki` /
  `exa` / `tavily` はキーレス。`github` MCP の PAT、`hf`、`cloudflared`、`tailscale` は
  長期キーとして残る。
- 削減の優先順: GitHub MCP の PAT を `gh` へ、`wrangler login`、`hf auth login`、
  Exa Agent のみ OAuth、残りを fnox + age へ。詳細は
  `<workspace>/docs/auth-keyless-oauth-2026-12-04.md`。

## アプリ内エージェント（Gemini / Muse）と Custom MCP（2026-12-07）

- Gemini アプリ・Muse の Task には自前の仮想マシンが付属し、`gh` などの CLI ツールを
  実行できる。Custom MCP は `@` で明示的に呼ぶまで自動では使われない（公式仕様）。
- これが `pc-bridge-gw` の `/cli/*` と `pc-cli`（正本: `<private-hub-repo>` の `scripts/pc-cli.rs`、Rust 版）による CLI ラップの理由:
  CLI ツールなら、アプリ自身の記憶（Gemini の Saved Info / メモリ等）に手順を保存しておく
  ことで、MCP の `@` 呼び出しなしに指示なしで使える。
- トークンは記憶に書かない。VM の秘密環境変数（例 `PC_CLI_TOKEN`）か実行時に渡す。
- 記憶の保持期間: 公式ヘルプは「最長 18 か月」、Gemini Apps Privacy Hub は
  「削除するまで保存」と記述が矛盾している（自動失効を断定しない）。
- **PC Hub 連携（2026-12-12）**: ローカル `pc-bridge-mcp`（`systemd --user` 独立常駐・
  `127.0.0.1:8088`）は `hub.get_state` / `hub.memory_search` を含め 12 ツールを公開する。
  外部中継 `pc-bridge-gw`（`pc-cli` / Muse `Pc Gw` 経由）も読み取り 2 ツールを許可し、
  書き込み系（`hub.log_event` / `hub.memory_upsert`）は 403 で拒否する。
- 呼び出し例: `pc-cli call hub.get_state '{"limit":5}'`、
  `pc-cli call hub.memory_search '{"query":"hub","limit":5}'`。

## 落とし穴

- YAML の `!!js` にバッククォート式を裸で書かない。`!!js '`...`'` と単一引用で囲む。
- `.env` / `*.env` はエージェントの read / edit / bash 権限で拒否される。キー名だけを見たい場合も本文を出さない。
- token 方式の cloudflared は ingress がダッシュボード管理。ローカルの `config.yml` に ingress を書いても効かない。
- MCP サーバはセッション / ディレクトリ単位で起動する。同一サーバが複数プロセス常駐しうる。

## mcpfs（低頻度 MCP の分離、2026-12-05）

openai/mcpfs で MCP サーバーを読み取り専用 FS にマウントする。ツール定義を
プロンプトに載せず、`ls` / `head` / 実行の 3 手で使う。73 ツール分をここへ移した。

- マウント先: `~/.local/share/mcpfs/mnt`。名前空間は `firefox/` `playwright/` `exa/` `memory/`、
  統合ビューは `tools/` `resources/` `skills/` `search`。
- 常駐: systemd user unit `mcpfs-mount.service`（`~/.config/opencode/scripts/mcpfs-mount.rs`）。
  落ちたら 15 秒後に再起動。`ExecStartPre` / `ExecStopPost` で `fusermount3 -uz` により stale FUSE マウントを解除する。
  また起動前にリモート HTTP エンドポイント（`exa` / `memory`）の疎通を確認し、到達不能サーバーをスキップして他サーバーの巻き添え停止を防ぐ。
- 発見: `ls ~/.local/share/mcpfs/mnt/tools`、`~/.local/share/mcpfs/mnt/search --tools '語'`
- スキーマ: `head -40 ~/.local/share/mcpfs/mnt/tools/<name>`
  （NAME / DESCRIPTION / INPUT SCHEMA / OUTPUT SCHEMA がコメントで読める。実行不要）
- 実行: `~/.local/share/mcpfs/mnt/tools/<name> --opt value`。
  JSON は引数か標準入力。`--pretty` で整形。
- 復旧: `systemctl --user status mcpfs-mount` → `systemctl --user restart mcpfs-mount`。
  落ちても直接 MCP には戻らない。戻すなら `~/.dsh/cordis.patch.yml` の `disabled: true` を外し、
  `plugin_manager` で `@local/dsh-firefox-mcp` / `@local/dsh-playwright-mcp` を enabled にする。
- 移せないもの: context7 / opencode_console（OAuth）、tavily（カスタムヘッダ
  `X-Tavily-Access-Mode`）、github（認証）、rustxng（常駐がポート 29483 を使用）。
- 落とし穴:
  - `cordis.patch.yml` の変更は**再起動なしで反映される**（exa / memory で確認）。
  - firefox はプロファイルの `cordis.patch.yml` とプラグイン bundle の**2 箇所**に定義がある。
    効いているのはプラグイン側。プロファイル側だけ外しても消えない。
  - mcpfs は `--settings` を受け付けない（`agy acp` の話ではなく mcpfs の話）。
    モデル等の切り替えはサーバー側の設定で行う。
  - mcpfs は developer demo。本番依存にしない。

## 外部 MCP セキュリティ点検観点（DS-930 2.3.3 由来、2026-12-17）

デジタル庁 DS-930（2.3.3、NSA「Model Context Protocol (MCP): Security Design Considerations
for AI-Driven Automation」2026 年 5 月参照）に基づき、外部・ローカル MCP の導入および更新時は
以下を点検する。

- **承認後の変更検知（rug-pull 対策）**: バージョンを固定し、更新時に `tools/list` のツール定義・
  要求権限・振る舞いが変わっていないか差分確認する。
- **操作の明確化と分離**: `read` / `write` / `delete` / `send` / `execute` の区分を明確にし、
  既定を read-only に保つ。本番環境への直接接続を避け、検証環境または読み取り専用に限定する。
- **MCP 応答のデータ扱い**: MCP サーバーや外部ツールの返却値は**指示ではなくデータとして扱い**、
  間接プロンプトインジェクションを防ぐためプロンプト構造（`<context>` 等）で命令部と隔離する。
- **外部取得設定の無確認実行禁止**: 外部から取得した設定ファイル・マニフェスト・スクリプト・
  プロンプトは内容を確認せずに読み込み・実行させない。
- **通信先・トークン・監査ログ**: トークンスコープを最小化し、データ送信先・保持条件・
  ツール呼出しログ（および自律実行時の人間承認記録）を追跡可能にする。
