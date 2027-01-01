<div align="center">
  <img src="assets/icon.png" alt="Azogue" width="96">
  <h1>Azogue</h1>
  <p><strong>Gathered and ready.</strong></p>
  <p>A free gallery for Windows that finds the pictures in your folders and converts them in batches, without uploading them.</p>

  <p>
    <a href="https://github.com/eyverode/azogue/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/azogue?style=flat-square&color=ff7a1a" alt="Latest release"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/azogue?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/azogue/">Website</a> ·
    <a href="https://github.com/eyverode/azogue/releases/latest/download/azogue.zip">Download</a> ·
    <a href="#demo">Watch the film</a> ·
    <a href="#features">Features</a> ·
    <a href="#installation">Installation</a> ·
    <a href="https://github.com/eyverode/azogue/issues">Issues</a>
  </p>

  <p><sub>English · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Azogue: Gathered and ready. Drops of mercury, each one reflecting a photo, roll together until they are a single pool" width="100%">
</p>

## Why Azogue

Azogue is an old Spanish word for mercury: two drops of it that touch become one. Your pictures are spread over Downloads, the desktop and a USB drive, and turning a handful of them into WEBP usually means a website that wants them uploaded. Azogue shows all your folders as one grid. You pick what you need and convert it right there, and the originals stay where they were.

| | Azogue | [XnView MP](https://www.xnview.com/en/image-viewer/) | [Eagle](https://eagle.cool/store) | [Adobe Bridge](https://helpx.adobe.com/bridge/get-started.html) |
| --- | --- | --- | --- | --- |
| Price | **Free, also for work** | Free for private use; companies need a license | One payment, after a 30-day trial | Free |
| Account | **None** | None to download | License key | Adobe ID |
| Open source | **Yes** | No | No | No |
| Video thumbnails | No | **Yes** | **Yes** | **Yes** |

<sub>Taken from each product’s own website in December 2026. All three do more than Azogue. For converting only, [XnConvert](https://www.xnview.com/en/xnconvert/) handles more than 500 formats, and companies need a license.</sub>

## Table of contents

- [Why Azogue](#why-azogue)
- [Features](#features)
- [Demo](#demo)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Usage](#usage)
- [Building from source](#building-from-source)
- [Notes](#notes)
- [Contributing](#contributing)
- [License](#license)
- [Acknowledgements](#acknowledgements)
- [Star History](#star-history)

## Features

**Gather**
- All your folders in one grid, subfolders included. It stays smooth with thousands of files.
- Filter by type, favorites and tags, search by name and sort by date, name or size.
- A large view with the file’s details, favorites, tags and a button that shows it in Explorer.

**Convert**
- Pick as many images as you want and turn them into JPG, PNG, WEBP, TIFF, BMP, GIF, ICO or PDF in one go.
- Keep the size, fit it inside a width and a height, or scale it by percent. JPG and PDF have a quality slider.
- Save next to each original or in a folder you choose. If the name is taken, it writes `name (1).ext`: nothing is overwritten.
- If a file fails, the others go on. It stays picked with the reason, and you retry only that one.

**Yours**
- No account and no connection: Azogue never goes online.
- Azogue doesn’t move your files, rename them or write to them. Favorites and tags are kept apart, in `%APPDATA%\vitrina\datos.json`.

## Demo

https://github.com/user-attachments/assets/d56acb48-e64b-45e8-868b-792f00a52f0d

<sub>24 seconds. It starts muted: turn the sound on. With subtitles in nine languages, on [the website](https://eyver.top/azogue/).</sub>

## Screenshots

<table>
  <tr>
    <td colspan="2"><img src="assets/screenshots/convertir-claro-en.png" alt="Pick as many images as you want and turn them into JPG, PNG, WEBP, TIFF, BMP, GIF, ICO or PDF in one go." width="100%"><br>Pick as many images as you want and turn them into JPG, PNG, WEBP, TIFF, BMP, GIF, ICO or PDF in one go.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/cuadricula-oscuro-en.png" alt="All your folders in one grid, subfolders included. It stays smooth with thousands of files." width="100%"><br>All your folders in one grid, subfolders included. It stays smooth with thousands of files.</td>
    <td width="50%" valign="top"><img src="assets/screenshots/detalle-oscuro-en.png" alt="A large view with the file’s details, favorites, tags and a button that shows it in Explorer." width="100%"><br>A large view with the file’s details, favorites, tags and a button that shows it in Explorer.</td>
  </tr>
</table>

## Installation

1. Download [`azogue.zip`](https://github.com/eyverode/azogue/releases/latest/download/azogue.zip) from the latest release and unzip it.
2. Open `azogue.exe`. There is nothing to install.
3. Drop a folder on the window.

Windows may warn that the publisher is unknown, because the program isn’t signed. `SHA256SUMS.txt`, in the same release, lets you check the download.

## Usage

| To… | Do this |
| --- | --- |
| Add a folder | Drop it on the window |
| Pick images | `Ctrl+click`, `Ctrl+A` |
| Convert what you picked | `Ctrl+Enter` |
| Convert loose images | `Ctrl+O` |
| Search by name | `Ctrl+F` |
| Mark a favorite in the large view | `F` |
| Go to the previous or next image | `←` `→` |

## Building from source

You need stable Rust on Windows 10 or 11. It also builds on Linux, with Wayland or X11. On Windows, `start.bat` builds it and opens it.

```sh
git clone https://github.com/eyverode/azogue.git
cd azogue
cargo test --workspace
cargo build --release
```

## Notes

- It doesn’t open HEIC, AVIF, RAW or SVG.
- Videos show an icon, not a frame.
- Converted files don’t keep the camera data (EXIF) or the color profile (ICC). Photos do keep their orientation.
- From an animated GIF, it converts the first frame.
- WEBP comes out lossless: it looks identical, but a photo can weigh more than its JPG.
- The app speaks English and Spanish.
- It used to be called Vitrina, and since 2.0 it includes Muda, the converter. Your library is still in `%APPDATA%\vitrina`.

## Contributing

Bugs, ideas, fixes and translations are welcome: start with [CONTRIBUTING.md](CONTRIBUTING.md). Report vulnerabilities in private, as [SECURITY.md](SECURITY.md) explains.

## License

[MIT](LICENSE) © eyverode

## Acknowledgements

- Photos in the screenshots, the film and the website, all CC0, from Wikimedia Commons: Chris Leipelt, Omair Khan, Mark Asthoff, Stas Kulesh, Leonard von Bibra, Sander van Dijk, Felix Russell-Saw, Logan Troxell, Lisa Ung, Marc Liu, Mike Petrucci, Hugo Alfredo Aguilar Jr, Willie Fineberg, Adam DeHaven, Hayden Hunt, Volkan Olmez, Matthew Landers, Breather, My Life Through A Lens.
- Font: [Geologica](https://fonts.google.com/specimen/Geologica), under the SIL Open Font License.
- Window and image formats: [egui](https://github.com/emilk/egui) and [image](https://github.com/image-rs/image).
- Film music: “Mesmerizing Galaxy” by [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), shortened and mixed with voice and sound effects. Narration made with ElevenLabs.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Fazogue&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
 </picture>
</a>
