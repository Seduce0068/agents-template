---
type: Reference
title: "ローカル知識検索と ragcore (RAG / Gemini Embedding 2) の運用"
description: "一次正本検索・過去ログ FTS5・memory MCP・ragcore (Qdrant)・NotebookLM の使い分けと ragcore の実運用手順"
tags:
  - rag
  - ragcore
  - qdrant
  - gemini-embedding-2
  - knowledge
generated:
  by: agy
  at: "2026-12-07T13:27:11+09:00"
verified:
  - by: agy
    at: "2026-12-07T13:27:11+09:00"
status: stable
---

## 検索手段の使い分け

すべてをベクトル RAG にせず、対象データの性質と検証精度に応じて使い分ける。

| 用途・対象 | 第一候補 | 根拠・参照 |
| --- | --- | --- |
| 正確な仕様・設定・コード確認（一次正本） | `~/references` や対象リポの `docs/` を `rg` + `read_file` で直読み（`index.md` 先読み） | [document-format.md](document-format.md) |
| 過去セッションの作業・議論 recall | `~/.config/opencode/scripts/session-search.py`（SQLite FTS5 trigram） | [agent-memory.md](agent-memory.md) |
| 安定した判断・環境設定の 0 ホップ参照（L0） | `memory` MCP（進捗や生ログは入れない） | [agent-memory.md](agent-memory.md) |
| 大規模 Markdown の横断・意味検索 | `~/.local/bin/ragcore`（Rust 製 CLI + ローカル Qdrant `127.0.0.1:6333`） | 本ファイル |
| 数十件の PDF / Web の一時的な横断調査 | NotebookLM / Gemini Notebook（機密・個人情報不可） | [knowledge-management.md](knowledge-management.md) |

## `ragcore` の構成と基本コマンド

実体は `~/document/deepseek-harness/default-workspace/rag_poc` にあり、リリースビルドが `~/.local/bin/ragcore` へ接続済み。

```bash
# 1. 設定状態と接続先の確認（読み取り専用）
QDRANT_URL=http://127.0.0.1:6333 ragcore doctor --format text
QDRANT_URL=http://127.0.0.1:6333 RAG_COLLECTION=rag_poc_ruri_full ragcore stats --format text

# 2. 埋め込みサーバ不要・課金ゼロのキーワード検索（既存コレクション向け）
QDRANT_URL=http://127.0.0.1:6333 RAG_VECTOR_SIZE=768 \
  ragcore query "検索語" --collection rag_poc_ruri_full --mode keyword --no-answer --top-k 5 --format markdown

# 3. Gemini Embedding 2 用の .env 生成（クラウド利用時）
ragcore init --preset gemini --output .env
```

- `llama-server` が常駐していない環境でも、`--mode keyword --no-answer` であれば Qdrant の既存コレクションを即座に検索できる。
- 意味検索（`--mode dense` / `hybrid`）を行う場合は、対象コレクションの次元数に合わせて
  `llama-server`（例: `ruri` 768 次元）または `RAG_CLOUD_ENABLED=1`（`gemini-embedding-2` 3072 次元）を設定する。

## ローカル Qdrant コレクションの現状（2026-12-07 確認）

| コレクション名 | 点数 | 次元 | 用途・特徴 |
| --- | --- | --- | --- |
| `rag_poc_ruri_full` | 2,200 | 768 | `ruri` ローカル埋め込みによるフルコーパス索引（`passkey-gateway/docs/` 等） |
| `rag_poc_cloud_full` | 1,317 | 1,536 | クラウド埋め込み評価のフルコーパス索引 |
| `ragcore_gemini2_e2e` | 66 | 3,072 | `gemini-embedding-2`（3072 次元）E2E 検証用サブセット |
| `knowledge_rust` | 54 | 768 | Rust 知識サブセット索引 |
| `refs_full` / `knowledge_full` | 432,139 / 88 | 8 | 8 次元スタブ埋め込みによる大規模走査・性能テスト用（意味検索用ではない） |

## 運用上の注意（コスト・安全）

- **大量再 ingest 前の見積り**: `gemini-embedding-2` 等で大規模コーパスを一括 `ingest` する場合は課金が発生し得るため、必ず先に `ragcore ingest --dry-run` で対象ファイル数とチャンク数を確認する。
- **秘密情報・個人情報の除外**: クラウド埋め込み（`RAG_CLOUD_ENABLED=1`）へ投入する対象から秘密値や非公開キーを除外し、必ず `RAG_ALLOWED_ENDPOINT_HOSTS` を明示する。
- **パスの基準**: `--corpus-dir` は `rag_poc` リポジトリルート基準、別ディレクトリから実行する場合は絶対パスを渡す。
