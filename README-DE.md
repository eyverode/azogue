<div align="center">
  <img src="assets/icon.png" alt="Azogue" width="96">
  <h1>Azogue</h1>
  <p><strong>Alles beisammen, alles bereit.</strong></p>
  <p>Eine kostenlose Galerie für Windows, die die Bilder aus deinen Ordnern sammelt und stapelweise umwandelt, ohne sie hochzuladen.</p>

  <p>
    <a href="https://github.com/eyverode/azogue/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/azogue?style=flat-square&color=ff7a1a" alt="Neueste Version"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/azogue?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/azogue/">Website</a> ·
    <a href="https://github.com/eyverode/azogue/releases/latest/download/azogue.zip">Herunterladen</a> ·
    <a href="#demo">Film ansehen</a> ·
    <a href="#funktionen">Funktionen</a> ·
    <a href="#installation">Installation</a> ·
    <a href="https://github.com/eyverode/azogue/issues">Issues</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · Deutsch · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Azogue: Alles beisammen, alles bereit. Quecksilbertropfen, in denen sich je ein Foto spiegelt, rollen zu einer einzigen Pfütze zusammen" width="100%">
</p>

## Warum Azogue

Azogue ist ein altes spanisches Wort für Quecksilber: Berühren sich zwei Tropfen, werden sie einer. Deine Bilder liegen verstreut in Downloads, auf dem Desktop und auf einem USB-Stick, und wer ein paar davon in WEBP umwandeln will, landet meist auf einer Website, die sie hochgeladen haben möchte. Azogue zeigt alle deine Ordner in einem Raster. Du wählst aus, wandelst an Ort und Stelle um, und die Originale bleiben, wo sie waren.

| | Azogue | [XnView MP](https://www.xnview.com/en/image-viewer/) | [Eagle](https://eagle.cool/store) | [Adobe Bridge](https://helpx.adobe.com/bridge/get-started.html) |
| --- | --- | --- | --- | --- |
| Preis | **Kostenlos, auch beruflich** | Privat kostenlos; Firmen brauchen eine Lizenz | Einmalzahlung nach 30 Tagen Testphase | Kostenlos |
| Konto | **Keins** | Keins zum Herunterladen | Lizenzschlüssel | Adobe ID |
| Open Source | **Ja** | Nein | Nein | Nein |
| Video-Vorschaubilder | Nein | **Ja** | **Ja** | **Ja** |

<sub>Angaben von den Websites der Hersteller, Dezember 2026. Alle drei können mehr als Azogue. Nur zum Umwandeln: [XnConvert](https://www.xnview.com/en/xnconvert/) beherrscht über 500 Formate, Firmen brauchen eine Lizenz.</sub>

## Inhalt

- [Warum Azogue](#warum-azogue)
- [Funktionen](#funktionen)
- [Demo](#demo)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Bedienung](#bedienung)
- [Aus dem Quellcode bauen](#aus-dem-quellcode-bauen)
- [Hinweise](#hinweise)
- [Mitmachen](#mitmachen)
- [Lizenz](#lizenz)
- [Danksagung](#danksagung)
- [Star History](#star-history)

## Funktionen

**Sammeln**
- Alle deine Ordner in einem Raster, samt Unterordnern. Es bleibt auch bei Tausenden Dateien flüssig.
- Nach Typ, Favoriten und Tags filtern, nach Namen suchen und nach Datum, Name oder Größe sortieren.
- Eine große Ansicht mit Dateidetails, Favoriten, Tags und einer Schaltfläche, die die Datei im Explorer zeigt.

**Umwandeln**
- Beliebig viele Bilder auswählen und auf einmal in JPG, PNG, WEBP, TIFF, BMP, GIF, ICO oder PDF umwandeln.
- Größe behalten, in Breite und Höhe einpassen oder prozentual skalieren. Für JPG und PDF gibt es einen Qualitätsregler.
- Neben jedem Original oder in einem Ordner deiner Wahl speichern. Ist der Name vergeben, entsteht `name (1).ext`: Nichts wird überschrieben.
- Scheitert eine Datei, laufen die anderen weiter. Sie bleibt mit dem Grund ausgewählt, und du wiederholst nur diese eine.

**Deins**
- Kein Konto, keine Verbindung: Azogue geht nie ins Internet.
- Azogue verschiebt deine Dateien nicht, benennt sie nicht um und schreibt nichts hinein. Favoriten und Tags liegen getrennt davon in `%APPDATA%\vitrina\datos.json`.

## Demo

https://github.com/user-attachments/assets/d56acb48-e64b-45e8-868b-792f00a52f0d

<sub>24 Sekunden, auf Englisch. Startet stumm: Ton einschalten. Mit Untertiteln in neun Sprachen auf [der Website](https://eyver.top/azogue/).</sub>

## Screenshots

<table>
  <tr>
    <td colspan="2"><img src="assets/screenshots/convertir-claro-en.png" alt="Beliebig viele Bilder auswählen und auf einmal in JPG, PNG, WEBP, TIFF, BMP, GIF, ICO oder PDF umwandeln." width="100%"><br>Beliebig viele Bilder auswählen und auf einmal in JPG, PNG, WEBP, TIFF, BMP, GIF, ICO oder PDF umwandeln.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/cuadricula-oscuro-en.png" alt="Alle deine Ordner in einem Raster, samt Unterordnern. Es bleibt auch bei Tausenden Dateien flüssig." width="100%"><br>Alle deine Ordner in einem Raster, samt Unterordnern. Es bleibt auch bei Tausenden Dateien flüssig.</td>
    <td width="50%" valign="top"><img src="assets/screenshots/detalle-oscuro-en.png" alt="Eine große Ansicht mit Dateidetails, Favoriten, Tags und einer Schaltfläche, die die Datei im Explorer zeigt." width="100%"><br>Eine große Ansicht mit Dateidetails, Favoriten, Tags und einer Schaltfläche, die die Datei im Explorer zeigt.</td>
  </tr>
</table>

## Installation

1. Lade [`azogue.zip`](https://github.com/eyverode/azogue/releases/latest/download/azogue.zip) aus der neuesten Version herunter und entpacke die Datei.
2. Öffne `azogue.exe`. Es gibt nichts zu installieren.
3. Zieh einen Ordner auf das Fenster.

Windows meldet womöglich einen unbekannten Herausgeber, weil das Programm nicht signiert ist. Mit `SHA256SUMS.txt` aus derselben Version prüfst du den Download.

## Bedienung

| Um… | Mach das |
| --- | --- |
| Einen Ordner hinzufügen | Aufs Fenster ziehen |
| Bilder auswählen | `Ctrl+click`, `Ctrl+A` |
| Die Auswahl umwandeln | `Ctrl+Enter` |
| Einzelne Bilder umwandeln | `Ctrl+O` |
| Nach Namen suchen | `Ctrl+F` |
| In der großen Ansicht als Favorit markieren | `F` |
| Zum vorigen oder nächsten Bild | `←` `→` |

## Aus dem Quellcode bauen

Du brauchst stabiles Rust unter Windows 10 oder 11. Azogue lässt sich auch unter Linux bauen, mit Wayland oder X11. Unter Windows baut und öffnet `start.bat` das Programm.

```sh
git clone https://github.com/eyverode/azogue.git
cd azogue
cargo test --workspace
cargo build --release
```

## Hinweise

- HEIC, AVIF, RAW und SVG werden nicht geöffnet.
- Videos zeigen ein Symbol, kein Einzelbild.
- Umgewandelte Dateien behalten weder Kameradaten (EXIF) noch Farbprofil (ICC). Die Ausrichtung der Fotos bleibt erhalten.
- Von einem animierten GIF wird das erste Bild umgewandelt.
- WEBP wird verlustfrei gespeichert: Es sieht identisch aus, aber ein Foto kann größer sein als sein JPG.
- Die App spricht Englisch und Spanisch.
- Früher hieß sie Vitrina, und seit 2.0 enthält sie den Konverter Muda. Deine Bibliothek liegt weiterhin in `%APPDATA%\vitrina`.

## Mitmachen

Fehlerberichte, Ideen, Korrekturen und Übersetzungen sind willkommen: Fang mit [CONTRIBUTING.md](CONTRIBUTING.md) an. Schwachstellen bitte vertraulich melden, wie in [SECURITY.md](SECURITY.md) beschrieben.

## Lizenz

[MIT](LICENSE) © eyverode

## Danksagung

- Fotos in den Screenshots, im Film und auf der Website, alle CC0, von Wikimedia Commons: Chris Leipelt, Omair Khan, Mark Asthoff, Stas Kulesh, Leonard von Bibra, Sander van Dijk, Felix Russell-Saw, Logan Troxell, Lisa Ung, Marc Liu, Mike Petrucci, Hugo Alfredo Aguilar Jr, Willie Fineberg, Adam DeHaven, Hayden Hunt, Volkan Olmez, Matthew Landers, Breather, My Life Through A Lens.
- Schrift: [Geologica](https://fonts.google.com/specimen/Geologica), unter der SIL Open Font License.
- Fenster und Bildformate: [egui](https://github.com/emilk/egui) und [image](https://github.com/image-rs/image).
- Filmmusik: „Mesmerizing Galaxy“ von [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), gekürzt und mit Stimme und Effekten gemischt. Sprecherstimme mit ElevenLabs erzeugt.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Fazogue&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
 </picture>
</a>
