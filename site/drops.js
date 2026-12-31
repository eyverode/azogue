// The neck that joins two drops when they are close. Same geometry as src/gotas.rs, so page and app move alike.
const { PI, acos, atan2, cos, sin, hypot, min, max } = Math, clamp = v => max(-1, min(1, v));

export function neck(ax, ay, ra, bx, by, rb) {
  const d = hypot(bx - ax, by - ay);
  if (d > ra + rb * 2.4 || d <= Math.abs(ra - rb) || ra <= 0 || rb <= 0) return '';
  const u1 = d < ra + rb ? acos(clamp((ra * ra + d * d - rb * rb) / (2 * ra * d))) : 0, u2 = d < ra + rb ? acos(clamp((rb * rb + d * d - ra * ra) / (2 * rb * d))) : 0;
  const axis = atan2(by - ay, bx - ax), most = acos(clamp((ra - rb) / d)), v = .5;
  const a1 = axis + u1 + (most - u1) * v, a2 = axis - u1 - (most - u1) * v, b1 = axis + PI - u2 - (PI - u2 - most) * v, b2 = axis - PI + u2 + (PI - u2 - most) * v;
  const on = (x, y, r, a) => [x + cos(a) * r, y + sin(a) * r], p1 = on(ax, ay, ra, a1), p2 = on(ax, ay, ra, a2), q1 = on(bx, by, rb, b1), q2 = on(bx, by, rb, b2);
  const h = min(v * 2.4, hypot(p1[0] - q1[0], p1[1] - q1[1]) / (ra + rb)) * min(1, d * 2 / (ra + rb));
  const pull = (p, a, r) => [p[0] + cos(a) * r * h, p[1] + sin(a) * r * h], s = p => p.map(n => n.toFixed(2)).join(' ');
  return `M${s(p1)}C${s(pull(p1, a1 - PI / 2, ra))} ${s(pull(q1, b1 + PI / 2, rb))} ${s(q1)}L${s(q2)}C${s(pull(q2, b2 - PI / 2, rb))} ${s(pull(p2, a2 + PI / 2, ra))} ${s(p2)}Z`;
}
const round = (x, y, r) => r > 0 ? `M${(x - r).toFixed(2)} ${y.toFixed(2)}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z` : '';
/** Path for two drops and whatever joins them. */
export const pair = (ax, ay, ra, bx, by, rb) => round(ax, ay, ra) + round(bx, by, rb) + neck(ax, ay, ra, bx, by, rb);
