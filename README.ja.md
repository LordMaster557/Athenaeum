<p align="center">
  <img src="crates/athenaeum-server/ui/icon.png" alt="Athenaeum" width="96">
</p>

<h1 align="center">Athenaeum</h1>
<p align="center"><em>アテナの図書館 – 書記の守護者。</em><br>
ローカルファーストの文書管理：すべてあなたのハードウェアのまま。</p>

<p align="center">
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.md">English</a> ·
  <a href="README.zh.md">中文</a> ·
  <a href="README.ja.md"><strong>日本語</strong></a>
</p>

---

Athenaeum は個人ユーザーと小規模オフィス向けのセルフホスト文書管理です。文書、メール、
スキャンはあなたのライブラリへ – OCR、全文検索、ルール、任意のローカル AI モデルは
あなたのハードウェアで動きます。**クラウドなし、テレメトリなし、サブスクリプションなし。**

## Athenaeum がすぐれる点

| | Athenaeum | クラウド文書管理 |
|---|---|---|
| データの場所 | あなたのサーバーまたは PC – 外に出ない | ベンダーのサーバー、多くの場合海外 |
| コスト | 一度きり、MIT ライセンス | 席ごとの月額サブスク |
| テレメトリ | なし（構造上） | 利用データ、多くの場合共有 |
| 検索と OCR | ローカル（tesseract + FTS）、ルール優先 | ベンダー側、オフラインでは制限 |
| AI | 任意のローカルモデル（Ollama）；提案のみ | ベンダーのクラウドモデル、自動操作も |
| メール | 自分のメールボックス（Thunderbird mbox または IMAP） | アカウントアクセスを伴う接続サービス |
| 退出 | 移行バンドル + 暗号化バックアップ、常にあなたのもの | エクスポートの壁、ロックイン形式 |

## 機能

- **取り込みと整理** – アップロード、ドライバなしスキャナー pull（eSCL）、メール import；
  アーカイブ、データベース、決定論的ルールがライブラリを整理。
- **検索と閲覧** – ローカル全文検索（FTS）、OCR テキスト層、ページプレビュー、
  文書ごとの詳細ビュー。
- **ルールと任意 AI** – キーワードルールを優先；Ollama モデルは確認キューの提案のみ、
  自動ではない。
- **PDF ツール** – 分割・再構築・結合（qpdf）；結果は自分の文書になる。
- **主権** – マスターパスワード、暗号化バックアップ、移行バンドル。
- **4 言語** – インターフェース、ドキュメント、インストーラー：ドイツ語・英語・中国語・日本語。

## 入手

- **Windows セットアップ（ウィザード）：** `Athenaeum-Setup.exe` – 7 ステップ、1 ページ目で
  言語選択、ツールチェックと visible な winget 補完、ライブログ。
- **ポータブル：** `Athenaeum_v1.0.0_portable.zip` を展開し `Athenaeum-Start.cmd` を
  ダブルクリック – 初回起動の言語選択付き。
- **ドキュメント：** `Doku/Doku-Check.pdf`（全言語は `Doku/Language/`）。

## ライセンス

MIT – `LICENSE` 参照。成果物のチェックサム：`RELEASE-NOTES_v1.0.0.md`。