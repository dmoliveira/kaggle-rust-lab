"""Build a no-script submission history from the same totals as the score register."""
import html
import json
from pathlib import Path

if __package__:
    from .iterations import chronological
else:
    from iterations import chronological


START = "          <!-- Iteration history -->"
END = "          <!-- End iteration history -->"


def render(events):
    records = chronological(events)
    ids = {m["title"]: m["id"] for m in events}
    lines = [START]
    for r in records:
        gain = r["change"]
        status = "gain" if gain > 0 else "loss" if gain < 0 else "tie"
        when = r["board_utc"]
        time = when[:10] + " · " + when[11:16] + " UTC"
        title = html.escape(r["competition"])
        target = html.escape(ids[r["competition"]])
        name = html.escape(r["entry"])
        rank = f"{r['team_rank']:,} / {r['teams']:,}"
        score = r["candidate"]
        metric = html.escape(r["metric"]) + (" ↑" if r["direction"] == "higher" else " ↓")
        fields = (
            ("Previous best", r["previous_best"]), ("Entry", score),
            ("Change", f"{gain:+f}" if gain else f"{gain:f}"), ("First", r["public_first"]),
            ("Gap to first", r["remaining_gap"]),
        )
        lines.extend([
            f'          <article class="step {status}" data-event="{target}">',
            '            <div class="step-top">',
            f'              <div><a href="journal.html#{target}">{title}</a> <small>{metric}</small></div>',
            f'              <a class="standing" href="{html.escape(r["board"])}">{rank} ↗</a>',
            '            </div>',
            f'            <p class="step-meta"><span>{name}</span><time datetime="{when}">{time}</time></p>',
            '            <dl>',
        ])
        for label, value in fields:
            lines.append(f'              <div><dt>{label}</dt><dd>{value}</dd></div>')
        lines.extend(['            </dl>', '          </article>'])
    return "\n".join([*lines, END])


def replace(text, results: Path):
    if START not in text and END not in text:
        return text
    if text.count(START) != 1 or text.count(END) != 1 or text.index(START) > text.index(END):
        raise ValueError("Malformed iteration history")
    return text.split(START)[0] + render(json.loads(results.read_text())) + text.split(END)[1]
