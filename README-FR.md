<div align="center">
  <img src="assets/icon.png" alt="Azogue" width="96">
  <h1>Azogue</h1>
  <p><strong>Tout se rassemble, tout est prêt.</strong></p>
  <p>Une galerie gratuite pour Windows qui réunit les images de vos dossiers et les convertit par lots, sans les envoyer nulle part.</p>

  <p>
    <a href="https://github.com/eyverode/azogue/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/azogue?style=flat-square&color=ff7a1a" alt="Dernière version"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/azogue?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/azogue/">Site web</a> ·
    <a href="https://github.com/eyverode/azogue/releases/latest/download/azogue.zip">Télécharger</a> ·
    <a href="#démo">Voir le film</a> ·
    <a href="#fonctionnalités">Fonctionnalités</a> ·
    <a href="#installation">Installation</a> ·
    <a href="https://github.com/eyverode/azogue/issues">Tickets</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · français · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Azogue : tout se rassemble, tout est prêt. Des gouttes de mercure, chacune avec le reflet d’une photo, roulent jusqu’à ne former qu’une seule flaque" width="100%">
</p>

## Pourquoi Azogue

Azogue est l’ancien nom espagnol du mercure : deux gouttes qui se touchent n’en font plus qu’une. Vos images sont éparpillées entre Téléchargements, le bureau et une clé USB, et en passer quelques-unes en WEBP finit souvent sur un site qui demande de les envoyer. Azogue montre tous vos dossiers dans une seule grille. Vous choisissez, vous convertissez sur place, et les originaux restent où ils étaient.

| | Azogue | [XnView MP](https://www.xnview.com/en/image-viewer/) | [Eagle](https://eagle.cool/store) | [Adobe Bridge](https://helpx.adobe.com/bridge/get-started.html) |
| --- | --- | --- | --- | --- |
| Prix | **Gratuit, au travail aussi** | Gratuit en usage privé ; licence pour les entreprises | Paiement unique, après 30 jours d’essai | Gratuit |
| Compte | **Aucun** | Aucun pour télécharger | Clé de licence | Adobe ID |
| Code source ouvert | **Oui** | Non | Non | Non |
| Miniatures vidéo | Non | **Oui** | **Oui** | **Oui** |

<sub>D’après le site de chaque produit, décembre 2026. Tous les trois font plus de choses qu’Azogue. Pour convertir uniquement, [XnConvert](https://www.xnview.com/en/xnconvert/) gère plus de 500 formats, avec une licence pour les entreprises.</sub>

## Sommaire

- [Pourquoi Azogue](#pourquoi-azogue)
- [Fonctionnalités](#fonctionnalités)
- [Démo](#démo)
- [Captures d’écran](#captures-décran)
- [Installation](#installation)
- [Utilisation](#utilisation)
- [Compiler depuis les sources](#compiler-depuis-les-sources)
- [Remarques](#remarques)
- [Contribuer](#contribuer)
- [Licence](#licence)
- [Remerciements](#remerciements)
- [Star History](#star-history)

## Fonctionnalités

**Rassembler**
- Tous vos dossiers dans une grille, sous-dossiers compris. Elle reste fluide avec des milliers de fichiers.
- Filtrez par type, favoris et étiquettes, cherchez par nom et triez par date, nom ou taille.
- Une grande vue avec les détails du fichier, les favoris, les étiquettes et un bouton qui l’affiche dans l’Explorateur.

**Convertir**
- Choisissez autant d’images que vous voulez et passez-les d’un coup en JPG, PNG, WEBP, TIFF, BMP, GIF, ICO ou PDF.
- Gardez la taille, ajustez-la à une largeur et une hauteur, ou réduisez-la en pourcentage. JPG et PDF ont un réglage de qualité.
- Enregistrez à côté de chaque original ou dans le dossier de votre choix. Si le nom est pris, Azogue écrit `nom (1).ext` : rien n’est écrasé.
- Si un fichier échoue, les autres continuent. Il reste sélectionné, avec la raison, et vous ne relancez que lui.

**À vous**
- Ni compte ni connexion : Azogue ne va jamais sur Internet.
- Azogue ne déplace pas vos fichiers, ne les renomme pas et n’écrit rien dedans. Favoris et étiquettes sont gardés à part, dans `%APPDATA%\vitrina\datos.json`.

## Démo

https://github.com/user-attachments/assets/d56acb48-e64b-45e8-868b-792f00a52f0d

<sub>24 secondes, en anglais. La vidéo démarre sans le son : activez-le. Avec des sous-titres en neuf langues sur [le site](https://eyver.top/azogue/).</sub>

## Captures d’écran

<table>
  <tr>
    <td colspan="2"><img src="assets/screenshots/convertir-claro-en.png" alt="Choisissez autant d’images que vous voulez et passez-les d’un coup en JPG, PNG, WEBP, TIFF, BMP, GIF, ICO ou PDF." width="100%"><br>Choisissez autant d’images que vous voulez et passez-les d’un coup en JPG, PNG, WEBP, TIFF, BMP, GIF, ICO ou PDF.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/cuadricula-oscuro-en.png" alt="Tous vos dossiers dans une grille, sous-dossiers compris. Elle reste fluide avec des milliers de fichiers." width="100%"><br>Tous vos dossiers dans une grille, sous-dossiers compris. Elle reste fluide avec des milliers de fichiers.</td>
    <td width="50%" valign="top"><img src="assets/screenshots/detalle-oscuro-en.png" alt="Une grande vue avec les détails du fichier, les favoris, les étiquettes et un bouton qui l’affiche dans l’Explorateur." width="100%"><br>Une grande vue avec les détails du fichier, les favoris, les étiquettes et un bouton qui l’affiche dans l’Explorateur.</td>
  </tr>
</table>

## Installation

1. Téléchargez [`azogue.zip`](https://github.com/eyverode/azogue/releases/latest/download/azogue.zip) depuis la dernière version et décompressez-le.
2. Ouvrez `azogue.exe`. Il n’y a rien à installer.
3. Déposez un dossier sur la fenêtre.

Windows peut signaler un éditeur inconnu, car le programme n’est pas signé. `SHA256SUMS.txt`, dans la même version, permet de vérifier le téléchargement.

## Utilisation

| Pour… | Faites ceci |
| --- | --- |
| Ajouter un dossier | Déposez-le sur la fenêtre |
| Choisir des images | `Ctrl+click`, `Ctrl+A` |
| Convertir la sélection | `Ctrl+Enter` |
| Convertir des images isolées | `Ctrl+O` |
| Chercher par nom | `Ctrl+F` |
| Marquer un favori dans la grande vue | `F` |
| Passer à l’image précédente ou suivante | `←` `→` |

## Compiler depuis les sources

Il faut Rust stable sous Windows 10 ou 11. Azogue se compile aussi sous Linux, avec Wayland ou X11. Sous Windows, `start.bat` le compile et l’ouvre.

```sh
git clone https://github.com/eyverode/azogue.git
cd azogue
cargo test --workspace
cargo build --release
```

## Remarques

- Azogue n’ouvre pas les fichiers HEIC, AVIF, RAW ou SVG.
- Les vidéos affichent une icône, pas une image.
- Les fichiers convertis ne gardent ni les données de l’appareil (EXIF) ni le profil de couleur (ICC). Les photos gardent leur orientation.
- D’un GIF animé, seule la première image est convertie.
- Le WEBP est sans perte : l’image est identique, mais une photo peut peser plus que son JPG.
- L’application est en anglais et en espagnol.
- Elle s’appelait Vitrina et, depuis la 2.0, elle inclut Muda, le convertisseur. Votre bibliothèque est toujours dans `%APPDATA%\vitrina`.

## Contribuer

Bugs, idées, corrections et traductions sont les bienvenus : commencez par [CONTRIBUTING.md](CONTRIBUTING.md). Signalez les vulnérabilités en privé, comme l’explique [SECURITY.md](SECURITY.md).

## Licence

[MIT](LICENSE) © eyverode

## Remerciements

- Photos des captures, du film et du site, toutes CC0, de Wikimedia Commons : Chris Leipelt, Omair Khan, Mark Asthoff, Stas Kulesh, Leonard von Bibra, Sander van Dijk, Felix Russell-Saw, Logan Troxell, Lisa Ung, Marc Liu, Mike Petrucci, Hugo Alfredo Aguilar Jr, Willie Fineberg, Adam DeHaven, Hayden Hunt, Volkan Olmez, Matthew Landers, Breather, My Life Through A Lens.
- Police : [Geologica](https://fonts.google.com/specimen/Geologica), sous licence SIL Open Font License.
- Fenêtre et formats d’image : [egui](https://github.com/emilk/egui) et [image](https://github.com/image-rs/image).
- Musique du film : « Mesmerizing Galaxy » de [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), raccourcie et mixée avec voix et effets. Narration réalisée avec ElevenLabs.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Fazogue&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
 </picture>
</a>
