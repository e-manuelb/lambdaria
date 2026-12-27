"""Subsets the interface's fonts and checks the result; run by subset.sh.

  subset.py write <source dir> <crates/client>
  subset.py verify <crates/client>
"""

import hashlib
import re
import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

# All the fonts together (ui-refresh.md, Global constraints).
MAX_TOTAL = 60 * 1024

# (file name, family in the CSS, weight in the CSS, weight axis to keep).
# A font without the axis has None.
FONTS = [
    ("pixelify-sans", "Pixelify Sans", "600", 600),
    ("space-grotesk", "Space Grotesk", "400 700", (400, 400, 700)),
    ("lambdaria-mono", "Lambdaria Mono", "400", None),
]

# The characters a family draws, when not all it has. The digits of Pixelify Sans
# are easy to misread (the 5 like an S, the 2 like an 8), so 0-9 are left out
# and the browser draws them with the next font of the CSS list.
UNICODE_RANGES = {"Pixelify Sans": "U+0000-002F, U+003A-10FFFF"}

# Share Tech Mono's licence reserves the name "Share" (condition 3): a
# modified copy may not use it, and a subset is a modified copy.
RESERVED = "share"
RENAMES = [("Share Tech Mono", "Lambdaria Mono"), ("ShareTechMono", "LambdariaMono")]
# Copyright, licence and licence address: kept word for word. The copyright
# line names the reserved name, and has to.
LEGAL_NAME_IDS = {0, 13, 14}

# Latin and Latin Extended letters with digits, the punctuation and the signs
# of the interface texts and the lessons. A font without one of these leaves
# it out, and the browser draws it with the next font of the CSS list.
RANGES = [
    (0x0020, 0x007E),  # ASCII
    (0x00A0, 0x024F),  # Latin-1, Latin Extended-A and -B
    (0x0259, 0x0259),
    (0x02BB, 0x02DD),  # modifier letters
    (0x0300, 0x036F),  # combining accents (a name may come decomposed)
    (0x0391, 0x03C9),  # Greek: the λ of the name, and α, δ, ε in lessons
    (0x1E00, 0x1EFF),  # Latin Extended Additional
    (0x2010, 0x2044),  # dashes, quotes, bullet, ellipsis
    (0x2070, 0x209F),  # superscripts and subscripts
    (0x20A0, 0x20BF),  # currency
    (0x2122, 0x2122),
    (0x2190, 0x2193),  # arrows
    (0x2200, 0x2265),  # mathematical signs
]
# Kerning and accents. No ligatures: the interface turns them off, because
# `->` and `!=` must read as they are typed.
FEATURES = ["kern", "mark", "mkmk", "ccmp", "locl"]


def subset_font(source, weight):
    """The font in `source`, cut down to the weight and the characters."""
    # `recalcTimestamp=False`: the file keeps its own date, so two runs give
    # the same bytes.
    font = TTFont(source, recalcTimestamp=False)
    if weight is not None:
        font = instancer.instantiateVariableFont(
            font, {"wght": weight}, updateFontNames=True
        )
        font.recalcTimestamp = False
    options = subset.Options()
    options.layout_features = FEATURES
    options.hinting = False
    options.name_IDs = ["*"]
    options.recalc_timestamp = False
    cutter = subset.Subsetter(options)
    cutter.populate(unicodes=[c for a, b in RANGES for c in range(a, b + 1)])
    cutter.subset(font)
    font.flavor = "woff2"  # compressed when saved
    return font


def rename(font):
    """Takes the reserved name out of every record that is not legal text."""
    for record in font["name"].names:
        if record.nameID in LEGAL_NAME_IDS:
            continue
        text = record.toUnicode()
        for old, new in RENAMES:
            text = text.replace(old, new)
        record.string = text


def face(family, weight, file):
    drawn = UNICODE_RANGES.get(family)
    unicode_range = f"  unicode-range: {drawn};\n" if drawn else ""
    return (
        "@font-face {\n"
        f'  font-family: "{family}";\n'
        "  font-style: normal;\n"
        f"  font-weight: {weight};\n"
        "  font-display: swap;\n"
        f'  src: url("/fonts/{file}") format("woff2");\n'
        f"{unicode_range}"
        "}\n"
    )


def write(source, client):
    out = client / "fonts"
    for old in out.glob("*.woff2"):
        old.unlink()
    css = (
        "/* Written by tools/fonts/subset.sh: do not edit. The number in each file\n"
        "   name is the start of its SHA-256, so a changed font gets a new address\n"
        "   and browsers may keep the old one forever (_headers, ADR 052). */\n"
    )
    for name, family, css_weight, weight in FONTS:
        font = subset_font(source / f"{name}.ttf", weight)
        if name == "lambdaria-mono":
            rename(font)
        made = source / f"{name}.woff2"
        font.save(made)
        data = made.read_bytes()
        file = f"{name}-{hashlib.sha256(data).hexdigest()[:16]}.woff2"
        (out / file).write_bytes(data)
        licence = (source / f"{name}-OFL.txt").read_bytes()
        (out / f"{name}-OFL.txt").write_bytes(licence)
        css += face(family, css_weight, file)
    (client / "styles" / "fonts.css").write_text(css, encoding="utf-8")


def verify(client):
    """Prints one line per problem; returns whether there was none."""
    problems = []
    folder = client / "fonts"
    css = (client / "styles" / "fonts.css").read_text(encoding="utf-8")
    named = re.findall(r'url\("/fonts/([^"]+)"\)', css)
    files = sorted(p.name for p in folder.glob("*.woff2"))
    if sorted(named) != files:
        problems.append(f"fonts.css names {sorted(named)}, the folder has {files}")
    total = 0
    for name, family, _, _ in FONTS:
        found = [f for f in files if f.startswith(f"{name}-")]
        if len(found) != 1:
            problems.append(f"{name}: expected one file, found {found}")
            continue
        path = folder / found[0]
        data = path.read_bytes()
        total += len(data)
        if found[0] != f"{name}-{hashlib.sha256(data).hexdigest()[:16]}.woff2":
            problems.append(f"{found[0]}: the name is not the start of its SHA-256")
        font = TTFont(path)
        if font.flavor != "woff2":
            problems.append(f"{found[0]}: not a WOFF2 file")
        records = {(r.nameID, r.toUnicode()) for r in font["name"].names}
        text = {i: t for i, t in records}
        # A static or variable instance may say its weight in record 1 and
        # keep the bare family in record 16.
        if text.get(16, text.get(1)) != family:
            problems.append(f"{found[0]}: the family inside is not {family}")
        if any(i not in LEGAL_NAME_IDS and RESERVED in t.lower() for i, t in records):
            problems.append(f"{found[0]}: a name record uses the reserved name")
        if "Open Font License" not in text.get(13, "") or 0 not in text:
            problems.append(f"{found[0]}: copyright or licence record missing")
        # The licence beside it opens with the copyright line of the font.
        licence = folder / f"{name}-OFL.txt"
        first = licence.read_text(encoding="utf-8").splitlines()[0] if licence.exists() else ""
        if first != text.get(0):
            problems.append(f"{licence.name}: missing, or not this font's licence")
        if "Reserved Font Name" in first and name != "lambdaria-mono":
            problems.append(f"{licence.name}: reserves a name this script does not change")
        print(f"{found[0]}: {len(data)} bytes, {len(font.getBestCmap())} characters")
    print(f"total: {total} bytes (limit {MAX_TOTAL})")
    if total > MAX_TOTAL:
        problems.append("the fonts are over the limit")
    for problem in problems:
        print(f"error: {problem}", file=sys.stderr)
    return not problems


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["write", source, client]:
            write(Path(source), Path(client))
        case ["verify", client]:
            sys.exit(0 if verify(Path(client)) else 1)
        case _:
            sys.exit(__doc__)
