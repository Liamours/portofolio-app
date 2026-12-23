"""Write the GPUI fonts and the images that come from the portfolio workspace.

Run: uv run --no-project scripts/prepare_media.py
"""
from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from PIL import Image

REPO = Path(__file__).resolve().parents[1]
SOURCE = REPO.parents[1] / "portofolio" / "information" / "illustrated"
FAMILY = "IBM Plex Sans"

for style, weight in {"Regular": 400, "SemiBold": 600, "Bold": 700}.items():
    font = TTFont(REPO / "assets/fonts/ibm-plex-sans-latin-wght-normal.woff2")
    axes = {axis.axisTag: axis.defaultValue for axis in font["fvar"].axes}
    font = instantiateVariableFont(font, axes | {"wght": weight})
    font["OS/2"].usWeightClass = weight
    for record in font["name"].names:
        if record.nameID in (1, 16):
            record.string = FAMILY
        elif record.nameID in (2, 17):
            record.string = style
    font.flavor = None
    font.save(REPO / f"web/fonts/IBMPlexSans-{style}.ttf")

for source, name in {"logika-group.png": "logika", "telplastina-22-viewer.png": "telplastina"}.items():
    image = Image.open(SOURCE / source).convert("RGB")
    image.thumbnail((1400, 1400))
    image.save(REPO / f"assets/images/{name}.webp", quality=84)
