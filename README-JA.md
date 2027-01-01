<div align="center">
  <img src="assets/icon.png" alt="Azogue" width="96">
  <h1>Azogue</h1>
  <p><strong>集まって、すぐ使える。</strong></p>
  <p>フォルダーの画像をまとめて表示し、アップロードせずに一括変換できる、無料の Windows 用ギャラリーです。</p>

  <p>
    <a href="https://github.com/eyverode/azogue/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/azogue?style=flat-square&color=ff7a1a" alt="最新版"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/azogue?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/azogue/">ウェブサイト</a> ·
    <a href="https://github.com/eyverode/azogue/releases/latest/download/azogue.zip">ダウンロード</a> ·
    <a href="#デモ">映像を見る</a> ·
    <a href="#機能">機能</a> ·
    <a href="#インストール">インストール</a> ·
    <a href="https://github.com/eyverode/azogue/issues">Issues</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · 日本語 · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Azogue：集まって、すぐ使える。写真を一枚ずつ映した水銀のしずくが転がり、ひとつの水たまりになる" width="100%">
</p>

## Azogue を選ぶ理由

Azogue はスペイン語で水銀を指す古い言葉です。二つのしずくは、触れ合うと一つになります。画像は「ダウンロード」やデスクトップ、USB メモリに散らばり、数枚を WEBP にしたいだけでも、たいていはどこかのサイトにアップロードすることになります。Azogue はすべてのフォルダーを一つのグリッドに表示します。必要な画像を選んでその場で変換でき、元の画像は元の場所に残ります。

| | Azogue | [XnView MP](https://www.xnview.com/en/image-viewer/) | [Eagle](https://eagle.cool/store) | [Adobe Bridge](https://helpx.adobe.com/bridge/get-started.html) |
| --- | --- | --- | --- | --- |
| 価格 | **無料（仕事でも）** | 個人利用は無料、企業はライセンスが必要 | 30日間の試用後、買い切り | 無料 |
| アカウント | **不要** | ダウンロードには不要 | ライセンスキー | Adobe ID |
| オープンソース | **はい** | いいえ | いいえ | いいえ |
| 動画のサムネイル | いいえ | **はい** | **はい** | **はい** |

<sub>各製品の公式サイトの情報（2026年12月）。三つとも Azogue より多機能です。変換だけなら、[XnConvert](https://www.xnview.com/en/xnconvert/) は500以上の形式に対応しています（企業はライセンスが必要）。</sub>

## 目次

- [Azogue を選ぶ理由](#azogue-を選ぶ理由)
- [機能](#機能)
- [デモ](#デモ)
- [スクリーンショット](#スクリーンショット)
- [インストール](#インストール)
- [使い方](#使い方)
- [ソースからビルド](#ソースからビルド)
- [補足](#補足)
- [貢献](#貢献)
- [ライセンス](#ライセンス)
- [謝辞](#謝辞)
- [Star History](#star-history)

## 機能

**集める**
- すべてのフォルダーを、サブフォルダーも含めて一つのグリッドに。数千ファイルでもなめらかです。
- 種類、お気に入り、タグで絞り込み、名前で検索し、日付、名前、サイズで並べ替えられます。
- 大きな表示では、ファイルの詳細、お気に入り、タグに加え、エクスプローラーで表示するボタンもあります。

**変換する**
- 好きなだけ画像を選び、JPG、PNG、WEBP、TIFF、BMP、GIF、ICO、PDF に一度に変換できます。
- 元のサイズのまま、幅と高さに収める、または割合で縮小。JPG と PDF は画質を調整できます。
- 元の画像の隣か、選んだフォルダーに保存します。同じ名前があれば `name (1).ext` と書き、何も上書きしません。
- 一つ失敗しても、残りは続きます。失敗したものは理由とともに選択されたまま残り、それだけをやり直せます。

**あなたのもの**
- アカウントも接続も不要。Azogue がインターネットにつながることはありません。
- Azogue はファイルを移動せず、名前も変えず、何も書き込みません。お気に入りとタグは別に `%APPDATA%\vitrina\datos.json` に保存されます。

## デモ

https://github.com/user-attachments/assets/d56acb48-e64b-45e8-868b-792f00a52f0d

<sub>24秒、英語音声。最初は消音なので、音を出してご覧ください。9言語の字幕付きは[ウェブサイト](https://eyver.top/azogue/)で見られます。</sub>

## スクリーンショット

<table>
  <tr>
    <td colspan="2"><img src="assets/screenshots/convertir-claro-en.png" alt="好きなだけ画像を選び、JPG、PNG、WEBP、TIFF、BMP、GIF、ICO、PDF に一度に変換できます。" width="100%"><br>好きなだけ画像を選び、JPG、PNG、WEBP、TIFF、BMP、GIF、ICO、PDF に一度に変換できます。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/cuadricula-oscuro-en.png" alt="すべてのフォルダーを、サブフォルダーも含めて一つのグリッドに。数千ファイルでもなめらかです。" width="100%"><br>すべてのフォルダーを、サブフォルダーも含めて一つのグリッドに。数千ファイルでもなめらかです。</td>
    <td width="50%" valign="top"><img src="assets/screenshots/detalle-oscuro-en.png" alt="大きな表示では、ファイルの詳細、お気に入り、タグに加え、エクスプローラーで表示するボタンもあります。" width="100%"><br>大きな表示では、ファイルの詳細、お気に入り、タグに加え、エクスプローラーで表示するボタンもあります。</td>
  </tr>
</table>

## インストール

1. 最新版から [`azogue.zip`](https://github.com/eyverode/azogue/releases/latest/download/azogue.zip) をダウンロードして展開します。
2. `azogue.exe` を開きます。インストールは不要です。
3. フォルダーをウィンドウにドロップします。

署名のないプログラムなので、Windows が発行元不明と警告することがあります。同じリリースの `SHA256SUMS.txt` でダウンロードを確認できます。

## 使い方

| したいこと | 操作 |
| --- | --- |
| フォルダーを追加する | ウィンドウにドロップする |
| 画像を選ぶ | `Ctrl+click`, `Ctrl+A` |
| 選んだ画像を変換する | `Ctrl+Enter` |
| 個別の画像を変換する | `Ctrl+O` |
| 名前で検索する | `Ctrl+F` |
| 大きな表示でお気に入りにする | `F` |
| 前後の画像に移る | `←` `→` |

## ソースからビルド

Windows 10 または 11 で安定版の Rust が必要です。Linux（Wayland または X11）でもビルドできます。Windows では `start.bat` がビルドして起動します。

```sh
git clone https://github.com/eyverode/azogue.git
cd azogue
cargo test --workspace
cargo build --release
```

## 補足

- HEIC、AVIF、RAW、SVG は開けません。
- 動画はコマではなくアイコンで表示されます。
- 変換後のファイルには、カメラ情報（EXIF）とカラープロファイル（ICC）は残りません。写真の向きは保たれます。
- アニメーション GIF は最初のコマだけを変換します。
- WEBP は可逆圧縮です。見た目は同じですが、写真では元の JPG より大きくなることがあります。
- アプリの表示は英語とスペイン語です。
- 以前の名前は Vitrina で、2.0 からは変換ツール Muda も含みます。ライブラリは今も `%APPDATA%\vitrina` にあります。

## 貢献

不具合の報告、アイデア、修正、翻訳を歓迎します。まず [CONTRIBUTING.md](CONTRIBUTING.md) をご覧ください。脆弱性は [SECURITY.md](SECURITY.md) の説明に従って非公開で報告してください。

## ライセンス

[MIT](LICENSE) © eyverode

## 謝辞

- スクリーンショット、映像、ウェブサイトの写真はすべて CC0、Wikimedia Commons より：Chris Leipelt, Omair Khan, Mark Asthoff, Stas Kulesh, Leonard von Bibra, Sander van Dijk, Felix Russell-Saw, Logan Troxell, Lisa Ung, Marc Liu, Mike Petrucci, Hugo Alfredo Aguilar Jr, Willie Fineberg, Adam DeHaven, Hayden Hunt, Volkan Olmez, Matthew Landers, Breather, My Life Through A Lens。
- フォント：[Geologica](https://fonts.google.com/specimen/Geologica)（SIL Open Font License）。
- ウィンドウと画像形式：[egui](https://github.com/emilk/egui) と [image](https://github.com/image-rs/image)。
- 映像の音楽：[Kevin MacLeod](https://incompetech.com/music/royalty-free/) の「Mesmerizing Galaxy」、[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)。短く編集し、声と効果音を重ねました。ナレーションは ElevenLabs で作成しました。

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Fazogue&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
 </picture>
</a>
