# 設定リファレンスガイド

2026年12月20日時点の内容です。すべての調整レバーを一か所にまとめました。基本設定、マシン用ファイル、PC用設定を、それぞれの意味と既定値とともに説明します。

## athenaeum.toml（データフォルダ内の基本設定）

| 設定キー | 意味 | 既定値 |
|---|---|---|
| `port` | サーバーがリッスンするポート | `8420` |
| `bind` | リッスンするインターフェース | `0.0.0.0` |
| `data_dir` | データフォルダ（DB、アーカイブ、設定） | `daten` |
| `bibliothek_pfad` | ドキュメントフォルダ階層の主要な場所。変更すると起動時に移行される | `data_dir/bibliothek` |
| `mail_pfad` | メール保管のルート（`<アドレス>/<フォルダ>`）。変更すると移行される | `data_dir/Mails` |
| `watch_dirs` | 自動取り込み有効の監視フォルダ | `["eingang"]` |

### [ocr]

| 設定キー | 意味 | 既定値 |
|---|---|---|
| `tesseract` | バイナリへのパス | `tesseract`（PATH） |
| `sprachen` | 言語認識 | `deu+eng` |

### [ai]（ローカルAI、詳細は ANLEITUNG-KI.md 参照）

| 設定キー | 意味 | 既定値 |
|---|---|---|
| `aktiv` | ローカルの Ollama を使った場合のみ自動タグ付けと要約を行う | `false` |
| `basis_url` | 主要インスタンス（PC） | `http://127.0.0.1:11434` |
| `basis_url_fallback` | 第一のアドレスが応答しない場合の第二のアドレス（例：Pi） | 空 |
| `modell` | 主要インスタンス上のモデル | `llama3.2` |
| `modell_fallback` | フォールバックアドレス上のモデル。空の場合は `modell` と同じ | 空 |
| `kontext_zeichen` | モデルに渡すドキュメントのテキスト量 | `1500` |

### [mail]（運行情報、秘密は意図的に含まない）

| 設定キー | 意味 | 既定値 |
|---|---|---|
| `aktiv` | インポートボタンとバックグラウンドのポーリング | `false` |
| `imap_server`, `port`, `sicher`, `ordner`, `benutzer` | メルボックスの接続情報 | – / `993` / `tls` / `INBOX` / – |
| `abstand_sekunden` | バックグラウンドポーリングの間隔 | – |

パスワードは `ATHENAEUM_MAIL_PASS` または UI のメモリ内プロンプトから取得され、決して RAM の外には出ていきません。

### [[regeln]]（自動ルール）

`schluesselwoerter`（リスト）、`typ`（任意）、`bereiche`（リスト）。空の場合は内蔵の標準ルールが使われます。一度でも項目が入ると、そのリストが標準ルールを完全に置き換えます。

### [scan]（ドライバ不要のスキャン経路）

| 設定キー | 意味 | 既定値 |
|---|---|---|
| `aktiv` | スキャンのエンドポイントと UI ボタン | `false` |
| `gerät` | デバイス URI（例：`escl:http://…`） | – |
| `quelle` | `ADF` または `Flatbed` | – |
| `format` | `pdf`（推奨）または `png` | `pdf` |
| `auflösung` | dpi | – |

## athenaeum-lokal.toml（マシン用ファイル、基本設定より優先される）

アプリおよびサーバーによって書き込まれるファイルで、マシンごとの差異を含みます。

- `imap_konten`：外部メルボックスのリスト（`name`、`server`、`port`、`sicher`、`ordner`、`benutzer`、`passwort`、`aktiv`）。ランナーなしでバックグラウンドから取得します。パスワードは意図的にこの家庭内ネットワーク用のファイルに保存されます。
- `[scan]`、`[backup]`、`[master]`：それぞれ対応するガイド（`ANLEITUNG-SCANNER.md`、`ANLEITUNG-BACKUP.md`、`ANLEITUNG-SICHERHEIT.md`）に従います。

## scripts/backup.toml（スケジューラ用の PC 設定）

`zeit`（HH:mm）、`taeglich`（このマシンを毎日のランナーとして使う）、`bei_anmeldung`、`ziel`（スケジューラからの表示）、`server_url`（ジョブが設定とアーカイブを取得する場所）。変更は `backup-plan.ps1` を一度実行するまで、スケジューラには引き継がれません。

## 設定の基本原則

- バイナリに固定で焼き込むものは何もない。パス、ポート、モデル――すべてここに記述します。
- 秘密情報：メールパスワードは RAM または環境変数を介してのみ。IMAP のパスワードはマシン用ファイルにのみ。バックアップの秘密情報はマスターパスワードの背後に守られて置かれます。
- ライブラリとメールのパス変更は起動時に移行を反映します。手動で並び替える必要はありません。