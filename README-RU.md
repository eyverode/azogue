<div align="center">
  <img src="assets/icon.png" alt="Azogue" width="96">
  <h1>Azogue</h1>
  <p><strong>Всё вместе и готово.</strong></p>
  <p>Бесплатная галерея для Windows: собирает изображения из ваших папок и конвертирует их пачками, никуда не загружая.</p>

  <p>
    <a href="https://github.com/eyverode/azogue/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/azogue?style=flat-square&color=ff7a1a" alt="Последняя версия"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/azogue?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/azogue/">Сайт</a> ·
    <a href="https://github.com/eyverode/azogue/releases/latest/download/azogue.zip">Скачать</a> ·
    <a href="#демо">Смотреть фильм</a> ·
    <a href="#возможности">Возможности</a> ·
    <a href="#установка">Установка</a> ·
    <a href="https://github.com/eyverode/azogue/issues">Issues</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · Русский</sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Azogue: всё вместе и готово. Капли ртути, в каждой из которых отражается фотография, скатываются в одну лужицу" width="100%">
</p>

## Почему Azogue

Azogue — старинное испанское название ртути: стоит двум каплям соприкоснуться, и они становятся одной. Ваши изображения разбросаны по «Загрузкам», рабочему столу и флешке, а чтобы перевести несколько штук в WEBP, обычно приходится загружать их на чей-то сайт. Azogue показывает все папки одной сеткой. Вы выбираете нужное и конвертируете на месте, а оригиналы остаются там, где были.

| | Azogue | [XnView MP](https://www.xnview.com/en/image-viewer/) | [Eagle](https://eagle.cool/store) | [Adobe Bridge](https://helpx.adobe.com/bridge/get-started.html) |
| --- | --- | --- | --- | --- |
| Цена | **Бесплатно, в том числе для работы** | Бесплатно для личного использования; компаниям нужна лицензия | Разовая оплата после 30 дней пробного периода | Бесплатно |
| Учётная запись | **Не нужна** | Для скачивания не нужна | Лицензионный ключ | Adobe ID |
| Открытый код | **Да** | Нет | Нет | Нет |
| Миниатюры видео | Нет | **Да** | **Да** | **Да** |

<sub>По данным сайтов самих продуктов, декабрь 2026 года. Все три умеют больше, чем Azogue. Если нужно только конвертировать, [XnConvert](https://www.xnview.com/en/xnconvert/) поддерживает более 500 форматов, компаниям нужна лицензия.</sub>

## Содержание

- [Почему Azogue](#почему-azogue)
- [Возможности](#возможности)
- [Демо](#демо)
- [Скриншоты](#скриншоты)
- [Установка](#установка)
- [Использование](#использование)
- [Сборка из исходного кода](#сборка-из-исходного-кода)
- [Примечания](#примечания)
- [Участие](#участие)
- [Лицензия](#лицензия)
- [Благодарности](#благодарности)
- [Star History](#star-history)

## Возможности

**Собрать**
- Все папки одной сеткой, вместе с вложенными. Она остаётся плавной и с тысячами файлов.
- Фильтр по типу, избранному и меткам, поиск по имени, сортировка по дате, имени или размеру.
- Крупный просмотр со сведениями о файле, избранным, метками и кнопкой, которая показывает файл в Проводнике.

**Конвертировать**
- Выберите сколько угодно изображений и переведите их разом в JPG, PNG, WEBP, TIFF, BMP, GIF, ICO или PDF.
- Сохраните размер, впишите в заданные ширину и высоту или измените в процентах. Для JPG и PDF есть регулятор качества.
- Сохраняйте рядом с оригиналом или в выбранную папку. Если имя занято, появится `имя (1).ext`: ничего не перезаписывается.
- Если один файл не удался, остальные продолжают. Он остаётся выбранным с указанием причины, и повторить можно только его.

**Ваше**
- Ни учётной записи, ни соединения: Azogue никогда не выходит в интернет.
- Azogue не перемещает ваши файлы, не переименовывает и ничего в них не пишет. Избранное и метки хранятся отдельно, в `%APPDATA%\vitrina\datos.json`.

## Демо

https://github.com/user-attachments/assets/d56acb48-e64b-45e8-868b-792f00a52f0d

<sub>24 секунды, на английском. Видео начинается без звука: включите его. С субтитрами на девяти языках — на [сайте](https://eyver.top/azogue/).</sub>

## Скриншоты

<table>
  <tr>
    <td colspan="2"><img src="assets/screenshots/convertir-claro-en.png" alt="Выберите сколько угодно изображений и переведите их разом в JPG, PNG, WEBP, TIFF, BMP, GIF, ICO или PDF." width="100%"><br>Выберите сколько угодно изображений и переведите их разом в JPG, PNG, WEBP, TIFF, BMP, GIF, ICO или PDF.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/cuadricula-oscuro-en.png" alt="Все папки одной сеткой, вместе с вложенными. Она остаётся плавной и с тысячами файлов." width="100%"><br>Все папки одной сеткой, вместе с вложенными. Она остаётся плавной и с тысячами файлов.</td>
    <td width="50%" valign="top"><img src="assets/screenshots/detalle-oscuro-en.png" alt="Крупный просмотр со сведениями о файле, избранным, метками и кнопкой, которая показывает файл в Проводнике." width="100%"><br>Крупный просмотр со сведениями о файле, избранным, метками и кнопкой, которая показывает файл в Проводнике.</td>
  </tr>
</table>

## Установка

1. Скачайте [`azogue.zip`](https://github.com/eyverode/azogue/releases/latest/download/azogue.zip) из последней версии и распакуйте.
2. Откройте `azogue.exe`. Устанавливать ничего не нужно.
3. Перетащите папку в окно.

Windows может предупредить о неизвестном издателе: программа не подписана. Проверить загрузку поможет `SHA256SUMS.txt` из той же версии.

## Использование

| Чтобы… | Сделайте так |
| --- | --- |
| Добавить папку | Перетащите её в окно |
| Выбрать изображения | `Ctrl+click`, `Ctrl+A` |
| Конвертировать выбранное | `Ctrl+Enter` |
| Конвертировать отдельные изображения | `Ctrl+O` |
| Искать по имени | `Ctrl+F` |
| Добавить в избранное в крупном просмотре | `F` |
| Перейти к предыдущему или следующему изображению | `←` `→` |

## Сборка из исходного кода

Нужен стабильный Rust в Windows 10 или 11. Программа собирается и в Linux, с Wayland или X11. В Windows `start.bat` соберёт её и откроет.

```sh
git clone https://github.com/eyverode/azogue.git
cd azogue
cargo test --workspace
cargo build --release
```

## Примечания

- Не открывает HEIC, AVIF, RAW и SVG.
- У видео показан значок, а не кадр.
- В готовых файлах не сохраняются данные камеры (EXIF) и цветовой профиль (ICC). Ориентация фотографий сохраняется.
- Из анимированного GIF берётся первый кадр.
- WEBP сохраняется без потерь: выглядит так же, но фотография может весить больше своего JPG.
- Программа говорит по-английски и по-испански.
- Раньше она называлась Vitrina, а с версии 2.0 включает конвертер Muda. Библиотека по-прежнему лежит в `%APPDATA%\vitrina`.

## Участие

Сообщения об ошибках, идеи, исправления и переводы приветствуются: начните с [CONTRIBUTING.md](CONTRIBUTING.md). Об уязвимостях пишите конфиденциально, как описано в [SECURITY.md](SECURITY.md).

## Лицензия

[MIT](LICENSE) © eyverode

## Благодарности

- Фотографии на скриншотах, в фильме и на сайте, все CC0, с Wikimedia Commons: Chris Leipelt, Omair Khan, Mark Asthoff, Stas Kulesh, Leonard von Bibra, Sander van Dijk, Felix Russell-Saw, Logan Troxell, Lisa Ung, Marc Liu, Mike Petrucci, Hugo Alfredo Aguilar Jr, Willie Fineberg, Adam DeHaven, Hayden Hunt, Volkan Olmez, Matthew Landers, Breather, My Life Through A Lens.
- Шрифт: [Geologica](https://fonts.google.com/specimen/Geologica), лицензия SIL Open Font License.
- Окно и форматы изображений: [egui](https://github.com/emilk/egui) и [image](https://github.com/image-rs/image).
- Музыка фильма: “Mesmerizing Galaxy”, [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), сокращена и сведена с голосом и эффектами. Закадровый голос создан в ElevenLabs.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Fazogue&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
 </picture>
</a>
