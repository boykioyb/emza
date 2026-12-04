"""Builds emza-mau-1x.html from src.html: embeds the OpenCode theme's fonts and the owner's screenshot.

Usage: python3 -I build.py [FONT_DIR]
FONT_DIR defaults to themes/opencode/assets/fonts of the Rune checkout at the pinned rev (71add23).
"""
import base64
import glob
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
if len(sys.argv) > 1:
    fonts = sys.argv[1]
else:
    found = glob.glob(os.path.expanduser('~/.cargo/git/checkouts/rune-*/71add23/themes/opencode/assets/fonts'))
    if not found:
        sys.exit('font dir not found: pass themes/opencode/assets/fonts of Rune rev 71add23')
    fonts = found[0]


def b64(path):
    with open(path, 'rb') as f:
        return base64.b64encode(f.read()).decode()


with open(os.path.join(HERE, 'src.html'), encoding='utf-8') as f:
    out = f.read()
out = (out.replace('__INTER__', b64(os.path.join(fonts, 'InterVariable.ttf')))
          .replace('__PLEX__', b64(os.path.join(fonts, 'IBMPlexMono-Regular.ttf')))
          .replace('__BEFORE__', b64(os.path.join(HERE, 'hien-tai.png'))))
# The source centres each frame; the built page keeps frames left-aligned and lets the pair wrap.
for old, new in (('.shot { margin: 0 auto 28px; width: max-content; }', '.shot { margin: 0 0 28px; }'),
                 ('.pair { display: flex; gap: 24px; align-items: flex-start; }',
                  '.pair { display: flex; flex-wrap: wrap; gap: 24px; align-items: flex-start; }')):
    if old not in out:
        sys.exit('expected rule not found: ' + old)
    out = out.replace(old, new)
for k in ('__INTER__', '__PLEX__', '__BEFORE__'):
    if k in out:
        sys.exit('placeholder left: ' + k)
with open(os.path.join(HERE, 'emza-mau-1x.html'), 'w', encoding='utf-8') as f:
    f.write(out)
print('ok', len(out))
