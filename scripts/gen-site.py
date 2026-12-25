#!/usr/bin/env python3
"""Écrit la page de présentation (docs/index.html et docs/fr/index.html) depuis scripts/site/."""
import re, sys
from pathlib import Path

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here / "site"))
sys.dont_write_bytecode = True
from texts import EN, FR  # noqa: E402

template = (here / "site" / "template.html").read_text()
assert EN.keys() == FR.keys(), EN.keys() ^ FR.keys()
for texts, out in ((EN, "index.html"), (FR, "fr/index.html")):
    page = re.sub(r"\{\{(\w+)\}\}", lambda m: texts[m[1]], template)
    (here.parent / "docs" / out).write_text(page)
    print("✓ docs/" + out)
