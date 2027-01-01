<div align="center">
  <img src="assets/icon.png" alt="Azogue" width="96">
  <h1>Azogue</h1>
  <p><strong>모이면, 바로 준비 끝.</strong></p>
  <p>폴더에 있는 이미지를 모아 보여 주고, 업로드하지 않고 한꺼번에 변환하는 무료 Windows 갤러리입니다.</p>

  <p>
    <a href="https://github.com/eyverode/azogue/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/azogue?style=flat-square&color=ff7a1a" alt="최신 버전"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/azogue?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/azogue/">웹사이트</a> ·
    <a href="https://github.com/eyverode/azogue/releases/latest/download/azogue.zip">다운로드</a> ·
    <a href="#데모">영상 보기</a> ·
    <a href="#기능">기능</a> ·
    <a href="#설치">설치</a> ·
    <a href="https://github.com/eyverode/azogue/issues">이슈</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · 한국어 · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Azogue: 모이면, 바로 준비 끝. 사진을 한 장씩 비추는 수은 방울들이 굴러와 하나의 웅덩이가 된다" width="100%">
</p>

## 왜 Azogue인가

Azogue는 수은을 뜻하는 옛 스페인어입니다. 두 방울이 닿으면 하나가 됩니다. 이미지는 다운로드 폴더와 바탕 화면, USB 드라이브에 흩어져 있고, 몇 장만 WEBP로 바꾸려 해도 대개 어떤 사이트에 업로드해야 합니다. Azogue는 모든 폴더를 하나의 그리드로 보여 줍니다. 필요한 것을 골라 그 자리에서 변환하고, 원본은 있던 곳에 그대로 남습니다.

| | Azogue | [XnView MP](https://www.xnview.com/en/image-viewer/) | [Eagle](https://eagle.cool/store) | [Adobe Bridge](https://helpx.adobe.com/bridge/get-started.html) |
| --- | --- | --- | --- | --- |
| 가격 | **무료, 업무용도 무료** | 개인 사용은 무료, 기업은 라이선스 필요 | 30일 체험 후 한 번 결제 | 무료 |
| 계정 | **필요 없음** | 다운로드에는 필요 없음 | 라이선스 키 | Adobe ID |
| 오픈 소스 | **예** | 아니요 | 아니요 | 아니요 |
| 동영상 미리보기 | 아니요 | **예** | **예** | **예** |

<sub>각 제품의 공식 웹사이트 기준, 2026년 12월. 세 제품 모두 Azogue보다 기능이 많습니다. 변환만 필요하다면 [XnConvert](https://www.xnview.com/en/xnconvert/)가 500개가 넘는 형식을 지원하며, 기업은 라이선스가 필요합니다.</sub>

## 목차

- [왜 Azogue인가](#왜-azogue인가)
- [기능](#기능)
- [데모](#데모)
- [스크린샷](#스크린샷)
- [설치](#설치)
- [사용법](#사용법)
- [소스에서 빌드](#소스에서-빌드)
- [참고](#참고)
- [기여](#기여)
- [라이선스](#라이선스)
- [감사의 말](#감사의-말)
- [Star History](#star-history)

## 기능

**모으기**
- 하위 폴더까지 모든 폴더를 하나의 그리드로 봅니다. 파일이 수천 개여도 부드럽습니다.
- 종류, 즐겨찾기, 태그로 거르고 이름으로 검색하며 날짜, 이름, 크기로 정렬합니다.
- 크게 보기에서는 파일 정보와 즐겨찾기, 태그, 탐색기에서 보기 버튼을 쓸 수 있습니다.

**변환하기**
- 원하는 만큼 이미지를 골라 JPG, PNG, WEBP, TIFF, BMP, GIF, ICO, PDF로 한 번에 바꿉니다.
- 크기를 유지하거나, 너비와 높이에 맞추거나, 비율로 줄입니다. JPG와 PDF는 품질을 조절할 수 있습니다.
- 원본 옆이나 원하는 폴더에 저장합니다. 이름이 이미 있으면 `name (1).ext`로 씁니다. 아무것도 덮어쓰지 않습니다.
- 파일 하나가 실패해도 나머지는 계속됩니다. 실패한 파일은 이유와 함께 선택된 채 남고, 그것만 다시 시도하면 됩니다.

**내 것으로**
- 계정도 연결도 없습니다. Azogue는 인터넷에 접속하지 않습니다.
- Azogue는 파일을 옮기거나 이름을 바꾸거나 파일에 무언가를 쓰지 않습니다. 즐겨찾기와 태그는 따로 `%APPDATA%\vitrina\datos.json`에 저장됩니다.

## 데모

https://github.com/user-attachments/assets/d56acb48-e64b-45e8-868b-792f00a52f0d

<sub>24초, 영어 음성. 처음에는 음소거 상태이니 소리를 켜세요. 9개 언어 자막은 [웹사이트](https://eyver.top/azogue/)에서 볼 수 있습니다.</sub>

## 스크린샷

<table>
  <tr>
    <td colspan="2"><img src="assets/screenshots/convertir-claro-en.png" alt="원하는 만큼 이미지를 골라 JPG, PNG, WEBP, TIFF, BMP, GIF, ICO, PDF로 한 번에 바꿉니다." width="100%"><br>원하는 만큼 이미지를 골라 JPG, PNG, WEBP, TIFF, BMP, GIF, ICO, PDF로 한 번에 바꿉니다.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/cuadricula-oscuro-en.png" alt="하위 폴더까지 모든 폴더를 하나의 그리드로 봅니다. 파일이 수천 개여도 부드럽습니다." width="100%"><br>하위 폴더까지 모든 폴더를 하나의 그리드로 봅니다. 파일이 수천 개여도 부드럽습니다.</td>
    <td width="50%" valign="top"><img src="assets/screenshots/detalle-oscuro-en.png" alt="크게 보기에서는 파일 정보와 즐겨찾기, 태그, 탐색기에서 보기 버튼을 쓸 수 있습니다." width="100%"><br>크게 보기에서는 파일 정보와 즐겨찾기, 태그, 탐색기에서 보기 버튼을 쓸 수 있습니다.</td>
  </tr>
</table>

## 설치

1. 최신 버전에서 [`azogue.zip`](https://github.com/eyverode/azogue/releases/latest/download/azogue.zip) 파일을 내려받아 압축을 풉니다.
2. `azogue.exe`를 엽니다. 설치할 것은 없습니다.
3. 폴더를 창에 끌어다 놓습니다.

서명되지 않은 프로그램이라 Windows가 알 수 없는 게시자라고 경고할 수 있습니다. 같은 릴리스의 `SHA256SUMS.txt`로 내려받은 파일을 확인할 수 있습니다.

## 사용법

| 하고 싶은 일 | 이렇게 하세요 |
| --- | --- |
| 폴더 추가 | 창에 끌어다 놓기 |
| 이미지 선택 | `Ctrl+click`, `Ctrl+A` |
| 선택한 이미지 변환 | `Ctrl+Enter` |
| 낱개 이미지 변환 | `Ctrl+O` |
| 이름으로 검색 | `Ctrl+F` |
| 크게 보기에서 즐겨찾기 표시 | `F` |
| 이전 또는 다음 이미지로 이동 | `←` `→` |

## 소스에서 빌드

Windows 10 또는 11에서 안정 버전 Rust가 필요합니다. Linux(Wayland 또는 X11)에서도 빌드됩니다. Windows에서는 `start.bat`가 빌드하고 실행합니다.

```sh
git clone https://github.com/eyverode/azogue.git
cd azogue
cargo test --workspace
cargo build --release
```

## 참고

- HEIC, AVIF, RAW, SVG는 열지 못합니다.
- 동영상은 장면이 아니라 아이콘으로 표시됩니다.
- 변환된 파일에는 카메라 정보(EXIF)와 색상 프로필(ICC)이 남지 않습니다. 사진의 방향은 유지됩니다.
- 움직이는 GIF는 첫 프레임만 변환합니다.
- WEBP는 무손실로 저장됩니다. 보기에는 똑같지만 사진은 원래 JPG보다 클 수 있습니다.
- 앱은 영어와 스페인어를 지원합니다.
- 예전 이름은 Vitrina이며, 2.0부터 변환기 Muda를 포함합니다. 라이브러리는 그대로 `%APPDATA%\vitrina`에 있습니다.

## 기여

버그 제보, 아이디어, 수정, 번역을 환영합니다. [CONTRIBUTING.md](CONTRIBUTING.md)부터 읽어 주세요. 취약점은 [SECURITY.md](SECURITY.md)의 안내대로 비공개로 알려 주세요.

## 라이선스

[MIT](LICENSE) © eyverode

## 감사의 말

- 스크린샷, 영상, 웹사이트의 사진은 모두 CC0이며 Wikimedia Commons에서 가져왔습니다: Chris Leipelt, Omair Khan, Mark Asthoff, Stas Kulesh, Leonard von Bibra, Sander van Dijk, Felix Russell-Saw, Logan Troxell, Lisa Ung, Marc Liu, Mike Petrucci, Hugo Alfredo Aguilar Jr, Willie Fineberg, Adam DeHaven, Hayden Hunt, Volkan Olmez, Matthew Landers, Breather, My Life Through A Lens.
- 글꼴: [Geologica](https://fonts.google.com/specimen/Geologica), SIL Open Font License.
- 창과 이미지 형식: [egui](https://github.com/emilk/egui), [image](https://github.com/image-rs/image).
- 영상 음악: [Kevin MacLeod](https://incompetech.com/music/royalty-free/)의 “Mesmerizing Galaxy”, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). 길이를 줄이고 음성 및 효과음과 섞었습니다. 내레이션은 ElevenLabs로 만들었습니다.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Fazogue&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
 </picture>
</a>
