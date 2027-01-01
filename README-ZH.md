<div align="center">
  <img src="assets/icon.png" alt="Azogue" width="96">
  <h1>Azogue</h1>
  <p><strong>聚到一处，随时可用。</strong></p>
  <p>一款免费的 Windows 图库：汇集各个文件夹里的图片并批量转换，无需上传。</p>

  <p>
    <a href="https://github.com/eyverode/azogue/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/azogue?style=flat-square&color=ff7a1a" alt="最新版本"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/azogue?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/azogue/">网站</a> ·
    <a href="https://github.com/eyverode/azogue/releases/latest/download/azogue.zip">下载</a> ·
    <a href="#演示">观看影片</a> ·
    <a href="#功能">功能</a> ·
    <a href="#安装">安装</a> ·
    <a href="https://github.com/eyverode/azogue/issues">问题反馈</a>
  </p>

  <p><sub><a href="README.md">English</a> · 简体中文 · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Azogue：聚到一处，随时可用。一颗颗水银珠各自映着一张照片，滚到一起，汇成一汪" width="100%">
</p>

## 为什么选择 Azogue

Azogue 是西班牙语里水银的旧称：两滴一碰，就成了一滴。你的图片散落在“下载”、桌面和 U 盘里，想把其中几张转成 WEBP，往往得上传到某个网站。Azogue 把所有文件夹显示在同一个网格里。选好图片，当场转换，原图留在原处。

| | Azogue | [XnView MP](https://www.xnview.com/en/image-viewer/) | [Eagle](https://eagle.cool/store) | [Adobe Bridge](https://helpx.adobe.com/bridge/get-started.html) |
| --- | --- | --- | --- | --- |
| 价格 | **免费，工作使用也免费** | 个人使用免费；企业需要许可证 | 试用 30 天后一次性付费 | 免费 |
| 账号 | **不需要** | 下载时不需要 | 许可证密钥 | Adobe ID |
| 开源 | **是** | 否 | 否 | 否 |
| 视频缩略图 | 否 | **是** | **是** | **是** |

<sub>数据来自各产品官网，2026 年 12 月。这三款的功能都比 Azogue 多。如果只需要转换，[XnConvert](https://www.xnview.com/en/xnconvert/) 支持 500 多种格式，企业需要许可证。</sub>

## 目录

- [为什么选择 Azogue](#为什么选择-azogue)
- [功能](#功能)
- [演示](#演示)
- [截图](#截图)
- [安装](#安装)
- [使用](#使用)
- [从源码构建](#从源码构建)
- [说明](#说明)
- [参与贡献](#参与贡献)
- [许可证](#许可证)
- [致谢](#致谢)
- [Star History](#star-history)

## 功能

**汇集**
- 所有文件夹显示在一个网格里，包括子文件夹。即使有几千个文件也很流畅。
- 按类型、收藏和标签筛选，按名称搜索，按日期、名称或大小排序。
- 大图视图显示文件详情，可收藏、加标签，还能一键在资源管理器中显示。

**转换**
- 想选多少张就选多少张，一次转成 JPG、PNG、WEBP、TIFF、BMP、GIF、ICO 或 PDF。
- 保持原尺寸、限定在指定宽高之内，或按百分比缩放。JPG 和 PDF 可调节质量。
- 保存在原图旁边或你选的文件夹。如果重名，会写成 `name (1).ext`：不会覆盖任何文件。
- 某个文件失败时，其他文件继续转换。它会保持选中并显示原因，你只需重试这一个。

**属于你**
- 没有账号，也不联网：Azogue 从不访问互联网。
- Azogue 不移动、不重命名你的文件，也不向其中写入内容。收藏和标签单独保存在 `%APPDATA%\vitrina\datos.json`。

## 演示

https://github.com/user-attachments/assets/d56acb48-e64b-45e8-868b-792f00a52f0d

<sub>时长 24 秒，英语配音。默认静音播放，请打开声音。[网站上](https://eyver.top/azogue/)有九种语言的字幕。</sub>

## 截图

<table>
  <tr>
    <td colspan="2"><img src="assets/screenshots/convertir-claro-en.png" alt="想选多少张就选多少张，一次转成 JPG、PNG、WEBP、TIFF、BMP、GIF、ICO 或 PDF。" width="100%"><br>想选多少张就选多少张，一次转成 JPG、PNG、WEBP、TIFF、BMP、GIF、ICO 或 PDF。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/cuadricula-oscuro-en.png" alt="所有文件夹显示在一个网格里，包括子文件夹。即使有几千个文件也很流畅。" width="100%"><br>所有文件夹显示在一个网格里，包括子文件夹。即使有几千个文件也很流畅。</td>
    <td width="50%" valign="top"><img src="assets/screenshots/detalle-oscuro-en.png" alt="大图视图显示文件详情，可收藏、加标签，还能一键在资源管理器中显示。" width="100%"><br>大图视图显示文件详情，可收藏、加标签，还能一键在资源管理器中显示。</td>
  </tr>
</table>

## 安装

1. 从最新版本下载 [`azogue.zip`](https://github.com/eyverode/azogue/releases/latest/download/azogue.zip) 并解压。
2. 打开 `azogue.exe`，无需安装。
3. 把一个文件夹拖到窗口上。

程序没有签名，Windows 可能会提示发布者未知。可用同一版本中的 `SHA256SUMS.txt` 校验下载的文件。

## 使用

| 想要… | 这样做 |
| --- | --- |
| 添加文件夹 | 拖到窗口上 |
| 选择图片 | `Ctrl+click`, `Ctrl+A` |
| 转换选中的图片 | `Ctrl+Enter` |
| 转换零散的图片 | `Ctrl+O` |
| 按名称搜索 | `Ctrl+F` |
| 在大图视图中收藏 | `F` |
| 切换到上一张或下一张 | `←` `→` |

## 从源码构建

需要在 Windows 10 或 11 上安装稳定版 Rust。也可以在 Linux（Wayland 或 X11）上构建。在 Windows 上，`start.bat` 会构建并打开程序。

```sh
git clone https://github.com/eyverode/azogue.git
cd azogue
cargo test --workspace
cargo build --release
```

## 说明

- 不支持 HEIC、AVIF、RAW 和 SVG。
- 视频只显示图标，不显示画面。
- 转换后的文件不保留相机数据（EXIF）和色彩配置文件（ICC），但会保留照片的方向。
- 动态 GIF 只转换第一帧。
- WEBP 为无损格式：看起来完全一样，但照片可能比原来的 JPG 更大。
- 应用界面有英语和西班牙语。
- 它以前叫 Vitrina，从 2.0 起包含了转换工具 Muda。你的图库仍在 `%APPDATA%\vitrina`。

## 参与贡献

欢迎反馈问题、提出想法、提交修复和翻译：请先看 [CONTRIBUTING.md](CONTRIBUTING.md)。安全漏洞请按 [SECURITY.md](SECURITY.md) 的说明私下报告。

## 许可证

[MIT](LICENSE) © eyverode

## 致谢

- 截图、影片和网站中的照片均为 CC0，来自 Wikimedia Commons：Chris Leipelt, Omair Khan, Mark Asthoff, Stas Kulesh, Leonard von Bibra, Sander van Dijk, Felix Russell-Saw, Logan Troxell, Lisa Ung, Marc Liu, Mike Petrucci, Hugo Alfredo Aguilar Jr, Willie Fineberg, Adam DeHaven, Hayden Hunt, Volkan Olmez, Matthew Landers, Breather, My Life Through A Lens。
- 字体：[Geologica](https://fonts.google.com/specimen/Geologica)，采用 SIL Open Font License。
- 窗口与图片格式：[egui](https://github.com/emilk/egui) 和 [image](https://github.com/image-rs/image)。
- 影片音乐：[Kevin MacLeod](https://incompetech.com/music/royalty-free/) 的 “Mesmerizing Galaxy”，[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，经过剪短并与旁白和音效混合。旁白由 ElevenLabs 制作。

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Fazogue&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
 </picture>
</a>
