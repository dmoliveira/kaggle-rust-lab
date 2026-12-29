#!/usr/bin/env python3
"""Stamp local site dependencies so a change invalidates dependent URLs."""

import hashlib
import html
import json
import re
from pathlib import Path

if __package__:
    from . import blend_summary, housing, iteration_summary, paired, progress, standings
    from .iterations import best_by_column
else:
    import blend_summary
    import housing
    import iteration_summary
    import paired
    import progress
    import standings
    from iterations import best_by_column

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
        if row.get("teamsAt"):
            observed += " · Team count at " + row["teamsAt"].replace("T", " ").replace("Z", " UTC")
        results = [("Public leader", row.get("publicLeader"))] + [
            (m["name"], m.get("publicScore"))
            for m in row["models"] + row.get("blends", []) + row.get("otherEntries", [])
        ]
        values = " · ".join(
            f"{html.escape(label)} <b>{score:.{precision}f}</b>"
            for label, score in results
            if score is not None
        )
        final = []
        if row.get("privatePlace"):
            selected, = [m for m in row["models"] + row.get("blends", []) + row.get("otherEntries", [])
                         if m["name"] == row["privateEntry"]]
            final.append(
                f"            <p>Private rank {row['privatePlace']:,} of {row['privateTeams']:,} · "
                f"{html.escape(selected['name'])} <b>{selected['privateScore']:.{precision}f}</b> · "
                f"Private leader <b>{row['privateWinner']:.{precision}f}</b></p>"
            )
        lines.extend(
            [
                f'          <article id="{html.escape(row["id"])}" class="entry-card">',
                f"            <h3>{html.escape(row['title'])}</h3>",
                f"            <p>{html.escape(row['metric'])} {sign}{position} · {html.escape(observed)}</p>",
                f"            <p>{values}</p>",
                *final,
                "          </article>",
            ]
        )
    return "\n".join([*lines, END])


PICKS = "      <!-- Public highlights -->"
END_PICKS = "      <!-- End public highlights -->"


def highlights(rows):
    """Keep the three selected stories in sync with the dated scoreboard."""
    by_id = {r["id"]: r for r in rows}
    cards = [
        ("delay-09", "min", "offset.html#board", "Explore the held intervals"),
        ("secom-02", "AUC", "groups.html", "Try the validation splits"),
        ("thermal-10", "°C", "journal.html#thermal-10", "Review the experiments"),
    ]
    lines = [PICKS, '      <section class="picks" aria-label="Public results and field notes">']
    for index, (slug, unit, href, link) in enumerate(cards, 1):
        r = by_id[slug]
        best = max if r["direction"] == "higher" else min
        score = best(v for v in best_by_column(r) if v is not None)
        places = r["precision"]
        gap = abs(score - r["publicLeader"])
        if gap:
            detail = f"{gap:.{places}f} behind first"
        elif r.get("sameScore", 1) > 1:
            detail = "Tied at displayed precision"
        else:
            detail = "Public leader"
        when = r["boardAt"]
        display = when[:16].replace("T", " ") + " UTC"
        lines.extend([
            f'        <a href="{href}">',
            f'          <b>{index:02} &nbsp; / &nbsp; Rank {r["place"]:,} of {r["teams"]:,} teams</b>',
            f'          <h2>{html.escape(r["title"])}</h2>',
            f'          <p>{score:.{places}f} {unit} · {detail}</p>',
            f'          <time datetime="{when}">{display}</time>',
            f'          <span>{link} ↗</span>',
            '        </a>',
        ])
    return "\n".join([*lines, "      </section>", END_PICKS])


def stamp(text):
    if PICKS in text or END_PICKS in text:
        if text.count(PICKS) != 1 or text.count(END_PICKS) != 1 or text.index(PICKS) > text.index(END_PICKS):
            raise ValueError("Invalid public highlight markers")
        rows = json.loads((DOCS / "data/results.json").read_text())
        text = text.split(PICKS)[0] + highlights(rows) + text.split(END_PICKS)[1]
    text = blend_summary.replace(text, DOCS / "data/results.json")
    text = iteration_summary.replace(text, DOCS / "data/results.json")
    text = paired.replace(text, DOCS / "data")
    text = progress.replace(text)
    text = standings.replace(text)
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
