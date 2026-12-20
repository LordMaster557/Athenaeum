# スキャナーを設定 – ドライバーなし（HP OfficeJet など）

Athenaeum はスキャンを**ネットワーク経由のプル**でスキャナーから取得する（eSCL/AirScan、HTTP ベース）– **メーカードライバはインストールされない**、サーバーにもクライアント PC にも。まさにそのおかげで、その道はのちに Windows アプリでも 1:1 機能する：アプリは同じサーバーボタンを呼び、サーバーがプリンターからプルする。

## 仕組み

- サーバーは `scanimage`（パッケージ `sane-airscan` から）を、`escl:http://<scanner-ip>:<port>` の形のデバイス URI で実行する – これは HTTP 上の eSCL/WS-Scan であり、ドライバの道ではない。
- スキャンはまず**中間置き場**（`daten/scan-zwischenablage`）に着地し、検証されてから初めてアトミックにウォッチフォルダ（`eingang/`）へ置かれる；ingest パイプラインがそこから取り込む（OCR、FTS、提案）。
- マシンが過積載のとき（“Device busy”、例：ADF がまだ使用中）、サーバーは少し待って再試行する；失敗のたび `daten/scan-fehler.log` に一行書く – 当惑時の最初の住所録。

## 前提条件

1. プリンターとサーバーが**同一ネットワーク**（HP OfficeJet Pro 8610 または同等の eSCL 対応機；HP では eSCL/WS-Scan は通常工場出荷時から有効 – 必要ならプリンターのウェブインターフェースのネットワークで確認）。
2. サーバーで：`sudo apt-get install -y sane-airscan` – `scanimage` と eSCL バックエンドを提供する。これだけ。
3. 任意：プリンターの IP を把握しておく（`escl:http://10.27.10.x:…`）。

## 設定（Config）

`athenaeum.toml`（データフォルダ）の、ファイル末尾のセクション：

```toml
[scan]
aktiv = true
gerät = "escl:http://192.0.2.30:80"   # 例；下文で特定
quelle = "ADF"                          # 既定；呼び出しごとに選べる
format = "pdf"                          # pdf（推奨）または png
auflösung = 300
```

その後：`sudo systemctl restart athenaeum`。

**デバイス URI の特定：** サーバーで `scanimage -L` を実行 – 出力されるデバイス行（例 `device \`escl:http://…' said …`）が URI を含む；バッククォートの間の部分を `gerät` に記入する。

## 操作

- **ウェブ GUI：** ボタン「給紙から取得」（ADF）と「ガラスから読み取り」（フラットベット）は `POST /api/scan?quelle=ADF` ないし `?quelle=Flatbed` を呼ぶ；ソースは呼び出しごとに選べ、Config はあくまで既定値。
- **アプリ：** メニュー帯/インターフェースの同じボタン – アプリ自身はドライバもスキャナーライブラリも不要で、サーバーと話す。
- スキャンした文書は通常どおり一覧に現れる：OCR テキスト、提案、領域/タイプ – スキャンのタイトルは AI が自動で設定する。

## トラブルシュート

| 症状 | 最初の確認箇所 |
|---|---|
| 「Scanner ist nicht aktiviert」 | `[scan] aktiv = true` かつサービスを再起動した？ |
| 「Kein Scanner-Gerät konfiguriert」 | `gerät` は設定した？ URI は `scanimage -L` から？ |
| 「scanimage startet nicht」 | パッケージ `sane-airscan` はインストールした？ |
| 「Device busy」 | ADF/ガラスが使用中か印刷ジョブがアクティブ – リトライが効く；ログ：`daten/scan-fehler.log` |
| スキャンが出ない | 中間置き場を確認、次にサービスの ingest ジャンルを確認 |

## なぜドライバなし？

ドライバはクライアントの保守負担：マシンごと、OS バージョンごと、プリンターファームウェアごと。eSCL はネットワークプロトコル：サーバーがプリンターと話し、各クライアントがサーバーと話す。ここでのプロジェクトは基本の約束を保つ – **すべてローカル、保守少、見知らぬ手にもポータブル**。