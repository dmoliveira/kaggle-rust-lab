#!/usr/bin/env python3
"""Stamp local site dependencies so a change invalidates dependent URLs."""

import hashlib
import re
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"
PATTERN = re.compile(
    r"""(?P<quote>["'])(?P<path>(?:assets|data)/[a-z]+\.(?:css|js|json|png))(?:\?v=[a-f0-9]+)?(?P=quote)"""
)


def stamp(text):
    def url(match):
        path = match["path"]
        version = hashlib.sha256((DOCS / path).read_bytes()).hexdigest()[:12]
        quote = match["quote"]
        return f"{quote}{path}?v={version}{quote}"

    return PATTERN.sub(url, text)


def pages():
    # Update JSON references first so new data also changes script URLs.
    yield from sorted((DOCS / "assets").glob("*.js"))
    yield from sorted(DOCS.glob("*.html"))


if __name__ == "__main__":
    for page in pages():
        text = page.read_text()
        updated = stamp(text)
        if text != updated:
            page.write_text(updated)
