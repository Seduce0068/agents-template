---
name: cloudflare-audit
description: Cloudflare の設定確認・監査を読み取り専用で行う。Use when Cloudflare の設定確認・監査が必要なとき。
---

# Cloudflare Audit

## いつ使うか

- WAF / Tunnel / DNS / API トークン権限の現状確認を行うとき
- 定期監査ジョブの実行結果や監査ログを確認・トリアージするとき

## 読み取り専用の確認コマンド例

CLI ラッパー `~/.local/bin/cf-api`（実体: `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/cf-api.sh`）を使用する。
トークンは `~/.config/cloudflare/api-token` から読み込まれるため、トークン値そのものは絶対に表示・ログ出力しないこと。

```bash
# API トークンの有効性確認
~/.local/bin/cf-api verify

# トークンに付与された権限（capabilities）の確認
~/.local/bin/cf-api capabilities

# Zone 設定の確認
~/.local/bin/cf-api zone

# Cloudflare Tunnel 一覧の確認
~/.local/bin/cf-api tunnels

# 特定 Tunnel の Ingress ルール確認
~/.local/bin/cf-api ingress <tunnel-id>

# DNS レコード一覧の確認
~/.local/bin/cf-api dns
```

## 関連する定期監査

| ジョブ名 | スケジュール | 主な確認対象・ログ出力先 |
| --- | --- | --- |
| `dsh-config-audit` | 毎日 08:30 | `config-audit.sh` による設定監査（ログ: `~/document/deepseek-harness/default-workspace/passkey-gateway/docs/config-audit.log`） |
| `security-review-weekly` | 毎週月曜 09:00 | WAF イベントの週次レビュー |
| `dsh-security-scan` | 毎週月曜 06:00 | 秘密ファイル権限等のセキュリティスキャン |

## 指摘対応（トリアージ）

監査ログや確認コマンドで検出された指摘事項は、以下の 3 区分に分類して対応する。

- **(a) 要修正**: セキュリティリスクや設定不備が明確なもの
  - 既存の起票と重複がないか確認したうえで、`todo.md` または GitHub Issue に **1 件ずつ** 起票する。
  - 起票内容には秘密値・API トークン・ローカルの個人パス（ユーザー名を含む実パス等）を絶対に記載しない。
- **(b) 要確認**: 意図的な設定か判断がつかないもの、運用背景の確認が必要なもの
- **(c) 許容**: 既知の仕様や許容済みのリスクとして記録にとどめるもの

## 書き込み系操作の制約

以下の書き込み系サブコマンドは、**ユーザーの明示的な承認がある場合のみ** `--apply` を付与して実行する。承認なしに変更を適用してはならない。

- `cf-api dns-add <name> <target> --apply`
- `cf-api ingress-add <id> <host> <svc> --apply`
