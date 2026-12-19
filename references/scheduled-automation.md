---
type: Reference
title: "定期自動実行インベントリと使い分け基準"
description: "systemd user timers・crontab・Antigravity automation sidecar・schedule ツールの構成一覧と新規追加ルール"
tags:
  - automation
  - systemd
  - cron
  - sidecar
  - harness
generated:
  by: agy
  at: "2026-12-07T13:27:11+09:00"
verified:
  - by: dsh
    at: "2026-12-19T21:00:35+09:00"
status: stable
---

## 実行手段の使い分け

| 手段 | 対象タスク | トークン消費 | 設定場所・定義元 |
| --- | --- | --- | --- |
| **systemd user timer** | 決定論的・非対話の監視、復旧、バックアップ、集計 | 0 | `~/.config/systemd/user/*.timer` |
| **crontab** | 軽量な読み取り専用スナップショット（レガシー維持分） | 0 | `crontab -l` |
| **Antigravity `/automation`** | AI 判断・要約・会話生成を伴う定期タスク | 会話分消費 | `~/.gemini/config/sidecars/<id>/sidecar.json` |
| **`schedule` ツール** | セッション内の一時的な待機・定期ポーリング（`sleep` 禁止） | セッション内 | 会話内の `schedule` ツール呼び出し |

- Antigravity `/automation` を作る場合は `access_grants` を最小権限で定義し、テスト実行で
  権限確認後にダッシュボードで手動有効化する（`~/.gemini/antigravity-cli/builtin/skills/automation/SKILL.md` 参照）。
- 2026-12-19 再確認時点で `~/.gemini/config/sidecars/` は未登録（0 件）であり、稼働中の
  定期実行は OS 層（systemd user timers 37 本＋crontab 1 本）に集約されている。
  個別の周期は `systemctl --user list-timers --all` を正とする。

## 稼働中の定期実行インベントリ（2026-12-19 更新）

### 1. 監視・復旧・利用状況記録

| タイマー / ジョブ | 周期 | 実行対象 |
| --- | --- | --- |
| `dsh-token-export.timer` | 10 秒ごと | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/dsh-token-export.sh` |
| `dsh-gate-guard.timer` | 15 秒ごと | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/gate-guard.sh` |
| `dsh-passkey-watchdog.timer` | 2 分ごと | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/watchdog.sh` |
| `antigravity-cli-daemon-reload.timer` | 15 分ごと | `~/.local/bin/agy-daemon-reload.rs` |
| `dsh-agy-usage.timer` | 6 時間ごと (`00,06,12,18:00`) | `~/.config/opencode/scripts/agy-usage-log.py` |
| `dsh-health-report.timer` | 毎日 `07:30` | `~/.dsh/scripts/health-report.sh` |
| crontab (`opencode-tab-monitor`) | 10 分ごと | `~/.local/bin/opencode-tab-monitor` |
| `dsh-skills-usage.timer` | 毎日 `04:00` | `~/.agents/bin/skills-usage.rs`（rust-script） |
| `dsh-token-savings.timer` | 毎日 `04:20` | `~/.agents/bin/token-savings.rs`（rust-script） |
| `dsh-rag-maintain.timer` | 毎日 `05:00` | `~/.config/opencode/scripts/rag-maintain.sh` |
| `hub-collect.timer` | 毎日 `05:10` | `~/agent-hub/collector/target/release/hub-collect --hub ~/agent-hub` |
| `dsh-audit-triage.timer` | 毎日 `09:00` | `~/.config/opencode/scripts/audit-triage.rs`（rust-script） |

### 2. 品質ゲート・セキュリティ・棚卸し

| タイマー | 周期 | 実行対象 |
| --- | --- | --- |
| `dsh-config-audit.timer` | 毎日 `08:30` | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/config-audit.sh` |
| `dsh-behavioral-evals.timer` | 毎週日曜 `08:00` | `~/.dsh/scripts/behavioral-evals.sh`（`agy` 5 ケース回帰評価） |
| `dsh-backup-verify.timer` | 毎週月曜 `05:00` | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/verify-backup.sh` |
| `dsh-security-scan.timer` | 毎週月曜 `06:00` | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/security-scan-home.sh` |
| `dsh-selftest.timer` | 毎週月曜 `06:40` | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/selftest.sh` |
| `ai-env-signal-weekly.timer` | 毎週月曜 `08:00` | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/ai-env-signal-scan.py` |
| `dsh-ai-env-signals.timer` | 毎週月曜 `08:10` | `~/document/deepseek-harness/default-workspace/passkey-gateway/tools/ai-env/target/release/ai-env signals` |
| `security-review-weekly.timer` | 毎週月曜 `09:00` | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/security-review-weekly.py` |
| `dsh-github-inventory.timer` | 毎週月曜 `09:00` | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/github-inventory.sh` |
| `dsh-advisory-check.timer` | 毎月 1 日 `07:00` | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/advisory-check.sh` |
| `ai-env-review-monthly.timer` | 毎月第 1 月曜 `10:00` | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/ai-env-inventory.py` |
| `dsh-lean-verify.timer` | 毎日 `05:30` | `~/.config/opencode/scripts/lean-verify.sh` |

### 3. バックアップ・更新・同期・収集

| タイマー | 周期 | 実行対象 |
| --- | --- | --- |
| `dsh-agent-pull.timer` | 10 分ごと | `~/.local/share/agent-pull/pull.sh` |
| `dsh-x-ingest.timer` | 毎日 `19:10` | `~/.local/bin/x-ingest run` |
| `dsh-update.timer` | 毎日 `03:00` | `~/.config/opencode/scripts/dsh-update.rs` |
| `dsh-plugin-update.timer` | 毎日 `03:30` | `~/.config/opencode/scripts/dsh-plugin-update.rs` |
| `auto-update-user.timer` | 毎日 `02:45` | `~/.local/share/auto-update/auto-update-user.rs` |
| `auto-update-system.timer` | 毎日 `02:10` | `/usr/local/sbin/auto-update-system` |
| `repo-deps-update.timer` | 毎日 `04:20` | `~/.local/share/repo-deps-auto/repo-deps-update --apply` |
| `dsh-backup-offsite.timer` | 毎日 `04:00` | `~/document/deepseek-harness/default-workspace/passkey-gateway/scripts/backup-offsite.sh` |
| `dsh-backup-r2.timer` | 毎日 `04:40` | `~/.dsh/scripts/backup-r2.sh` |
| `public-sync.timer` | 毎日 `04:30` | `public-sync --manifest ~/agent-hub/config/public-sync-manifest.toml`（agent-hub） |
| `dsh-backup-gdrive.timer` | 毎日 `04:50` | `~/.config/opencode/scripts/backup-gdrive.sh` |
| `opencode-log-rotate.timer` | 毎日 | `logrotate -s ~/.local/share/logrotate/opencode.state ~/.config/logrotate.d/opencode` |

- 上記以外に OS・パッケージ標準のユーザータイマー 3 本（`launchpadlib-cache-clean.timer`、`drkonqi-coredump-cleanup.timer`、`drkonqi-sentry-postman.timer`）が存在する。

## 新規追加時のルールと既知の整理候補

1. **重複確認**: 新規作成前に `systemctl --user list-timers --all` と本ファイルを確認し、既存の周期処理と役割が重複しないようにする。
2. **監視接続**: 常駐ユニットや重要タイマーを増やした場合は `~/.dsh/scripts/health-report.sh` の死活監視対象に含める。
3. **ログ肥大化防止**: 標準出力のログ追記を行う場合はローテーションまたは `journald` 上限（500MB 目安）に収まる設計とする。
4. **整理候補メモ（現状維持）**: `ai-env-signal-weekly.timer` と `dsh-ai-env-signals.timer` が月曜 08:00 台に並存している。ユニットの完全削除はユーザー承認が必要なため、整理する場合は確認の上で片側を退役させる。

## 定期タスク肥大化防止・監査ルール（2026-12-09 追記）

- **状態ファイルの上限**: 定期タスクが毎回読み込む状態ファイル（既読台帳・ログ等）には必ず件数・バイト数上限
  （または直近 N 件のみ読み込む設計）を設け、全文丸読みによるトークン膨張を防ぐ。
- **夜間自己書き換えの禁止と 1-in 1-out 原則**: 定期タスクによる自身のプロンプト・スクリプト自動書き換えを禁止し、
  新規定期タスクを追加するときは 2 週間未読・未使用の既存タスク停止と対で整理する。
- **0 件取得とエラー 0 件の分離**: 正常な「新着 0 件」と `curl`/API の 4xx/5xx 失敗を明確に分離して記録し、
  新規タスクは既定 `Paused`（初回テスト実行で検証後に有効化）とする。
- **他 AI 監査と規約留意**: 定期タスクの棚卸しは別モデル（Gemini Task Neon 等）で監査し、
  Google MCP 経由データのスクレイピング・長期キャッシュ禁止（GCP SST 第 17 条、2027-01-01 発効）に留意する。
