# python limpia.py: takes the mouse pointer's traces (outline, buttons, tooltip) off cap/library.png by putting the same photo back in its cell.
from PIL import Image, ImageOps, ImageDraw
i = Image.open('cap/library.png').convert('RGB'); s = 4
p = ImageOps.fit(Image.open('../../docs/photos/concrete.jpg').convert('RGB'), (266, 201), Image.LANCZOS)
m = Image.new('L', (266 * s, 201 * s)); ImageDraw.Draw(m).rounded_rectangle((0, 0, 266 * s, 201 * s), 4 * s, 255)
d = ImageDraw.Draw(i); d.rectangle((525, 727, 1060, 990), fill=i.getpixel((1450, 800))); d.line((525, 954, 1060, 954), fill=i.getpixel((1200, 954)))
o = Image.open('cap/library.png').convert('RGB'); i.paste(o.crop((525, 727, 527, 932)), (525, 727)); i.paste(o.crop((803, 727, 1061, 932)), (803, 727))
i.paste(p, (532, 729), m.resize(p.size, Image.LANCZOS)); i.save('cap/library.png')
