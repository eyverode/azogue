// Writes docs/ (English, and Spanish in es/) from the texts below: node site/build.mjs
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
const root = new URL('..', import.meta.url), at = p => new URL(p, root);
const REPO = 'https://github.com/eyverode/azogue', SITE = 'https://eyver.top/azogue/', GET = REPO + '/releases/latest';
const ASK = 'https://github.com/GoogleChromeLabs/squoosh/issues/301';
const PHOTOS = [['golden-gate', 723], ['concrete', 690], ['manhattan', 690], ['cliffs', 470], ['sparkler', 460], ['peony', 690], ['yellow-chair', 690], ['alley', 690], ['valley', 690], ['arch', 307], ['pines', 690], ['floodlight', 693], ['leaves', 690], ['orange-chair', 690], ['bridge', 659], ['corner', 690], ['half-dome', 368], ['ships', 816], ['rooftops', 690]];
const SHOWN = [3, 9, 0, 14, 4, 7, 8, 1, 15, 11, 12, 16, 5, 2, 6, 13, 18, 10, 17], FIRST = [4, 1, 5];
const BY = 'Chris Leipelt, Omair Khan, Mark Asthoff, Stas Kulesh, Leonard von Bibra, Sander van Dijk, Felix Russell-Saw, Logan Troxell, Lisa Ung, Marc Liu, Mike Petrucci, Hugo Alfredo Aguilar Jr, Willie Fineberg, Adam DeHaven, Hayden Hunt, Volkan Olmez, Matthew Landers, Breather, My Life Through A Lens';

const T = {
  en: {
    desc: 'A free gallery for Windows that converts your pictures in batches, without uploading them. Open source, no account.',
    skip: 'Skip to content', menu: 'Menu', close: 'Close', nav: { convert: 'Try it', app: 'The window', originals: 'Your originals', limits: 'Limits' }, code: 'Code', other: 'Español', get: 'Download', sound: 'Sound',
    h1: ['Gathered', 'and ready'], size: ['11.4vw', 'min(20.4vw, 15svh)'],
    lead: 'A free gallery for Windows. Point it at your folders, pick the pictures you want and convert them right there.',
    some: '$ of $ gathered. Touch one.', done: '$ gathered and ready.', on: 'Gather the rest', off: 'Scatter them', dl: 'Download for Windows',
    cH: 'Pick some. Press Convert.', cP: 'It works right here, with these 19 photos or with yours. Your own browser does the job, so nothing gets uploaded.',
    own: 'Drop yours here,<br>or choose them', ownA: 'Choose your own pictures', none: 'Pick a photo', one: '$ picked', many: '$ picked', going: '$ of $', make: 'Convert', clear: 'Unpick all', kinds: 'Format',
    new: '$ new. Your originals, untouched.', newone: '1 new. Your original, untouched.', someFail: '$ new. $ couldn’t be read and stay picked.', bad: 'Those files aren’t pictures this browser can open.', save: 'Save $',
    cN: 'The app does this with whole folders. It also writes TIFF, BMP, GIF and ICO, resizes, and saves wherever you tell it. One difference: the WEBP this page makes gives up a little detail to weigh less, and the app’s keeps every pixel.',
    mH: 'Watch them gather.', mA: 'Film: photos scattered across many folders gather in one grid and come out converted',
    aH: 'The whole app is one window.', views: [['Library', 'All your folders in one grid, subfolders included. Types and tags on the left, each with its count.'], ['Convert', 'What you pick drops into the orange tray. Choose a format there, or open the rest of the options.'], ['Large view', 'Arrow keys for the next one, F for a favorite, and a button that shows the file in Explorer.'], ['Search', 'Ctrl+F and part of the name. It combines with a type, a tag or your favorites.']],
    shotA: 'Azogue window: ',
    kH: 'Your originals never change.', files: [['cliffs.jpg', 'Yours. Azogue doesn’t move it, rename it or write to it.'], ['cliffs.webp', 'The new one, saved next to it.'], ['cliffs (1).webp', 'You converted it again. The first one is still there.']],
    kP: 'Favorites and tags are kept in one small file in your user folder, never inside your pictures. There is no account, and Azogue never goes online.',
    qB: '“Uploading them one at a time is not feasible.”', qBy: `gavinmassey77, asking Squoosh for batches in 2018. <a href="${ASK}">89 people agreed</a>.`,
    qA: 'In Azogue, Ctrl+A picks everything on screen. If a file fails, the others go on: it stays picked with the reason, and you retry only that one.',
    lH: 'What it doesn’t do.', limits: ['It doesn’t open HEIC, AVIF, RAW or SVG.', 'Videos show an icon, not a frame.', 'Converted files don’t keep the camera data (EXIF) or the color profile (ICC).', 'From an animated GIF, it converts the first frame.', 'WEBP comes out lossless: it looks identical, but a photo can weigh more than its JPG.', 'Windows may warn that the publisher is unknown, because the program isn’t signed. The code is public, and you can build it yourself.'],
    tH: 'Next to the others', table: [['', 'Azogue', 'XnView MP', 'Eagle', 'Adobe Bridge'], ['Price', 'Free, also for work', 'Free for private use; companies need a license', 'One payment, after a 30-day trial', 'Free'], ['Account', 'None', 'None to download', 'License key', 'Adobe ID'], ['Open source', 'Yes, MIT', 'No', 'No', 'No'], ['Video thumbnails', 'No', 'Yes', 'Yes', 'Yes']],
    eH: 'Bring a folder.', eP: 'Unzip it, open <b>azogue.exe</b> and drop a folder on the window. There’s nothing to install.', eN: 'Windows 10 and 11, 64-bit. Version VERSION, SIZE.',
    story: 'Azogue is an old Spanish word for mercury. Two drops of it that touch become one. For centuries it was also what turned glass into a mirror.',
    by: 'Made by', src: 'Source code', credits: 'Photos and licences', photos: `Photos, all CC0, from Wikimedia Commons: ${BY}. Font: Geologica, OFL. Glass bar: liquid-glass.js, MIT.`,
    lost: 'This drop rolled away.', back: 'Back to Azogue',
  },
  es: {
    desc: 'Una galería gratis para Windows que convierte tus imágenes por lotes sin subirlas a ningún sitio. Código abierto y sin cuenta.',
    skip: 'Ir al contenido', menu: 'Menú', close: 'Cerrar', nav: { convert: 'Pruébalo', app: 'La ventana', originals: 'Tus originales', limits: 'Límites' }, code: 'Código', other: 'English', get: 'Descargar', sound: 'Sonido',
    h1: ['Todo se junta', 'y sale listo'], size: ['8.5vw', 'min(14.6vw, 13svh)'],
    lead: 'Una galería gratis para Windows. Dile dónde están tus carpetas, elige las imágenes que quieras y conviértelas ahí mismo.',
    some: '$ de $ juntas. Toca una.', done: '$ juntas y listas.', on: 'Juntar las demás', off: 'Soltarlas', dl: 'Descargar para Windows',
    cH: 'Elige unas cuantas. Convierte.', cP: 'Funciona aquí mismo, con estas 19 fotos o con las tuyas. Lo hace tu propio navegador: no se sube nada.',
    own: 'Suelta aquí las tuyas<br>o elígelas', ownA: 'Elegir tus propias imágenes', none: 'Elige una foto', one: '$ elegida', many: '$ elegidas', going: '$ de $', make: 'Convertir', clear: 'Quitar la selección', kinds: 'Formato',
    new: '$ nuevas. Tus originales, intactos.', newone: '1 nueva. Tu original, intacto.', someFail: '$ nuevas. $ no se pudieron leer y siguen elegidas.', bad: 'Esos archivos no son imágenes que este navegador pueda abrir.', save: 'Guardar $',
    cN: 'La app hace esto con carpetas enteras. También guarda en TIFF, BMP, GIF e ICO, cambia el tamaño y deja el resultado donde le digas. Una diferencia: el WEBP de esta página pierde algo de detalle para pesar menos y el de la app conserva cada píxel.',
    mH: 'Mira cómo se juntan.', mA: 'Video en inglés con subtítulos: fotos repartidas en muchas carpetas se juntan en una cuadrícula y salen convertidas',
    aH: 'Toda la app es una ventana.', views: [['Biblioteca', 'Todas tus carpetas en una cuadrícula, subcarpetas incluidas. A la izquierda, tipos y etiquetas con su cuenta.'], ['Convertir', 'Lo que eliges cae en la barra naranja. Escoge ahí el formato o abre las demás opciones.'], ['Vista grande', 'Flechas para pasar a la siguiente, F para favorita y un botón que enseña el archivo en el Explorador.'], ['Buscar', 'Ctrl+F y un trozo del nombre. Se combina con un tipo, una etiqueta o tus favoritas.']],
    shotA: 'Ventana de Azogue: ',
    kH: 'Tus originales no cambian nunca.', files: [['cliffs.jpg', 'La tuya. Azogue no la mueve, no le cambia el nombre y no escribe en ella.'], ['cliffs.webp', 'La nueva, guardada a su lado.'], ['cliffs (1).webp', 'La convertiste otra vez. La primera sigue ahí.']],
    kP: 'Las favoritas y las etiquetas se guardan en un archivo pequeño de tu carpeta de usuario, nunca dentro de tus imágenes. No hay cuenta y Azogue no se conecta a internet.',
    qB: '«Subirlas de una en una no es viable».', qBy: `gavinmassey77, pidiendo lotes a Squoosh en 2018 (en inglés). <a href="${ASK}">A 89 personas les pareció bien</a>.`,
    qA: 'En Azogue, Ctrl+A elige todo lo que se ve. Si un archivo falla, los demás siguen: ese queda elegido, con el motivo, y reintentas solo ese.',
    lH: 'Lo que no hace.', limits: ['No abre HEIC, AVIF, RAW ni SVG.', 'Los videos salen con un icono, no con un fotograma.', 'Lo convertido no conserva los datos de la cámara (EXIF) ni el perfil de color (ICC).', 'De un GIF animado convierte el primer fotograma.', 'El WEBP sale sin pérdida: se ve idéntico, pero una foto puede pesar más que su JPG.', 'Windows puede avisar de que el editor es desconocido, porque el programa no está firmado. El código es público y puedes compilarlo tú.'],
    tH: 'Al lado de las demás', table: [['', 'Azogue', 'XnView MP', 'Eagle', 'Adobe Bridge'], ['Precio', 'Gratis, también para trabajar', 'Gratis para uso privado; las empresas necesitan licencia', 'Un pago, tras 30 días de prueba', 'Gratis'], ['Cuenta', 'Ninguna', 'Ninguna para descargarlo', 'Clave de licencia', 'Adobe ID'], ['Código abierto', 'Sí, MIT', 'No', 'No', 'No'], ['Miniaturas de video', 'No', 'Sí', 'Sí', 'Sí']],
    eH: 'Trae una carpeta.', eP: 'Descomprime, abre <b>azogue.exe</b> y suelta una carpeta en la ventana. No hay nada que instalar.', eN: 'Windows 10 y 11, 64 bits. Versión VERSION, SIZE.',
    story: 'Azogue es el nombre antiguo del mercurio. Si dos gotas se tocan, son una. Durante siglos fue también lo que convertía un vidrio en espejo.',
    by: 'Hecho por', src: 'Código fuente', credits: 'Fotos y licencias', photos: `Fotos, todas CC0, de Wikimedia Commons: ${BY}. Letra: Geologica, OFL. Barra de vidrio: liquid-glass.js, MIT.`,
    lost: 'Esta gota se escapó.', back: 'Volver a Azogue',
  },
};
const TRACKS = { en: 'English', zh: '简体中文', de: 'Deutsch', es: 'Español', fr: 'Français', ja: '日本語', ko: '한국어', pt: 'Português', ru: 'Русский' };
const FACTS = JSON.parse(readFileSync(at('site/facts.json'), 'utf8'));
const NAME = readFileSync(at('site/name.svg'), 'utf8').trim().replace('<svg ', '<svg role="img" aria-label="Azogue" ').replaceAll('#101114', 'currentColor');
const FLAT = '<svg viewBox="0 0 100 100" aria-hidden="true"><circle cx="39" cy="59" r="35"/><circle cx="81.7" cy="23.3" r="14"/><path d="M73.77 62.97Q71.64 38.28 80.8 37.27L67.79 21.71Q65.17 30.55 41.25 24.07Z"/></svg>';
const ROUTES = ['film', 'convert', 'app', 'originals', 'limits', 'download'], SHOTS = ['cuadricula', 'convertir', 'detalle', 'filtro'], FILES = ['library', 'convert', 'large', 'search'];
const esc = s => s.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;');

function page(lang) {
  const t = T[lang], up = lang === 'es' ? '../' : '', url = SITE + (lang === 'es' ? 'es/' : ''), f = s => s.replace('VERSION', FACTS.version).replace('SIZE', FACTS.size[lang]);
  const ear = '<button type="button" class="ear" data-mute aria-label="' + t.sound + '"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="8" cy="12" r="4.6" fill="currentColor" stroke="none"/><g class="wave"><path d="M15.4 8.6a5 5 0 0 1 0 6.8M18.6 5.6a9.2 9.2 0 0 1 0 12.8"/></g><path class="cut" d="m16 9.5 5 5m0-5-5 5"/></svg></button>';
  const tile = i => { const [n, w] = PHOTOS[i]; return `<button type="button" class="tile${FIRST.includes(i) ? ' first' : ''}" aria-pressed="false" aria-label="${n}.jpg" data-name="${n}.jpg" style="--r:${(w / 460).toFixed(3)}"><img src="${up}photos/${n}.jpg" width="${w}" height="460" alt="" loading="lazy" decoding="async"><i></i></button>`; };
  return `<!doctype html>
<html lang="${lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; media-src 'self'; connect-src 'self' blob:; base-uri 'none'; form-action 'none'">
<title>Azogue</title>
<meta name="description" content="${esc(t.desc)}">
<meta name="theme-color" content="#ff7a1a">
<meta property="og:type" content="website"><meta property="og:title" content="Azogue"><meta property="og:description" content="${esc(t.desc)}"><meta property="og:image" content="${SITE}img/og.jpg"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630"><meta property="og:url" content="${url}"><meta name="twitter:card" content="summary_large_image">
<link rel="canonical" href="${url}"><link rel="alternate" hreflang="en" href="${SITE}"><link rel="alternate" hreflang="es" href="${SITE}es/"><link rel="alternate" hreflang="x-default" href="${SITE}">
<link rel="icon" href="${up}img/icon-64.png"><link rel="apple-touch-icon" href="${up}img/apple-touch-icon.png">
<link rel="preload" href="${up}fonts/Geologica.woff2" as="font" type="font/woff2" crossorigin><link rel="preload" href="${up}img/drops.webp" as="image">
<link rel="stylesheet" href="${up}style.css"><script type="module" src="${up}page.js"></script><script src="${up}autoplay.js" data-acento="#ff7a1a" data-icono="#ffffff" data-fondo="#101114" defer></script>
</head>
<body style="--h1:${t.size[0]};--h1m:${t.size[1]}">
<a class="skip" href="#content">${t.skip}</a>
<header class="bar"><a class="name" href="./">${NAME}</a><i class="at" aria-hidden="true"></i>
${Object.entries(t.nav).map(([r, n]) => `<a href="${r}" data-go="${r}">${n}</a>`).join('')}<a class="code" href="${REPO}">${t.code} <b data-count></b></a><a class="other" href="${lang === 'es' ? '../' : 'es/'}" lang="${lang === 'es' ? 'en' : 'es'}">${t.other}</a>${ear}
<button type="button" class="open" popovertarget="menu">${t.menu}</button><a class="pill ink get" href="${GET}">${t.get}</a></header>
<div id="menu" popover aria-label="${t.menu}"><button type="button" class="close" popovertarget="menu" popovertargetaction="hide">${t.close}</button>
<ul>${Object.entries(t.nav).map(([r, n]) => `<li><a href="${r}" data-go="${r}">${n}</a></li>`).join('')}<li><a href="${REPO}">${t.code} <b data-count></b></a></li></ul>
<div class="foot"><a href="${lang === 'es' ? '../' : 'es/'}" lang="${lang === 'es' ? 'en' : 'es'}">${t.other}</a>${ear}</div></div>
<main id="content" tabindex="-1">
<section class="hero" data-atlas="${up}img/drops.webp"><canvas aria-hidden="true"></canvas>
<h1>${t.h1.map(l => `<span>${l}</span>`).join(' ')}</h1><div class="pool">${FLAT}</div>
<div class="row"><p class="lead big">${t.lead}</p><div class="do"><span id="count" role="status" data-some="${t.some}" data-done="${t.done}"></span><button type="button" id="all" data-on="${t.on}" data-off="${t.off}">${t.on}</button><a class="pill ink get" href="${GET}">${t.dl}</a></div></div></section>

<section class="night" data-route="convert"><div class="top"><h2>${t.cH}</h2><p class="big">${t.cP}</p></div>
<div id="demo" data-none="${t.none}" data-one="${t.one}" data-many="${t.many}" data-going="${t.going}" data-new="${t.new}" data-newone="${t.newone}" data-some="${t.someFail}" data-bad="${t.bad}" data-save="${t.save}">
<div class="grid"><button type="button" id="own" aria-label="${t.ownA}"><svg viewBox="0 0 74 48" fill="#ff7a1a" aria-hidden="true"><circle cx="27" cy="28" r="18"/><circle class="b" cx="60" cy="12" r="7"/></svg><span>${t.own}</span></button>${SHOWN.map(tile).join('')}</div>
<input type="file" id="files" accept="image/*" multiple hidden>
<svg class="rain" aria-hidden="true"></svg>
<div class="tray"><button type="button" class="clear" aria-label="${t.clear}">×</button><svg aria-hidden="true"><path class="sum"/></svg><span class="picked" role="status"></span>
<fieldset class="kinds"><legend class="hide">${t.kinds}</legend>${['JPG', 'PNG', 'WEBP', 'PDF'].map(k => `<label><input class="hide" type="radio" name="format" value="${k}"${k === 'WEBP' ? ' checked' : ''}><span>${k}</span></label>`).join('')}</fieldset><button type="button" class="make">${t.make}</button></div>
<div class="after"><p id="news" role="status" hidden></p><ol class="fresh" hidden></ol><p class="say">${t.cN}</p></div></div></section>

<section class="film" data-route="film"><h2>${t.mH}</h2><video data-sonido controls muted playsinline preload="none" width="1280" height="720" poster="${up}img/film.webp" src="${up}film-en.mp4" aria-label="${t.mA}">${Object.entries(TRACKS).map(([k, n]) => `<track kind="subtitles" srclang="${k}" label="${n}" src="${up}film-en.${k}.vtt">`).join('')}</video></section>

<section class="window" data-route="app"><h2>${t.aH}</h2>
<div class="views" role="tablist" aria-orientation="vertical" aria-label="${t.aH}"><svg aria-hidden="true"><path/></svg>${t.views.map(([n, p], i) => `<button type="button" role="tab" id="view-${i}" aria-controls="shots" aria-selected="${!i}" tabindex="${i ? -1 : 0}"><b>${n}</b><span>${p}</span></button>`).join('')}</div>
<div class="shots" id="shots" role="tabpanel" aria-labelledby="view-0">${FILES.map((s, i) => `<picture${i ? '' : ' class="on"'}><source srcset="${up}img/${s}-dark-${lang}.webp" media="(prefers-color-scheme: dark)"><img src="${up}img/${s}-light-${lang}.webp" width="1592" height="968" alt="${esc(t.shotA + t.views[i][0].toLowerCase())}" loading="lazy"></picture>`).join('')}</div></section>

<section class="keep night" data-route="originals"><h2>${t.kH}</h2><ol>${t.files.map(([n, p], i) => `<li><b${i ? ' class="new"' : ''}>${n}</b><p class="big">${p}</p></li>`).join('')}</ol><p class="big">${t.kP}</p></section>

<section class="asked"><figure><blockquote cite="${ASK}">${t.qB}</blockquote><figcaption>${t.qBy}</figcaption></figure><div><p class="big">${t.qA}</p><p class="note">${FACTS.measured[lang]}</p></div></section>

<section class="limits" data-route="limits"><h2>${t.lH}</h2><ul>${t.limits.map(l => `<li>${l}</li>`).join('')}</ul>
<div class="scroll" tabindex="0" role="region" aria-label="${t.tH}"><table><caption>${t.tH}</caption><thead><tr>${t.table[0].map((c, i) => i ? `<th scope="col">${c}</th>` : '<td></td>').join('')}</tr></thead><tbody>${t.table.slice(1).map(r => `<tr>${r.map((c, i) => i ? `<td>${c}</td>` : `<th scope="row">${c}</th>`).join('')}</tr>`).join('')}</tbody></table></div></section>
</main>
<section class="last" data-route="download"><div class="meet"><div><h2>${t.eH}</h2><p class="big">${t.eP}</p><a class="pill ink get" href="${GET}">${t.dl}</a><p class="small">${f(t.eN)}</p></div><svg class="sign" viewBox="0 0 110 100" aria-hidden="true"><path/></svg></div>
<footer><div><p style="margin:0 0 16px">${t.story}</p></div><div><nav><a href="https://eyver.top/">${t.by} eyverode</a><a href="${REPO}">${t.src}</a></nav><details><summary>${t.credits}</summary><p style="margin:8px 0 0">${t.photos}</p></details></div></footer></section>
</body>
</html>
`;
}
mkdirSync(at('docs/es'), { recursive: true });
for (const lang of ['en', 'es']) {
  const dir = lang === 'es' ? 'docs/es/' : 'docs/';
  writeFileSync(at(dir + 'index.html'), page(lang));
  for (const r of ROUTES) writeFileSync(at(`${dir}${r}.html`), `<!doctype html>
<html lang="${lang}">
<meta charset="utf-8">
<title>Azogue</title>
<link rel="canonical" href="${SITE}${lang === 'es' ? 'es/' : ''}">
<meta property="og:title" content="Azogue"><meta property="og:image" content="${SITE}img/og.jpg">
<script>try { sessionStorage.azogueRoute = '${r}' } catch {} location.replace('./')</script>
<noscript><meta http-equiv="refresh" content="0;url=./"></noscript>
</html>
`);
}
writeFileSync(at('docs/404.html'), `<!doctype html>
<html lang="en">
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex">
<title>Azogue</title><link rel="icon" href="/azogue/img/icon-64.png"><link rel="stylesheet" href="/azogue/style.css">
<body><section class="last" style="min-height:100svh;display:grid;place-content:center start"><h1 style="font-size:clamp(48px,9vw,140px)">${T.en.lost}</h1><p class="big">${T.es.lost}</p><a class="pill ink" href="/azogue/" style="justify-self:start">${T.en.back}</a></section></body>
</html>
`);
for (const f of ['style.css', 'page.js', 'mercury.js', 'glass.js', 'sound.js', 'autoplay.js', 'drops.js', 'convert.js']) copyFileSync(at('site/' + f), at('docs/' + f));
console.log('docs/ written');
