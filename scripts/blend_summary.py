"""Generate only the reviewed public scores and paired fold differences for the first slate."""
import html
import json
from decimal import Decimal

START = "          <!-- Blend scores -->"
END = "          <!-- End blend scores -->"
PUBLIC = ("attrition-01", "secom-02", "strela-03", "space-05")
FOLDS = ("attrition-01", "secom-02", "house-04", "space-05", "bank-08", "delay-09")


def summary(rows):
    by_id = {row["id"]: row for row in rows}
    lines = [START]
    folds = []
    for name in PUBLIC:
        event = by_id[name]
        if event["direction"] != "higher" or len(event["blends"]) != 1:
            raise ValueError(f"Review the public comparison for {name}")
        solo = max(Decimal(str(m["publicScore"])) for m in event["models"])
        blend = Decimal(str(event["blends"][0]["publicScore"]))
        leader = Decimal(str(event["publicLeader"]))
        change = blend - solo
        direction = "delta-plus" if change > 0 else "delta-minus"
        title, metric = html.escape(event["title"]), html.escape(event["metric"])
        lines.extend([
            '          <div class="board-event">',
            f'            <div><a href="journal.html#{name}">{title}</a><small>{metric}</small></div>',
            f'            <span class="number" data-name="Best solo">{solo:.5f}</span>',
            f'            <span class="number" data-name="Blend">{blend:.5f}</span>',
            f'            <span class="number {direction}" data-name="Change">{change:+.5f}</span>',
            f'            <span class="number" data-name="First">{leader:.5f}</span>',
            '          </div>',
        ])
    for name in FOLDS:
        event = by_id[name]
        if event.get("publicScoresOnly") or len(event["blends"]) != 1:
            raise ValueError(f"Missing public paired scores for {name}")
        sign = {"higher": 1, "lower": -1}[event["direction"]]
        reference = max(event["models"], key=lambda m: sign * m["mean"])
        if reference["name"] != "Scikit-learn in Rust":
            raise ValueError(f"Review the fixed reference for {name}")
        joint = event["blends"][0]
        paired = joint["scores"], reference["scores"]
        n = len(paired[0])
        labels = event.get("foldLabels", [str(i + 1) for i in range(n)])
        if len(paired[1]) != n or n not in (5, 15) or len(labels) != n:
            raise ValueError(f"Invalid fold data in {name}")
        deltas = [float(sign * (Decimal(str(a)) - Decimal(str(b)))) for a, b in zip(*paired)]
        public = None
        if joint["publicScore"] is not None:
            public = float(sign * (Decimal(str(joint["publicScore"])) -
                                   Decimal(str(reference["publicScore"]))))
        folds.append(dict(id=name, title=event["title"], metric=event["metric"],
                          labels=labels, deltas=deltas, public=public))
    data = json.dumps(folds, ensure_ascii=False, separators=(",", ":"), allow_nan=False)
    data = data.replace("<", r"\u003c")
    return "\n".join(lines + [f'          <script id="paired" type="application/json">{data}</script>', END])


def replace(text, source):
    if START not in text and END not in text:
        return text
    if text.count(START) != 1 or text.count(END) != 1 or text.index(END) < text.index(START):
        raise ValueError("Invalid blend summary markers")
    rows = json.loads(source.read_text(encoding="utf-8"))
    return text.split(START)[0] + summary(rows) + text.split(END)[1]


def export(rows, stream):
    """Export paired, published folds only. A positive delta always favours the blend."""
    import csv

    summary(rows)  # Apply the same scope, shape and reference checks as the article.
    by_id = {row["id"]: row for row in rows}
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(("competition", "metric", "direction", "fold", "tabrivet",
                     "scikit_learn_rust", "blend", "gain_over_scikit_learn_rust",
                     "outcome", "lab_report"))
    for key in FOLDS:
        event = by_id[key]
        sign = 1 if event["direction"] == "higher" else -1
        models = {model["name"]: model["scores"] for model in event["models"]}
        combined = event["blends"][0]["scores"]
        labels = event.get("foldLabels", [str(i + 1) for i in range(len(combined))])
        if len(models["TabRivet"]) != len(combined):
            raise ValueError(f"Unpaired results in {key}")
        for i, label in enumerate(labels):
            base = Decimal(str(models["Scikit-learn in Rust"][i]))
            mix = Decimal(str(combined[i]))
            gain = sign * (mix - base)
            outcome = "win" if gain > 0 else "loss" if gain < 0 else "tie"
            # A textual prefix keeps spreadsheet apps from reading 42/5 as a date.
            cells = (event["title"], event["metric"], event["direction"], "Fold " + label,
                     models["TabRivet"][i], base, mix, format(gain, "f"), outcome,
                     f"https://dmoliveira.github.io/kaggle-rust-lab/journal.html#{key}")
            if any(str(v).lstrip().startswith(("=", "+", "-", "@")) for v in cells[:4]):
                raise ValueError("Unsafe spreadsheet cell")
            writer.writerow(cells)


if __name__ == "__main__":
    import sys
    from pathlib import Path

    source = Path(__file__).resolve().parents[1] / "docs/data/results.json"
    export(json.loads(source.read_text(encoding="utf-8"), parse_float=Decimal), sys.stdout)
