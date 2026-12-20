# ガイド：Raspberry Pi へのインストール

2026 年 12 月 20 日時点。以下に、私たちの所有する RasPi（Pi 5、「Raspi-Guard」）を稼働させる方法を示す；Ubuntu/Debian ベースの機械であれば、どの機材でも同様に動作する。

## 前提条件

- Raspberry Pi OS 64 ビット（Bookworm 以降）；Python は不要。
- ツール：`sudo apt-get install -y poppler-utils tesseract-ocr
  tesseract-ocr-deu sane-airscan qpdf`（プレビュー、OCR、スキャナー、
  PDF ツール）– `libreoffice` はオフィス文書のプレビューにのみ必要。
- Rust：`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`。

## データと設定

1. データフォルダを作成する：`sudo mkdir -p /srv/athenaeum/daten` を実行し、所有権をサービスユーザーに渡す。
2. `athenaeum.toml` をデータフォルダに置く（ベース設定）；マシンごとの差異はアプリ/サーバーが `athenaeum-lokal.toml`（同じフォルダ）に書き込み、これがベース設定に優先する。
3. メール保存先をデータフォルダの外に置きたい場合は `mail_pfad` を設定する；バックアップストリームはどちらの場合でもその保存先も一緒に取り込む。

## ビルドとサービス

```bash
cd Athenaeum
cargo build --release
```

systemd ユニット `athenaeum`（抜粋）：

```ini
[Service]
WorkingDirectory=/srv/athenaeum
ExecStart=/srv/athenaeum/target/release/athenaeum-server
Restart=on-failure
User=<dienst-benutzer>

[Install]
WantedBy=multi-user.target
```

その後 `sudo systemctl daemon-reload` を実行し、`sudo systemctl enable --now
athenaeum` とする。ポート 8420 でアクセスできる（`http://<pi>:8420`）。

## ファイアウォールとネットワーク

ポート 8420 をホームネットワークで開放する（`sudo ufw allow 8420/tcp`）；外部へは中継しない：サーバーはネットワークを信頼するが、公開ゲートウェイは不要。プリンターは同じネットワーク内に置き、ドライバ不要のスキャン経路を用いる（`ANLEITUNG-SCANNER.md`）。

## AI のフォールバックとしての Pi

Ollama は Pi 上では低速なフォールバックとしてのみ動作する；主要な情報源は PC である（`ANLEITUNG-KI.md` 参照）。設定：`[ki] basis_url` を PC の URL に設定し、フォールバック用の URL はここに残す。

## アップデートを適用する

リポジトリを更新し、`cargo build --release` を実行し、`sudo systemctl restart
athenaeum` とする。データフォルダと設定は無傷のまま残る – これこそが肝である：アップデートとデータは別の世界なのだ。