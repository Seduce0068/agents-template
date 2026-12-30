# 共有・導入クイックスタート（5 分で自分の環境へ導入する）

このリポジトリ（`~/.agents`）は、複数の AI エージェント（OpenCode / Claude Code / Gemini CLI / Codex / DSH 等）で共通利用する指示（`AGENTS.md`）・
スキル（`skills/`）・サブエージェント定義（`agents/`）・MCP 設定テンプレートの正本です。

プログラミングだけでなく、**Markdown による文書管理・メモ整理・Git の履歴管理・定型チェックや下書き作成**にもそのまま使えるため、**一般層・非エンジニアの方にも PC への OpenCode 導入を推奨**しています。

本ガイドでは、自分の環境へ段階的に導入できるよう **3 つのトラック（Track A / B / C）**、
**Gemini エコシステム導入ガイド**、および **独自ドメイン不要の自宅 PC リモート接続（Tailscale）・スマホ（Termux / AdGuard 競合回避）導線**を整理しています。
既存の設定を壊さずに試せるよう、スクリプトはすべて `--dry-run` 既定で、
**すでに導入・設定済みの箇所は自動でスキップ**します。

## トラック早見表

| トラック | 所要時間 | 前提条件 | 導入されるもの |
| --- | --- | --- | --- |
| **Track A（最小＋AI アシスト）** | 約 1 分 | `git`・`bash`（Windows は Git Bash + Node.js 推奨、Rust 不要・課金不要） | `AGENTS.md` + `skills/` 安全リンク ＋ OpenCode 2（未導入時のみ・文書/Git 管理にも推奨）＋ 無料モデル対話アシスト |
| **Track B（標準）** | 約 5 分 | Track A + 任意で `rustc` / `rust-script`（`bin/*.rs` 実行時） | キー不要 MCP + `AGENTS.local.md` + 秘密漏洩防止フック + 健全性検査 |
| **Track C（フル構成）** | 15 分〜 | フォーク先リポジトリ + Rust / Node.js | マルチハーネス同期 + 決定論ガードレール + ゲートウェイ連携 |

## ライトユーザー・一般層向けの端末・ツール別スコープ

| 対象 | 共有できる範囲（Tier 0） | おすすめの導入・共有方法 | 共有対象外 |
| --- | --- | --- | --- |
| **PC（Windows / WSL / macOS / Linux）** | `AGENTS.md`・`skills/`・OpenCode 2 無料モデルアシスト（文書管理・Git 運用にも推奨） | 下の Track A（`--with-opencode --assist`）。Windows は Git Bash + Node.js 推奨（Track A は Rust 不要、Track B/C で `bin/*.rs` を使う場合は Rust / `rust-script` を追加）。CLI 不使用なら `README.md` の AI 抽出プロンプト | Private 運用ハブ（`agent-hub`）・認証ゲート（`passkey-gateway`） |
| **Gemini（アプリ / Task / Task VM / NotebookLM）** | 汎用カスタム指示・公開リポ連携・NotebookLM 調査テンプレート | 下の「Gemini エコシステム導入ガイド」を順に適用（導入済みはスキップ） | Private リポ連携・個人ドメイン・PC ブリッジトークン・生活情報（Tier 2） |
| **Muse** | `AGENTS.md`・使いたい `SKILL.md`・公開リポ URL | OpenCode は不要。公開 GitHub URL や `SKILL.md` 本文をそのまま読ませる | 個人の外部コネクタ・PC 接続・生活メモリ（Tier 2） |
| **Android / iOS（任意）** | 汎用ルール抜粋・Gemini アプリ設定・Tier 0 構成図の閲覧・任意の自宅 PC 接続 | 基本は Gemini アプリのカスタム指示＋ブラウザ閲覧で十分。必要時のみ下の Tailscale（AdGuard は都度一時停止）を利用（Termux 導線は Android 専用） | 単体 CLI ハーネス強制配布・独自ドメイン前提の公開ゲートウェイ |

---

## Track A（最小・1 分 / 課金不要＋OpenCode 無料モデルアシスト）

コーディング用途に限らず、**ローカルのメモ・仕様書・家計や手順書などの文書管理や Git の履歴管理**を自然言語の対話で進められるため、一般層にも OpenCode 2 の導入を推奨しています。

本リポジトリを `~/.agents` に clone して `AGENTS.md` と `skills/` を接続する最小構成です。`--with-opencode --assist` を付けると、OpenCode 2 が
未導入の環境だけ自動導入したうえで、アカウント不要・ゼロ保持の無料モデルを使って
Track A・`AGENTS.local.md`・Gemini エコシステム設定まで対話で進められます。

### 1 コマンド実行例（導入済み箇所は自動スキップ）

```bash
# まずは dry-run で実行内容を確認（~/.agents・opencode・既存リンクは導入済みならスキップ）
([ -d ~/.agents/.git ] && echo "SKIP ~/.agents already exists" || git clone https://github.com/<owner>/agents-template ~/.agents) && \
  bash ~/.agents/examples/starter/bootstrap-minimal.sh --with-opencode --assist --dry-run
```

差分を確認して問題なければ、`--apply` を付けて適用します（OpenCode 導入や対話アシストが不要な場合は
`--with-opencode --assist` を外して実行できます）。

```bash
# 全ツールへ接続＋OpenCode 2（未導入時のみ）＋無料モデルで対話アシスト
bash ~/.agents/examples/starter/bootstrap-minimal.sh --with-opencode --assist --apply

# 既存ツールへのリンクだけ行う場合（対象を絞る例: Claude Code と Gemini CLI のみ）
bash ~/.agents/examples/starter/bootstrap-minimal.sh --apply --target claude,gemini
```

### OpenCode 無料モデルアシストの仕組みと安全ルール

- **冪等スキップ**: `~/.agents/.git`、`opencode` コマンド、同一リンク先のシンボリックリンクが
  すでに存在する場合は自動でスキップします。OpenCode 導入が失敗した場合もリンク処理は継続します。
- **OS 別の自動判定とサプライチェーン注意**: Linux / macOS / WSL では `https://opencode.ai/v2/install` を
  一時ファイルへ保存してから実行し、Windows（Git Bash / MSYS）では `npm install -g @opencode/cli` を使います
  （Node.js なしの Windows では OpenCode Desktop インストーラを案内）。なお外部インストーラは版固定していないため、
  厳格な版固定が必要な環境は Track C の `bin/bootstrap.rs` を利用してください。
- **ゼロ保持の無料モデル許可リスト（2026-12-03 時点の OpenCode Console 確認）**:
  - 推奨（Zero retention / 学習利用なし）: `opencode/deepseek-v4.1-flash-free`、
    `opencode/mimo-v2.6-flash-free`
  - 回避（モデル改善への利用・保持あり）: `big-pickle`、`iceman-free`、`seaglass-alpha-free`、`flint-40b-free`
- **TUI 起動とモデル選択**: 現行 OpenCode v2（v2.5.1 実測）では root TUI に `--model` フラグが無いため、
  `bootstrap-minimal.sh --assist` はプロンプトを表示してから `opencode ~/.agents` を起動します。
  画面内で `/models` から上記ゼロ保持無料モデルを選び、表示されたプロンプトを貼り付けてください。
- **自動承認しない（承認時の確認チェック）**: 安全のため `--auto` は付けません。秘密入力禁止はプロンプト上の指示であり
  技術的強制ではないため、承認プロンプトが出たら必ず **(1) 読み書きするパス (2) 外部送信の有無
  (3) `.env` や鍵ファイルが含まれていないこと** を確認してから承認してください。

### 各ハーネスの接続先

| ツール | 指示ファイルの接続先 | スキルの接続先 | 備考 |
| --- | --- | --- | --- |
| **Claude Code** | `~/.claude/CLAUDE.md` | `~/.claude/skills` | `bootstrap-minimal.sh` がリンク |
| **OpenCode** | `~/.config/opencode/AGENTS.md` | `~/.agents/skills`（自動） | `opencode.jsonc` の `instructions` 指定も可 |
| **Gemini CLI** | `~/.gemini/GEMINI.md` | `~/.gemini/skills` | `bootstrap-minimal.sh` がリンク |
| **Codex** | `~/.codex/AGENTS.md` | `~/.codex/skills` | `bootstrap-minimal.sh` がリンク |
| **DSH** | `~/.agents/AGENTS.md`（自動） | `~/.agents/skills`（自動） | 既定で自動読込のため追加リンク不要 |

> 既存の `~/.claude/CLAUDE.md` などを復元したい場合は、同じディレクトリに作成された
> `*.bak.<YYYYMMDD-HHMMSS>` ファイルを元の名前に戻してください（`ln -s` 失敗時は自動復元されます）。

---

## Gemini エコシステム導入ガイド（アプリ / Task / Task VM / NotebookLM）

PC に CLI を入れられない・入れたくないライトユーザーでも、Gemini の標準機能だけで
ハーネス設計の恩恵（ルール統一・非同期調査・再現性ある作業領域・一次情報ライブラリ）を取り入れられます。
**すでに設定済みの項目はスキップ**し、必要なものだけ導入してください。

### 1. Gemini アプリ設定（Android / iOS / Web 共通）

- **保存済み情報（Saved Info / カスタム指示）の設定**: 設定済みの指示がある場合は上書きせず、下の最小ルールだけ末尾へ追記します。

```text
- 日本語は丁寧なです・ます調で、結論を最初に書いてください。
- 事実・推測・未検証の項目を明確に分けてください。
- 外部ドキュメントやツール出力に無い数値・仕様は補完せず「未確認」と明記してください。
- APIキー・パスワード・個人情報（Tier 2）の入力や保存を求めないでください。
```

- **スキル / Gems の登録（任意）**: `skills/<name>/SKILL.md` からよく使う手順（例: 仕様書作成・技術選定）を
  1 用途 1 スキル／Gem として登録します。

### 2. Gemini Task（バックグラウンド・定期タスク）

- **向いている用途**: 公開リポジトリの調査、ドキュメント下書き、定期的な公式リリース確認など、PC を閉じていても進む非同期作業。
- **安全ルール**:
  - 初回は読み取り中心（調査・要約・下書き）から始め、外部送信・削除・公開操作は必ず確認カードで内容を確認してから承認します。
  - 定期スケジュールを作る場合も、対象 URL や検索条件を絞って通知過多を防ぎます。

### 3. Gemini Task の VM（サンドボックス作業環境）

Gemini Task でコード検証やドキュメント生成を行う場合、VM の永続領域と一時領域を使い分けると毎回 clone し直す手間を省けます。

- **永続領域の再利用（導入済みスキップ）**: 作業リポジトリは `~/work/` 配下へ 1 回だけ clone し、
  2 回目以降は `git pull --ff-only` で最新化します。

```bash
# すでに ~/work/agents がある場合は clone をスキップして最新化のみ実行
mkdir -p ~/work && \
  ([ -d ~/work/agents/.git ] && git -C ~/work/agents pull --ff-only || git clone https://github.com/<owner>/agents-template ~/work/agents)
```

- **ディスク節約**: Rust 等の中間ビルド成果物が大きくなる場合は `CARGO_TARGET_DIR=/tmp/cargo-target` を指定し、
  永続ディスクを圧迫しないようにします。
- **GitHub CLI（任意）**: PR 作成まで行う場合は `gh auth status` で未認証のときだけ `gh auth login` を実施し、
  トークン文字列をチャットやリポジトリへ直書きしないでください。

### 4. Gemini NotebookLM（クラウド参照ライブラリ）

一次資料（仕様書・PDF・公開ドキュメント・YouTube）を根拠に調査・比較を行うための参照庫として使います。
詳細な運用基準・Restricted 既定・投入／共有前チェックリストは
[NotebookLM 運用ポリシー（`references/notebooklm-policy.md`）](../references/notebooklm-policy.md) を参照してください。

- **ノートブック構成**: 「1 ノートブック = 1 テーマ」で作成し、質問時はソース横チェックボックスで参照対象を絞ります。
- **チャットカスタム設定（ハルシネーション抑制用テンプレート）**:

```text
あなたは厳格なリサーチアドバイザーです。
- 推測や一般論を排し、ソースに基づく事実・仕様・数値のみを回答してください。
- すべての主張に必ずソースからの引用を含めてください。
- ソースに記載がない事項は補完せず「ソースに記載なし」と明記してください。
- 回答の最後に「不足している一次情報」を1文で添えてください。
```

- **プラン・セキュリティ境界**: まず無料プラン（上限に達してから有料検討）で試し、
  個人アカウントへ業務機密や個人情報（Tier 2）は投入しないでください。

---

## ドメイン不要のリモート接続・スマホ連携導線（Tailscale / Termux・任意）

独自ドメインを持っていない一般層でも、ルーターのポート開放や公開サーバを立てずに、**自宅 PC の OpenCode や文書リポジトリへ外出先・別端末から安全に接続**できます。
スマホ連携は**必須ではなく任意**です。まずは PC 単体＋Gemini アプリで運用し、必要になった段階で導入してください。

### 1. PC 側: Tailscale によるドメイン不要のプライベート接続

[Tailscale](https://tailscale.com/)（無料プランあり・WireGuard ベースのプライベート VPN）を使うと、自分の端末同士だけを暗号化ネットワーク（tailnet）で結べます。インターネットへ公開しないため、**独自ドメインや公開ゲートウェイは不要**です。

1. **PC に Tailscale を導入してサインイン**:
   - **Windows / macOS**: 公式サイトからインストーラを導入してサインインします。
   - **Linux**: 公式スクリプトを一時ファイルへ保存・確認してから実行し、必要に応じて Tailscale SSH を有効化します（WSL2 では Windows 側 Tailscale を共有するか、WSL 側で systemd を有効化して `tailscaled` を起動します）。

```bash
# Linux での導入例（一時ファイルへ保存・内容確認してから実行）
curl -fsSL https://tailscale.com/install.sh -o /tmp/tailscale-install.sh
less /tmp/tailscale-install.sh
sh /tmp/tailscale-install.sh
sudo tailscale up --ssh
```

2. **MagicDNS を確認**: Tailscale 管理画面で MagicDNS を有効にしておくと、IP アドレス（`100.x.y.z`）の代わりにホスト名（例: `my-pc`）で接続できます。
3. **別 PC から接続（SSH 受け口の有効化）**:
   - **Linux**: 上記 `tailscale up --ssh` で接続可能。
   - **Windows**: 「設定 → システム → オプション機能」から **OpenSSH サーバー** を追加し、`sshd` サービスを有効化します。
   - **macOS**: 「システム設定 → 一般 → 共有 → **リモートログイン**」を有効化します。
   - 有効化後、同じアカウントでログインした別 PC から `ssh <user>@<pc-hostname>` で自宅 PC に繋ぎ、OpenCode や Git 管理文書をそのまま操作できます。
4. **IPv6 の活用（モバイル回線・固定回線の双方で使える場合）**: 日本の固定回線（IPoE / MAP-E / DS-Lite 等）やモバイル回線では IPv4 が CGNAT 背後になり中継（DERP）経由になりがちですが、**双方で IPv6 が有効な環境なら Tailscale が IPv6 経由の直接接続（Direct）を自動確立しやすく**、低遅延で安定します（接続後に `tailscale status` で `direct` 表示を確認可能）。自宅 PC のグローバル IPv6 アドレスへ SSH 等を直接外部公開するのではなく、**Tailscale の下回り経路として IPv6 を活かす**方がファイアウォールを閉じたまま運用でき安全です。

### 2. スマホ側（任意）と AdGuard 等の VPN 競合回避

スマホから Tailscale 経由で自宅 PC へ接続する場合は、以下の点に注意してください。

- **スマホ導入は任意**: 外出先から自宅 PC を操作したい場合だけ追加します。
- **AdGuard とのローカル VPN 競合（Android）**: Android の OS 仕様上、ローカル VPN 枠は同時に 1 つしか使えません。そのため **AdGuard（ローカル VPN 保護）と Tailscale は同時常駐できません**（iOS でも個人 VPN プロファイル同士の切替が必要になる場合があります）。
- **推奨する現実的な運用（都度手動切替）**:
  - 普段は AdGuard を ON（Tailscale は OFF）にしておく。
  - 自宅 PC へ繋ぐときだけ、クイック設定パネル等から **AdGuard を一時停止 → Tailscale を ON** に切り替える。
  - 作業が終わったら Tailscale を OFF にして AdGuard を再開する。

### 3. Android + Termux 導入導線（任意）

Android 端末から自宅 PC へ SSH 接続したり、端末単体で最小構成の CLI / OpenCode を動かしたりしたい場合は **Termux** を使います。

- **入手元の注意**: Google Play 版は更新停止・非互換のため避け、必ず **[F-Droid](https://f-droid.org/packages/com.termux/) または [Termux GitHub Releases](https://github.com/termux/termux-app/releases)** から導入してください。
- **最小セットアップ**:

```bash
pkg update && pkg upgrade -y
pkg install -y git bash nodejs-lts openssh
```

- **おすすめの使い分け**:
  1. **軽量リモート端末として使う（推奨・端末負荷小）**: 必要時だけ AdGuard を一時停止して Tailscale を ON にし、Termux から `ssh <user>@<pc-hostname>` で自宅 PC の OpenCode・文書リポジトリへ接続します。
  2. **スマホ単体で動かす（任意・上級）**: Termux 上で `agents-template` を `~/.agents` へ clone して Track A を適用します（MCP やヘッドレスブラウザまで載せる場合は [opencode-settings-template](https://github.com/Seduce0068/opencode-settings-template) の Termux 手順を参照してください）。

---

## Track B（標準・5 分 / 安全＋キー不要 MCP）

Track A に加えて、個人差分の分離・キー不要 MCP・秘密漏洩防止フック・リンク健全性検査を導入します。

### 1. 個人差分の分離（`AGENTS.local.md`）

`AGENTS.md` には作者環境のツールパスやリポジトリ名が含まれています。
正本を直接書き換えず、スターターテンプレートをコピーして自分の環境差分だけを上書き定義します。

```bash
cp ~/.agents/examples/starter/AGENTS.local.example.md ~/.agents/AGENTS.local.md
```

`~/.agents/AGENTS.local.md` を開き、作業ディレクトリ・使用モデル・自分のリポジトリ一覧を記入してください。
（秘密情報やプライベートドメインは書かないこと。）

### 2. キー不要の最小 MCP テンプレートを配置

`mcp.example.json` にはローカル専用ランチャーや個人向け設定が含まれるため、初回導入では
API キー不要で動く最小テンプレート `examples/starter/mcp.minimal.example.json` を使います。

```bash
cp ~/.agents/examples/starter/mcp.minimal.example.json ~/.agents/mcp.json
```

初期状態で有効なのは以下の 3 サーバ（いずれもリモート・API キー不要）です。

- **context7**: ライブラリ・CLI・フレームワークの公式ドキュメント検索
- **deepwiki**: 公開 GitHub リポジトリの構造・ドキュメント検索
- **exa**: Web 検索・本文取得

GitHub MCP 等を追加で有効にする場合は、`mcp.json` 内の `"enabled": false` を `true` に変え、
トークンは直書きせず `{env:GITHUB_MCP_TOKEN}` のように環境変数から渡してください。

### 3. 秘密漏洩防止フックの導入（`git-hooks/install.sh`）

誤って API キーや秘密情報を push しないよう、自分のリポジトリへ `pre-push` フックを設置します。
既存の `pre-push` がある場合は `.bak` へ自動退避されます。

```bash
bash ~/.agents/git-hooks/install.sh ~/.agents
# 他の管理リポジトリへまとめて入れる場合:
# bash ~/.agents/git-hooks/install.sh ~/work/repo-a ~/work/repo-b
```

秘密スキャン本体として [Betterleaks](https://github.com/betterleaks/betterleaks) を導入しておくと、
push 前に履歴・差分を自動検査できます。

### 4. ルーティング・リンクの健全性確認（`bin/check-routes.rs`）

`AGENTS.md` の文字数上限（10,000 文字 / 目安 200 行）、`references/` への 1 階層リンク切れ、
孤立参照がないかを決定論的に検査します。

```bash
# rust-script がある場合
rust-script ~/.agents/bin/check-routes.rs \
  --agents-home ~/.agents \
  --gemini-md ~/.agents/harness/agy/GEMINI.md

# rust-script が無く rustc のみある場合
rustc --edition 2024 ~/.agents/bin/check-routes.rs -o /tmp/check-routes && \
  /tmp/check-routes --agents-home ~/.agents --gemini-md ~/.agents/harness/agy/GEMINI.md
```

---

## 導入状態の軽量ヘルスチェック（Track A / Track B 共通・Rust 不要）

Track A / Track B の導入後は、Rust 環境がなくても `bash` だけで必須ファイル（`AGENTS.md`・`skills/`）・各ツールのシンボリックリンク状態・`AGENTS.local.md`・`git-hooks`・任意ツールの導入状況を 1 コマンドで確認できます。

```bash
# リポジトリ直下から実行（必須欠落・リンク切れがあれば終了コード 1、それ以外は 0）
./examples/starter/doctor.sh

# 正本ディレクトリを明示して JSON 出力（jq 連携・自動検証向け）
./examples/starter/doctor.sh --agents-home ~/.agents --json
```

---

## Track C（フル構成 / マルチハーネス＋ゲート）

複数ハーネスの同期・高リスク操作の決定論的ガード・外部アクセス中継・非公開ランブック分離まで
自分の環境で再現する構成です。

### コンポーネントの役割分担

| コンポーネント | 役割 | 機密境界 |
| --- | --- | --- |
| **`agents`（本リポ）** | 共通指示・スキル・サブエージェント・公開テンプレートの正本（Tier 0） | Public 可（秘密ゼロ） |
| **`policy-guard`** | `git reset --hard`・force push・公開リポ操作等の高リスクコマンドを事前検査する決定論ガードレール | ローカル実行 |
| **`dsh-config`** | DSH 本体・プロファイル・プラグインの再現性あるインストーラと設定群 | 個人/チーム管理 |
| **`passkey-gateway`** | モバイルや外部クライアントから安全に中継するための認証ゲートウェイ（API 認証層を外さず保護） | 境界プロキシ |
| **`agent-hub`** | 実機固有の運用ランブック・状態・非公開メモリ層（Tier 1）。公開知見と物理的に分離 | Private 必須 |

### 自分のリポジトリへフォーク・差し替える際の変数一覧

`bin/bootstrap.rs`（および `bin/bootstrap.sh`）は、既定の個人リポジトリ URL や配置先をすべて
環境変数で差し替えられます。フォーク後に以下の変数を指定して実行してください。

| 環境変数 | 用途 | 既定値（差し替え対象） |
| --- | --- | --- |
| `AGENTS_HOME` | 設定正本の配置先 | `$HOME/.agents` |
| `AGENTS_REPO` | フォークした `agents` リポ URL | `https://github.com/<OWNER>/agents` |
| `BOOTSTRAP_HOME` | ブートストラップ作業・レポート保存先 | `$HOME/.local/share/ai-bootstrap` |
| `OPENCODE_CONFIG` | OpenCode 設定ディレクトリ | `$HOME/.config/opencode` |
| `OPENCODE_CONFIG_REPO` | フォークした OpenCode 設定リポ URL | 自分の設定リポ URL へ変更 |
| `DSH_CONFIG_REPO` | フォークした `dsh-config` リポ URL | 自分の設定リポ URL へ変更 |
| `RAG_REPO` | ローカル RAG ツールリポ URL（`--profile full`） | 自分のリポ URL へ変更 |
| `KNOWLEDGE_REPO` | ナレッジコーパスリポ URL（`--profile full`） | 自分のリポ URL へ変更 |
| `QDRANT_URL` | ベクトル DB エンドポイント（`--profile full`） | `http://127.0.0.1:6333` |
| `LLAMA_SERVER_URL` | ローカル推論サーバ URL（`--profile full`） | `http://127.0.0.1:8090` |
| `DSH_VERSION` | 導入する DSH バージョン | `alpha` |
| `OPENCODE_VERSION` | 導入する OpenCode バージョン（任意） | 未指定（最新） |

#### 差し替え実行例（dry-run から開始）

```bash
AGENTS_REPO="https://github.com/<YOUR_ORG>/agents" \
DSH_CONFIG_REPO="https://github.com/<YOUR_ORG>/dsh-config" \
OPENCODE_CONFIG_REPO="https://github.com/<YOUR_ORG>/opencode-settings" \
  rust-script ~/.agents/bin/bootstrap.rs --dry-run --strict
```

`--strict` を付けると失敗を記録した場合に exit 1 になります（`--strict` なしでは失敗を記録しても exit 0 のままです）。
問題なければ `--apply --profile minimal`（または `--profile full`）へ切り替えます。
不要なフェーズは `--skip-packages` / `--skip-dsh` / `--skip-opencode` / `--skip-config` 等で個別に
スキップできます。

### シークレット管理のルール

- `AGENTS.md` / `mcp.json` / `skills/` に実秘密値を置かない（`{env:VAR_NAME}` 参照のみ）。
- `bin/bootstrap.rs` のフェーズ 8 は `mcp.json` 内の `{env:...}` 参照を走査し、**未設定の変数名だけ**を
  表示します（値は出力しません）。
- フォーク後は `.github/workflows/secret-scan.yml`（Betterleaks）を有効化し、CI と `pre-push` フックの
  二重ゲートを維持してください。
