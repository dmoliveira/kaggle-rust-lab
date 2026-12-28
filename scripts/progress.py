#!/usr/bin/env python3
"""Reproduce the December 28 score review and export the two boards separately."""

import csv
import html
import json
import re
import sys
from datetime import datetime
from decimal import Decimal
from pathlib import Path

DATA = Path(__file__).resolve().parents[1] / "docs/data"
START = "        <!-- Score changes -->"
END = "        <!-- End score changes -->"
PAIRS = "        <!-- Dal pairs -->"
STOP = "        <!-- End Dal pairs -->"


def read():
    def load(stem):
        return json.loads((DATA / (stem + ".json")).read_text(), parse_float=Decimal)

    return load("results"), load("round")


def number(x):
    if not re.fullmatch(r"[0-9]+\.[0-9]{5}", str(x)):
        raise ValueError("Expected a score with five decimal places")
    return Decimal(x)


def instant(s):
    if not s.endswith("Z"):
        raise ValueError("Time must be UTC")
    return datetime.fromisoformat(s.replace("Z", "+00:00"))


def scored(event):
    return [
        m
        for group in ("models", "blends", "otherEntries")
        for m in event.get(group, [])
        if m.get("publicScore") is not None
    ]


def progress(events, snapshots):
    ids = [e["id"] for e in events]
    if len(set(ids)) != len(ids) or set(ids) != set(snapshots):
        raise ValueError("Missing or ambiguous competition")
    for e in events:
        key = e["id"]
        h = snapshots[key]
        if set(h) != {"opening", "submitted", "firstBoard", "comparison", "current", "leader", "tied"}:
            raise ValueError("Unexpected observation fields")
        if not re.fullmatch(r"[a-z0-9-]+", key):
            raise ValueError("Invalid id")
        direction = {"higher": 1, "lower": -1}[e["direction"]]
        scores = {Decimal(str(m["publicScore"])) for m in scored(e)}
        before = number(h["opening"])
        when = instant(h["submitted"])
        if before not in scores:
            raise ValueError("Unknown first submission")
        for stage in ("firstBoard", "comparison", "current"):
            rec = h[stage]
            if set(rec) != {"at", "best", "rank", "teams"} or not 1 <= rec["rank"] <= rec["teams"]:
                raise ValueError("Invalid board observation")
            value = number(rec["best"])
            at = instant(rec["at"])
            if when > at or value not in scores or direction * (value - before) < 0:
                raise ValueError("Inconsistent progression")
            before, when = value, at
        old, new, early = h["comparison"], h["current"], h["firstBoard"]
        leader = number(h["leader"])
        gap = direction * (leader - before)
        if gap < 0 or (new["rank"] == 1 and gap) or h["tied"] < 1:
            raise ValueError("Impossible public result")
        # A later update to the live journal must preserve the December snapshot.
        if when > instant(e["boardAt"]):
            raise ValueError("Unverified observation")
        if when == instant(e["boardAt"]) and (
            (new["rank"], new["teams"], leader, h["tied"])
            != (e["place"], e["teams"], e["publicLeader"], e["sameScore"])
            or before != max(scores, key=lambda n: direction * n)
        ):
            raise ValueError("Public board mismatch")
        yield {
            "id": key,
            "competition": e["title"],
            "metric": e["metric"],
            "direction": e["direction"],
            "opening": h["opening"],
            "submitted": h["submitted"],
            "first_best": early["best"],
            "first_rank": early["rank"],
            "first_teams": early["teams"],
            "first_at": early["at"],
            "previous": old["best"],
            "previous_rank": old["rank"],
            "previous_teams": old["teams"],
            "previous_at": old["at"],
            "current": new["best"],
            "rank": new["rank"],
            "teams": new["teams"],
            "observed": new["at"],
            "gain": abs(before - number(old["best"])),
            "places_gained": old["rank"] - new["rank"],
            "first": h["leader"],
            "gap": abs(gap),
            "matching_scores": h["tied"],
        }


def closing(events):
    """Only award a place to the entry that matched the team's displayed private result."""
    (event,) = [r for r in events if r["id"] == "dal-06"]
    if event["direction"] != "higher" or instant(event["privateAt"]) < instant("2026-12-28T21:00Z"):
        raise ValueError("Unverified final event")
    names = [
        "Scikit-learn in Rust",
        "Rust ensemble B",
        "Rust ensemble C",
        "Scikit-learn in Rust · Scope D",
        "Scikit-learn in Rust · Focus F",
    ]
    rows = scored(event)
    if [m["name"] for m in rows] != names or event["privateEntry"] not in names:
        raise ValueError("Unknown closing entry")
    if not 1 <= event["privatePlace"] <= event["privateTeams"]:
        raise ValueError("Invalid private rank")
    original = event["iterationSnapshot"]["scores"]
    for code, m in zip("ABCDF", rows, strict=True):
        public, private = (number(m[k]) for k in ("publicScore", "privateScore"))
        if private > event["privateWinner"] or public > event["publicLeader"]:
            raise ValueError("Entry beats the matching leader")
        placed = event["privateEntry"] == m["name"]
        yield {
            "entry": code,
            "name": m["name"],
            "before_close": f"{original[m['name']]:.3f}",
            "public": public,
            "private": private,
            "shift": private - public,
            "public_first": event["publicLeader"],
            "private_first": event["privateWinner"],
            "private_gap": event["privateWinner"] - private,
            "final_rank": event["privatePlace"] if placed else "",
            "teams": event["privateTeams"],
            "observed": event["privateAt"],
        }


def render_rows(items):
    lines = [START]
    for i, r in enumerate(items):

        def data(label, text, note, tone=""):
            return (
                f'              <td data-label="{label}" class="{tone}">{text}<small>{note}</small></td>'
            )

        def place(rank, teams):
            return f"#{rank:,} of {teams:,}"

        shift = r["places_gained"]
        move = f"{abs(shift)} up" if shift > 0 else f"{-shift} down" if shift else "same rank"
        gain = "+" + str(r["gain"]) if r["gain"] else "Same"
        arrow = "↑" if r["direction"] == "higher" else "↓"
        tone = "rise" if shift > 0 else "drop" if shift else ""
        marker = "higher" if r["gain"] else "steady"
        tie = " · tie" if r["matching_scores"] > 1 else ""
        lines.extend(
            [
                f'            <tr data-change="{marker}" data-shift="{shift}" data-order="{i}">',
                f'              <th scope="row"><a href="journal.html#{r["id"]}">{html.escape(r["competition"])}</a>'
                f"<small>{html.escape(r['metric'])} {arrow}</small></th>",
                data("Opening", r["opening"], "first entry"),
                data("First check", r["first_best"], place(r["first_rank"], r["first_teams"])),
                data("Previous", r["previous"], place(r["previous_rank"], r["previous_teams"])),
                data("Latest", r["current"], place(r["rank"], r["teams"]) + tie, "today"),
                data("Score gain", gain, move, tone),
                data("First place", r["first"], f"gap {r['gap']}"),
                "            </tr>",
            ]
        )
    return "\n".join([*lines, END])


def render_pairs(items):
    lines = [PAIRS]
    for r in items:
        code = r["entry"]
        name = {"A": "Opening", "B": "Ensemble", "C": "Ensemble", "D": "Scope", "F": "Focus"}[code]
        lo, hi = Decimal("0.865"), Decimal("0.890")
        start, end = sorted([r["private"], r["public"]])
        if not lo <= start <= end <= hi:
            raise ValueError("Scores outside the chart")

        def pct(x):
            return (x - lo) * 100 / (hi - lo)

        selected = " primary" if r["final_rank"] else ""
        lines.extend(
            [
                f'          <div class="pair{selected}" data-file="{code}" data-public="{r["public"]}" '
                f'data-private="{r["private"]}">',
                f"            <b>{code} <span>{name}</span></b>",
                f'            <div class="track" aria-hidden="true" style="--p:{pct(r["public"]):.3f}%;'
                f'--q:{pct(r["private"]):.3f}%;--left:{pct(start):.3f}%;--right:{100 - pct(end):.3f}%">'
                "<i></i></div>",
                f'            <span class="pub"><span>Public </span>{r["public"]}</span>',
                f'            <span class="priv"><span>Private </span>{r["private"]}</span>',
                "          </div>",
            ]
        )
    return "\n".join([*lines, STOP])


def replace(text):
    markers = (START, END, PAIRS, STOP)
    if not any(x in text for x in markers):
        return text
    if any(text.count(x) != 1 for x in markers) or not text.index(PAIRS) < text.index(STOP) < text.index(
        START
    ) < text.index(END):
        raise ValueError("Invalid progress markers")
    events, snapshot = read()
    text = text.split(PAIRS)[0] + render_pairs(closing(events)) + text.split(STOP)[1]
    return text.split(START)[0] + render_rows(progress(events, snapshot)) + text.split(END)[1]


def export(stream, mode):
    events, snapshot = read()
    if mode not in ("progress", "dal"):
        raise ValueError("Use progress or dal")
    records = list(progress(events, snapshot) if mode == "progress" else closing(events))
    writer = csv.DictWriter(stream, fieldnames=list(records[0]), lineterminator="\n")
    writer.writeheader()
    for row in records:
        if any(isinstance(x, str) and x.lstrip().startswith(("=", "+", "-", "@")) for x in row.values()):
            raise ValueError("Unsafe spreadsheet input")
        writer.writerow(row)


if __name__ == "__main__":
    export(sys.stdout, sys.argv[1] if sys.argv[1:] else "progress")
