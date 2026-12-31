// Liquid sounds, computed on the fly: no audio files. A drop is a short sine whose pitch rises as the bubble closes.
let ctx, out, quiet = false;
try { quiet = localStorage.azogueQuiet === '1'; } catch {}
export const muted = () => quiet;
export function mute(v) { quiet = v; try { localStorage.azogueQuiet = v ? '1' : '0'; } catch {} }

function ready() {
  if (!ctx) {
    ctx = new AudioContext();
    const len = ctx.sampleRate * .5, ir = new AudioBuffer({ numberOfChannels: 2, length: len, sampleRate: ctx.sampleRate });
    for (let c = 0; c < 2; c++) { const d = ir.getChannelData(c); for (let i = 0; i < len; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / len) ** 5; }
    out = new GainNode(ctx, { gain: .8 }); out.connect(ctx.destination);
    out.connect(new GainNode(ctx, { gain: .16 })).connect(new ConvolverNode(ctx, { buffer: ir })).connect(ctx.destination);
  }
  if (ctx.state === 'suspended') ctx.resume();
}
function bubble(hz, rise, at, len, level) {
  const t = ctx.currentTime + .005 + at, o = new OscillatorNode(ctx, { frequency: hz }), g = new GainNode(ctx, { gain: 0 });
  o.frequency.setValueAtTime(hz, t); o.frequency.exponentialRampToValueAtTime(hz * rise, t + len);
  g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(level, t + .004); g.gain.exponentialRampToValueAtTime(.0001, t + len);
  o.connect(g).connect(out); o.start(t); o.stop(t + len + .02);
}
const SCALE = [392, 440, 523, 587, 659, 784, 880, 1047];
/** n makes neighbouring drops sound like neighbours: size, order or place in the queue. */
export function play(name, n = 0) {
  if (quiet) return;
  try { ready(); } catch { return; }
  const hz = SCALE[Math.abs(Math.round(n)) % SCALE.length];
  if (name === 'tap') bubble(720, 1.25, 0, .05, .09);
  if (name === 'pick') { bubble(hz, 1.7, 0, .09, .15); bubble(hz * 2.02, 1.3, .015, .05, .04); }
  if (name === 'drop') bubble(hz * 1.4, .72, 0, .09, .12);
  if (name === 'fall') bubble(hz * 1.2, 1.5, 0, .08, .13);
  if (name === 'in') { bubble(hz * .42, 1.9, 0, .2, .26); bubble(hz * .85, 1.5, .03, .11, .09); }
  if (name === 'out') for (let i = 0; i < 7; i++) bubble(SCALE[i] * .9, 1.6, i * .045, .08, .09);
  if (name === 'done') { bubble(262, 1.5, 0, .22, .24); bubble(523, 1.01, .1, .5, .09); bubble(784, 1.005, .17, .7, .08); }
}
