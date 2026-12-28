#!/usr/bin/env python3
"""Generate the offline Markdown catalog from the reviewed public snapshot."""

import json
from collections import Counter
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
URL = "https://www.kaggle.com/competitions/"


def format_bytes(value):
    if not value:
        return "—"
    for unit in ("B", "KiB", "MiB", "GiB", "TiB"):
        if value < 1024:
            return f"{value:.2f} {unit}" if unit != "B" else f"{value} B"
        value /= 1024
    raise ValueError("Unexpected size")


def clean(text):
    out = escape(text, quote=False)
    for token in r"\|`*_[]":
        out = out.replace(token, "\\" + token)
    return out


def group(r):
    if r["storage"] == "Over budget":
        return "Over budget"
    if r["storage"] == "Unknown":
        return "Unknown size"
    if r["access"] == "Hold":
        return "Participation on hold"
    if r["access"] == "Course check":
        return "Check course or cohort"
    if "priority" in r:
        return "Ranked shortlist"
    return {
        "Direct": "Other direct fits",
        "Adapt": "Needs adaptation",
        "Specialist": "Specialist approach",
        "Review": "Needs task review",
    }[r["fit"]]


def cutoff(row):
    return min(row["entry"] or row["deadline"], row["deadline"])


def objective(row):
    if row["direction"] == "Judged":
        return "Judged"
    symbol = {"Maximise": "↑", "Minimise": "↓", "Unknown": "?"}[row["direction"]]
    flag = {
        "Check formula": " · verify formula",
        "Check conflict": " · source conflict",
    }.get(row["metricSource"], "")
    return clean(row["metric"]) + " " + symbol + flag


def render(data):
    rows = data["rows"]
    counts = Counter(group(r) for r in rows)
    sections = [
        "Ranked shortlist",
        "Over budget",
        "Unknown size",
        "Participation on hold",
        "Check course or cohort",
        "Other direct fits",
        "Needs adaptation",
        "Specialist approach",
        "Needs task review",
    ]
    lines = [
        "# Competition register",
        "",
        f"**{len(rows)} public listings · {data['asOf'][:10]} UTC** · [Interactive explorer](https://dmoliveira.github.io/kaggle-rust-lab/) · [How we screened them](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#method)",
        "",
        "Each competition appears once. Storage exceptions come before participation flags. See the entry column for both. The shortlist follows research priority. Over-budget rows run largest first. Other sections follow the earliest known cutoff.",
        "",
        "↑ means maximise and ↓ means minimise. A question mark means the direction is uncertain. Check flagged metrics on the host evaluation page before choosing a loss. Team counts can lag the leaderboard.",
        "",
        "Working space is the archive plus twice the extracted bytes, with a 48 GiB cap. Stage means more than half the cap. A dash flags missing or placeholder information. Dates are UTC. Ongoing follows the Kaggle UI. A missing entry date is inconclusive. Check host rules before acting.",
        "",
    ]
    lines += [
        " · ".join(
            f"[{name} ({counts[name]})](#{name.lower().replace(' ', '-')})"
            for name in sections
        ),
        "",
    ]
    for name in sections:
        section = [r for r in rows if group(r) == name]
        if name == "Over budget":
            section.sort(key=lambda r: -r["working"])
        elif name != "Ranked shortlist":
            section.sort(key=lambda r: (cutoff(r), r["slug"]))
        lines += [
            "## " + name,
            "",
            "| Competition | Task | Metric | Enter by | Final | Teams | Archive | Extracted | Working | Rust | Entry |",
            "|---|---|---|---|---|---:|---:|---:|---:|---|---|",
        ]
        for r in section:
            title = clean(r["title"])
            url = URL + r["slug"]
            if "priority" in r:
                title = str(r["priority"]) + ". " + title
            date = (
                "Ongoing" if r["category"] == "Getting Started" else r["deadline"][:10]
            )
            plan = format_bytes(r["working"])
            if r["storage"] == "Stage":
                plan += " (stage)"
            lines.append(
                "| "
                + " | ".join(
                    [
                        f"[{title}]({url})",
                        clean(r["kind"]),
                        objective(r),
                        (r["entry"] or "—")[:10],
                        date,
                        str(r["teams"]),
                        format_bytes(r["archive"]),
                        format_bytes(r["extracted"]),
                        plan,
                        r["fit"],
                        f"[{r['access']}]({url}/rules)",
                    ]
                )
                + " |"
            )
        lines.append("")
    lines += [
        "Based on [Meta Kaggle](https://www.kaggle.com/datasets/kaggle/meta-kaggle), with editorial annotations. [Provenance](SOURCES.md).",
        "",
    ]
    return "\n".join(lines)


if __name__ == "__main__":
    source = json.loads((ROOT / "docs/data/competitions.json").read_text())
    (ROOT / "CATALOG.md").write_text(render(source))
