---
type: Reference
title: "AI ハーネス・プロバイダ利用規約コンプライアンス基準"
description: "Google Antigravity / Anthropic / OpenCode Go / DeepSeek Harness / Gemini Web UI の一次規約に基づく許可・注意・禁止境界"
tags:
  - compliance
  - tos
  - antigravity
  - anthropic
  - opencode
  - deepseek
  - gemini
generated:
  by: agy
  at: "2026-12-06T21:26:00+09:00"
status: draft
---

> **確認日時**: `2026-12-06T21:26:00+09:00`
>
> **免責**: 本ファイルは各プロバイダの公式規約・FAQ・公開 Issue 等（一次資料）を整理した技術運用リファレンスであり、
> **法的助言（legal advice）ではない**（`policy-law` スキル準拠）。規約は改定され得るため、重要な判断や疑問点は公式一次情報および専門家へ確認する。

## 一次資料と要点

### 1. Google Antigravity（`agy`）

- **一次資料**:
  - [Google Antigravity Additional Terms of Service](https://antigravity.google/terms/)（§4, §5, §6, §8）
  - [Google Antigravity FAQ](https://antigravity.google/docs/faq)
  - [GitHub Issue #2065](https://github.com/google-antigravity/antigravity-cli/issues/2065)
    （2026-12-01 UTC の ToS/FAQ 更新および 2026-12-02 UTC のメンテナー確認コメント）
- **§4（利用者の責任）**: AI Agent が実行する操作の監督、用途適合性の判断、データ／システムへの接続認可、本番利用時の監視は利用者が単独で責任を負う。
- **§5（Interactions・データ利用）**: Interactions は Google の研究開発・ML 技術改善等に利用され、Google 社員や委託先が閲覧・確認する場合がある。
  機密情報・秘密値は入力しない。Settings から収集設定を変更できるが、Telemetry オフでも提供・安全性維持・フィードバック処理には使われる。
- **§6（利用制限とサポート境界）**:
  - 2026-12-01 UTC 更新後の規約および Issue #2065 メンテナー説明では、**単一ユーザーがローカル環境で公式・未改変の `agy` バイナリを
    サポート済みインターフェース経由で実行する利用**が許容されている。
    具体的には、`agy` 対話チャットを親として CLI ツールを駆動する形態（§4 責任下）や、
    他ハーネスから未改変の `agy -p`（headless）または `agy acp` をツール／サブエージェントとして呼び出す形態が該当する。
  - **禁止事項**: Antigravity OAuth トークンを公式ランタイム外へ抽出して直接利用すること、公式ランタイムの改変・バイパス、
    `agy` を外部エージェントループや推論バックエンド向けの **raw model proxy（素のモデルプロキシ）** へ転用すること、
    複数ユーザー間でのアカウント共有・プーリング・リセール・自動アカウントローテーション。
  - **FAQ 記載との整合に注意**: FAQ には
    *"Antigravity CLI headless mode (`agy -p`) is intended for direct scripting and CI workflows.
    Wrapping `agy` inside third-party coding agents or applications,
    or automating account rotation, is not supported under consumer plans."* との記述がある。
    したがって、サードパーティ製アプリへの `agy` バンドルや再配布、外部ループへのモデルプロキシ的組み込みは避け、個人環境での直接スクリプト／未改変サブエージェント呼び出しに留める。
  - 公式ランタイム外から Gemini モデルへ直接接続する場合は、Google AI Studio または Gemini Enterprise Agent Platform の API キーを使用する。
- **§8（サードパーティモデル）**: メインモデルにサードパーティ／OSS モデルを選んだ場合、当該モデルの規約にも服する。Anthropic モデル選択時は Anthropic Commercial Terms が適用される。

### 2. Anthropic Commercial Terms（Antigravity §8 経由）

- **一次資料**: [Anthropic Commercial Terms of Service](https://www.anthropic.com/legal/commercial-terms)
- **要点**:
  - Antigravity §8 に基づき Claude モデル選択時に適用される。
  - 顧客は入力（Inputs）の権利を保持し出力（Outputs）の所有権を得る。Anthropic は同規約下の Customer Content をモデル学習に使用しない（Section B / C）。
  - **遵守・禁止事項（Section D.2–D.4）**: Usage Policy・Supported Regions Policy・Service Specific Terms の遵守が必須。
    出力の正確性確認と人間レビュー要否の判断は顧客責任。競合製品・競合モデル学習目的でのアクセス、無承認リセール、リバースエンジニアリング、複製は禁止。
  - Antigravity 経由では Google 側規約（§5 Interactions 等）も重なるため、機密値不送信など双方の厳しい方の基準で運用する。

### 3. OpenCode Go / OpenCode Terms of Use

- **一次資料**:
  - [OpenCode Go Docs](https://opencode.ai/docs/console/go/)
  - [OpenCode CLI Docs](https://opencode.ai/docs/cli/)（`Automation` / `opencode run`）
  - [OpenCode Console Models](https://opencode.ai/docs/console/models)（旧 `docs/zen/` 統合先：Zen 無料モデルのクライアント条件とプライバシー）
  - [OpenCode Inference API（Authentication）](https://opencode.ai/docs/console/api/inference)（無料チャットモデルの `HTTP 403` 要件）
  - [OpenCode Legal](https://opencode.ai/legal)
    （Legal インデックスおよび [Terms of Use](https://opencode.ai/legal/terms-of-service) 本文とも `Effective date: Nov 25, 2026` 表記）
  - [DeepSeek Harness Discussion #5495](https://github.com/deepseek-ai/deepseek-harness/discussions/5495)
- **利用範囲・Zen（現 Console models）無料モデルの CLI 境界（CLI Docs / Console Models / Inference API / Terms of Use）**:
  - 「自身の内部利用（own internal use）」限定であり、第三者の代理・第三者向け提供（#14）は不可。
  - **純正 `opencode` CLI（`opencode run -m opencode/*-free`）**: CLI Docs の *Automation* 節でスクリプト・CI・自動化向けに明示設計されており、
    Console Models Docs でも *"Free-tier chat models require OpenCode; use paid models or Go from other clients."* と定義されているため、
    **純正 `opencode` CLI 経由で自身の内部開発ワークフローから Zen 無料モデルを呼ぶことは Allowed**。
  - **他クライアントからの無料チャットモデル API 直叩き（`HTTP 403` 要件）**:
    Inference API Docs に
    *"Free-tier chat models are only available from within OpenCode; other clients receive HTTP 403,
    even with an API key. Use paid models or a Go subscription from other clients."*
    と明記されているとおり、公式 `opencode` 以外のクライアントからは API キーがあっても `HTTP 403` で拒否される。
    他クライアントからは有料モデルまたは OpenCode Go を使用し、クライアント識別子の偽装等による回避は行わない。
  - **禁止事項（Terms of Use #4, #5, #7, #10, #11, #14）**: 制限や課金を回避するための複数・大量アカウント運用（#4）、
    データ／出力の自動抽出（#5）、AI 生成物を人間作成と偽る行為（#6）、競合モデル開発への利用（#7）、
    未ログイン状態で動く常駐プロセスや過大負荷（#10）、スクレイピング（#11）、第三者への再提供・共有（#14）。
  - **Zen 無料アカウント／モデル別のデータ扱い・プライバシー区分（Console Models Privacy / Terms of Use、一次仕様メモ）**:
    原則 *"All our models are hosted in the US and EU. Our providers follow a zero-retention policy
    and do not use your data for model training"*
    だが、無課金アカウント経由の Content はサービス改善に利用され得るほか、無料・試用モデルごとに以下の例外区分がある。
    ※ **当環境の運用方針（2026-12-07 確定）**: 学習利用・データ保持・ログ記録を理由に安価／無料モデルを除外しない（安さ最優先。
    考慮するのはパブリックな外部サイトへの平文送信回避と秘密情報・認証値の送信禁止のみ。詳細は `references/model-registry/README.md`）。
    - **無料期間中のモデル改善（学習）利用あり**:
      - `Iceman Free`（`iceman-free`）・`Tidepool Alpha Free`・`Seaglass Alpha Free`: 無料期間中、収集データは保持されモデル改善に使用され得る。
      - `Flint 40B Free`: 無料期間中、収集データはモデル改善に使用され得る（データ保持 30 日）。
      - `Big Pickle`: 無料期間中、収集データはモデル改善に使用され得る。
    - **学習利用なし・保持あり**:
      - `SubQ Savant 1.4 Free`（`subq-savant-1.4-free`）: モデル学習には使われないが、不正利用検知のためリクエストが保持されプロバイダによりレビューされ得る（モデル固有の日次リクエスト上限あり）。
      - `Tinsel Alpha Free`: モデル学習には使われないが、データは 30 日間保持される。
    - **NVIDIA 試用枠（Trial use only）**:
      - `Nemotron 3.5 Lightning Free`・`Nemotron 3.5 Super VL Free`（NVIDIA free endpoints）: 試用専用（個人情報・機密データの送信禁止）。
        利用内容はセキュリティ目的および NVIDIA の製品・サービス改善のためにログ記録される。
- **Go クライアント要件（Go Docs）**:
  - OpenCode および同等のコーディングエージェントトラフィックを想定し、不正トラフィック監視がある。
  - クライアントは (1) 典型的なコーディングエージェントトラフィックを送り、(2) 汎用ライブラリ名ではなく独自 User-Agent（例: `my-coding-agent/1.0`）を名乗り、
    (3) ルーティングとプロンプトキャッシュ最適化のため会話ごとに安定した `x-opencode-session` ヘッダを送信することが期待される（Decision / Embedding エンドポイント除く）。
- **Known problematic clients と DSH の扱い**:
  - Go Docs の「セッションサポートが不完全な既知クライアント」に **DeepSeek Harness（DSH）** が記載されている
    （一部モデルパスではセッション情報が届くが、他アダプタで欠落するため
    [Discussion #5495](https://github.com/deepseek-ai/deepseek-harness/discussions/5495) で追跡中）。
  - このため、高並列・大量の探索や反復ワーカーでは **DSH ではなく純正 `opencode run` を優先**し、DSH は DSH 固有機能（スキル・権限）が必要な単発タスクに抑える。
- **プライバシー仕様メモ（Go Docs Privacy）**: 一部の無料／割引モデル（`*-contributor*` 等）はプロンプトと応答をモデル学習・改善へ利用する条件がある
  （当環境ではコスト最優先のためモデル除外理由にせず、秘密情報・認証値の送信禁止のみ適用）。

### 4. DeepSeek Harness（DSH）Terms of Use

- **一次資料**: [DeepSeek Harness Terms of Use](https://www.deepseek.com/en/harness/terms-of-use/)
  （`Last Update: September 20th, 2026`）
- **要点**:
  - **実験的・無保証（I.2 Security Policy）**: ハーネスおよびエージェント機能は継続テスト中の実験的サービスであり、本番環境向けに完全安全とはみなされない。
    モデル生成コード・コマンド実行やローカルファイル・認証情報・ネットワークへのアクセスが伴い、プロンプトインジェクション等の固有リスクがある。出力の検証と利用責任はユーザー側にある。
  - **Official models / Custom models（I.1 / III）**: 自前 API を接続する Custom models では、入力・出力は接続先プロバイダへ直接送られ（DSH サーバーで保存・処理しない）、
    当該プロバイダの利用規約・プライバシーポリシーが別途適用される。
  - **禁止用途・輸出管理（VI 等）**: 法令違反、与信・雇用・教育等の高リスク自動判定、制裁対象地域・リストへの利用・輸出は禁止。

### 5. Gemini Web UI（`gemini.google.com`）

- **運用方針**:
  - コンシューマ向け Gemini Web UI への **非 HITL（Human-in-the-Loop なし）自動アクセス**は、公式に明示許可されたプログラマティック経路ではない
    （Issue #2065 内のフォローアップ質問でも自動化可否は明確な認可を得ていない）。
  - 自動スクリプトやワーカーから Web UI へ直接リクエストを送らず、**人間が手動でコピー＆ペーストするリレー（meat-prompt relay）** に留めるか、
    非 HITL 自動化が必要な用途には **公式 Gemini API キー（Google AI Studio / Gemini Enterprise）または未改変 `agy` CLI** を用いる。

## Allowed / Caution / Prohibited チェックリスト

| 区分 | 運用パターン | 根拠・条件 |
| --- | --- | --- |
| **Allowed** | `agy` 対話チャットを親とし、人間監督下で `~/.local/bin/worker-dispatch`（`opencode run` 等）を駆動する | Antigravity §4 / #2065・OpenCode Go Docs |
| **Allowed** | 単一ユーザーのローカル環境で、公式・未改変 `agy -p` / `agy acp` をツール／サブエージェントとして呼ぶ | Antigravity §6 / #2065（認証は `agy` 本体に委譲） |
| **Allowed** | 純正 `opencode run`（`-m opencode/*-free` 含む）を自身の内部スクリプト／作業で実行する | OpenCode CLI Docs（Automation）・Console Models・Terms of Use（内部利用限定） |
| **Allowed** | 正の compute unit 残高がある Colab で公式 `colab --auth=adc exec` / `colab ssh --proxy-mode` ローカルポートフォワードを対話的計算・実験に使う | [Google Colab FAQ](https://research.google.com/colaboratory/faq.html)（有料残高時は SSH 制限解除・外部公開禁止） |
| **Caution** | 他クライアントや独自 HTTP スクリプトから OpenCode 無料チャットモデルを直叩きする | Inference API / Console Models Docs（`HTTP 403` で拒否、他クライアントは有料または Go のみ） |
| **Allowed** | 非 HITL 自動バッチや外部エージェントループに公式 Gemini API キーを使用する | Issue #2065 メンテナー推奨経路 |
| **Caution** | DSH 経由で OpenCode Go を使う | `Discussion #5495`（一部パスでセッション欠落）。高並列探索は `opencode run` 優先 |
| **Caution** | Antigravity 上で Claude モデルを選択する | Antigravity §8 により Anthropic Commercial Terms も同時適用 |
| **Allowed** | 学習利用・データ保持・ログ記録のある安価／無料モデル（`*-contributor*`・Zen 無料枠・NVIDIA 試用枠等）を通常開発で使う | 2026-12-07 ユーザー方針（コスト最優先・プライバシー区分で除外しない。秘密情報／認証値の送信禁止と公開サイトへの平文送信回避のみ適用） |
| **Caution** | `agy` の消費者プラン向け FAQ 文言との整合 | サードパーティ製アプリへのバンドル・再配布・アカウントローテーションをしない |
| **Prohibited** | Antigravity OAuth トークンの抽出・外部流用、公式ランタイムの改変・バイパス | Antigravity §6 / FAQ / #2065 |
| **Prohibited** | クライアント偽装等により OpenCode Zen（Console）無料チャットモデルを公式クライアント外から呼び出す | Inference API / Console Models Docs（公式 OpenCode 必須・`HTTP 403` 回避は規約/仕様違反） |
| **Prohibited** | `agy` を外部ループや推論バックエンド向けの raw model proxy として転用する | Antigravity §6 / #2065 |
| **Prohibited** | アカウント共有・プーリング・リセール・制限回避の複数アカウント／自動ローテーション | Antigravity §6 / FAQ・OpenCode Terms |
| **Prohibited** | `gemini.google.com` への非 HITL 自動アクセス・スクレイピング | 公式未認可・Google 規約違反リスク |
| **Prohibited** | 競合モデル学習目的アクセス、データ自動抽出、高リスク自動意思決定への流用 | Anthropic D.4・OpenCode Terms・DSH Terms |
| **Prohibited** | Colab ランタイム上での外部 Web サービス公開、リモートプロキシ接続（ngrok / cloudflared 等）、複数アカウントによる制限回避 | [Google Colab FAQ](https://research.google.com/colaboratory/faq.html)（有料プラン含む全 managed runtime で禁止） |

## 実務ルーティングへの適用

- 新しいエージェント連携や外部呼び出しスクリプトを追加する際は、本ファイルのチェックリストを先に確認する。
- 推奨パターン（`agy` 親コックピット + `~/.local/bin/worker-dispatch` による隔離ワーカー委譲）の手順は [agent-bridge.md](agent-bridge.md) を参照する。
