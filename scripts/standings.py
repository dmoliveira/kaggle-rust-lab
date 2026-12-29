"""Build a dated, static standings table from checked public observations."""
import csv
import html
import re
from datetime import datetime, timedelta
from decimal import Decimal
from pathlib import Path

START = "      <!-- Standings snapshot -->"
END = "      <!-- End standings snapshot -->"
COLUMNS = (
    "competition title metric direction first previous best leader rank teams "
    "first_rank first_teams score_utc rank_utc deadline_utc final_score final_rank final_leader"
).split()


def parse_time(value):
    return datetime.strptime(value, "%Y-%m-%dT%H:%M:%SZ")


def rank(row, field="rank", count="teams"):
    return f"{int(row[field]):,} / {int(row[count]):,}"


def validate(records):
    """Fail if a board is ambiguous or an improvement points the wrong way."""
    slugs = set()
    for r in records:
        slug = r["competition"]
        if not re.fullmatch(r"[a-z0-9-]+", slug) or slug in slugs:
            raise ValueError("Invalid or repeated competition")
        slugs.add(slug)
        if r["direction"] not in ("higher", "lower") or not r["metric"] or not r["title"]:
            raise ValueError("Missing metric or title")
        sign = 1 if r["direction"] == "higher" else -1
        for a, b in (("first_rank", "first_teams"), ("rank", "teams")):
            if not 1 <= int(r[a]) <= int(r[b]):
                raise ValueError("Rank outside field")
        keys = ["first", "best", "leader"]
        if r["previous"]:
            keys.insert(1, "previous")
        if not all(re.fullmatch(r"\d+(\.\d+)?", r[k]) for k in keys):
            raise ValueError("Invalid displayed score")
        order = [sign * Decimal(r[k]) for k in keys]
        if order != sorted(order):
            raise ValueError("Scores are out of order")
        if int(r["rank"]) == 1 and order[-1] != order[-2]:
            raise ValueError("First place does not match leader")
        observed = max(parse_time(r[k]) for k in ("score_utc", "rank_utc"))
        deadline = parse_time(r["deadline_utc"]) if r["deadline_utc"] else None
        final = [bool(r[k]) for k in ("final_score", "final_rank", "final_leader")]
        if any(final):
            if not all(final) or not deadline or deadline > observed:
                raise ValueError("Unconfirmed final")
            if not 1 <= int(r["final_rank"]) <= int(r["teams"]):
                raise ValueError("Invalid final rank")
            if sign * (Decimal(r["final_leader"]) - Decimal(r["final_score"])) < 0:
                raise ValueError("Final leader trails the entry")
        elif deadline and deadline < observed:
            raise ValueError("Separate closed competitions from current standings")
    if not slugs:
        raise ValueError("No records")


def gap(r):
    return str(abs(Decimal(r["best"]) - Decimal(r["leader"])))


def link(r):
    title = html.escape(r["title"])
    url = "https://www.kaggle.com/competitions/" + r["competition"] + "/leaderboard"
    return f'<a href="{url}">{title}</a>'


def one_row(r, last):
    place, teams = int(r["rank"]), int(r["teams"])
    before, count = int(r["first_rank"]), int(r["first_teams"])
    trend = (place - 1) / max(1, teams - 1)
    start = (before - 1) / max(1, count - 1)
    expiry = parse_time(r["deadline_utc"]) if r["deadline_utc"] else None
    soon = int(bool(expiry and last <= expiry < last + timedelta(hours=72)))
    close = expiry.strftime("%d %b %Y · %H:%M UTC") if expiry else "Ongoing practice"
    delta = "Level" if not Decimal(gap(r)) else "Gap " + gap(r)
    metric = html.escape(r["metric"]) + (" ↑" if r["direction"] == "higher" else " ↓")
    previous = r["previous"] or "—"
    highlights = " lead" if place == 1 else ""
    return f'''            <tr data-place="{place}" data-field="{teams}" data-soon="{soon}"
                data-deadline="{r["deadline_utc"]}" class="board-row{highlights}">
              <th scope="row">{link(r)}<small>{metric}</small><small>{close}</small></th>
              <td data-label="Opening">{r["first"]}<small>{rank(r, "first_rank", "first_teams")}</small></td>
              <td data-label="Previous">{previous}</td>
              <td data-label="Our best"><strong>{r["best"]}</strong></td>
              <td data-label="Leader">{r["leader"]}<small>{delta}</small></td>
              <td data-label="Rank / teams"><b>{rank(r)}</b>
                <span class="field" aria-hidden="true" style="--start:{start*100:.3f}%;--now:{trend*100:.3f}%">
                  <i></i><i></i>
                </span>
              </td>
            </tr>'''


def content(records):
    validate(records)
    live = [r for r in records if not r["final_score"]]
    final = [r for r in records if r["final_score"]]
    times = [parse_time(r[k]) for r in records for k in ("score_utc", "rank_utc")]
    when = max(times)
    if not live or (when - min(times)) > timedelta(minutes=30):
        raise ValueError("Use a single public refresh")
    stamp = min(times).strftime("%d %b %Y · %H:%M") + "–" + when.strftime("%H:%M UTC")
    n = len(live)
    won = sum(int(r["rank"]) == 1 for r in live)
    top = sum(int(r["rank"]) <= 10 for r in live)
    better = sum(Decimal(r["first"]) != Decimal(r["best"]) for r in live)
    sort = lambda r: (int(r["rank"]), -int(r["teams"]), r["title"])
    rows = "\n".join(one_row(r, when) for r in sorted(live, key=sort))
    closed = []
    for r in final:
        closed.append(f'''        <section class="closed" aria-label="Final result">
          <div><p class="overline">Final · {html.escape(r["metric"])}</p><h2>{link(r)}</h2>
            <p>Opening {r["first"]} · Previous {r["previous"] or "—"} · Public best {r["best"]} ({rank(r)})</p></div>
          <div><p class="overline">Final rank</p><b>{rank(r, "final_rank")}</b></div>
          <div><p class="overline">Our private score</p><b>{r["final_score"]}</b></div>
          <div><p class="overline">Winning score</p><b>{r["final_leader"]}</b></div>
        </section>''')
    final_html = "\n".join(closed)
    return f'''{START}
      <section class="mast">
        <div>
          <p class="overline">Standings &nbsp; / &nbsp; {stamp}</p>
          <h1>Where we stand</h1>
          <p>We improved our opening score in <b>{better} of {n}</b> open competitions shown here. Public ranks can change until the host scores the final entries.</p>
        </div>
        <dl>
          <div><dt>Ranked first</dt><dd>{won}</dd></div>
          <div><dt>In the top ten</dt><dd>{top}</dd></div>
          <div><dt>Final results</dt><dd>{len(final)}</dd></div>
        </dl>
      </section>
      <section class="reports" aria-labelledby="active">
        <div class="heading"><h2 id="active">Open competitions</h2>
          <a download href="data/standings.csv">Download scores ↓</a>
        </div>
        <div class="options" hidden>
          <div role="group" aria-label="Filter competitions">
            <button type="button" data-show="all" aria-pressed="true">All</button>
            <button type="button" data-show="top" aria-pressed="false">Top ten</button>
            <button type="button" data-show="big" aria-pressed="false">100+ teams</button>
            <button type="button" data-show="soon" aria-pressed="false">Closing within 72 hours</button>
          </div>
          <label>Order by <select id="sort">
            <option value="place">Rank</option><option value="ratio">Rank ÷ teams</option>
            <option value="field">Largest field</option><option value="deadline">Deadline</option>
          </select></label>
        </div>
        <p class="key" id="notes"><span id="count" aria-live="polite">{n} of {n}</span>
          <span><i class="open-dot"></i> Opening rank</span>
          <span><i class="now-dot"></i> Latest rank</span>
          <span>First on the left, last on the right. <a href="#method">How to read this</a></span>
        </p>
        <table aria-describedby="notes">
          <thead><tr><th scope="col">Competition</th><th scope="col">Opening</th><th scope="col">Previous</th>
            <th scope="col">Our best</th><th scope="col">Leader</th><th scope="col">Rank / teams</th></tr></thead>
          <tbody>
{rows}
          </tbody>
        </table>
        <p id="empty" hidden>No competitions match this filter.</p>
      </section>
{final_html}
{END}'''


def replace(text, path=None):
    if START not in text and END not in text:
        return text
    if text.count(START) != 1 or text.count(END) != 1 or text.index(START) > text.index(END):
        raise ValueError("Invalid standings markers")
    if path is None:
        path = Path(__file__).resolve().parents[1] / "docs/data/standings.csv"
    with path.open(encoding="utf-8", newline="") as stream:
        source = csv.DictReader(stream)
        if source.fieldnames != COLUMNS:
            raise ValueError("Unexpected standings columns")
        rows = list(source)
    return text.split(START)[0] + content(rows) + text.split(END)[1]
