// The demo's converter: the browser's own encoders. Nothing here talks to a network.
const TYPE = { JPG: 'image/jpeg', PNG: 'image/png', WEBP: 'image/webp', PDF: 'image/jpeg' };
export const EXT = { JPG: 'jpg', PNG: 'png', WEBP: 'webp', PDF: 'pdf' };

/** One page, one JPEG, 300 dpi: what the app writes too. */
export function pdf(jpeg, w, h) {
  const pw = (w * .24).toFixed(2), ph = (h * .24).toFixed(2), page = `q ${pw} 0 0 ${ph} 0 0 cm /Im0 Do Q`;
  const text = new TextEncoder(), parts = [], starts = []; let size = 0;
  const add = p => { const b = typeof p === 'string' ? text.encode(p) : p; parts.push(b); size += b.length; };
  const object = (n, ...body) => { starts.push(size); add(`${n} 0 obj\n`); body.forEach(add); add('\nendobj\n'); };
  add('%PDF-1.4\n');
  object(1, '<</Type/Catalog/Pages 2 0 R>>');
  object(2, '<</Type/Pages/Kids[3 0 R]/Count 1>>');
  object(3, `<</Type/Page/Parent 2 0 R/MediaBox[0 0 ${pw} ${ph}]/Resources<</XObject<</Im0 5 0 R>>>>/Contents 4 0 R>>`);
  object(4, `<</Length ${page.length}>>stream\n${page}\nendstream`);
  object(5, `<</Type/XObject/Subtype/Image/Width ${w}/Height ${h}/ColorSpace/DeviceRGB/BitsPerComponent 8/Filter/DCTDecode/Length ${jpeg.length}>>stream\n`, jpeg, '\nendstream');
  const xref = size;
  add(`xref\n0 6\n0000000000 65535 f \n${starts.map(s => String(s).padStart(10, '0') + ' 00000 n \n').join('')}trailer<</Size 6/Root 1 0 R>>\nstartxref\n${xref}\n%%EOF`);
  return new Blob(parts, { type: 'application/pdf' });
}

export async function convert(blob, format) {
  const img = await createImageBitmap(blob), c = document.createElement('canvas');
  c.width = img.width; c.height = img.height;
  const g = c.getContext('2d');
  if (format === 'JPG' || format === 'PDF') { g.fillStyle = '#fff'; g.fillRect(0, 0, c.width, c.height); }   // no transparency there
  g.drawImage(img, 0, 0); img.close();
  const made = await new Promise(ok => c.toBlob(ok, TYPE[format], format === 'WEBP' ? .8 : .9));
  if (!made || made.type !== TYPE[format]) throw new Error('encoder');
  return format === 'PDF' ? pdf(new Uint8Array(await made.arrayBuffer()), c.width, c.height) : made;
}
export const canWebp = () => { const c = document.createElement('canvas'); c.width = c.height = 1; return c.toDataURL('image/webp').startsWith('data:image/webp'); };
/** "beach.webp", or "beach (1).webp" if that name is taken. */
export function freeName(name, ext, taken) {
  const stem = name.replace(/\.[^.]+$/, ''); let out = `${stem}.${ext}`;
  for (let n = 1; taken.has(out); n++) out = `${stem} (${n}).${ext}`;
  return out;
}
