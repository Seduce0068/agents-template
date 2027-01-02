---
type: Reference
title: "AGENTS.md の取り扱い（読み方・変更手順・短縮基準）"
description: "常在ルールと参照ファイルの使い分け、変更時の退避と承認、トークン削減の判断基準"
tags:
  - agents-md
  - meta
  - token-budget
---

## 読み方の原則

- `~/.agents/AGENTS.md` は毎ターン注入される常在ルールであり、全ルールの正本ではない。
  詳細手順は `~/.agents/references/` に分離されている。
- ポインタだけでは起点が弱い。常在側には **「いつ読むか」のトリガー** を必ず残し、
  参照先ファイルには本体を置く。トリガーだけを見て詳細を読まないまま作業しない。
- ユーザーが「まず X を読め」と毎回教える状態、またはミスしてから検索する状態は、
  この設計の失敗とみなす。トリガー文言を見直す。

## トリガー対応表（正本の一元化）

全参照ファイル（`references/*.md` と `references/model-registry/README.md`）の 1 階層トリガー正本は
`~/.agents/AGENTS.md` 冒頭の「作業別ルーティング表（1 階層）」に一元化する。このファイルに別表を持たない。

- **決定論的検査**: 到達性（孤立・2 段ネスト）・リンク切れ・文字数/行数上限の検査は
  `~/.agents/bin/check-routes.rs`（`~/.agents/bin/check.rs --routes-only` および
  CI `.github/workflows/docs.yml`）で行う。

## 変更手順

1. 追記・整理は承認不要。完全削除・履歴改変・秘密情報の外部送信のみ承認を得る。
2. 既存の作業ツリー差分を確認する。未コミットの変更がある場合は退避し、
   短縮版や参照ファイルへ吸収してから置換する。上書きで失わないこと。
3. `AGENTS.md` を置換し、参照ファイルを追加・更新する。トリガーも同じコミットで更新する。
4. `secrets.md` を読み、Betterleaks で履歴全体を走査する（`betterleaks git`）。
5. 対象ファイルだけをステージし、無関係な変更を混ぜない。
6. 公開リポジトリでは author を匿名化してコミットする
   （`git -c user.name=dsh-agent -c user.email=dsh-agent@users.noreply.github.com commit`）。
7. push は追記・整理フローに含まれ、承認不要。秘密情報の外部送信を伴う場合のみ承認を得る。

## 導線の検証（整理時）

整理（短縮・参照分離・見出しの付け替え）は、次を確認してからコミットする。

1. `~/.agents/bin/check.rs --routes-only`（`bin/check-routes.rs`）を実行し、全トリガーが実在し孤立・2 段ネスト・リンク切れが 0 件であることを確認する。
2. 参照ファイルを追加・改名・削除した場合、`AGENTS.md` のルーティング表と同じコミットで更新する。
3. 旧パス・旧見出し・旧トリガー文言が残っていないか `rg` で検索する。
4. 参照ファイル間のリンクが壊れていないか確認する。
5. markdownlint と Betterleaks を実行する。
6. core の行数（目安 200 行）とトークン数を記録し、12,000 トークン（日本語で約 10,000 文字）を超える場合は
   次の分離候補を報告する。測定は `wc -m` の文字数 × 1.2 で概算する。

## 短縮・分離の判断基準

「削るか残すか」ではなく **「いつ読むかを常在側に残すか」** で判断する。

| ルール種別 | 発生頻度 | 配置 |
| --- | --- | --- |
| 言語・権限・安全性・出力規約 | 毎ターン | 常在（短縮） |
| コミット前スキャン | 毎コミット | 常在にトリガー＋詳細は別文件 |
| 公開時サニタイズ / GUI 検証 / ブリッジ | 低 | 別文件＋強いトリガー |

費用はおおむね「発生頻度 × 1 回あたりのコスト」と「ミスしたときの修正コスト」で比較する。

## 追記・整理の裁き方（依頼・承認不要）

ユーザーの依頼を待たず、エージェントが配置先を判断して実行する。
選択肢を並べて「どちらにしますか」と聞かず、判断根拠を短く添えて報告する。

自律的に追記・整理する契機:

- 同じ失敗・誤解が再現した、またはユーザーが「こうすべき」と明示した
- 既存ルールの例外ケースが判明した
- 環境やツールの仕様変更で既存ルールが陳腐化した
- レビューで「起点が弱い」「導線が切れている」と判明した
- core が 12,000 トークンを超えた、または分離候補が決まった

追記しない場合:

- 一度きりの偶発事象で再現性がない
- 既存ルールで説明できる
- ユーザーが明示的に「今回は追記しない」と示した

| 判断順 | 条件 | 対応 |
| --- | --- | --- |
| 1 | 既存ルールと重複している | 既存行を修正し、新規追記しない |
| 2 | 毎ターン必要（言語・権限・安全性・出力規約・起動トリガー） | core に 1〜3 行で追記 |
| 3 | 特定作業時のみ必要 | 参照ファイルへ本文を置き、core には「いつ読むか」だけ |
| 4 | 既存トリガーでカバーできる | core への追記をしない |
| 5 | 既存ルールで十分 | 追記せず、その旨を報告 |

追記のコストは「追加行 × 毎ターン × セッション数」で見積もる。
core が 12,000 トークン（日本語で約 10,000 文字）を超えたら、追記と同時に分離が必要か検討する。
追記したルールが使われない場合は、次の整理時に削除候補として扱う。

## 追記・整理フローの実行範囲

ユーザーの依頼・承認を待たず、判断順に従って配置し、導線を接続・検証できるなら次を実行する。

- core への 1〜3 行の追記、既存行の修正、参照ファイルの作成・更新
- core へのトリガー追加・更新、参照間のリンク補修
- 短縮・参照分離・見出しの付け替え（「導線の検証」を満たす場合）
- 上記変更のコミットと push（追記・整理フローに含まれる範囲）

承認が必要なままの操作:

- 既存ルール／参照ファイルの**完全削除**（アーカイブ移動は不要）
- force push、履歴改変、タグの付け替え
- 秘密情報の外部送信を伴う変更
- リモート force update 時の `reset --hard` と再適用

実行後は「どこへ何を書いたか」と判断根拠を短く報告する。選択肢を並べて質問しない。

## 不要になった導線・知識の退役（自動化）

完全削除は情報復元が困難なため、まずアーカイブへ退避する。これにより退役処理は承認不要で自動化できる。

退役の判定条件:

- 対応する参照ファイルがアーカイブされた、または別ファイルへ統合された
- その作業種別が行われなくなり、トリガーが空振りする
- 上位ルールに吸収され、重複している
- 一度きりの事象で再現性がない
- 長期間参照されず、現状の手順と矛盾しない

処理手順:

1. core の該当行／参照ファイルを `~/.agents/references/archive/YYYY-MM-DD-<name>.md` へ移動する。
   core の行は `agents-md-policy.md` の「退役済みルール」節へ 1 行で記録する。
2. core のトリガーを外し、他ファイルからの孤立リンクを補修する。
3. 変更をコミット・push する（承認不要の範囲）。
4. 報告に「退役させたもの」と理由を 1 行残す。
5. 完全削除（git rm）が必要になった場合は、その時点でユーザー承認を得る。

## 退役済みルール

- 2026-12-08: `AGENTS.md` §0 の「内部思考を日本語で行う」および「内部思考で『やる』『確認する』等を反復せず、
  ツール呼び出し前は実行操作を 1 行で具体的に書く」と、`GEMINI.md` の「High-Precision Japanese」
  （内部思考の日本語化を必須化）を退役。根拠は、内部思考の言語・形式はハーネスの表示制御とモデルの生成様式に
  依存し、カスタム指示で保証も検証もできないため。応答の日本語化規定は維持。

## プロジェクト AGENTS.md への汎用方針

対象はユーザー管理下のリポジトリのみ。上流クローン・`references/`・worktree・
設定リポジトリ（`.config/opencode`、`.agents`）の `AGENTS.md` は変更しない。

### 担当の境界線

| 区分 | グローバル | プロジェクト |
| --- | --- | --- |
| 言語・正確性・出典 | 置く | 置かない |
| 検証ループ・Git 基本・スキル・MCP | 置く | 置かない |
| メタルール（追記・退役・承認範囲） | 置く | 参照のみ |
| 検証コマンド・CI の呼び出し | 基本のみ | 固有のものだけ |
| ディレクトリ契約・命名規約・固有メタデータ | 置かない | 置く |
| プロジェクト固有 TODO・ドメイン判断 | 置かない | 置く |

### 他リポジトリへの適用手順

1. ユーザー管理下のリポジトリを列挙し、上記の除外対象を除く。
2. 各 `AGENTS.md` をグローバル正本と照合し、古いパス参照（例: `~/.config/opencode/AGENTS.md`）、
   グローバルと矛盾する承認ルール、重複した汎用ルールを検出する。
3. 検出したら依頼・承認不要で修正する。パスは `~/.agents/AGENTS.md` に統一し、
   矛盾ルールは削除、汎用ルールはグローバルへ集約する。
4. そのリポジトリの規約に従い、検証と `log.md` 追記を行う。
5. コミット・push まで実行し、変更先を報告する。一度に全リポジトリを対象にする必要はない。

## 検証方法

短縮後に数ターン走らせ、次が落ちないか確認する。

1. 日本語で回答するときに言語指定を守るか。
2. コミット前に Betterleaks を自発的に実行するか。
3. 文書作成時に OKF / markdownlint を自発的に実行するか。

落ちる場合は、トリガーを強くするか詳細を常在側へ戻す。

## 実施例（2026-11-27）

- `AGENTS.md` を 465 行 / 47,183 B から 148 行 / 10,416 B へ圧縮。
- 詳細を 8 ファイルへ分離。既存の未コミット変更 58 行（rag-poc、OKF v0.3、MCP 選択など）
  は短縮版と参照ファイルへ吸収し、情報落ちなし。
- Betterleaks は履歴全体 9.74 MB を走査し `no leaks found`。
- コミット `11fbab5` を作成。push は未実施（`origin/master` に 1 コミット遅れ）。
- RAG の `rag-poc` 失敗例は core と `verification.md` の両方に残した。
- `jev` は DSH 同梱 `pi-ai` の classifier モデルでユーザー設定ではないため対象外。
  `lean` は英語表現のみで設定項目ではないため対象外。

## 定数の根拠と再評価（2026-12-05 改正）

### 現在の定数

- **core の上限: 12,000 トークン**（日本語で約 10,000 文字）
- 測定: `wc -m` の文字数 × 1.2（日本語主体の概算）
- 現在値: 10,232 トークン（8,527 文字 / 17,944 B）→ 閾値内

### 旧定数の何が悪かったか

2026-11-27 に「200 行 / 15 KB」を設定した。根拠は「47 KB を 11.9 KB へ圧縮できた」という
実績だった。しかし:

- **バイト基準は言語で意味が変わる。** 15 KB は英語なら約 15,000 文字、日本語なら
  約 5,000 文字。同じ「15 KB」でも日本語は 3 分の 1 の情報量しか入らない
- **行数も同じ。** 1 行の情報量が言語で違う
- 結果として、日本語で運用しているこの環境では**閾値が 67% 超過したまま数週間放置された**
  （228 行 / 17.9 KB）。守られない定数は形骸化する

### 再評価のトリガー

次のどれかが起きたら、この定数を見直す。

1. **モデルのコンテキスト窓が変わる**（1M → 128K など）。占有比率の意味が変わる
2. **四半期（3 ヶ月）ごと**。言語・運用・注入方式の変化を吸収する
3. **閾値超過が 2 回連続した**。定数が実態に合っていない証拠

再評価では次を実測して記録する。

- 現在のトークン数（`wc -m` × 1.2）と占有比率
- 参照ファイルの総量（分離しても全体は増える）
- 実際に読まれた参照ファイルの数（トリガーが機能しているか）

### 形骸化を防ぐ原則

- **定数には根拠・測定方法・再評価トリガーを必ず添える。** 数値だけを書かない
- **守られていない定数は、定数側を直す。** 実態に合わせず「守るべき」と唱えない
- **定数を見直したら、改正前の問題を記録する。** 同じ判断を繰り返さないため

### モデル別に AGENTS.md を作らない（2026-12-05 追記）

コンテキスト窓はモデルで違う（1M / 262K / 128K）が、AGENTS.md は**1 つに保つ**。

- **正本の一元性**: 複数あると、どれが正しいか決められなくなる
- **二重管理**: ルールを 1 つ変えるたびに全モデル分を更新する必要があり、更新漏れが出る
- **切替コスト**: モデルを変えるたびに「どの版を読むか」を判断する必要が生じる

代わりに**上限の数値だけを可変**にする。親モデルのコンテキスト窓 × 1.2% を目安とする
（1M なら 12,000）。親を小さいモデルに変えたら、AGENTS.md を複製せず上限を見直す。

小さいモデルを使う場合は、AGENTS.md を分岐させず**注入する範囲で調整**する。
サブエージェントにはタスクに必要な `references/` の 1〜2 ファイルだけを渡す。

## コア指示とオーバーレイの契約（上書き / 追記スロット）

`agents`（SSOT）と各ハーネスの設定ファイルの間で、何を置き換えてよく、何を必ず保持するかを定める。
背景は [agents#58](https://github.com/<owner>/agents-template/issues/58)
（Warp Factory Components / Open Factory Spec v0.2.0 監査からの応用）。
ツール本体・Warp ランタイム・`warp/...` 依存は採用しない。

### 用語

- **core**: `~/.agents/AGENTS.md`（常在）と `~/.agents/references/`（1 階層で読む詳細）、および中立サブエージェント定義 `~/.agents/agents/*.md`。
- **overlay**: ハーネス固有の設定・指示ファイル（`harness/agy/GEMINI.md`、`harness/opencode/agents.json`、
  `~/.config/opencode/AGENTS.md`、`dsh-config`、`grobalOpencodeSettings` 等）。
- **slot**: overlay が保持・変更してよい単位。設定フィールド、または見出し・マーカで区切られたルール群。

### overlay の 4 類型

| 類型 | 例 | 許すこと | 禁じること |
| --- | --- | --- | --- |
| reference | `~/.config/opencode/AGENTS.md`、プロジェクト `AGENTS.md` | core への参照 1 本＋ハーネス/プロジェクト固有の追記 | core ルールの再掲・言い換え・弱体化 |
| mirror | `harness/agy/GEMINI.md`、`harness/copilot/copilot-instructions.md` | core の常在分を複製し、固有節を明示して加える | 追記専用スロット（不変条件）の削除・弱体化 |
| field-replace | `harness/opencode/agents.json`、`opencode.jsonc` | 許可リスト内の指定フィールドの差し替え | 本文・`access` 等の無断置換、管理対象外の無関係キー削除、`read-only` / `tests-only` 権限の緩和 |
| snapshot | `dsh-config/instructions/` 等の退避 | 実ファイルの復元用控えとしての記録 | 正本としての参照・手編集 |

### 上書き可能フィールド（overlay が決めてよい）

- モデル名（`model` / `fallbackModels`）・reasoning effort・runner / preset 名と、その割当
- 起動コマンド・実行パス・ハーネス固有のツール名と権限表
  （ただし `read-only` の `edit` / `shell` / `subagent`、および `tests-only` の `shell` / `subagent` は `resource: "*"` の `deny` を維持）
- `~` 展開後の実パス、OS 固有の分岐、UI / 表示・通知の設定
- MCP の `supported` / `reason` と、ハーネス側だけの接続定義
- `cordis.patch.yml` 等の生成設定における、明示されたキーの値

上書きは **パッチ意味論**で行う。`harness/opencode/agents.json` ではトップレベルを
`$comment` / `version` / `accessPermissions` / `agents`、各エージェント配下を `model` / `fallbackModels` に限定し、
中立定義（`agents/*.md`）の本文や `access` を暗黙に上書きしない。管理対象外の無関係キー（他ツールや手動設定のキー）の削除は禁止し、
許可リスト内の管理対象キーを削除する場合（例: `fallbackModels` の整理や廃止エージェント削除）は理由を PR に明記する。

### 追記専用スロット（`additional_instructions` 相当・コア更新時に保持すべき差分）

追記専用スロットは双方向の境界契約として機能する。

1. **コア不変条件（設計上 overlay が削除・弱体化してはならないスロット）**:
   - 言語・応答規約（日本語、コード/パスは原文維持）
   - 安全・秘密・公開境界（秘密の外部送信禁止、公開前サニタイズ、`policy-guard`）
   - 検証ループ（formatter → build → lint → test → 差分レビュー）
   - PR 自己承認・自己マージ禁止と `Author-Harness` 申告
   - 並列着手・デグレ防止（既存 PR / Issue / claim の確認）
   - 文書形式（OKF / markdownlint）とメタルール（追記・退役・承認範囲）
   - 知見の 2 系統保存（`<private-notes-repo>` と `agent-hub/memory/`）
2. **ハーネス固有追記（core 更新時に上書き・消去してはならないスロット）**:
   - `harness/agy/GEMINI.md` の固有節（§1〜§8: Local Reference Sovereignty、Tavily 指定、CLI Batching 等）
   - `~/.config/opencode/AGENTS.md` の opencode 固有運用（TODO 書式、サブエージェント起動条件、MCP Code Mode）
   - `~/.dsh/cordis.patch.yml` における生成ブロック末尾の手動追記
     （`agents-sync.rs --check-dsh` は先頭一致で保護し、`dsh-persona` も `complete: true` ではなく `prefix:` を使う）
   - プロジェクト `AGENTS.md` の固有検証コマンド・ディレクトリ契約

**機械検査の保証範囲と限界:**

- 現在の機械検査が強制している範囲は、`bin/check.rs` の `HARNESS_INVARIANTS`（ローカル総合検査）および
  `bin/check-routes.rs` の `APPEND_ONLY_SLOT_MARKERS`（CI `.github/workflows/docs.yml` で常時実行、既定 fail-closed）に登録された
  **10 マーカーの部分文字列保持検出（`AGENTS.md` と `harness/agy/GEMINI.md` の双方向必須）**である。両配列の一致は
  `bin/check-routes.rs` のユニットテストで機械検証している。
- 上記 7 分類のうち 10 マーカーに含まれない項目（言語規約詳細・検証ループ詳細・OKF / markdownlint・Betterleaks 手順等）は、
  `harness/agy/GEMINI.md` では `references/verification.md` / `references/secrets.md` へのリンク参照またはレビュー時の確認対象であり、
  文字列マーカーでは機械強制していない。
- また、部分文字列一致はマーカー語句を残したまま否定文や条件付き表現へ弱体化する改変を検出できないため、意味的な弱体化の有無は
  クロスハーネス PR レビューで確認する。マーカーを増やすときは両配列へ 1 行追加し、`AGENTS.md` と `harness/agy/GEMINI.md` の両方へ同じ文言を入れてから
  `bin/check-routes.rs` と `bin/check.rs` を通す。

### ゲート単位オーバーライド（`gateOverrides` 相当）の要否評価

- **結論**: **緩和方向のゲート単位オーバーライド（`gateOverrides`）は不採用**とする。
  ドメイン別ワークフローやプロジェクト `AGENTS.md` では、**厳格化（追加ゲートの追記）のみ**を許可する。
- **根拠**:
  - `policy-guard`（`Seduce0068/policy-guard`、Lean 4 定理証明ベース、`references/lean-guardrails.md`）は、
    13 種の `Action` と 10 個の `Facts` に対する安全命題（58 定理）を `#print axioms` で機械検証し、fail-closed を担保している。
  - 設定ファイル側の `gateOverrides` で既存ゲート（`betterleaksPassed` / `differentHarness` / `humanApproved` 等）の
    無効化・緩和を許すと、形式検証の保証が抜ける。
  - 一方、能力・権限の縮小や追加チェック（例: `dsh-config` リポジトリ側の `tools/check-config.sh`、公開リポの `--public` 指定）は
    安全側への単調増加（monotonic tightening）であり、追記専用スロットとして安全に表現できる。
- **例外の扱い**: 既知の誤検知除外が必要な場合は汎用 `gateOverrides` を作らず、`.betterleaksignore` や
  `policy-guard` 本体の Lean 4 仕様・定理更新（レビュー付き PR）として管理する。

### 配布時の競合保留（update hold）＋差分提示ルールの採用範囲・非採用範囲

| 区分 | 対象 | 扱い |
| --- | --- | --- |
| 採用（update hold） | `mirror` 型（`harness/agy/GEMINI.md` ↔ `~/.gemini/GEMINI.md`） | 自動上書き禁止。正本↔home の差分検知は `bin/check.rs`、`AGENTS.md`↔`GEMINI.md` の 10 マーカー保持・リンク検査は `bin/check-routes.rs` で行い、差分提示＋レビュー付きで反映 |
| 採用（update hold） | 生成ブロック＋手動追記の混在ファイル（`~/.dsh/cordis.patch.yml`、`~/.config/opencode/opencode.jsonc` の MCP ブロック） | `bin/agents-sync.rs --check-dsh` / `bin/mcp-sync.rs --check` / `--check-dsh` で不一致時は exit 1 で停止（保留）。DSH 側への手動反映は `--emit-*` 断片と差分突合し、一時ファイル検証後に原子的差し替え。なお現行の `bin/mcp-sync.rs --apply` は JSON 検証後に `opencode.jsonc` へ直接書き込む実装 |
| 採用（update hold） | 追記専用スロット（`HARNESS_INVARIANTS` 対象）に独自変更がある場合 | 自動適用せず保留し、採否を PR に記録 |
| 非採用（再生成） | 純粋な生成専用ファイル（`~/.config/opencode/agents/*.md`） | ヘッダで直接編集禁止を明記。`bin/agents-sync.rs --check` で事前検知し、`--apply` で再生成（直接書き込み。正本にない余剰 `.md` は自動削除しないため、余剰が報告された場合は手動削除後に `--check` を再実行） |
| 非採用（一方向控え） | `snapshot` 型バックアップ（`dsh-config/instructions/`） | `dsh-config` リポジトリ側の `tools/export-instructions.sh`（既定 dry-run）による一方向エクスポート |

保留時の手順:

1. `bin/agents-sync.rs --check` / `--check-dsh`、`bin/mcp-sync.rs --check` / `--check-dsh`、
   `bin/check.rs`、`bin/check-routes.rs` で core と overlay の差分を列挙する。
2. 差分を上書き可能フィールドと追記専用スロットへ分類する。
3. 採用範囲の対象で overlay 側に独自変更がある場合は自動適用しない（保留）。
4. 保留時は core の旧値・新値・overlay の現行値を並べた diff を提示し、採否を PR に記録する。
5. 手動反映で構造化設定を更新する場合は、適用前に退避コピーを作成し、
   「一時ファイルへ生成 → パーサー/linter 検証 → 同一ファイルシステム上で原子的差し替え」の順に行う
   （`references/verification.md`）。`agents-sync --apply` / `mcp-sync --apply` を使う場合も、
   適用前の対象ファイルを退避または git 管理下で差分確認できる状態にする。
6. 適用後に `bin/check.rs` と `bin/check-routes.rs` を通し、結果を PR に書く。
7. **ロールバック手順**: 適用後に検証が失敗した場合は、退避ファイル（または git 管理下なら `git checkout -- <path>`）へ復元し、
   再度 `bin/check.rs` / `bin/check-routes.rs` を実行して適用前の状態へ戻ったことを確認する。

### 現行 overlay の棚卸し（2026-12-20 実ファイル検証）と検証観点

実ファイルを突合した結果、現行のオーバーレイにコア指示の暗黙置換・欠落は確認されなかった。

| 対象 | 類型 | 棚卸し結果（2026-12-20） | 機械検証・不変条件 |
| --- | --- | --- | --- |
| `harness/agy/GEMINI.md`（`~/.gemini/GEMINI.md` → `harness/agy/GEMINI.md` の symlink） | mirror | `HARNESS_INVARIANTS` 10 マーカーを全保持、20 参照リンク有効、固有節（§1〜§8）を分離（検証ループ詳細・OKF 等は `references/` 参照＋レビュー対象）。core との二重管理コストあり | `bin/check-routes.rs`（CI、双方向 10 マーカー＋リンク）＋ `bin/check.rs`（ローカル、正本↔home 一致） |
| `harness/copilot/copilot-instructions.md`（+ `overlay.md` / `managed-settings.example.json`） | mirror | `AGENTS.md`（`## 作業別ルーティング表` 以降）＋ `overlay.md` から決定論生成（10,000 文字上限） | `bin/build-copilot.rs --agents-home . --check`（CI、`rustfmt`・単体テスト・鮮度・雛形 fail-closed 検証）。展開先実ファイルは `--managed-settings <path>` |
| `harness/opencode/agents.json` | field-replace | `agents/*.md` 8 体と 1:1 対応。`model` / `fallbackModels` と `accessPermissions` のみ上書き（本文・`access` の置換なし、`read-only` の `edit` / `shell` / `subagent` および `tests-only` の `shell` / `subagent` の `resource: "*"` deny 維持） | `bin/check-routes.rs`（CI、fail-closed）で許可キー・1:1 対応・frontmatter 整合・`read-only` / `tests-only` 権限不変条件を検査 |
| `~/.config/opencode/opencode.jsonc`（MCP ブロック＋非 MCP フィールド） | field-replace / 混在 | `mcp` ブロックは `mcp.json` 正本から管理。`instructions` / `model` / プラグイン等の非 MCP フィールドは opencode 側で保持 | `bin/mcp-sync.rs --check` で `mcp` ブロック一致を検査（非 MCP フィールドは `--apply` 時も保持） |
| `~/.config/opencode/AGENTS.md`（=`grobalOpencodeSettings/AGENTS.md`） | reference | 冒頭で `~/.agents/AGENTS.md` 参照を明記。opencode 固有（TODO・サブエージェント起動条件・MCP Code Mode）のみ追記し、コアの置換なし | `bin/check.rs` で `~/.agents/AGENTS.md` 参照を検査 |
| DSH ルート `cordis.patch.yml`（`~/.dsh/`・`~/.dsh-agentrouter/`） | 混在 | 先頭の生成ブロック（`agent-presets.patch.yml`）の後ろに手動管理の追記を持つ構成（ローカル実環境のドリフト有無は `--check-dsh` で別途監視） | `bin/agents-sync.rs --check-dsh` で生成先頭一致（末尾の手動追記保持）を検査 |
| DSH プロファイル配下 `cordis.patch.yml`（`dsh-config` 管理対象含む） | 混在 | プロファイルごとの MCP 定義（`serverName:`）とプラグイン設定を保持 | `bin/mcp-sync.rs --check-dsh` で MCP 定義一致、`dsh-config` 側の `tools/check-config.sh` で構成検証 |
| `dsh-config`（`AGENTS.md` / `instructions/`） | reference / snapshot | プロジェクト `AGENTS.md` は `~/.agents/AGENTS.md` 参照＋固有差分のみ。`instructions/` は復元用控えと明記 | `dsh-config` 側の `tools/check-config.sh` / `tools/export-instructions.sh`（既定 dry-run） |

### 非採用範囲

以下は明示的に非採用とし、本リポジトリおよび関連ハーネス設定へ持ち込まない。

- Warp ランタイムおよび `warp/...` パッケージ・スキーマへの依存
- `latest` タグ・浮動バージョンへの自動追従
- 実行時の動的な指示マージや常駐同期デーモン（永続 hold state DB・3-way 自動マージを含む）
- 既存安全ゲートを弱める方向の `gateOverrides`
- 検査・同期ツールへの新規外部依存の追加（CI 検証は標準ライブラリのみの Rust で完結させる）
