<div align="center">
  <img src="assets/icon.png" alt="Azogue" width="96">
  <h1>Azogue</h1>
  <p><strong>Tudo se junta e sai pronto.</strong></p>
  <p>Uma galeria gratuita para Windows que reúne as imagens das suas pastas e as converte em lote, sem enviá-las a lugar nenhum.</p>

  <p>
    <a href="https://github.com/eyverode/azogue/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/azogue?style=flat-square&color=ff7a1a" alt="Última versão"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/azogue?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/azogue/">Site</a> ·
    <a href="https://github.com/eyverode/azogue/releases/latest/download/azogue.zip">Baixar</a> ·
    <a href="#demonstração">Ver o filme</a> ·
    <a href="#recursos">Recursos</a> ·
    <a href="#instalação">Instalação</a> ·
    <a href="https://github.com/eyverode/azogue/issues">Issues</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · Português · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Azogue: tudo se junta e sai pronto. Gotas de mercúrio, cada uma com o reflexo de uma foto, rolam até virar uma só poça" width="100%">
</p>

## Por que Azogue

Azogue é o nome antigo do mercúrio em espanhol: duas gotas que se tocam viram uma. Suas imagens estão espalhadas entre Downloads, a área de trabalho e um pen drive, e passar algumas para WEBP costuma acabar em um site que pede para enviá-las. O Azogue mostra todas as suas pastas em uma só grade. Você escolhe, converte ali mesmo e os originais ficam onde estavam.

| | Azogue | [XnView MP](https://www.xnview.com/en/image-viewer/) | [Eagle](https://eagle.cool/store) | [Adobe Bridge](https://helpx.adobe.com/bridge/get-started.html) |
| --- | --- | --- | --- | --- |
| Preço | **Grátis, também para trabalhar** | Grátis para uso privado; empresas precisam de licença | Pagamento único, após 30 dias de teste | Grátis |
| Conta | **Nenhuma** | Nenhuma para baixar | Chave de licença | Adobe ID |
| Código aberto | **Sim** | Não | Não | Não |
| Miniaturas de vídeo | Não | **Sim** | **Sim** | **Sim** |

<sub>Dados do site de cada produto, dezembro de 2026. Os três fazem mais coisas que o Azogue. Só para converter, o [XnConvert](https://www.xnview.com/en/xnconvert/) lida com mais de 500 formatos, e empresas precisam de licença.</sub>

## Índice

- [Por que Azogue](#por-que-azogue)
- [Recursos](#recursos)
- [Demonstração](#demonstração)
- [Capturas de tela](#capturas-de-tela)
- [Instalação](#instalação)
- [Uso](#uso)
- [Compilar a partir do código](#compilar-a-partir-do-código)
- [Observações](#observações)
- [Contribuir](#contribuir)
- [Licença](#licença)
- [Agradecimentos](#agradecimentos)
- [Star History](#star-history)

## Recursos

**Juntar**
- Todas as suas pastas em uma grade, com as subpastas. Continua fluida com milhares de arquivos.
- Filtre por tipo, favoritas e etiquetas, busque por nome e ordene por data, nome ou tamanho.
- Uma visão ampliada com os detalhes do arquivo, favoritas, etiquetas e um botão que o mostra no Explorador.

**Converter**
- Escolha quantas imagens quiser e passe todas de uma vez para JPG, PNG, WEBP, TIFF, BMP, GIF, ICO ou PDF.
- Mantenha o tamanho, ajuste a uma largura e altura ou reduza por porcentagem. JPG e PDF têm controle de qualidade.
- Salve ao lado de cada original ou na pasta que escolher. Se o nome já existir, ele grava `nome (1).ext`: nada é sobrescrito.
- Se um arquivo falhar, os outros continuam. Ele fica selecionado, com o motivo, e você tenta de novo só esse.

**Seu**
- Sem conta e sem conexão: o Azogue nunca acessa a internet.
- O Azogue não move seus arquivos, não os renomeia e não escreve neles. Favoritas e etiquetas ficam à parte, em `%APPDATA%\vitrina\datos.json`.

## Demonstração

https://github.com/user-attachments/assets/d56acb48-e64b-45e8-868b-792f00a52f0d

<sub>24 segundos, em inglês. Começa sem som: ative-o. Com legendas em nove idiomas, no [site](https://eyver.top/azogue/).</sub>

## Capturas de tela

<table>
  <tr>
    <td colspan="2"><img src="assets/screenshots/convertir-claro-en.png" alt="Escolha quantas imagens quiser e passe todas de uma vez para JPG, PNG, WEBP, TIFF, BMP, GIF, ICO ou PDF." width="100%"><br>Escolha quantas imagens quiser e passe todas de uma vez para JPG, PNG, WEBP, TIFF, BMP, GIF, ICO ou PDF.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/cuadricula-oscuro-en.png" alt="Todas as suas pastas em uma grade, com as subpastas. Continua fluida com milhares de arquivos." width="100%"><br>Todas as suas pastas em uma grade, com as subpastas. Continua fluida com milhares de arquivos.</td>
    <td width="50%" valign="top"><img src="assets/screenshots/detalle-oscuro-en.png" alt="Uma visão ampliada com os detalhes do arquivo, favoritas, etiquetas e um botão que o mostra no Explorador." width="100%"><br>Uma visão ampliada com os detalhes do arquivo, favoritas, etiquetas e um botão que o mostra no Explorador.</td>
  </tr>
</table>

## Instalação

1. Baixe [`azogue.zip`](https://github.com/eyverode/azogue/releases/latest/download/azogue.zip) da última versão e descompacte.
2. Abra `azogue.exe`. Não há nada para instalar.
3. Solte uma pasta na janela.

O Windows pode avisar que o editor é desconhecido, porque o programa não é assinado. Com `SHA256SUMS.txt`, na mesma versão, você confere o download.

## Uso

| Para… | Faça isto |
| --- | --- |
| Adicionar uma pasta | Solte-a na janela |
| Escolher imagens | `Ctrl+click`, `Ctrl+A` |
| Converter as escolhidas | `Ctrl+Enter` |
| Converter imagens avulsas | `Ctrl+O` |
| Buscar por nome | `Ctrl+F` |
| Marcar uma favorita na visão ampliada | `F` |
| Ir para a imagem anterior ou seguinte | `←` `→` |

## Compilar a partir do código

Você precisa do Rust estável no Windows 10 ou 11. Também compila no Linux, com Wayland ou X11. No Windows, `start.bat` compila e abre.

```sh
git clone https://github.com/eyverode/azogue.git
cd azogue
cargo test --workspace
cargo build --release
```

## Observações

- Não abre HEIC, AVIF, RAW nem SVG.
- Os vídeos mostram um ícone, não um quadro.
- Os arquivos convertidos não guardam os dados da câmera (EXIF) nem o perfil de cor (ICC). As fotos mantêm a orientação.
- De um GIF animado, converte o primeiro quadro.
- O WEBP sai sem perdas: fica idêntico, mas uma foto pode pesar mais que o JPG.
- O aplicativo está em inglês e espanhol.
- Antes se chamava Vitrina e, desde a 2.0, inclui o Muda, o conversor. Sua biblioteca continua em `%APPDATA%\vitrina`.

## Contribuir

Falhas, ideias, correções e traduções são bem-vindas: comece por [CONTRIBUTING.md](CONTRIBUTING.md). Vulnerabilidades, em particular, como explica [SECURITY.md](SECURITY.md).

## Licença

[MIT](LICENSE) © eyverode

## Agradecimentos

- Fotos das capturas, do filme e do site, todas CC0, do Wikimedia Commons: Chris Leipelt, Omair Khan, Mark Asthoff, Stas Kulesh, Leonard von Bibra, Sander van Dijk, Felix Russell-Saw, Logan Troxell, Lisa Ung, Marc Liu, Mike Petrucci, Hugo Alfredo Aguilar Jr, Willie Fineberg, Adam DeHaven, Hayden Hunt, Volkan Olmez, Matthew Landers, Breather, My Life Through A Lens.
- Fonte: [Geologica](https://fonts.google.com/specimen/Geologica), sob a SIL Open Font License.
- Janela e formatos de imagem: [egui](https://github.com/emilk/egui) e [image](https://github.com/image-rs/image).
- Música do filme: “Mesmerizing Galaxy”, de [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), encurtada e mixada com voz e efeitos. Narração feita com ElevenLabs.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Fazogue&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/azogue&type=date&legend=bottom-right" />
 </picture>
</a>
