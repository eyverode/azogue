<div align="center">
  <img src="assets/icon.png" alt="Azogue" width="96">
  <h1>Azogue</h1>
  <p><strong>Todo se junta y sale listo.</strong></p>
  <p>Una galería gratis para Windows que reúne las imágenes de tus carpetas y las convierte por lotes, sin subirlas a ningún sitio.</p>

  <p>
    <a href="https://github.com/eyverode/azogue/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/azogue?style=flat-square&color=ff7a1a" alt="Última versión"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/azogue?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/azogue/">Web</a> ·
    <a href="https://github.com/eyverode/azogue/releases/latest/download/azogue.zip">Descargar</a> ·
    <a href="#demo">Ver la película</a> ·
    <a href="#funciones">Funciones</a> ·
    <a href="#instalación">Instalación</a> ·
    <a href="https://github.com/eyverode/azogue/issues">Incidencias</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · Español · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Azogue: todo se junta y sale listo. Gotas de mercurio, cada una con el reflejo de una foto, ruedan hasta ser un solo charco" width="100%">
</p>

## Por qué Azogue

Azogue es el nombre antiguo del mercurio: si dos gotas se tocan, son una. Tus imágenes están repartidas entre Descargas, el escritorio y una memoria USB, y pasar unas cuantas a WEBP suele acabar en una web que te pide subirlas. Azogue enseña todas tus carpetas en una sola cuadrícula. Eliges las que quieras, las conviertes ahí mismo y los originales se quedan donde estaban.

| | Azogue | [XnView MP](https://www.xnview.com/en/image-viewer/) | [Eagle](https://eagle.cool/store) | [Adobe Bridge](https://helpx.adobe.com/bridge/get-started.html) |
| --- | --- | --- | --- | --- |
| Precio | **Gratis, también para trabajar** | Gratis para uso privado; las empresas necesitan licencia | Un pago, tras 30 días de prueba | Gratis |
| Cuenta | **Ninguna** | Ninguna para descargarlo | Clave de licencia | Adobe ID |
| Código abierto | **Sí** | No | No | No |
| Miniaturas de video | No | **Sí** | **Sí** | **Sí** |

<sub>Datos de la web de cada producto, diciembre de 2026. Los tres hacen más cosas que Azogue. Si solo quieres convertir, [XnConvert](https://www.xnview.com/en/xnconvert/) maneja más de 500 formatos y las empresas necesitan licencia.</sub>

## Contenido

- [Por qué Azogue](#por-qué-azogue)
- [Funciones](#funciones)
- [Demo](#demo)
- [Capturas](#capturas)
- [Instalación](#instalación)
- [Uso](#uso)
- [Compilar desde el código](#compilar-desde-el-código)
- [Notas](#notas)
- [Contribuir](#contribuir)
- [Licencia](#licencia)
- [Agradecimientos](#agradecimientos)
- [Star History](#star-history)

## Funciones

**Juntar**
- Todas tus carpetas en una cuadrícula, subcarpetas incluidas. Va fluida con miles de archivos.
- Filtra por tipo, favoritas y etiquetas, busca por nombre y ordena por fecha, nombre o tamaño.
- Vista grande con los datos del archivo, favoritas, etiquetas y un botón que lo enseña en el Explorador.

**Convertir**
- Elige las imágenes que quieras y pásalas de una vez a JPG, PNG, WEBP, TIFF, BMP, GIF, ICO o PDF.
- Conserva el tamaño, ajústalo a un ancho y un alto o redúcelo por porcentaje. JPG y PDF tienen control de calidad.
- Guarda junto a cada original o en la carpeta que digas. Si el nombre ya existe, escribe `nombre (1).ext`: no se sobrescribe nada.
- Si un archivo falla, los demás siguen. Ese queda elegido, con el motivo, y reintentas solo ese.

**Tuyo**
- Sin cuenta y sin conexión: Azogue nunca se conecta a internet.
- Azogue no mueve tus archivos, no les cambia el nombre y no escribe en ellos. Las favoritas y las etiquetas se guardan aparte, en `%APPDATA%\vitrina\datos.json`.

## Demo

https://github.com/user-attachments/assets/d56acb48-e64b-45e8-868b-792f00a52f0d

<sub>24 segundos, en inglés. Empieza sin sonido: actívalo. Con subtítulos en nueve idiomas, en [la web](https://eyver.top/azogue/).</sub>

## Capturas

<table>
  <tr>
    <td colspan="2"><img src="assets/screenshots/convertir-claro-en.png" alt="Elige las imágenes que quieras y pásalas de una vez a JPG, PNG, WEBP, TIFF, BMP, GIF, ICO o PDF." width="100%"><br>Elige las imágenes que quieras y pásalas de una vez a JPG, PNG, WEBP, TIFF, BMP, GIF, ICO o PDF.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/cuadricula-oscuro-en.png" alt="Todas tus carpetas en una cuadrícula, subcarpetas incluidas. Va fluida con miles de archivos." width="100%"><br>Todas tus carpetas en una cuadrícula, subcarpetas incluidas. Va fluida con miles de archivos.</td>
    <td width="50%" valign="top"><img src="assets/screenshots/detalle-oscuro-en.png" alt="Vista grande con los datos del archivo, favoritas, etiquetas y un botón que lo enseña en el Explorador." width="100%"><br>Vista grande con los datos del archivo, favoritas, etiquetas y un botón que lo enseña en el Explorador.</td>
  </tr>
</table>

## Instalación

1. Descarga [`azogue.zip`](https://github.com/eyverode/azogue/releases/latest/download/azogue.zip) de la última versión y descomprímelo.
2. Abre `azogue.exe`. No hay nada que instalar.
3. Suelta una carpeta en la ventana.

Windows puede avisar de que el editor es desconocido, porque el programa no está firmado. Con `SHA256SUMS.txt`, en la misma versión, compruebas la descarga.

## Uso

| Para… | Haz esto |
| --- | --- |
| Añadir una carpeta | Suéltala en la ventana |
| Elegir imágenes | `Ctrl+click`, `Ctrl+A` |
| Convertir lo elegido | `Ctrl+Enter` |
| Convertir imágenes sueltas | `Ctrl+O` |
| Buscar por nombre | `Ctrl+F` |
| Marcar una favorita en la vista grande | `F` |
| Ir a la imagen anterior o siguiente | `←` `→` |

## Compilar desde el código

Necesitas Rust estable en Windows 10 u 11. También compila en Linux, con Wayland o X11. En Windows, `start.bat` la compila y la abre.

```sh
git clone https://github.com/eyverode/azogue.git
cd azogue
cargo test --workspace
cargo build --release
```

## Notas

- No abre HEIC, AVIF, RAW ni SVG.
- Los videos salen con un icono, no con un fotograma.
- Lo convertido no conserva los datos de la cámara (EXIF) ni el perfil de color (ICC). Las fotos sí conservan su orientación.
- De un GIF animado convierte el primer fotograma.
- El WEBP sale sin pérdida: se ve idéntico, pero una foto puede pesar más que su JPG.
- La app habla español e inglés.
- Antes se llamaba Vitrina y desde la 2.0 incluye Muda, el conversor. Tu biblioteca sigue en `%APPDATA%\vitrina`.

## Contribuir

Se agradecen fallos, ideas, arreglos y traducciones: empieza por [CONTRIBUTING.md](CONTRIBUTING.md). Las vulnerabilidades, en privado, como explica [SECURITY.md](SECURITY.md).

## Licencia

[MIT](LICENSE) © eyverode

## Agradecimientos

- Fotos de las capturas, la película y la web, todas CC0, de Wikimedia Commons: Chris Leipelt, Omair Khan, Mark Asthoff, Stas Kulesh, Leonard von Bibra, Sander van Dijk, Felix Russell-Saw, Logan Troxell, Lisa Ung, Marc Liu, Mike Petrucci, Hugo Alfredo Aguilar Jr, Willie Fineberg, Adam DeHaven, Hayden Hunt, Volkan Olmez, Matthew Landers, Breather, My Life Through A Lens.
- Letra: [Geologica](https://fonts.google.com/specimen/Geologica), con licencia SIL Open Font License.
- Ventana y formatos de imagen: [egui](https://github.com/emilk/egui) e [image](https://github.com/image-rs/image).
- Música de la película: «Mesmerizing Galaxy», de [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), recortada y mezclada con voz y efectos. Narración hecha con ElevenLabs.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Fazogue&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
 </picture>
</a>
