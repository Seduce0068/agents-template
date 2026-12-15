---
name: device-optimizer
description: >-
  Kubuntu (KDE Plasma) PC、Windows 10/11 PC、Android（ADB）、iOS（iPhone/iPad）の
  ボトルネック診断・安全な最適化を Phase 1（読み取り専用診断）→承認→Phase 2（退避・適用）
  →Phase 3（Before/After 検証）で実行する。
  Use when PC やスマホの重さ・発熱・通信遅延・メモリ圧迫・容量逼迫を診断または最適化したいとき。
---

# device-optimizer（Linux / Windows / Android / iOS 診断・最適化）

Kubuntu（KDE Plasma）PC、Windows 10/11 PC、Android（ADB）、iOS（iPhone / iPad）を、
「動作の軽さ・通信の安定性・省メモリ・低遅延・長期安定性」の 5 軸で診断し、
安全かつ可逆な範囲で最適化するマルチ OS 対応スキル。

## モード選択

対象 OS と深さに応じて以下を使い分ける（未指定時は実行環境の OS を自動判別し、簡易版を既定とする）。

- `pc-quick`: Kubuntu（KDE Plasma）PC 向けの簡易・安全版
- `pc-full`: Kubuntu（KDE Plasma）PC 向けの徹底 3-Phase 版（Bash 3 点セット生成）
- `win-quick`: Windows 10/11 PC 向けの簡易・安全版
- `win-full`: Windows 10/11 PC 向けの徹底 3-Phase 版（PowerShell 3 点セット生成）
- `android`: PC から ADB 経由で Android を非 root 診断・最適化
- `ios`: iOS（iPhone / iPad）向けの非脱獄・安全ガイド診断（任意で `libimobiledevice` 読み取り補助）

## 共通の絶対ルール（安全・再現性ガード）

1. **初回は変更ゼロ。** 必ず Phase 1（読み取り専用実測またはヒアリング診断）と提案一覧を出し、
   承認項目だけ適用する。
2. **退避と復元手順を先に作る。**
   - Linux / Android: `~/pcopt-backup/<YYYYMMDD-HHMMSS>/` へ退避し、Bash 復元スクリプトに
     `set -euo pipefail` を付けて `bash -n` を通す。
   - Windows: `%USERPROFILE%\PCOpt-Backup\<YYYYMMDD-HHMMSS>\` へ退避し、PowerShell 3 本
     （`Apply-PCOpt.ps1` / `Verify-PCOpt.ps1` / `Rollback-PCOpt.ps1`）の構文チェックを通す。
   - iOS: 変更前の設定値をメモに残し、全項目に標準 UI での元に戻す手順を添える。
3. **禁止事項（絶対に触れない領域）。**
   - OS のセキュリティ機能・ファイアウォール・自動更新の無効化
     （Linux: `ufw` / `nftables` / AppArmor、Windows: Defender / Firewall / Windows Update、
     iOS: パスコード / Face ID / 盗難デバイスの保護 / 探す）
   - 出所不明な一括 Debloater・クリーナーアプリ・怪しい構成プロファイル（`.mobileconfig`）の導入
   - 自作エージェント基盤（`dsh`、`mcpfs-mount.service`、`passkey-gateway` 等）の無断停止
   - BIOS / UEFI 変更・OC / UV・根拠のないレジストリ / GRUB / `sysctl` 改造
   - 個人ファイル・Cookie・ログイン情報・IndexedDB・拡張機能データ・SSH 鍵・`gh` 認証・
     `~/.agents`・`~/.config/opencode`・トークン類の削除や改変
   - ブラウザ拡張機能ファイルの外部改ざん（入れ替え推奨時は公式 URL と手動手順のみ案内）
   - Android の root 化・システム必須機能削除、iOS の脱獄（Jailbreak）
4. **ネットワーク変更は自動復旧ガード必須。**
   - PC / Android の通信設定変更時は前後でゲートウェイ Ping と外部疎通を自動計測し、
     切断または悪化したら即座に元の設定へ復元する。
5. **数値を盛らない。**
   - 計測は複数回反復して中央値・最小〜最大・エラー数を出す。
   - 裏で大型ダウンロードや更新が並走していれば注記し、再起動による一時解放と恒久改善を混ぜない。
   - 実測できない項目は推測と事実を明確に区別する。

## Linux モード（Kubuntu / KDE Plasma: `pc-quick` / `pc-full`）

### 環境差の自動判別（Linux）

- `/sys/class/power_supply/BAT*` や `upower` でデスクトップ / ノートを判別する
  （ノートでは発熱・バッテリー寿命を悪化させる省電力解除を強制しない）。
- `lscpu` と `scaling_driver`（`amd-pstate-epp` / `intel_pstate` 等）を判別し、
  動的スケジューリングを壊す無闇な `performance` 固定を行わない。
- `$XDG_SESSION_TYPE`（Wayland / X11）と KDE Plasma バージョンを判別する。

### Phase 1: 読み取り専用診断（Linux 6 領域）

1. **ハードウェア・OS・ストレージ健全性**:
   CPU / RAM / Swap・ZRAM / GPU / モニター実効 Hz（`kscreen-doctor -o` 等）、カーネル版数・稼働時間、
   空き容量（15% 未満警告）・SSD TRIM（`fstrim.timer`）・SMART（`smartctl` / `nvme smart-log`）、
   `journalctl -p err -b` の NVMe・GPU・KWin エラー、RSS/PSS・CPU 上位プロセス。
2. **ネットワーク・Wi-Fi・回線天井の切り分け**:
   `nmcli` / `iw` / `ethtool -i`、無負荷 Ping・DNS 応答（`resolvectl` / `dig`）・上下実効速度、
   負荷時 Bufferbloat（`pc-full`）、Idle Rx/Tx 裏トラフィック、IPv4 MTU・IPv4/IPv6 DNS 統一・
   Wi-Fi `power_save`・NIC EEE、物理天井（CAT5 100Mbps 罠・VDSL 上限・5GHz チャネル）の切り分け。
3. **ブラウザ（Chrome / Chromium / Firefox / Brave 等）**:
   `browser` / `gpu-process` / `renderer(タブ)` / `renderer(拡張機能)` 別 RSS/PSS、
   GPU シェーダーキャッシュ等の肥大、VA-API・メモリセーバー・バックグラウンド常駐、重複拡張の抽出。
4. **入力遅延・マウス引っかかり・画面カクつき**:
   マウス・キーボード・無線ドングル・Bluetooth の USB autosuspend、
   KWin コンポジタ・マルチモニター Hz 不一致・PipeWire xrun、異常 FD 増加・サーマルスロットリング。
5. **スタートアップ・常駐・タイマー全量棚卸し**:
   autostart・`systemctl`（user / system）サービスとタイマー・cron・Snap / Flatpak 常駐を
   【維持】（OS・KDE・セキュリティ・`dsh` / `mcpfs-mount.service` 等）/【要確認】/【停止推奨】に仕分け。
6. **ストレージ・Swap / ZRAM・開発キャッシュ**:
   Swap / ZRAM と `vm.swappiness`、マウントオプション、`journalctl --disk-usage`、
   apt / Snap / Flatpak キャッシュ、開発キャッシュ（`~/.cargo/registry`、`target/`、`uv`、`mise` 等。削除は個別承認）。

### Phase 2〜3（Linux）

- 退避先: `~/pcopt-backup/<YYYYMMDD-HHMMSS>/`（`apply-pcopt.sh` / `verify-pcopt.sh` / `rollback-pcopt.sh`）。
- `sudo` 変更は差分を明示して分離適用し、Phase 3 で Before/After 比較・`verify-pcopt.sh`・
  ハード/回線側の天井・ワンコマンド復元手順を報告する。

## Windows モード（Windows 10 / 11: `win-quick` / `win-full`）

### 実行環境と自動判別（Windows）

- Git Bash（`dsh-gitbash-win` 等）から実行する場合は
  `powershell.exe -NoProfile -ExecutionPolicy Bypass` 経由で PowerShell 診断・構文チェックを行う。
- バッテリー有無からデスクトップ / ノートを判別し、ノートではバッテリー寿命や発熱を悪化させる省電力解除を強制しない。
- CPU を判別し、AMD Ryzen X3D（動的コアパーキング前提）や Intel ハイブリッド CPU のスケジューラを壊す
  無闇な「高パフォーマンス固定」は行わない。

### Phase 1: 読み取り専用診断（Windows 6 領域）

1. **ハードウェア・OS・ストレージ健全性**:
   CPU / RAM / GPU（複数 GPU の役割分担含む） / モニター実効 Hz（60Hz 落ち確認）、
   最終完全再起動日時（高速スタートアップによる長期未再起動）、全ドライブ空き率（15% 未満警告）・
   SSD TRIM・SMART・PnP 異常（NVMe `Code 10` 等）、WorkingSet/Private・CPU 上位プロセス、
   イベントログの GPU ドライバエラー（`nvlddmkm` 等）。
2. **ネットワーク・Wi-Fi・回線天井の切り分け**:
   接続種別・Wi-Fi RSSI / 周波数帯 / チャネル / Rx・Tx PHY 速度・NIC 型番とドライバ版数、
   無負荷 Ping・DNS 応答（中央値＋最大スパイク）・上下実効速度、負荷時 Bufferbloat（`win-full`）、
   Idle Rx/Tx 裏トラフィック（P2P・クラウド同期・Delivery Optimization 等）、
   IPv4 MTU・IPv4/IPv6 DNS 統一・NIC 省電力・RSC、物理天井（CAT5 100Mbps 罠・VDSL 上限・5GHz チャネル）の切り分け。
3. **ブラウザ（Chrome / Edge 等）**:
   `browser` / `gpu-process` / `renderer(タブ)` / `renderer(拡張機能)` 別 PrivateMem / WorkingSet、
   一時キャッシュ・GPU シェーダーキャッシュ（`GrShaderCache` / `ShaderCache` / `GraphiteDawnCache` /
   `Code Cache` / `GPUCache` 等）の肥大、メモリセーバー・バックグラウンド常駐・プリロード・不要内蔵機能、
   重量級拡張や広告ブロッカー重複の抽出（軽量代替は公式 URL と手動手順のみ）。
4. **入力遅延・マウス引っかかり・画面カクつき**:
   マウス・キーボード・マイク・無線ドングル・Bluetooth の USB 省電力（`EnhancedPowerManagementEnabled` 等）、
   マウスフック（`WH_MOUSE_LL`）や割り込み常駐（古いマウスユーティリティ・RGB 管理・ゲームオーバーレイ・
   Nahimic 等）のハンドル数リーク・優先度・EcoQoS 誤適用、高 Hz / マルチモニター時のチラつきや MPO（症状ベース）。
5. **スタートアップ・常駐・スケジュールタスク全量棚卸し**:
   `HKCU/HKLM Run`・スタートアップフォルダ・タスクスケジューラ・サードパーティ常駐サービスを
   【維持】/【要確認】/【停止推奨】（削除せず無効化で可逆維持）に仕分け。
6. **ストレージ・仮想メモリ・NTFS 設定**:
   `pagefile.sys` サイズと C ドライブ圧迫度（C: 完全ゼロはクラッシュダンプ維持のため避ける）、
   `fsutil behavior`（`DisableLastAccess` / `MemoryUsage`）、一時ファイル回収可能量。

### Phase 2〜3（Windows）

- 退避先: `%USERPROFILE%\PCOpt-Backup\<YYYYMMDD-HHMMSS>\`
  （`before.json`・レジストリ・電源プラン・設定ファイル＋`Apply-PCOpt.ps1` / `Verify-PCOpt.ps1` / `Rollback-PCOpt.ps1`）。
- 管理者権限（UAC）が必要な変更は箇条書きで明示して 1 本のスクリプトへまとめ、
  ネットワーク変更（特に RSC 等）は悪化時の自動ロールバックを必須とする。
- Phase 3 で Before/After 比較表、即時反映 vs 再起動後反映、`Verify-PCOpt.ps1` コマンド、
  ハード/回線側の天井、ワンコマンド復元手順（`Rollback-PCOpt.ps1`）を報告する。

## Android モード（PC から ADB 実行: `android`）

### 接続ガード（Android）

- 最初に `adb devices -l` で対象端末を確認し、複数端末接続時は必ず `-s <serial>` を確認する。

### Phase 1: 読み取り専用診断（Android 9 項目）

- RAM / ZRAM / Swap / メモリプレッシャー（`dumpsys meminfo`, `/proc/meminfo`）
- CPU 使用率・温度・サーマルスロットリング（`dumpsys thermalservice`, `dumpsys battery`）
- 常駐プロセス・バックグラウンド処理・WakeLock 消費
- リフレッシュレート・アニメーション倍率設定（`settings get`）
- ART コンパイル状態（常用アプリ中心）
- アプリ別キャッシュ・ストレージ使用量
- バッテリー最適化の除外設定（`dumpsys deviceidle whitelist`）
- 長期間使用していないアプリ（`dumpsys usagestats` 等）
- DNS 応答速度・Wi-Fi リンク速度・通信遅延

### 保護条件・Phase 2〜3（Android）

- システム必須機能・決済・通話・SMS・主要通知・PC/スマートホーム連携アプリ
  （Termux・KDE Connect・Home Assistant 等）を維持する。
- Phase 2: `~/pcopt-backup/android-<YYYYMMDD-HHMMSS>/` へ退避し、
  `rollback-android.sh`（`bash -n` 済み）を先に生成してから承認分のみ適用する。
- Phase 3: 同条件で Before/After を比較し、復元コマンドと USB / ワイヤレスデバッグ無効化手順を提示する。

## iOS モード（iPhone / iPad 非脱獄ガイド診断: `ios`）

iOS は OS サンドボックスにより非脱獄での外部コマンド改変ができないため、
**対話型ヒアリング（＋スクショまたは設定画面の数値確認）による原因特定と、標準 UI の安全手順ガイド**で進める。
PC と USB 接続でき、`libimobiledevice`（`ideviceinfo` / `idevicediagnostics` 等）が利用可能な場合のみ、
読み取り専用の補助実測（バッテリー状態・空き容量・クラッシュログ確認）を併用してよい。

### Phase 1: 現状診断（iOS 7 領域）

ユーザーから以下を確認し、推測と事実を分けてボトルネック TOP 5 を特定する。

1. **機種・iOS バージョン・バッテリー健全性**:
   機種名、iOS 版数（大型更新直後の再インデックス中か）、
   `設定 > バッテリー > バッテリーの状態と充電` の最大容量とピークパフォーマンス性能
   （**80% 未満または劣化表示はハード要因の天井として明示**）。
2. **ストレージ逼迫・システムデータ肥大**:
   `設定 > 一般 > iPhoneストレージ` の空き容量・空き率（10〜15% 未満で極端に重くなる）、
   システムデータ・写真・LINE / SNS・Safari キャッシュの肥大状況。
3. **バッテリー・バックグラウンド消費**:
   `設定 > バッテリー`（過去 24 時間 / 過去 10 日間）の消費上位アプリとバックグラウンド稼働時間。
4. **表示・リフレッシュレート・操作感**:
   ProMotion（120Hz）対応機で低電力モードや `アクセシビリティ > 動作 > フレームレートを制限` により
   60Hz 落ちしていないか、透明度を下げる / 視差効果の設定状況。
5. **常駐・同期・位置情報**:
   `Appのバックグラウンド更新`、`位置情報サービス` の「常に許可」アプリ、不要通知、
   iCloud 写真 / バックアップの詰まり。
6. **通信・Wi-Fi・VPN / プロファイル**:
   Wi-Fi 5GHz / 2.4GHz 接続・ルーター速度・DNS、不調な VPN や広告ブロック構成プロファイル、
   Wi-Fi アシスト・5G オート設定（PC 側と同じく回線/ルーター天井も切り分ける）。
7. **発熱・サーマルスロットリング**:
   充電しながらの高負荷利用、放熱を妨げるケース、高輝度＋屋外利用などの発熱要因。

### Phase 2〜3（iOS）

- 提案は **プラン S（ノーリスク即効枠：不要キャッシュ・Safari 履歴整理・再起動・バックグラウンド更新見直し）**、
  **プラン A（効果大・確認要：位置情報「常に許可」整理・不要 VPN/プロファイル解除・アプリ取り除き・写真/iCloud 整理）**、
  **プラン B（ハード/回線側：バッテリー交換・ルーター 5GHz 見直し・機種スペック上限）** に分類する。
- 各項目に **正確な設定画面のパス（`設定 > ...`）、期待効果、副作用、元に戻す手順** を明記して承認を得る。
- 適用後は同じ体感・数値指標（空き容量・バッテリー消費・通信速度・発熱頻度）で Before/After を確認し、
  ソフト最適化の到達点とハード側の限界を整理する。

## Phase 1 共通出力フォーマット（全 OS）

1. **環境サマリー**（機種/OS 構成・デスクトップ/ノート判定・異常警告の有無）
2. **体感に最も効くボトルネック TOP 5**（実測値または確認済み数値つき）
3. **リスク別・最適化プラン一覧**（プラン S / プラン A / プラン B）
4. 各項目に「期待効果 / 副作用リスク / 可逆性 / 再起動要否」を明記し、
   **「どのプラン・項目を実施しますか？」と確認して停止する。**
