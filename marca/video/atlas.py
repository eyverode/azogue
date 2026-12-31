# python atlas.py: the 19 photos on one sheet (5 x 4 cells of 640 x 480), as data, because WebGL refuses file:// pictures.
import base64, io
from PIL import Image, ImageOps
N = 'golden-gate concrete manhattan cliffs sparkler peony yellow-chair alley valley arch pines floodlight leaves orange-chair bridge corner half-dome ships rooftops'.split()
a = Image.new('RGB', (3200, 1920))
for i, n in enumerate(N): a.paste(ImageOps.fit(Image.open(f'../../docs/photos/{n}.jpg').convert('RGB'), (640, 480), Image.LANCZOS), (i % 5 * 640, i // 5 * 480))
b = io.BytesIO(); a.save(b, 'JPEG', quality=86)
open('atlas.js', 'w', newline='\n').write('window.ATLAS="data:image/jpeg;base64,' + base64.b64encode(b.getvalue()).decode() + '"\n')
