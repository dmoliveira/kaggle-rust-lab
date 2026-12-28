"""Audit the House Prices experiment using only published aggregate errors."""
import csv
import json
import math
from pathlib import Path
import sys

DATA = Path(__file__).resolve().parents[1] / "docs/data/housing.json"
START = "        <!-- Housing comparison -->"
END = "        <!-- End housing comparison -->"
NAMES = ("prior", "combined")


def pooled(rows):
    """Pool squared errors over disjoint rows. Overlapping repeats stay separate."""
    n = sum(r["homes"] for r in rows)
    if not n:
        raise ValueError("select a nonempty set of sales")
    return {k: math.sqrt(math.fsum(r["homes"] * r[k] ** 2 for r in rows) / n)
            for k in NAMES}


def check(dataset):
    folds, years = dataset["folds"], dataset["years"]
    expected = [(s, k) for s in (42, 73, 101) for k in range(1, 6)]
    if [(r["seed"], r["fold"]) for r in folds] != expected:
        raise ValueError("expected three ordered runs of five distinct folds")
    if [r["year"] for r in years] != [2008, 2009, 2010]:
        raise ValueError("unexpected sales year")
    for r in [*folds, *years, dataset["consensus"], dataset["future"]]:
        if type(r["homes"]) is not int or r["homes"] < 1:
            raise ValueError("invalid number of homes")
        if not all(type(r[k]) in (int, float) and math.isfinite(r[k]) and r[k] >= 0 for k in NAMES):
            raise ValueError("invalid error")
    if any(sum(r["homes"] for r in folds if r["seed"] == s) != dataset["consensus"]["homes"]
           for s in (42, 73, 101)):
        raise ValueError("unequal populations across seeds")
    future = dataset["future"]
    if future["homes"] != sum(r["homes"] for r in years) or any(
            abs(pooled(years)[k] - future[k]) > 2e-10 for k in NAMES):
        raise ValueError("pooled error does not match the individual years")
    left, right = dataset["interval"]
    if not left <= dataset["consensus"]["prior"] - dataset["consensus"]["combined"] <= right:
        raise ValueError("check published resampling bounds")
    return dataset


def read(path=DATA):
    return check(json.loads(path.read_text(encoding="utf-8")))


def export(file):
    data = read()
    w = csv.writer(file, lineterminator="\n")
    w.writerow(["test", "seed", "fold", "year", "homes", "earlier_rmsle",
                "combined_rmsle", "rmsle_reduction"])
    for name in ("folds", "years"):
        for row in data[name]:
            a, b = (row[k] for k in NAMES)
            w.writerow([name, row.get("seed", ""), row.get("fold", ""), row.get("year", ""),
                        row["homes"], f"{a:.10f}", f"{b:.10f}", f"{a-b:.10f}"])


def render(data):
    lines = [START, '        <fieldset id="sale-years">', '          <legend>Which years count?</legend>']
    for r in data["years"]:
        a, b = (r[k] for k in NAMES)
        gain = a - b
        sign = "+" if gain > 0 else "−" if gain < 0 else ""
        lines.append(
            f'          <label><input type="checkbox" checked value="{r["year"]}" '
            f'data-homes="{r["homes"]}" data-before="{a}" data-after="{b}">'
            f'<b>{r["year"]}</b><span>{r["homes"]} sales</span>'
            f'<span>{a:.6f} → {b:.6f}</span><b>{sign}{abs(gain):.6f}</b></label>')
    f = data["future"]
    lines.extend(['        </fieldset>',
                  '        <p class="sale-result"><output id="sale-result" aria-live="polite">'
                  f'All {f["homes"]} sales · {f["prior"]:.6f} → {f["combined"]:.6f} RMSLE'
                  '</output></p>', END])
    return "\n".join(lines)


def replace(text, data=DATA):
    if START not in text and END not in text:
        return text
    if text.count(START) != 1 or text.count(END) != 1 or text.index(END) < text.index(START):
        raise ValueError("invalid housing markers")
    return text.split(START)[0] + render(read(data)) + text.split(END)[1]


if __name__ == "__main__":
    export(sys.stdout)
