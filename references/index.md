# 参照文書索引（references）

`~/.agents/references/` 配下の参照文書一覧。探索時はこの索引を先に読み、`type` / `status` / 概要で候補を絞ってから必要な本文だけを開く（索引は候補選択の材料であり、根拠にする前に本文を確認する）。

## 参照文書一覧（35 件）

| 文書 | 状態 | 概要 |
| --- | --- | --- |
| [adr-scaffold.md](adr-scaffold.md) | approved | ADR scaffold（テンプレート・命名・運用）：意思決定記録を最小の型で残すためのテンプレートと運用ルール |
| [agent-bridge.md](agent-bridge.md) | - | クロスハーネス・プロンプトブリッジ：共有フォルダによるタスク受け渡し、依頼側／受領側の手順、安全境界 |
| [agent-framing.md](agent-framing.md) | draft | エージェントの過剰な慎重さとアンカリングを前提にした依頼パターン（chainsaw・options-first・blind review） |
| [agent-memory.md](agent-memory.md) | draft | エージェント記憶は raw log + 検索を主にする：L0/L1/L2 設計と SQL/FTS 検索 |
| [agents-md-policy.md](agents-md-policy.md) | - | AGENTS.md の取り扱い：常在ルールと参照ファイルの使い分け、変更時の退避と承認、トークン削減基準 |
| [antigravity-iteration.md](antigravity-iteration.md) | draft | Antigravity で『なんか違う』を直す 7 つの技を CLI（agy + git）運用へ移植する手順 |
| [ci-delegation.md](ci-delegation.md) | - | 個人リポジトリの CI 委譲（`rust-gates.yml`）：共通ワークフローへの委譲、snake_case、タグピンと self-test |
| [context-management.md](context-management.md) | - | コンテキスト管理：長いセッションでの文脈の扱いとファイル正本原則 |
| [dependencies.md](dependencies.md) | approved | ツール・依存関係の追加とインストールの判断基準：承認不要／要承認の境界と安全性確認項目 |
| [document-format.md](document-format.md) | - | 成果物の文書形式と GitHub issue 運用：OKF v0.3 フロントマター、markdownlint、index/log、命名規約 |
| [free-capacity-routing.md](free-capacity-routing.md) | - | 容量節約のルーティング：ホストクォータ保護のための無料ワーカー委譲と親統合の役割分担 |
| [gui-verification.md](gui-verification.md) | - | 環境・GUI アプリ・シェルの詳細手順：sudo/kiri、Flatpak user スコープ、GUI 検証とメニュー配置 |
| [harness-codebase-quality.md](harness-codebase-quality.md) | draft | コードベースとハーネス品質：反復する注意のゲート化、動作での完了判定、コメントよりコード |
| [harness-tos-compliance.md](harness-tos-compliance.md) | draft | AI ハーネス・プロバイダ利用規約コンプライアンス基準：各一次規約に基づく許可・注意・禁止境界 |
| [knowledge-management.md](knowledge-management.md) | draft | ナレッジ管理：Markdown 正本、Tier 0 / Tier 1 の 2 系統運用、再現性ある失敗知見の記録基準 |
| [lean-guardrails.md](lean-guardrails.md) | draft | Lean 4 定理証明ガードレール：事実グラフ・最終状態命題・不足事実逆算と `policy-guard` 運用 |
| [mcp.md](mcp.md) | - | MCP 設定の同期とハーネス別の反映：正本 `~/.agents/mcp.json` と各ハーネス実ファイルの同期手順 |
| [multi-harness-concurrency.md](multi-harness-concurrency.md) | approved | マルチハーネス並列着手・worktree 分離・PR/レビュー競合防止の標準運用手順 |
| [notebooklm-policy.md](notebooklm-policy.md) | - | NotebookLM の公開範囲ポリシー：クラウド保存を前提とした投入可否と共有ルール |
| [prompt-structure.md](prompt-structure.md) | approved | プロンプト・ミートプロンプト構成標準：複数 LLM 横断で効くプロンプトとハンドオフ文書の構造化 |
| [proposal-review.md](proposal-review.md) | stable | ユーザー提案の評価プロトコル：非迎合・3 段階ゲートでの一次調査・Web 調査・中立／敵対的レビュー |
| [providers.md](providers.md) | draft | プロバイダ・ハーネス接続の現状：各 CLI・モデル提供元の認証・指示投入方法と検証コマンド |
| [public-sanitization.md](public-sanitization.md) | - | 公開リポジトリのサニタイズ基準：個人識別子・内部ネットワーク・実機 fingerprint・author 匿名化 |
| [public-writing.md](public-writing.md) | draft | 公用文作成の考え方（文化審議会建議）の要点：対外文書・解説の表記・用語・文体・構成規則 |
| [qa-judgment-delegation.md](qa-judgment-delegation.md) | draft | QA の判断を AI に教えるための 5 項目と期待値の固定（深刻度・トリガー・トリアージ分類・判断委任） |
| [rag-usage.md](rag-usage.md) | stable | ローカル知識検索と `ragcore`（RAG / Gemini Embedding 2）の運用・検索手段の使い分け |
| [scheduled-automation.md](scheduled-automation.md) | stable | 定期自動実行インベントリと使い分け基準（systemd user timers・crontab・sidecar・schedule） |
| [scripting-rust.md](scripting-rust.md) | - | スクリプトと Rust の詳細手順：スクリプト作成・Rust 実装・userscript 作業の要件 |
| [secrets.md](secrets.md) | - | シークレットスキャン（Betterleaks）の運用：pre-commit・CI ゲート・画像 OCR・履歴改変後の再走査 |
| [skills-over-mcp.md](skills-over-mcp.md) | draft | Skills over MCP のこの環境への適用可否：作業手順の `SKILL.md` 分離と MCP のツール限定設計 |
| [skills-policy.md](skills-policy.md) | - | スキル運用とゴール上限：自動選択、オーケストレーション既定、`max_goal_rounds`、スキル一覧 |
| [sns-source-review.md](sns-source-review.md) | - | SNS・動画・添付情報の品質レビュー：スロップ／驚き屋／スパム／実用性の仕分け手順 |
| [tool-lifecycle.md](tool-lifecycle.md) | - | ツール・MCP・スキルのライフサイクル：試用 → 効果測定 → 本導入またはアーカイブ（削除しない運用） |
| [verification-integrity.md](verification-integrity.md) | draft | 検証をコードに合わせるとき、バグごと正しくしない：形式検証・テスト・スナップショット追随の原則 |
| [verification.md](verification.md) | - | ソフトウェア変更の標準検証ループ（詳細）：formatter から AI review・振る舞い検証・誤検知の扱い |

## サブディレクトリ索引

- [model-registry/index.md](model-registry/index.md) — サブエージェント向けモデルレジストリ索引
