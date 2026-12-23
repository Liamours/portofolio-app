"""Fail when site text uses a character that the GPUI fonts do not have."""
import json
from pathlib import Path

from fontTools.ttLib import TTFont

REPO = Path(__file__).resolve().parents[1]


def strings(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, (list, dict)):
        for item in value.values() if isinstance(value, dict) else value:
            yield from strings(item)


text = "".join(strings([json.loads(p.read_text("utf-8")) for p in (REPO / "public/data").glob("*.json")]))
text += "".join(p.read_text("utf-8") for p in (REPO / "web/src").glob("*.rs"))
for font in (REPO / "web/fonts").glob("*.ttf"):
    missing = {c for c in text if c.isprintable()} - {chr(c) for c in TTFont(font).getBestCmap()}
    assert not missing, f"{font.name} lacks {sorted(missing)}"
print("Every character has a glyph.")
