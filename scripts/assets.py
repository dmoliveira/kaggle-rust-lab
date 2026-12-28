#!/usr/bin/env python3
"""Stamp local site dependencies so a change invalidates dependent URLs."""

import hashlib
import html
import json
import re
from pathlib import Path

if __package__:
    from . import blend_summary, housing, iteration_summary, paired
else:
    import blend_summary
    import housing
    import iteration_summary
    import paired

DOCS = Path(__file__).resolve().parents[1] / "docs"
PATTERN = re.compile(
    r"""(?P<quote>["'])(?P<path>(?:assets|data)/[a-z]+\.(?:css|js|json|png))(?:\?v=[a-f0-9]+)?(?P=quote)"""
)


START = "          <!-- Reviewed score summaries -->"
END = "          <!-- End score summaries -->"


def summaries(rows):
    """Keep bookmarked scores readable even when scripts or the data request fail."""
    lines = [START]
    for row in rows:
        precision = row["precision"]
        sign = "↑" if row["direction"] == "higher" else "↓"
        position = ""
        if row.get("place") and row.get("teams"):
            position = f" · Rank {row['place']:,} of {row['teams']:,}"
        observed = row["boardAt"].replace("T", " ").replace("Z", " UTC")
        results = [("Public leader", row.get("publicLeader"))] + [
            (m["name"], m.get("publicScore"))
            for m in row["models"] + row.get("blends", []) + row.get("otherEntries", [])
        ]
        values = " · ".join(
            f"{html.escape(label)} <b>{score:.{precision}f}</b>"
            for label, score in results
            if score is not None
        )
        lines.extend(
            [
                f'          <article id="{html.escape(row["id"])}" class="entry-card">',
                f"            <h3>{html.escape(row['title'])}</h3>",
                f"            <p>{html.escape(row['metric'])} {sign}{position} · {html.escape(observed)}</p>",
                f"            <p>{values}</p>",
                "          </article>",
            ]
        )
    return "\n".join([*lines, END])


def stamp(text):
    text = blend_summary.replace(text, DOCS / "data/results.json")
    text = iteration_summary.replace(text, DOCS / "data/results.json")
    text = paired.replace(text, DOCS / "data")
    text = housing.replace(text, DOCS / "data/housing.json")
    if START in text or END in text:
        if (
            text.count(START) != 1
            or text.count(END) != 1
            or text.index(START) > text.index(END)
        ):
            raise ValueError("Invalid score summary markers")
        rows = json.loads((DOCS / "data/results.json").read_text())
        text = text.split(START)[0] + summaries(rows) + text.split(END)[1]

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
