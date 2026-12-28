"""Recalculate paired ROC AUC gains and link each trial to its dated board result."""
import csv
import html
import json
import re
import sys
from decimal import Decimal, InvalidOperation
from pathlib import Path

if __package__:
    from .iterations import history
else:
    from iterations import history


DATA = Path(__file__).resolve().parents[1] / "docs" / "data"
START = "        <!-- Paired trials -->"
END = "        <!-- End paired trials -->"
FIELDS = ("event", "label", "unit", "entry", "baseline", "splits", "pairs", "pooled", "interval", "draws")
COLUMNS = ("competition", "trial", "resampling_unit", "seed", "fold", "reference_auc",
           "candidate_auc", "change", "public_reference", "public_candidate", "public_change")


def number(value, minimum=0):
    try:
        score = Decimal(str(value))
    except InvalidOperation as err:
        raise ValueError("Invalid AUC") from err
    if not score.is_finite() or not minimum <= score <= 1:
        raise ValueError("Invalid AUC")
    return score


def trials(events, cases):
    lookup = {event["id"]: event for event in events}
    seen = set()
    for case in cases:
        if set(case) != set(FIELDS) or case["event"] not in lookup:
            raise ValueError("Unreviewed field or competition")
        event = lookup[case["event"]]
        label, unit = case["label"], case["unit"]
        key = (case["event"], label)
        if key in seen or event["metric"] != "ROC AUC" or event.get("publicScoresOnly"):
            raise ValueError("Duplicate or ineligible comparison")
        seen.add(key)
        if not all(re.fullmatch(r"[A-Za-z][A-Za-z0-9 .-]{0,48}", token) for token in (label, unit)):
            raise ValueError("Unrecognised label")
        splits = case["splits"]
        if len(splits) != len(set(splits)) or set(splits) != set(event["foldLabels"]):
            raise ValueError("Check split coverage")
        pairs = []
        for split, (a, b) in zip(splits, case["pairs"], strict=True):
            if not re.fullmatch(r"\d+/\d+", split):
                raise ValueError("Invalid split")
            pairs.append((split, number(a), number(b)))
        gains = [b - a for _, a, b in pairs]
        lo, hi = (number(x, -1) for x in case["interval"])
        if lo > hi or type(case["draws"]) is not int or case["draws"] < 1:
            raise ValueError("Check bootstrap metadata")
        base = number(case["baseline"])
        score = change = None
        if case["entry"] is not None:
            match = [r for r in history(event) if r["entry"] == case["entry"]]
            if len(match) != 1 or base != match[0]["previous_best"]:
                raise ValueError("Reference differs from the reviewed result")
            score, change = match[0]["candidate"], match[0]["change"]
        else:
            reviewed = event["models"] + event.get("blends", []) + event.get("otherEntries", [])
            if base not in {number(m["publicScore"]) for m in reviewed if m.get("publicScore") is not None}:
                raise ValueError("Missing reference")
        yield {
            "event": event, "label": label, "unit": unit, "pairs": pairs,
            "wins": sum(v > 0 for v in gains), "mean": sum(gains) / len(gains),
            "pooled": number(case["pooled"], -1), "low": lo, "high": hi, "draws": case["draws"],
            "base": base, "score": score, "change": change,
        }


def read(data=DATA):
    def load(name):
        return json.loads((data / name).read_text(encoding="utf-8"), parse_float=Decimal)
    return trials(load("results.json"), load("checks.json"))


def export(file):
    out = csv.writer(file, lineterminator="\n")
    out.writerow(COLUMNS)
    for t in read():
        title = t["event"]["title"]
        if title.lstrip().startswith(("=", "+", "-", "@")):
            raise ValueError("Unsafe competition title")
        for split, a, b in t["pairs"]:
            out.writerow([title, t["label"], t["unit"], *split.split("/"), a, b, b - a,
                          t["base"], t["score"], t["change"]])


def signed(x, places=6):
    return f"{x:+.{places}f}".replace("-", "−") if x else f"{x:.{places}f}"


def render(checks):
    lines = [START]
    for t in checks:
        event = t["event"]
        title, link = html.escape(event["title"]), html.escape(event["id"])
        label, unit = html.escape(t["label"]), html.escape(t["unit"].lower())
        change = t["change"]
        if change is None:
            board = "Held back"
        else:
            board = signed(change, event["precision"])
        lines.extend([
            '        <details class="trial">',
            '          <summary>',
            f'            <span class="trial-name">{title} · {label}</span>',
            f'            <span>Folds won <b>{t["wins"]} / {len(t["pairs"])}</b></span>',
            f'            <span>Mean Δ <b>{signed(t["mean"])}</b></span>',
            f'            <span>Kaggle Δ <b>{board}</b></span>',
            '          </summary>',
            f'          <p>Pooling the held-out predictions gave a change of {signed(t["pooled"])}. '
            f'The 95% interval across {t["draws"]:,} draws by {unit} ran from '
            f'{signed(t["low"])} to {signed(t["high"])}. '
            f'<a href="journal.html#{link}">See the {title} results</a>.</p>',
            '          <table><thead><tr><th scope="col">Seed / fold</th><th scope="col">Earlier</th>'
            '<th scope="col">Trial</th><th scope="col">Change</th></tr></thead><tbody>',
        ])
        for split, a, b in t["pairs"]:
            lines.append(f'            <tr><th scope="row">{split}</th><td>{a:.6f}</td>'
                         f'<td>{b:.6f}</td><td>{signed(b - a)}</td></tr>')
        lines.extend(['          </tbody></table>', '        </details>'])
    return "\n".join([*lines, END])


def replace(text, data):
    if START not in text and END not in text:
        return text
    if text.count(START) != 1 or text.count(END) != 1 or text.index(END) < text.index(START):
        raise ValueError("Malformed paired trials")
    return text.split(START)[0] + render(read(data)) + text.split(END)[1]


if __name__ == "__main__":
    export(sys.stdout)
