#!/usr/bin/env python3
"""Subset a font to the characters another font covers, as WOFF2.

Cairn ships Iosevka Aile cut down to JetBrains Mono's character set, so the
two faces cover the same text and the bundle stays small. Both are under the
SIL Open Font License; see assets/fonts/OFL-*.txt.

Usage: scripts/subset_font.py SOURCE REFERENCE OUT
    SOURCE     the full font (woff2, ttf or otf), e.g. iosevka-aile-400.woff2
    REFERENCE  the font whose characters to keep, e.g. assets/fonts/jetbrains-mono-400.woff2
    OUT        where the subset goes, e.g. assets/fonts/iosevka-aile-400.woff2

Needs fontTools and brotli (pip install fonttools brotli).
"""

import sys

from fontTools import subset
from fontTools.ttLib import TTFont


def main() -> int:
    if len(sys.argv) != 4:
        print(__doc__, file=sys.stderr)
        return 2
    source, reference, out = sys.argv[1:]
    keep = set(TTFont(reference).getBestCmap())
    font = TTFont(source)
    kept = len(keep & set(font.getBestCmap()))
    options = subset.Options()
    options.flavor = "woff2"
    options.layout_features = ["*"]
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=keep)
    subsetter.subset(font)
    font.flavor = "woff2"
    font.save(out)
    print(f"{out}: {kept} of the reference's {len(keep)} characters kept")
    return 0


if __name__ == "__main__":
    sys.exit(main())
