"""Makes the font of the answers: Inter, with the taller lines the rest of starfall asks for by number.

Styled text cannot be told how far its lines are apart, so the font itself says it.
Run it again when Inter changes: python scripts/fonts.py (needs fonttools)
"""
from pathlib import Path

from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont

FOLDER = Path(__file__).parent.parent / "assets/fonts"
NAME = "Inter Answers"
# As in Words, in ui/parts.slint.
TALLER = 1.198

for style in ("Regular", "SemiBold"):
    font = TTFont(FOLDER / f"Inter-{style}.ttf")
    lines, marks = font["hhea"], font["OS/2"]
    more = round((lines.ascent - lines.descent) * (TALLER - 1) / 2)
    lines.ascent += more
    lines.descent -= more
    marks.sTypoAscender, marks.sTypoDescender, marks.sTypoLineGap = lines.ascent, lines.descent, 0
    marks.usWinAscent, marks.usWinDescent = lines.ascent, -lines.descent
    for name in font["name"].names:
        if name.nameID in (1, 3, 4, 6, 16):
            to = NAME.replace(" ", "") if name.nameID == 6 else NAME
            name.string = name.toUnicode().replace("Inter", to, 1)
    # Every letter stays; other shapes of them that nobody asks for go.
    options = Options(name_IDs=["*"], notdef_outline=True, hinting=False)
    smaller = Subsetter(options)
    smaller.populate(unicodes=font.getBestCmap())
    smaller.subset(font)
    font.save(FOLDER / f"InterAnswers-{style}.ttf")
