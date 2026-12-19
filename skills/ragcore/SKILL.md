---
name: ragcore
description: ローカル RAG（ragcore CLI）でコーパスの投入・検索・評価・診断を行う。Use when RAG の検索、投入、評価、または設定の診断が必要なとき。
---
# RAG（ragcore）

`~/.local/bin/ragcore`（実体: `~/document/deepseek-harness/default-workspace/rag_poc/ragcore/target/release/ragcore`）を使う。

## いつ使うか

- 手元のコーパスから根拠を検索したい（大量の文書を丸ごと読む代わりのトークン節約）
- コーパスの投入・再インデックス、検索品質の評価、設定の診断

## 基本手順

1. まず `ragcore doctor` で設定・Qdrant・embedding エンドポイントの健全性を確認する。
   - `embedding endpoint is unreachable` と出たら、ローカル embedding サーバ（llama-server）を起動してから再実行する。
2. 検索: `ragcore query "質問"`（`--top-k`、`--mode hybrid|...`、`--collection` で調整）
3. 投入: `ragcore ingest`（対象コーパスは設定に従う）
4. 評価: `ragcore evaluate`（qrels 使用）、比較は `ragcore compare`
5. 実効設定の確認: `ragcore config`（秘密値は伏せられる）

## クラウド埋め込み（OpenCode Go、2026-12-07 実測）

ローカルの llama-server が無い場合は、OpenCode Go の OpenAI 互換エンドポイントで埋め込みできる。

```bash
# トークンは ~/.dsh/.env の OPENCODE_CONSOLE_TOKEN（値を表示しない）
export OPENCODE_API_KEY="$(grep -m1 '^OPENCODE_CONSOLE_TOKEN=' ~/.dsh/.env | cut -d= -f2-)"
export RAG_CLOUD_ENABLED=1
export RAG_CLOUD_BASE_URL=https://opencode.ai/inference/go/openai/v1
export RAG_CLOUD_EMBED_MODEL=gemini-embedding-2   # 実測: 3072 次元, 約 0.8s/呼び出し
export RAG_VECTOR_SIZE=3072                      # モデルの次元と一致させる
export RAG_COLLECTION=rag_cloud_3072             # 既存コレクションと混ぜない
export RAG_ALLOW_REMOTE_ENDPOINTS=1
export RAG_ALLOWED_ENDPOINT_HOSTS=opencode.ai
```

- Go エンドポイントで実測できたモデル: `gemini-embedding-2`（3072）、
  `qwen3-embedding-8b`（4096、約 4.2s/呼び出し）、`text-embedding-3-small`（1536）。
  `bge-m3` は OpenCode Go の対象外。
- NVIDIA NIM を使う場合も同じ cloud 設定で可（`RAG_CLOUD_BASE_URL=https://integrate.api.nvidia.com/v1`、
  `RAG_CLOUD_EMBED_MODEL=nvidia/nemotron-3.5-embed-1b`、`RAG_CLOUD_INPUT_TYPE_QUERY=query` /
  `RAG_CLOUD_INPUT_TYPE_PASSAGE=passage` が必須）。
- チャット回答（`answer_error`）は別途 `LLAMA_CHAT_URL` が必要。検索・投入は埋め込みだけで動く。

### `gemini-embedding-2` 利用時の注意（公式 `gemini-embeddings-rag` 準拠）

- **バッチ集約の罠**：`gemini-embedding-001` と異なり、`gemini-embedding-2` に複数入力をリストでまとめて渡すと 1 つの埋め込みに集約される。チャンクごとに個別リクエスト（並列制御）するか Batch API を使うこと。
- **タスク指定の規約**：`gemini-embedding-2` のテキスト検索では `task_type` を送らず、テキスト内に `task: search result | query: ...` / `title: ... | text: ...` の形式で含めること（`task_type` は `gemini-embedding-001` 用）。
- **次元と L2 正規化**：デフォルト 3,072 次元（MRL で 768 / 1,536 / 3,072）。API で次元指定した `gemini-embedding-2` ベクトルは正規化済みだが、手動トリミング時や `gemini-embedding-001` の 3,072 未満では L2 正規化が必須。

## 注意

- 秘密値は表示しない。設定ファイルやトークンを echo しない。
- `ragcore init` は `.env` を生成するため、既存設定を上書きしないか事前に確認する。
- Qdrant のコレクションが多数残っている場合は `ragcore stats` で確認し、整理は明示承認を得てから行う。
