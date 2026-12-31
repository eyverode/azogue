import { mercury } from './mercury.js';
import { svgGlass } from './glass.js';
import { play, mute, muted } from './sound.js';
import { pair } from './drops.js';
import { convert, canWebp, freeName, EXT } from './convert.js';

const $ = (s, el = document) => el.querySelector(s), $$ = (s, el = document) => [...el.querySelectorAll(s)];
const calm = matchMedia('(prefers-reduced-motion: reduce)');
const say = (text, ...values) => values.reduce((t, v) => t.replace('$', v), text);
const NS = 'http://www.w3.org/2000/svg';

// ---------- The bar, the menu and clean addresses ----------
svgGlass($('.bar'), { refract: 20 });
const go = (route, behavior = calm.matches ? 'auto' : 'smooth') => {
  const to = $(`[data-route="${route}"]`);
  if (!to) return scrollTo({ top: 0, behavior });
  to.tabIndex = -1; to.scrollIntoView({ behavior }); to.focus({ preventScroll: true });
};
for (const a of $$('[data-go]')) a.addEventListener('click', e => {
  if (e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
  e.preventDefault(); play('tap');
  if ($('#menu').matches(':popover-open')) $('#menu').hidePopover();
  if (a.href !== location.href) history.pushState(null, '', a.href);
  go(a.dataset.go);
});
onpopstate = () => go(location.pathname.split('/').pop());
let from = '';
try { from = sessionStorage.azogueRoute || ''; sessionStorage.removeItem('azogueRoute'); } catch {}
if (from && $(`[data-route="${CSS.escape(from)}"]`)) { history.replaceState(null, '', from); go(from, 'instant'); }

// A drop under the link of the section you are reading
const mark = $('.bar .at'), links = $$('.bar [data-go]');
const lean = a => { mark.style.opacity = a ? 1 : 0; if (a) mark.style.translate = `${a.offsetLeft + a.offsetWidth / 2}px 0`; };
let here = null;
const spy = new IntersectionObserver(list => { for (const e of list) { const a = links.find(l => l.dataset.go === e.target.dataset.route); if (e.isIntersecting) here = a; else if (here === a) here = null; } lean(here); }, { rootMargin: '-45% 0px -54%' });
$$('[data-route]').forEach(s => spy.observe(s));
// Over the dark sections the glass turns dark
const dark = matchMedia('(prefers-color-scheme: dark)');
const under = () => {
  const s = $$('.hero, main > section, .last').findLast(n => n.getBoundingClientRect().top < 44);
  $('.bar').classList.toggle('dim', !!s && !s.matches('.hero, .last') && (dark.matches || s.matches('.night')));
};
dark.addEventListener('change', under);
addEventListener('scroll', under, { passive: true }); under();
for (const a of links) { a.onpointerenter = () => lean(a); a.onpointerleave = () => lean(here); }
addEventListener('resize', () => lean(here));

const hush = $$('[data-mute]');
const paintHush = () => hush.forEach(b => { b.setAttribute('aria-pressed', !muted()); });
hush.forEach(b => b.onclick = () => { mute(!muted()); paintHush(); play('pick', 4); });
paintHush();

// GitHub stars come from a file on this same domain: the page asks nobody else
if (location.hostname === 'eyver.top') fetch('/stars.json').then(r => r.json()).then(({ azogue: n }) => {
  if (n > 0) for (const b of $$('[data-count]')) b.textContent = '★ ' + (n < 1000 ? n : (n / 1000).toFixed(1).replace('.0', '') + 'k');
}).catch(() => {});

// ---------- The pool ----------
const hero = $('.hero'), count = $('#count'), all = $('#all');
const atlas = new Image();
/** Without WebGL, or if the graphics driver gives up, the flat sign takes its place; twice it tries again. */
function pour(tries = 2) {
  const canvas = $('canvas', hero);
  const fail = () => {
    hero.classList.remove('live'); hero.classList.add('flat');
    if (tries) setTimeout(() => { canvas.replaceWith(canvas.cloneNode()); pour(tries - 1); }, 900);
  };
  const pool = mercury(canvas, {
    pool: $('.pool', hero), atlas, start: true, onLost: fail,
    avoid: () => [$('.bar'), ...$$('h1 span, .lead, .do', hero)],
    onCount(n, total) {
      const done = n === total;
      count.textContent = say(done ? count.dataset.done : count.dataset.some, n, total);
      all.textContent = done ? all.dataset.off : all.dataset.on;
    },
    onFall(kind, n) { if (hero.dataset.touched) play(kind, kind === 'fall' ? n / 6 : n); },
  });
  if (!pool) return fail();
  hero.classList.remove('flat'); hero.classList.add('live');
  canvas.addEventListener('pointerdown', () => { hero.dataset.touched = 1; });
  all.onclick = () => { hero.dataset.touched = 1; pool.full ? pool.scatter() : pool.gatherAll(); };
}
atlas.onload = () => pour(); atlas.onerror = () => hero.classList.add('flat');
atlas.src = hero.dataset.atlas;

// ---------- The gallery: pick, convert, and the new files show up ----------
const demo = $('#demo'), grid = $('.grid', demo), tray = $('.tray', demo), fresh = $('.fresh', demo), label = $('.picked', tray), make = $('.make', tray), own = $('#own'), news = $('#news');
const text = demo.dataset, taken = new Set($$('.tile', grid).map(t => t.dataset.name));
let format = 'WEBP', busy = false;
const chosen = () => $$('.tile[aria-pressed="true"]', grid);
const size = b => b < 1024 ? `${b} B` : b < 1048576 ? `${Math.round(b / 1024)} KB` : `${(b / 1048576).toFixed(1)} MB`;

function tally() {
  const n = chosen().length;
  label.textContent = n ? say(n === 1 ? text.one : text.many, n) : text.none;
  make.disabled = !n || busy; $('.clear', tray).disabled = !n || busy; tray.classList.toggle('empty', !n && !busy);
}
/** An orange drop leaves the photo, falls and runs into the tray: 600 ms, always faster (t²), as in the app. */
const rain = $('.rain', demo);
function fall(tile) {
  if (calm.matches) return;
  const b = rain.getBoundingClientRect(), t = tile.getBoundingClientRect(), y = tray.getBoundingClientRect();
  const x0 = t.left + t.width / 2 - b.left, y0 = t.top + t.height / 2 - b.top, x1 = Math.max(y.left + 40, Math.min(y.right - 40, t.left + t.width / 2)) - b.left, y1 = y.top + 26 - b.top;
  const path = rain.appendChild(document.createElementNS(NS, 'path')), start = performance.now();
  const step = now => {
    const k = Math.min(1, (now - start) / 600), e = k * k, x = x0 + (x1 - x0) * k, yy = y0 + (y1 - y0) * e;
    path.setAttribute('d', pair(x1, y1, 25, x, yy, 17 - 5 * k));
    if (k < 1) requestAnimationFrame(step); else { path.remove(); play('drop', chosen().length); tray.animate([{ scale: '1 1' }, { scale: '1.012 .94' }, { scale: '.996 1.03' }, { scale: '1 1' }], { duration: 420, easing: 'ease-out' }); }
  };
  requestAnimationFrame(step);
}
function pick(tile, on = tile.getAttribute('aria-pressed') !== 'true') {
  if (busy) return;
  tile.setAttribute('aria-pressed', on); tally();
  if (on) { play('pick', $$('.tile', grid).indexOf(tile)); fall(tile); } else play('tap');
}
grid.addEventListener('click', e => { const t = e.target.closest('.tile'); if (t) pick(t); });
grid.addEventListener('keydown', e => {
  const list = $$('.tile', grid), i = list.indexOf(e.target); if (i < 0) return;
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'a') { e.preventDefault(); list.forEach(t => t.setAttribute('aria-pressed', true)); tally(); play('in', 3); }
  const to = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (to) { e.preventDefault(); list[(i + to + list.length) % list.length].focus(); }
});
$('.clear', tray).onclick = () => { chosen().forEach(t => t.setAttribute('aria-pressed', false)); tally(); play('tap'); };
for (const r of $$('input[name=format]', tray)) r.onchange = () => { format = r.value; play('pick', $$('input[name=format]', tray).indexOf(r) * 2); };
if (!canWebp()) { const w = $('input[value=WEBP]', tray); w.disabled = true; w.closest('label').hidden = true; $('input[value=JPG]', tray).checked = true; format = 'JPG'; }

function add(files) {
  const good = [...files].filter(f => /^image\/(jpeg|png|webp|gif|bmp|avif)$/.test(f.type)).slice(0, 60);
  for (const f of good) {
    const url = URL.createObjectURL(f), img = new Image(), tile = document.createElement('button');
    tile.type = 'button'; tile.className = 'tile'; tile.dataset.name = freeName(f.name, f.name.split('.').pop(), taken); tile.setAttribute('aria-label', f.name); tile.file = f; taken.add(tile.dataset.name);
    img.onload = () => { tile.style.setProperty('--r', Math.min(3, Math.max(.4, img.naturalWidth / img.naturalHeight)).toFixed(3)); };
    img.onerror = () => { tile.remove(); tally(); };
    img.alt = ''; img.src = url; tile.append(img); grid.insertBefore(tile, own.nextSibling); pick(tile, true);
  }
  if (!good.length && files.length) { news.textContent = text.bad; news.hidden = false; }
}
own.onclick = () => $('#files').click();
$('#files').onchange = e => { add(e.target.files); e.target.value = ''; };
let inside = 0;
demo.addEventListener('dragenter', e => { if (e.dataTransfer?.types.includes('Files')) { inside++; demo.classList.add('over'); } });
demo.addEventListener('dragleave', () => { if (inside && !--inside) demo.classList.remove('over'); });
demo.addEventListener('dragover', e => e.preventDefault());
demo.addEventListener('drop', e => { e.preventDefault(); inside = 0; demo.classList.remove('over'); add(e.dataTransfer.files); });

make.onclick = async () => {
  const list = chosen(); if (!list.length || busy) return;
  busy = true; tally(); news.hidden = true; tray.classList.add('busy');
  const ext = EXT[format], drop = $('.sum', tray), made = [], failed = [];
  for (const [i, tile] of list.entries()) {
    label.textContent = say(text.going, i + 1, list.length); play('fall', i);
    try {
      const src = tile.file || await (await fetch($('img', tile).currentSrc || $('img', tile).src)).blob();
      const blob = await convert(src, format), name = freeName(tile.dataset.name, ext, taken); taken.add(name);
      made.push({ tile, name, before: src.size, blob }); tile.setAttribute('aria-pressed', false);
    } catch { failed.push(tile); }
    // each file is a drop that runs into the big one
    await new Promise(done => {
      const start = performance.now(), big = 9 + 11 * (i + 1) / list.length, time = calm.matches ? 1 : Math.max(70, 260 - list.length * 8);
      const step = now => { const k = Math.min(1, (now - start) / time); drop.setAttribute('d', pair(26, 26, big, 26 + 46 * (1 - k * k), 26, 7 * (1 - .6 * k))); k < 1 ? requestAnimationFrame(step) : done(); };
      requestAnimationFrame(step);
    });
  }
  for (const { tile, name, before, blob } of made) {
    const li = document.createElement('li'), a = document.createElement('a'), img = new Image(), b = document.createElement('b'), s = document.createElement('span');
    a.href = URL.createObjectURL(blob); a.download = name; a.title = say(text.save, name);
    img.src = $('img', tile).src; img.alt = ''; b.textContent = name; s.textContent = `${size(before)} → ${size(blob.size)}`;
    a.append(img, b, s); a.onclick = () => play('drop', 2); li.append(a); fresh.prepend(li);
  }
  busy = false; tray.classList.remove('busy'); tally(); play('done');
  news.textContent = say(failed.length ? text.some : made.length === 1 ? text.newone : text.new, made.length, failed.length); news.hidden = false; fresh.hidden = !fresh.children.length;
  news.scrollIntoView({ behavior: calm.matches ? 'auto' : 'smooth', block: 'center' });
};
$$('.tile.first', grid).forEach(t => t.setAttribute('aria-pressed', true)); tally();

// ---------- The window: four views, one drop that moves between them ----------
const views = $$('.views button'), shots = $$('.shots picture'), bead = $('.views path');
let on = 0, moving = 0;
const middle = i => views[i].offsetTop + 14 + $('b', views[i]).offsetHeight / 2;
function rest() { bead.setAttribute('d', pair(14, middle(on), 9, 14, middle(on), 0)); }
function view(i, focus) {
  if (focus) views[i].focus();
  if (i === on) return;
  const a = middle(on), b = middle(i), start = performance.now(), turn = ++moving; on = i; play('pick', i * 2);
  views.forEach((v, k) => { v.setAttribute('aria-selected', k === i); v.tabIndex = k === i ? 0 : -1; });
  shots.forEach((s, k) => s.classList.toggle('on', k === i));
  $('.shots').setAttribute('aria-labelledby', views[i].id);
  if (calm.matches) return rest();
  const step = now => { // the front runs ahead, the tail lets go late
    if (turn !== moving) return;
    const k = Math.min(1, (now - start) / 460), f = 1 - (1 - k) ** 3, t = k * k * k;
    bead.setAttribute('d', pair(14, a + (b - a) * f, 4 + 5 * k, 14, a + (b - a) * t, 9 - 5 * k)); k < 1 ? requestAnimationFrame(step) : rest();
  };
  requestAnimationFrame(step);
}
views.forEach((v, i) => { v.onclick = () => view(i); v.onkeydown = e => { const d = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key]; if (d) { e.preventDefault(); view((i + d + views.length) % views.length, true); } }; });
new ResizeObserver(rest).observe($('.views')); document.fonts.ready.then(rest);

// ---------- The sign at the end: two drops, one ----------
const sign = $('.sign path'), get = $('.sign');
let near = 0, want = 0, run = 0;
const drawSign = () => sign.setAttribute('d', pair(39, 59, 35 + 1.6 * near, 81.7 + 22 - 34 * near, 23.3 - 18 + 28 * near, 14 - 1.5 * near));
drawSign();
new IntersectionObserver(([e]) => { want = e.isIntersecting ? .62 : 0; if (!run) run = requestAnimationFrame(meet); }, { threshold: .4 }).observe(get);
let speed = 0;
function meet() { if (calm.matches) { near = .62; run = 0; return drawSign(); } speed += (want - near) * .02 - speed * .12; near += speed; drawSign(); run = Math.abs(want - near) + Math.abs(speed) > .001 ? requestAnimationFrame(meet) : 0; }
get.onpointerenter = () => { want = 1; play('in', 2); run ||= requestAnimationFrame(meet); };
get.onpointerleave = () => { want = .62; run ||= requestAnimationFrame(meet); };
$$('a.get').forEach(a => a.addEventListener('click', () => play('done')));
