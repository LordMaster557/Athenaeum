<div align="center">

# 🦉 Athenaeum

**ローカルファーストの文書管理 – あなたのハードウェアに帰り、あなたの文書とともに。**

Built with Rust · Axum · Tauri 2 · SQLite

[![Version](https://img.shields.io/badge/version-1.0.1-d4af6a?style=for-the-badge)](https://github.com/LordMaster557/Athenaeum/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-444444?style=for-the-badge)]()
[![Rust](https://img.shields.io/badge/Rust-stable-ce9178?style=for-the-badge)]()
[![Axum + Tauri](https://img.shields.io/badge/axum%20%2B%20tauri-2-6a5acd?style=for-the-badge)]()
[![License](https://img.shields.io/badge/license-MIT-d4af6a?style=for-the-badge)](LICENSE)
[![Made with love](https://img.shields.io/badge/made%20with-%E2%99%A5-c8102e?style=for-the-badge)]()

[🇬🇧 English](README.md) · [🇩🇪 Deutsch](README.de.md) · [🇨🇳 中文](README.zh.md) · **🇯 日本語**

### ⬇ ダウンロード

[![Download the latest release](https://img.shields.io/badge/%E2%AC%87%20%E3%83%80%E3%82%A6%E3%83%B3%E3%83%AD%E3%83%BC%E3%83%89-Athenaeum%20v1.0.1-d4af6a?style=for-the-badge&logo=github&logoColor=white)](https://github.com/LordMaster557/Athenaeum/releases/latest)

本リリースは4つの部品から成ります：
`Athenaeum-Setup.exe`（7ステップのウィザード、1ページ目で言語選択） · `Athenaeum_v1.0.1_portable.zip`（フォルダーを展開し、`Athenaeum-Start.cmd` をダブルクリック、完了） · `Athenaeum_v1.0.1_Source-Code.zip`（完全なソース） · `Doku\`（4言語ハンドブック）

</div>

---

## Why Athenaeum?（なぜ Athenaeum か）

Windows とウェブにはここ数年文書管理がありました – その多くはあなたの書類を他人のサーバーへ送り、毎月料金を取り、働きながら電話します。ファイルは他人のクラウドへ、検索はベンダーの機械で、文書を“整理する”AI は見えない場所で動きます。その一方で、あなたのライブラリには、本当にあなた自身のものである家がありません。

Athenaeum はその逆：一つのセルフホストフォルダが、すべてをあなたのマシンでオフラインに保ちます – ライブラリ、全文検索（FTS5）、OCR テキスト層、決定論的ルール、そして望むならローカル AI モデル（Ollama）。それは*提案だけ*を確認キューに投げます。メールは自分のメールボックスから（Thunderbird mbox パスワードなし、または設定した IMAP）；スキャンはドライバなしで eSCL 経由；PDF は qpdf で分割・再構築・結合。アカウントなし、テレメトリなし、サブスクリプションなし。一つのフォルダ、ダブルクリック、完了。

そして名前はすべてを語る：*Athenaeum* はラテン語でアテナの図書館 – 我々がこのアプリを造った意味：書記の守護者。シンプル、飾りなし、本質に集中：あなたの文書。

---

## 🎨 見た目

Athenaeum は一つの静かな外観を持ちます – 暗いガラス表面に金のアクセント – そしてインターフェースとドキュメント全体で Deutsch・English・中文・日本語 を話します。柱のフクロウが印であり、ライブラリが棚です。

|  スタート – ライブラリとメールバー  |  アプリとドキュメント、ヘルプ  |
|:---:|:---:|
| ![Start](Screenshots/Athenaeum-Web-GUI.png) | ![App](Screenshots/Athenaeum-App-Dokus.png) |

|  LLM 提案付きアプリ  |  柱のフクロウ  |
|:---:|:---:|
| ![Vorschau](Screenshots/Athenaeum-App-LLMs.png) | ![Icon](Screenshots/Athenaeum-Logo.png) |

インターフェース全体が選ばれた言語に従います – セットアップウィザードは1ページ目で尋ねます。

---

## ✨ 機能

<table>
<tr>
<td width="50%" valign="top">

### 📥 取り込みとメール
- ドラッグ&ドロップまたはファイルダイアログでアップロード、sha256 重複チェック
- ドライバなしスキャナー pull（eSCL/AirScan、ADF またはフラットベット、pdf または png）
- Thunderbird プロファイル（mbox、パスワードなし）または IMAP からメール import
- メールは添付と全文を持つ文書になる；メールボックスごとにメールバー
- アーカイブ、データベース、決定論的ルールがライブラリを整理

### 🔍 検索と閲覧
- ローカル全文検索（FTS5）、抜粋付き
- tesseract による OCR テキスト層（既定 deu+eng）
- ページプレビュー（最初のページを png）、文書ごとの詳細ビュー
- 領域とタイプ、改名、結合、削除
- 検索、提案、履歴はあなたのマシンに残る

</td>
<td width="50%" valign="top">

### 🧠 ルールと任意の AI
- 決定論的キーワードルールを優先、無料で即時
- ローカル Ollama モデルは提案のみを確認キューへ – 自動ではない
- 主ソースと fallback（PC ↔ Pi）は再構築なしで切替可

### 📄 PDF とリンク
- PDF の分割・再構築・結合（qpdf）；結果は自分の文書になる
- 文書間のリンク、手動管理、双方向に有効

### 🛡️ 主権
- マスターパスワード（AES-256-CBC + HMAC-SHA256、encrypt-then-MAC）
- 暗号化バックアップと移行バンドル
- すべて連れて行ける – lock-in なし

### 🌍 言語
- インターフェース：ドイツ語・英語・中国語・日本語 – すべて四つが利用可能
- 本 README：Deutsch · English · 中文 · 日本語

</td>
</tr>
</table>

---

## 📥 インストール

**方法 1 – インストーラー：** `Athenaeum-Setup.exe` を実行。ウィザードは目標フォルダーを尋ね、ツール（tesseract、poppler、qpdf、sane-airscan）を確認し、不足には目に見える winget 補完を提案；サーバー、アプリ、設定、ショートカットをインストールし、任意でサーバーを起動。

**方法 2 – ポータブル：** `Athenaeum_v1.0.1_portable.zip` を展開し、`Athenaeum-Start.cmd` をダブルクリック。初回起動は言語を尋ね、サーバーを最小化して起動しアプリを開く。インストールなし、管理者権限なし – USB メモリで完璧。

**方法 3 – ソースから：** `cargo build --release`、次に `./target/release/athenaeum-server` – http://localhost:8420 で動作。

Athenaeum は self-contained に構築：サーバーは Windows 10/11 x64 と Linux（例えば Raspberry Pi OS）で動き、デスクトップアプリは Windows x64；任意で tesseract/poppler/qpdf/sane-airscan（スキャンと PDF 作業用）。

すべての個人データ（設定、データベース、アーカイブ、cache）はサーバー旁边的 `daten\` フォルダー – フォルダーを動かせばすべて随之して動く。

---

<details>
<summary><b>🛠️ 開発者：ソースからビルド</b></summary>

```
git clone <repo>
cd Athenaeum
cargo build --release
./target/release/athenaeum-server
# http://localhost:8420 で動作
```

- **ターゲット：** Rust workspace（core、server、runner）+ Tauri 2 Windows アプリ；サーバーは単一 binary。
- **ストレージ：** SQLite（FTS5）+ アーカイブフォルダー；ingest 時 sha256 重複チェック。
- **OCR と PDF：** テキスト層に tesseract、分割/再構築/結合に qpdf、プレビューに poppler。
- **スキャン：** eSCL/AirScan via sane-airscan – ドライバなし、vendor ツールなし。
- **秘密：** マスターパスワード核心（PBKDF2-SHA256、AES-256-CBC + HMAC-SHA256、encrypt-then-MAC）。

</details>

---

## 🐞 変ですか？ 教えてください。

Athenaeum に既製 roadmap はありません – アプリは人々が実際に直面することから成長します。何か crash、誤配、または変な感じなら：[issue を開く](https://github.com/LordMaster557/Athenaeum/issues)；ドイツ語と英語の両方を歓迎します。スクリーンショットと再現ステップが大きな助けになります。

機能の希望も同じ場所にいます。

## 📄 ライセンス

Athenaeum は Open Source、[MIT ライセンス](LICENSE) の下：自由な使用、変更、再配布、出典表示付きで。© 2026 Athenaeum。

<div align="center">

**Athenaeum v1.0.1 · made with ♥**

我々の家族の一部 – [Auris](https://github.com/LordMaster557/Auris)、音楽プレイヤー、と [Captor-Sonus](https://github.com/LordMaster557/Captor-Sonus)、YouTube ダウンローダー & sorter もお試しください – そしてあなたが読んでいる README。

</div>