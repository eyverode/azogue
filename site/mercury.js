// Quicksilver: a pool and its drops, drawn as one liquid mirror. Each drop reflects one photo; the pool reflects all it has gathered.
const MAX = 20;
const VERT = `#version 300 es
in vec2 p; void main(){ gl_Position = vec4(p, 0., 1.); }`;
const FRAG = `#version 300 es
precision highp float;
uniform vec2 uRes; uniform float uDpr, uTime, uMix, uWob, uAng, uK;
uniform int uN;
uniform vec4 uB[${MAX}];           // x, y, radius, photo (the pool is 0)
uniform vec3 uRing;                 // where the last drop fell in, and how long ago
uniform sampler2D uAtlas, uOld, uNew;
out vec4 frag;

float field(vec2 q, out vec2 dir, out float rad, out float w[${MAX}]) {
  float dist[${MAX}]; vec2 to[${MAX}]; float best = 1e9;
  for (int i = 0; i < uN; i++) {
    vec2 v = q - uB[i].xy; float l = length(v) + 1e-4, r = uB[i].z;
    if (i == 0) { float a = atan(v.y, v.x), far = smoothstep(.15, .95, l / r); r *= 1. + far * (uWob * cos(2. * (a - uAng)) + .006 * sin(3. * a + uTime * .9) + .004 * sin(5. * a - uTime * 1.3)); }
    dist[i] = l - r; to[i] = v / l; best = min(best, dist[i]);
  }
  float sum = 0.; dir = vec2(0.); rad = 0.;
  for (int i = 0; i < uN; i++) { w[i] = exp(-(dist[i] - best) / uK); sum += w[i]; }
  for (int i = 0; i < uN; i++) { w[i] /= sum; dir += to[i] * w[i]; rad += uB[i].z * w[i]; }
  return best - uK * log(sum);
}
vec3 photo(int k, vec2 uv, float px) {
  uv = clamp(uv, .02, .98);
  vec2 cell = vec2(float(k % 5), float(k / 5));
  return textureLod(uAtlas, (cell + uv) / vec2(5., 4.), clamp(log2(320. / px), 0., 3.)).rgb;
}
void main() {
  vec2 q = vec2(gl_FragCoord.x, uRes.y - gl_FragCoord.y) / uDpr;
  float w[${MAX}]; vec2 dir; float rad;
  float d = field(q, dir, rad, w);

  // what it casts on the table: a tight contact shadow and a wider, softer one
  float ws[${MAX}]; vec2 ds; float rs;
  float s = field(q - vec2(rad * .03, rad * .07), ds, rs, ws);
  float shade = .42 * exp(-max(s, 0.) / (rs * .07 + 2.)) + .3 * exp(-max(s, 0.) / (rs * .3 + 2.));
  vec4 table = vec4(vec3(.34, .09, .0) * shade, shade);

  float a = smoothstep(.7, -.7, d * uDpr);
  if (a <= 0.) { frag = table; return; }

  // a sphere, seen from above: the edge leans away
  float t = clamp(-d / (rad * .98), 0., 1.), edge = 1. - t;
  vec2 n = dir * edge;
  if (uRing.z < 2.2) {
    vec2 v = q - uRing.xy; float l = length(v) + .001, front = uRing.z * 420.;
    n += v / l * sin((l - front) * .07) * exp(-pow((l - front) / 60., 2.)) * .16 * exp(-uRing.z * 1.5);
  }
  n += .012 * vec2(sin(q.y * .021 + uTime * .8), cos(q.x * .019 - uTime * .7));
  float m = min(length(n), .995); n *= m / max(length(n), 1e-4);
  float z = sqrt(1. - m * m);
  vec2 p = n / (.42 + z);             // where that point of the mirror looks

  vec3 seen = vec3(0.);
  for (int i = 1; i < uN; i++) if (w[i] > .004) seen += w[i] * photo(int(uB[i].w), p * vec2(.62, .8) + .5, uB[i].z * 2.);
  if (w[0] > .004) {
    vec2 uv = p * .56 + .5; float lod = clamp(log2(1024. * .5 / uB[0].z / uDpr) + m * m * 1.4, 0., 4.);
    seen += w[0] * mix(textureLod(uOld, uv, lod).rgb, textureLod(uNew, uv, lod).rgb, uMix);
  }
  float grey = dot(seen, vec3(.3, .59, .11));
  vec3 c = mix(vec3(grey), seen, .86);
  c = mix(c, c * c * (3. - 2. * c), .5) * vec3(.94, .97, 1.02);

  // bare metal around the picture: bright sky, a thin dark horizon, then the orange table
  float up = .5 - .5 * dir.y, side = .5 + .5 * dir.x;
  vec3 sky = mix(vec3(.50, .54, .60), vec3(.97, .98, 1.), smoothstep(.15, .95, up * .8 + (1. - side) * .3));
  sky *= .86 + .14 * sin(6. * dir.x + 3. * dir.y + uTime * .3);
  c = mix(c, sky, smoothstep(.78, .89, m) * .95);
  c = mix(c, vec3(.05, .055, .07), smoothstep(.90, .93, m) * .88);
  vec3 orange = mix(vec3(.62, .24, .07), vec3(1., .74, .52), up);
  c = mix(c, orange, smoothstep(.945, .97, m));
  c = mix(c, vec3(.16, .06, .03), smoothstep(.98, 1., m) * .7);

  // two windows
  vec2 g = mat2(.94, -.34, .34, .94) * p;
  vec2 b = abs(g - vec2(-.30, -.60)) - vec2(.27, .055 + .05 * (g.x + .3));
  float win = smoothstep(.035, -.02, max(b.x, b.y));
  vec2 b2 = abs(g - vec2(.42, .66)) - vec2(.20, .016);
  win += .55 * smoothstep(.03, -.01, max(b2.x, b2.y));
  c += win * .75 * (1. - smoothstep(.8, .9, m));

  frag = vec4(mix(table.rgb, c, a), mix(table.a, 1., a));
}`;

const calm = matchMedia('(prefers-reduced-motion: reduce)');
const lerp = (a, b, t) => a + (b - a) * t;

/** Draws on `canvas`. `pool` is the element whose box the pool fills; drops keep clear of `avoid`. */
export function mercury(canvas, { pool, avoid, atlas, start, onCount, onFall, onLost }) {
  const gl = canvas.getContext('webgl2', { premultipliedAlpha: true, antialias: false, powerPreference: 'low-power' });
  if (!gl) return null;
  const prog = gl.createProgram();
  for (const [kind, src] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, FRAG]]) {
    const s = gl.createShader(kind); gl.shaderSource(s, src); gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) { console.error(gl.getShaderInfoLog(s)); return null; }
    gl.attachShader(prog, s);
  }
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) { console.error(gl.getProgramInfoLog(prog)); return null; }
  gl.useProgram(prog);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.bindAttribLocation(prog, 0, 'p'); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  const at = Object.fromEntries(['uRes', 'uDpr', 'uTime', 'uMix', 'uWob', 'uAng', 'uK', 'uN', 'uB', 'uRing', 'uAtlas', 'uOld', 'uNew'].map(n => [n, gl.getUniformLocation(prog, n)]));
  const texture = unit => {
    const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    return t;
  };
  const fill = (unit, tex, img) => {
    gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img); gl.generateMipmap(gl.TEXTURE_2D);
  };
  fill(0, texture(0), atlas);
  let texOld = texture(1), texNew = texture(2);
  gl.uniform1i(at.uAtlas, 0); gl.uniform1i(at.uOld, 1); gl.uniform1i(at.uNew, 2);

  // The pool's picture: everything gathered so far, in justified rows
  const wall = document.createElement('canvas'); wall.width = wall.height = 1024;
  const ctx = wall.getContext('2d');
  function hang(list) {
    const rows = Math.max(1, Math.round(Math.sqrt(list.length) * .92)), h = 1024 / rows; let k = 0;
    ctx.fillStyle = '#101114'; ctx.fillRect(0, 0, 1024, 1024);
    for (let r = 0; r < rows; r++) {
      const n = Math.floor(list.length * (r + 1) / rows) - Math.floor(list.length * r / rows), w = 1024 / n;
      for (let c = 0; c < n; c++, k++) {
        const scale = Math.max(w / 320, h / 240), sw = w / scale, sh = h / scale, i = list[k];
        ctx.drawImage(atlas, (i % 5) * 320 + (320 - sw) / 2, Math.floor(i / 5) * 240 + (240 - sh) / 2, sw, sh, c * w + 4, r * h + 4, w - 8, h - 8);
      }
    }
  }

  let dead = false, W = 0, H = 0, dpr = 1, big = { x: 0, y: 0, r: 0 }, drops = [], inside = [], mix = 1;
  let wob = 0, wobV = 0, ang = 0, ring = { x: 0, y: 0, t: 9 }, mouse = null;
  const total = 19, order = [14, 0, 3, 12, 5, 16, 6, 4, 1, 18, 2, 10, 13, 15, 8, 7, 11, 9, 17];
  const paint = () => {
    [texOld, texNew] = [texNew, texOld]; hang(inside); mix = calm.matches ? 1 : 0; fill(2, texNew, wall);
    gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, texOld);
  };

  // A home for every drop: seeded, clear of the words and of each other
  function homes(n) {
    let seed = 7; const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    const box = canvas.getBoundingClientRect();
    const walls = avoid().map(e => e.getBoundingClientRect()).map(r => ({ l: r.left - box.left, t: r.top - box.top, r: r.right - box.left, b: r.bottom - box.top }));
    const R = big.full * Math.sqrt(.8), unit = Math.min(W, H * 1.3), out = [{ x: big.x + R * 1.09, y: big.y - R * .91, r: R * .4, held: true }];
    for (let tries = 0; out.length < n && tries < 6000; tries++) {
      const r = unit * lerp(.05, .024, out.length / n) * (.86 + .28 * rnd()) * (tries > 3000 ? .7 : 1) + 5, x = r + 12 + rnd() * (W - 2 * r - 24), y = r + 12 + rnd() * (H - 2 * r - 24), pad = r + 16;
      if (walls.some(b => x > b.l - pad && x < b.r + pad && y > b.t - pad && y < b.b + pad)) continue;
      if (Math.hypot(x - big.x, y - big.y) < big.full + r * 1.9) continue;
      if (out.some(o => Math.hypot(x - o.x, y - o.y) < (o.r + r) * (o.held ? 1.25 : 1) + unit * .035)) continue;
      out.push({ x, y, r });
    }
    return out;
  }

  function layout() {
    const box = canvas.getBoundingClientRect(), p = pool.getBoundingClientRect();
    if (dead || !box.width || !p.width) return;
    W = box.width; H = box.height;
    dpr = Math.min(devicePixelRatio || 1, 2, Math.sqrt(2.6e6 / (W * H)));
    canvas.width = Math.round(W * dpr); canvas.height = Math.round(H * dpr);
    gl.viewport(0, 0, canvas.width, canvas.height);
    big.full = Math.min(p.width, p.height) * .417; big.x = p.left - box.left + p.width * .383; big.y = p.top - box.top + p.height * .6;
    const want = Math.min(total - 7, W < 700 ? 8 : 12), spots = homes(want);
    if (!drops.length) {
      drops = spots.map((s, i) => ({ photo: order[total - 1 - i], home: s, x: big.x, y: big.y, vx: 0, vy: 0, r: 0, state: 'out', wait: i * .06, ph: i * 1.7 }));
      inside = order.slice(0, total - drops.length); hang(inside); fill(1, texOld, wall); fill(2, texNew, wall);
      onCount(inside.length, total);
    } else drops.forEach((d, i) => { if (spots[i]) d.home = spots[i]; else if (d.home.x > W) d.home = { ...d.home, x: W - d.home.r - 12 }; });
    if (calm.matches || !start) for (const d of drops) if (d.state === 'out') Object.assign(d, { x: d.home.x, y: d.home.y, r: d.home.r });
    big.r ||= goal();
    if (calm.matches) { big.r = goal(); draw(0); }
  }
  // Volume adds up: the pool is as wide as what it holds
  const goal = () => big.full * Math.sqrt(lerp(.8, 1, (inside.length - 7) / (total - 7)));

  function gather(d) {
    if (!d || d.state !== 'out') return;
    d.state = 'fall'; d.vx *= .3; d.vy *= .3; onFall('fall', d.r);
    if (calm.matches) { arrive(d); big.r = goal(); draw(0); }
  }
  function arrive(d) {
    d.state = 'in'; d.r = 0; inside.push(d.photo); paint();
    const a = Math.atan2(d.y - big.y, d.x - big.x);
    ang = a; wobV += .55; ring = { x: big.x + Math.cos(a) * big.r, y: big.y + Math.sin(a) * big.r, t: 0 };
    onCount(inside.length, total); onFall('in', inside.length);
  }
  function scatter() {
    drops.forEach((d, i) => { if (d.state === 'in') Object.assign(d, { state: 'out', x: big.x, y: big.y, vx: 0, vy: 0, r: calm.matches ? d.home.r : 0, wait: calm.matches ? 0 : i * .04 }); if (calm.matches) { d.x = d.home.x; d.y = d.home.y; } });
    inside = inside.filter(p => !drops.some(d => d.photo === p)); paint(); wobV += .5;
    onCount(inside.length, total); onFall('out');
    if (calm.matches) { big.r = goal(); draw(0); }
  }

  let time = 0;
  function step(dt) {
    time += dt; mix = Math.min(1, mix + dt * 2.2); ring.t += dt;
    wobV += (-wob * 170 - wobV * 4.2) * dt; wob += wobV * dt;
    big.r += (goal() - big.r) * Math.min(1, dt * 5);
    for (const d of drops) {
      if (d.state === 'in') continue;
      if (d.state === 'fall') {
        const dx = big.x - d.x, dy = big.y - d.y, l = Math.hypot(dx, dy) || 1;
        d.pull = (d.pull || 300) * (1 + dt * 5.5);        // it lets go slowly and lands fast
        d.vx += dx / l * d.pull * dt * 6; d.vy += dy / l * d.pull * dt * 6;
        d.vx *= 1 - dt * 1.5; d.vy *= 1 - dt * 1.5;
        if (l < big.r + d.r * .1) { d.vx *= 1 - dt * 9; d.vy *= 1 - dt * 9; d.r -= d.home.r * dt * 4.5; if (d.r < d.home.r * .3 || l < big.r * .5) { d.pull = 0; arrive(d); continue; } }
      } else {
        if ((d.wait -= dt) > 0) continue;
        d.r += (d.home.r - d.r) * Math.min(1, dt * 4);
        const sway = d.home.held ? 4 : 7; let hx = d.home.x + Math.sin(time * .5 + d.ph) * sway, hy = d.home.y + Math.cos(time * .43 + d.ph * 1.3) * sway;
        if (mouse) { const mx = mouse.x - d.home.x, my = mouse.y - d.home.y, l = Math.hypot(mx, my); if (l < 170) { const k = (1 - l / 170) * .34; hx += mx * k; hy += my * k; } }
        d.vx += ((hx - d.x) * 34 - d.vx * 7.5) * dt; d.vy += ((hy - d.y) * 34 - d.vy * 7.5) * dt;
      }
      d.x += d.vx * dt; d.y += d.vy * dt;
    }
  }
  const data = new Float32Array(MAX * 4);
  function draw() {
    let n = 1; data.set([big.x, big.y, big.r, 0]);
    for (const d of drops) if (d.state !== 'in' && d.r > .5) data.set([d.x, d.y, d.r, d.photo], 4 * n++);
    gl.uniform2f(at.uRes, canvas.width, canvas.height); gl.uniform1f(at.uDpr, dpr); gl.uniform1f(at.uTime, time);
    gl.uniform1f(at.uMix, mix * mix * (3 - 2 * mix)); gl.uniform1f(at.uWob, wob); gl.uniform1f(at.uAng, ang); gl.uniform1f(at.uK, Math.max(6, big.full * .1));
    gl.uniform1i(at.uN, n); gl.uniform4fv(at.uB, data); gl.uniform3f(at.uRing, ring.x, ring.y, ring.t);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  let last = 0, seen = true, frame = 0;
  const loop = now => {
    frame = 0; if (dead || !seen || document.hidden || calm.matches) return;
    let dt = Math.min(.05, (now - last) / 1000 || .016); last = now;
    for (; dt > 0; dt -= .008) step(Math.min(dt, .008));
    draw(); frame = requestAnimationFrame(loop);
  };
  const wake = () => { if (dead) return; if (calm.matches) draw(); else if (!frame) { last = performance.now(); frame = requestAnimationFrame(loop); } };
  const near = e => {
    const b = canvas.getBoundingClientRect(), x = e.clientX - b.left, y = e.clientY - b.top; let hit = null, min = 1e9;
    for (const d of drops) if (d.state === 'out') { const l = Math.hypot(d.x - x, d.y - y) - d.r; if (l < 16 && l < min) { hit = d; min = l; } }
    return hit;
  };
  canvas.addEventListener('pointermove', e => { const b = canvas.getBoundingClientRect(); mouse = e.pointerType === 'mouse' ? { x: e.clientX - b.left, y: e.clientY - b.top } : null; canvas.style.cursor = near(e) ? 'pointer' : ''; });
  canvas.addEventListener('pointerleave', () => { mouse = null; });
  canvas.addEventListener('click', e => gather(near(e)));
  canvas.addEventListener('webglcontextlost', () => { dead = true; onLost(); });
  new IntersectionObserver(([e]) => { if ((seen = e.isIntersecting)) wake(); }).observe(canvas);
  document.addEventListener('visibilitychange', wake); calm.addEventListener('change', () => { layout(); wake(); });
  new ResizeObserver(() => { layout(); wake(); }).observe(canvas);
  layout(); wake();

  return {
    gatherAll() { drops.filter(d => d.state === 'out').forEach((d, i) => calm.matches ? gather(d) : setTimeout(gather, i * 90, d)); },
    scatter,
    get full() { return !drops.some(d => d.state !== 'in'); },
  };
}
