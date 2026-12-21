---
type: Reference
title: "環境・GUI アプリ・シェルの詳細手順"
description: "sudo/kiri、Flatpak user スコープ、クロスプラットフォーム、GUI 検証とメニュー配置"
tags:
  - environment
  - gui
  - kubuntu
---

## ユーザー環境

- PC: Kubuntu（Linux）をメイン開発環境とし、実機動作検証にも対応する。
- スマートフォン: Android（Edge / Violentmonkey）と iOS（PWA）に対応する。
- 回線・キャリア等の固有情報は記載しない。
- 開発ツール: [mise](https://mise.jdx.dev/) を想定。
- Windows向け手順ではなく、Linux/Kubuntu向けの手順を提供する。

## 権限昇格とコンテナランタイム

- `sudo` はパスキー／顔認証による**対話承認**で利用できる。権限が必要な操作ではユーザーに承認を促す形で通常の `sudo` を実行する。`sudo -n` は使わず、失敗から「sudo は使えない」と断定しない。
- コンテナ操作はまず `kiri`（`/usr/bin/kiri`、Rust 製の Docker 互換 CLI）を確認する。Docker CLI も導入済みだが、セッションによって `docker` グループが反映されず
  `permission denied` になることがある。その場合は再ログイン、`newgrp docker`、または上記の対話 `sudo` を使う。
- `kiri daemon --help` は終了せずハングすることがあるため、ヘルプ確認では `timeout` を付ける。
- 2026-11-22 時点で `kubectl` / `kind` / `k3d` は `~/.local/bin` に導入済み。バージョンは変わり得るため、必要なら `kubectl version --client`、`kind
  version`、`k3d version` で確認する。

## Flatpak のユーザースコープ

- `flatpak install --user` では依存解決にユーザースコープのリモートだけが使われる。system スコープに `flathub` があっても参照されず、`error: ... requires the
  runtime org.kde.Platform/x86_64/6.10 which was not found` のように失敗する。
- 対処: 先に `flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo`
  を実行し、アプリ固有のリモートも `--user` で追加する。
- 実例: 2026-11-24 の Ladybird α（2026.47.7）インストールで再現し、上記で解消した（root 権限不要で導入可能）。

## クロスプラットフォーム対応方針

- **Kubuntu（Linux）**: メイン開発環境とし、実機動作検証にも対応する。
- **Android**: アプリ版とPWAの両方に対応する。
- **iOS**: アプリ版は提供せず、PWAに対応する。
- **Windows**: 評価版Windowsで動作検証する。
- **macOS**: 実機動作検証は行わない。

## ブラウザ対応対象

- Webフロントエンド、ユーザースクリプト、拡張機能等でブラウザ対応を検討・実装・検証する場合、対象ブラウザは Chrome・Edge・Brave・Firefox・Safari を基本とする。

## シェルとコマンド提示

- 対話シェルとスクリプトは bash を使う。ユーザーに提示するコマンド例は bash で動作する構文にする（Nushell/zsh/fish固有の構文を提示しない）。
- スクリプトは `#!/usr/bin/env bash` と `set -euo pipefail` を基本とする。
- `$(...)`、`&&`、`if ...; then ...; fi`、`for ...; do ...; done`、ヒアドキュメント（`<<'EOF'`）を使う。
- 環境変数は `export VAR=value`、終了コードは `$?` で扱う。配列は `arr=(a b c)`、連想配列は `declare -A`。
- 外部コマンドに `^` を付けない。パイプとリダイレクトはPOSIX準拠で書く。
- 提示前に `bash -n`、`shellcheck`、`shfmt -d` で検証する。構造化データは `jq`/`yq`/`jc` で扱い、シェル内でJSONを手組みしない。
- ユーザーに実行してもらう確認コマンドは1つのコードブロックにまとめ、コピー&ペーストで順に実行できる形にする。各コマンドの前に `echo` で見出しを付け、実行環境（Kubuntu /
  リモートホスト等）を直前に明記する。確認と修正が混在する場合は「確認 → 修正 → 再確認」の順に同じブロック内へ並べる。

## 実行環境での自己確認

- エージェントが実行できる確認は、ユーザーに依頼せず自分で行う。対象はコマンドの実行結果、終了コード、ファイルやディレクトリの存在、バージョン、設定値、環境変数、プロセスの有無、ネットワーク到達性など。
- ユーザーへ依頼するのは、エージェントから実行できない操作に限る。物理的な操作、画面やUIの目視確認、権限昇格が必要な操作、アクセス権限を持たないホストや実機での操作、対話的な認証入力、秘密情報の入力。
- 実行が拒否された場合や環境制約で確認できない場合のみ、理由と確認手順を示してユーザーへ依頼する。結果を推測で補わない。
- 確認結果は Runtime Proof として扱い、過去のログや記憶より優先する。
- GUIアプリの動作確認は、ユーザーに委ねずエージェント自身で検証する。Xwayland(X11)アプリは `xwininfo -root -tree` / `xprop`、Waylandネイティブは `kdotool`
  等で確認する。取得できない場合は理由を添えてユーザーに確認を依頼する。

## 設定ファイルと個人プロファイル

- 設定ファイルを書き換える前に `ls -l` でシンボリックリンクを確認し、リンク先を退避する。
  `cp` はリンクを辿って実体を上書きするため、リンク自体の存在を見落とすと設定を失う。
- 構造化された設定（JSON / JSONC / YAML）を書き換えたら、**書き込み前にパース検証**する。
  壊れた設定は MCP や指示の読み込みを落とし、機能全体を止める。
  検証は実際のローダ（`dsh --profile <name> --dump-config`、`opencode mcp list`）で行う。
- 個人の文脈は `~/.agents/profile/` にある（`identity.md` と `preferences.md` を起点に読む）。
  無ければ読まない。内容はローカル専用で、リポジトリには含めない。

## Wayland ネイティブ GUI の操作と検証（KDE Plasma）

- ウィンドウ制御は `kdotool`（v0.3.0: `search` / `windowactivate` / `getactivewindow` / `getwindowgeometry` / `kwinscript`）。key /
  click コマンドは非対応で、入力は `ydotool` を使う。
- 入力は `ydotool`（uinput 仮想デバイス）。`/dev/uinput` は root:input 0660。導入は通常の `sudo apt-get install ydotool` → `sudo usermod -aG
  input <user>` → `ydotoold --socket-perm 0666` の起動。
  0666 ソケットは任意ローカルユーザーが入力注入できるため、恒久運用では 0600 と所有者／グループへ戻す。
- キーは `ydotool key -d 50 106:1 106:0`（右）／`105:1 105:0`（左）のように `<keycode>:<1|0>` で down/up を対で送る。-d
  はイベント間隔であり同期プリミティブではない。
- `ydotool mousemove` は相対移動。`kdotool getmouselocation` で現在位置を確認しながら目的座標へ合わせる。
- `windowactivate` に `--sync` は無い。活性化後 `kdotool getactivewindow` が対象 UUID と一致するまで待ち、不一致なら入力を送らない。
- 撮影は `spectacle -a -b -n -o <path>`、文字検出は `tesseract <image> stdout -l eng+jpn`。OCR 単独で原因を断定せず画像も確認する。
- Tauri の `cli-options-server.json` は dev/build セッションが生きている間だけ存在する。欠落時は注入前に fail-closed で中止しセッションを再起動する。Wayland の
  `cx.activate(true)` は no-op なのでフォーカスは `kdotool` で別途確認する。
- GPUI（`gpui-pre-platform`）は `wayland` / `x11` feature が無いと headless になり、`open_window` が成功しても KWin に現れない。feature 明示と
  `compositor_name` の確認を先に行う。

## GUIアプリのビルド成果物をアプリケーションメニューへ配置

- `cargo build --release` だけではバイナリが `target/release/` に生成されるだけで、KDE
  のアプリケーションメニューには登録されない。ビルド後に成果物を使える状態にするには、リポジトリが用意しているローカルインストールスクリプトを実行する。
- GPUI Task Manager の場合は `bash scripts/install-local.sh` を使う。これは root 不要で、`cargo build --release` →
  `~/.local/bin/gpui-task-manager` → `~/.local/share/applications/gpui-task-manager.desktop` →
  `~/.local/share/icons/hicolor/` へのアイコン配置 → `update-desktop-database` / `kbuildsycoca6`
  によるメニューキャッシュ更新を一括で行う。再ビルド後も同じコマンドを再実行すれば、バイナリとメニューが最新化される。既存バイナリを再利用する場合は `--skip-build` を付ける。
- 配布用 Debian パッケージは `packaging/linux/build-deb.sh` が作成する。こちらは `/usr/bin` と `/usr/share/applications`
  配下へインストールされるため、開発中の反復には `scripts/install-local.sh`、配布には `.deb` を使い分ける。
- エージェントがビルド成果物を「使える状態にした」と報告する前に、ランチャーエントリが実際に存在すること（`desktop-file-validate` と `kbuildsycoca6` 後のメニュー確認）を Runtime Proof
  として確認する。

## Edge/Chromium 拡張機能のPWA化（タスクバー独立表示）

- 拡張機能（`extension://` や `chrome-extension://`）を `--app` で起動する際、KDE
  Plasma等のタスクバーでEdge本体とグループ化されるのを防ぐには、実際のウィンドウクラス（`WM_CLASS`）に `.desktop` の `StartupWMClass` を一致させる。
- 拡張機能のクラス名は単なるIDではなく `[拡張機能ID]__index.html`（アンダースコア2つでメインファイルを連結）などになるため、
  実際のウィンドウ情報を調査してから `StartupWMClass` を指定する。

## GUI アプリの実動作ドッグフーディング規約（Web / Tauri / モバイル / ネイティブ共通）

単体テストや単一デスクトップ幅（`1280×900`）の E2E だけでは、実画面・実入力時の
GUI 不具合（レスポンシブ CSS 崩れ、スクロールコンテナ切替による先頭ジャンプ、
固定ボタンの本文重なり、タップ誤爆、表示切替の視覚的ノーオペ、非対応環境への
デスクトップ専用エラー露出）を取りこぼす。GUI を持つ全アプリは以下を標準ゲートとする。

### 1. マルチビューポート＋入力種別マトリクス（Web / Tauri / モバイル必須）

- デスクトップ幅（`1280×900`・ポインタ入力）だけで完了扱いしない。Web / Tauri /
  モバイル対応アプリは **モバイル幅（`390×844`、`mobile: true`・タッチ有効）** でも
  実ブラウザ検証（Chromium CDP / Playwright 等）を実行する。
- モバイルとデスクトップでスクロールコンテナ（`window` vs 内部コンテナ）や
  `@media` 切替挙動が食い違わないことを実描画で確認する。

### 2. DOM 属性ではなく「実描画座標・実挙動」を検証する

- **非対応 UI・エラー露出ゼロ**: モバイルやブラウザ単独環境でデスクトップ専用
  ツールバー（常時 `disabled` ボタンや「未接続」「取得できませんでした」等）が
  露出せず、横はみ出し（`scrollWidth <= innerWidth`）がゼロであることを検証する。
- **表示切替の実レイアウト変化**: カード／リスト切替や折りたたみ等のトグル操作は
  `aria-pressed` や `data-*` 属性の変化だけで合格にせず、**`getBoundingClientRect()`
  による実際の高さ・列数・配置変化**をアサートする。
- **スクロール・タップ安定性**: 本文を途中までスクロールした状態でタップ操作を行い、
  意図せず先頭（`scrollTop = 0` / `scrollY = 0`）へ戻らないこと、およびモーダルや
  集中モードが誤爆しないことを確認する。
- **固定要素の非重なり**: 固定・追従 UI（集中モード終了ボタン、FAB、sticky ヘッダー等）
  の矩形が本文先頭や主要操作要素と交差していないことを `getBoundingClientRect()` で確認する。
- **全画面・全ボタン操作＋エラーゼロ**: 主要画面と全ボタンを一通り操作し、
  コンソールエラー・未処理 Promise 拒否・IPC 失敗がゼロであることを確認する。

### 3. ネイティブ GUI（GPUI / デスクトップ）の 2 段階検証

- **Stage 1（ヘッドレス）**: バイナリ整合性（サイズ・SHA-256）、CLI 契約
  （`--version` / `--help` / 不正引数）、設定・永続化整合性、`cargo test --locked`、
  短時間起動スモーク（クラッシュなし）。
- **Stage 2（実画面目視）**: 実デスクトップ（Wayland では `spectacle -b -n -a -o <path>` 等）
  で起動・撮影し、画像確認ツールで実データ（共有時は `--redact`）の切捨て・重なり・
  コントラスト・文字サイズを目視確認し、起動した子プロセス PID のみ後始末する。

### 4. 継続デバッグと CI 回帰固定

- UI 変更バッチ・リリースごとに主要画面のスクリーンショット目視確認を回す。
- 実機・目視で発見した GUI 不具合は口頭修正で終わらせず、**必ずマルチビューポート
  自動検証（CI ゲート）へ回帰テストとして固定**する。
