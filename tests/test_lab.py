import csv
import io
import json
import math
import statistics
import unittest
from collections import Counter
from datetime import date, datetime
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlsplit

from scripts import assets, catalog, iterations, scan, workspace

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / "docs"


def load(name):
    return json.loads((DOCS / "data" / (name + ".json")).read_text())


class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links, self.ids = [], []

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if "id" in a:
            self.ids.append(a["id"])
        self.links.extend(a[key] for key in ("href", "src") if key in a)


class TestSurvey(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = load("competitions")
        cls.rows = cls.data["rows"]
        cls.slugs = {r["slug"] for r in cls.rows}

    def test_directory(self):
        self.assertEqual(len(self.slugs), len(self.rows))
        self.assertEqual(len(self.rows), 506)
        self.assertEqual(scan.fingerprint(self.rows), self.data["directoryCheck"])
        self.assertEqual(self.data["directoryCheck"], 1967964296)
        self.assertEqual(sum(r["category"] == "Community" for r in self.rows), 483)
        self.assertEqual(sum(r["format"] == "Hackathon" for r in self.rows), 29)
        self.assertEqual(sum(r["tier"] for r in self.rows), 5)
        self.assertEqual(
            [r["priority"] for r in self.rows if "priority" in r], list(range(1, 23))
        )
        for row in self.rows:
            self.assertRegex(row["slug"], r"^[A-Za-z0-9_-]+$")
            self.assertLessEqual(row["start"], self.data["asOf"])
            self.assertGreater(row["deadline"], self.data["asOf"])
            self.assertNotIn(row.get("access"), [None, "Approved"])
            self.assertTrue(
                {
                    "rules",
                    "overview",
                    "user",
                    "email",
                    "token",
                    "description",
                }.isdisjoint(k.lower() for k in row)
            )

    def test_reviewed_delta(self):
        new = {r["slug"] for r in self.rows if r.get("new")}
        old = set(self.data["expired"])
        self.assertEqual(new, set(self.data["added"]))
        self.assertEqual((len(new), len(old)), (4, 2))
        self.assertTrue(self.slugs.isdisjoint(old))
        self.assertEqual(old, {"exp-7-2026", "ai-team-msk-molecular-spectra"})
        self.assertNotIn("dal-tabular-turing", self.slugs)
        self.assertEqual(sum(r["archive"] is None and r["slug"] in new for r in self.rows), 4)
        indexed = [r for r in self.rows if r["slug"] not in new]
        self.assertEqual((len(indexed), scan.fingerprint(indexed)), (502, 1759038090))
        self.assertEqual(self.data["indexRows"], len(indexed))
        self.assertEqual(self.data["indexCheck"], scan.fingerprint(indexed))
        self.assertEqual(self.data["asOf"], "2026-12-29T23:16:45Z")

    def test_objectives(self):
        self.assertEqual(Counter(r["direction"] for r in self.rows),
                         {"Maximise": 351, "Minimise": 122, "Judged": 30, "Unknown": 3})
        flags = Counter(r["metricSource"] for r in self.rows)
        self.assertEqual((flags["Check conflict"], flags["Check formula"]), (19, 16))
        for row in self.rows:
            self.assertTrue(row["kind"].strip() and row["metric"].strip())
            if row["format"] == "Hackathon":
                self.assertEqual(catalog.objective(row), "Judged")
            if row["metricSource"].startswith("Check"):
                self.assertRegex(catalog.objective(row), "verify formula|source conflict")
        rows = {r["slug"]: r for r in self.rows}
        self.assertEqual(catalog.objective(rows["2027-food-matching-challenge"]), "ROC AUC ↑")
        self.assertEqual(catalog.objective(rows["house-prices-advanced-regression-techniques"]), "RMSLE ↓")
        self.assertEqual(rows["grinch-brings-back-christmas"]["access"], "Hold")

    def test_reviewed_host_limits(self):
        by_slug = {r["slug"]: r for r in self.rows}
        for slug, max_team, daily in [
            ("playground-series-s6e12", 3, 5),
            ("secom-defect-detection-challenge", 3, 5),
            ("strela-challenge", 1, 3),
        ]:
            row = by_slug[slug]
            self.assertEqual((row["maxTeam"], row["daily"]), (max_team, daily))

    def test_sizes(self):
        self.assertEqual(
            Counter(r["storage"] for r in self.rows),
            {"Fits": 467, "Stage": 3, "Over budget": 3, "Unknown": 33},
        )
        self.assertEqual(self.data["budgetGiB"] * workspace.GIB, workspace.CAP)
        self.assertEqual(self.data["reserveGiB"] * workspace.GIB, workspace.RESERVE)
        for r in self.rows:
            self.assertEqual(r["working"], workspace.footprint(r))
            self.assertEqual(r["storage"], workspace.storage(r))
        adequate = [
            r
            for r in self.rows
            if r["storage"] in ("Stage", "Fits")
            and r["access"] not in ("Course check", "Hold")
            and r["fit"] == "Direct"
        ]
        self.assertEqual(len(adequate), 133)
        self.assertEqual(sum(r["fit"] == "Direct" for r in self.rows), 202)
        self.assertEqual(sum(r["access"] == "Hold" for r in self.rows), 30)

    def test_access_and_archive_checks(self):
        rows = {r["slug"]: r for r in self.rows}
        self.assertEqual(rows["asia-2027-sci-rehab-recovery-prediction-challenge"]["access"], "Hold")
        self.assertEqual(rows["housing-price-prediction-2026"]["extracted"], 38209)
        self.assertEqual(rows["predict-spotify-track-popularity"]["extracted"], 20319385)
        self.assertEqual(rows["bank-customer-churn-prediction-challeng-zhenliu"]["extracted"], 2152330)

    def test_fresh_listings_require_separate_size_and_rules_checks(self):
        rows = {r["slug"]: r for r in self.rows}
        for slug in self.data["added"]:
            row = rows[slug]
            self.assertGreater(row["extracted"], 300)
            self.assertIsNone(row["archive"])
            self.assertIsNone(row["working"])
            self.assertEqual(row["storage"], "Unknown")
        self.assertEqual(rows["sip-score-predict"]["metric"], "Quadratic weighted kappa")
        self.assertEqual(rows["the-voshti-tablets-63"]["metric"], "MRR@5")
        for slug in ("smoking-challenge", "sip-score-predict",
                     "rx-guard-sprint-serious-drug-side-effect-prediction"):
            self.assertEqual(rows[slug]["access"], "Hold")
        self.assertEqual(rows["tabular-arena-s-1-e-1-bureaucratic-tenure-risk"]["archive"], 2364165)

    def test_budget_edges(self):
        test = {"archive": 400, "extracted": 800}
        for budget, label in [
            (1999, "Over budget"),
            (2000, "Stage"),
            (3999, "Stage"),
            (4000, "Fits"),
        ]:
            self.assertEqual(workspace.storage(test, budget), label)
        for size in (None, 0, 212, 300):
            self.assertEqual(workspace.storage(dict(test, archive=size)), "Unknown")
        for env in (
            {},
            {"RUST_LAB_MOUNT": "/", "RUST_LAB_DIR": "/anything"},
            {"RUST_LAB_MOUNT": str(ROOT), "RUST_LAB_DIR": str(ROOT / "datasets")},
        ):
            with self.assertRaises(ValueError):
                workspace.location(env)
        with self.assertRaises(ValueError):
            workspace.prepare(ROOT, ROOT, "../foo", ["datasets"])

    def test_scanner(self):
        keys = [
            "Slug",
            "Title",
            "EnabledDate",
            "DeadlineDate",
            "ProhibitNewEntrantsDeadlineDate",
            "HostSegmentTitle",
            "TotalTeams",
            "MaxTeamSize",
            "MaxDailySubmissions",
            "TotalCompressedBytes",
            "TotalUncompressedBytes",
            "OnlyAllowKernelSubmissions",
            "EvaluationAlgorithmName",
            "RewardType",
            "RewardQuantity",
            "CanQualifyTiers",
            "Rules",
        ]
        file = io.StringIO()
        w = csv.DictWriter(file, fieldnames=keys)
        w.writeheader()
        for slug, start, finish in [("old", 1, 2), ("current", 2, 3), ("future", 3, 4)]:
            w.writerow(
                {
                    "Slug": slug,
                    "Title": "Example\x00 title",
                    "EnabledDate": f"01/0{start}/2026 00:00:00",
                    "DeadlineDate": f"01/0{finish}/2026 00:00:00",
                    "Rules": "Do not export",
                }
            )
        file.seek(0)
        rows = list(scan.select(file, "2026-01-02T00:00:00Z"))
        self.assertEqual([r["slug"] for r in rows], ["current"])
        self.assertEqual(rows[0]["title"], "Example title")
        self.assertNotIn("Rules", rows[0])

    def test_markdown(self):
        self.assertEqual((ROOT / "CATALOG.md").read_text(), catalog.render(self.data))

    def test_public_targets(self):
        boards = load("targets")["boards"]
        self.assertEqual(len(boards), 4)
        for item in boards:
            self.assertIn(item["slug"], self.slugs)
            self.assertGreaterEqual(float(item["first"]), float(item["third"]))
            self.assertGreaterEqual(float(item["third"]), float(item["tenth"]))
            self.assertTrue(0 < item["publicPercent"] < 100)

    def test_readme_leaders(self):
        readme = (ROOT / "README.md").read_text()
        for row in load("results"):
            lines = [
                line
                for line in readme.splitlines()
                if f"/{row['competition']}/leaderboard)" in line
            ]
            self.assertEqual(len(lines), 1)
            line = lines[0]
            self.assertIn("#" + row["id"] + ")", line)
            self.assertIn(row["title"], line)
            def display(value):
                return "—" if value is None else f"{value:.{row['precision']}f}"
            self.assertIn("[" + display(row["publicLeader"]) + "]", line)
            cells = [item.strip() for item in line.split("|")[1:-1]]
            self.assertEqual(len(cells), 7)
            self.assertEqual(cells[3:6], [display(v) for v in iterations.best_by_column(row)])
            opt = max if row["direction"] == "higher" else min
            def best(models):
                values = [m["publicScore"] for m in models if m.get("publicScore") is not None]
                return opt(values) if values else None
            winner = best(row["models"] + row.get("blends", []) + row.get("otherEntries", []))
            if winner is not None:
                self.assertEqual(opt(winner, row["publicLeader"]), row["publicLeader"])
                self.assertEqual(cells[6], display(abs(winner - row["publicLeader"])))
            else:
                self.assertEqual(cells[6], "—")

    def test_run_records(self):
        records = load("results")
        self.assertEqual(len({r["id"] for r in records}), len(records))
        for r in records:
            self.assertRegex(r["id"], r"^[a-z0-9][a-z0-9-]+$")
            if r.get("boardAt"):
                self.assertTrue(r["boardAt"].endswith("Z"))
                dt = datetime.fromisoformat(r["boardAt"].replace("Z", "+00:00"))
                self.assertEqual(dt.date().isoformat(), r["date"])
            if r.get("place") is not None:
                self.assertTrue(1 <= r["place"] <= r["teams"])
                self.assertTrue(r.get("boardAt"))
            for ref in r.get("references", []):
                url = urlsplit(ref["url"])
                self.assertTrue(url.scheme == "https" and url.hostname)
                self.assertTrue(ref["label"].strip())
            # The catalog's expiry list is a delta. DAL closed before the previous snapshot.
            self.assertIn(r["competition"], self.slugs | {"dal-tabular-turing"})
            if r["competition"] not in self.slugs:
                self.assertEqual(r["competition"], "dal-tabular-turing")
                self.assertEqual(r["privatePlace"], 146)
            date.fromisoformat(r["date"])
            for key in ["split", "learning", "metric"]:
                self.assertTrue(r[key].strip())
            self.assertEqual(
                {m["name"] for m in r["models"]},
                {"TabRivet", "Scikit-learn in Rust"},
            )
            folds = [len(m.get("scores", [])) for m in r["models"]]
            self.assertEqual(folds[0], folds[1])
            if "foldLabels" in r:
                self.assertEqual(len(r["foldLabels"]), folds[0])
                self.assertEqual(len(set(r["foldLabels"])), folds[0])
            for m in r["models"] + r.get("blends", []) + r.get("otherEntries", []):
                self.assertTrue(m["name"].strip())
                if m in r.get("blends", []):
                    self.assertNotIn(m["name"], {"TabRivet", "Scikit-learn in Rust"})
                if m.get("validationOnly"):
                    self.assertIsNone(m["publicScore"])
                    self.assertIsNone(m["privateScore"])
                    self.assertTrue(m["scores"])
                if m.get("scores"):
                    self.assertEqual(len(m["scores"]), folds[0])
                    self.assertGreaterEqual(len(m["scores"]), 2)
                    self.assertAlmostEqual(m["mean"], statistics.mean(m["scores"]), places=7)
                    self.assertAlmostEqual(m["sd"], statistics.stdev(m["scores"]), places=7)
                if m.get("publicScore") is not None:
                    self.assertTrue(math.isfinite(m["publicScore"]))
                    self.assertIsNotNone(r.get("publicLeader"))
                    self.assertTrue(r.get("boardAt"))
                if m.get("privateScore") is not None:
                    self.assertTrue(math.isfinite(m["privateScore"]))
                    self.assertIsNotNone(r.get("privateWinner"))
            if r.get("publicScoresOnly"):
                for m in r["models"] + r.get("blends", []) + r.get("otherEntries", []):
                    self.assertEqual(set(m), {"name", "publicScore", "privateScore"})
                    if m["name"] in r.get("unsubmitted", []):
                        self.assertIsNone(m["publicScore"])
                        self.assertIsNone(m["privateScore"])
                    else:
                        self.assertTrue(math.isfinite(m["publicScore"]))
                withheld = r.get("unsubmitted", [])
                self.assertLess(len(withheld), len(r["models"]))
                self.assertEqual(len(set(withheld)), len(withheld))
                self.assertTrue(set(withheld) <= {m["name"] for m in r["models"]})
                self.assertFalse(r.get("foldLabels"))
            if r["competition"] == "strela-challenge":
                self.assertTrue(r.get("publicScoresOnly"))
            for m in r["models"]:
                if r.get("publicScoresOnly"):
                    continue
                for k in ("mean", "sd", "seconds", "peakMiB"):
                    self.assertTrue(math.isfinite(m[k]))
                    if k != "mean":
                        self.assertGreaterEqual(m[k], 0)
                for key in ("publicScore", "privateScore"):
                    self.assertTrue(m.get(key) is None or math.isfinite(m[key]))
            self.assertIn(r["direction"], ("higher", "lower"))
            self.assertEqual(len(r["models"]), 2)
            for key in ("publicLeader", "privateWinner"):
                self.assertTrue(r.get(key) is None or math.isfinite(r[key]))
            if r.get("solutionUrl"):
                url = urlsplit(r["solutionUrl"])
                self.assertTrue(url.scheme == "https" and url.hostname)
                self.assertTrue(r["solutionLabel"].strip())

    def test_site_dependencies(self):
        for page in assets.pages():
            text = page.read_text()
            self.assertEqual(
                text, assets.stamp(text), f"Run scripts/assets.py to update {page}"
            )

    def test_summary_fallback(self):
        rows = load("results")
        text = assets.summaries(rows)
        self.assertIn(text, (DOCS / "journal.html").read_text())
        parser = Links()
        parser.feed(text)
        self.assertEqual(parser.ids, [row["id"] for row in rows])
        for row in rows:
            section = text.split(f'id="{row["id"]}"')[1].split("</article>")[0]
            for model in row["models"] + row.get("blends", []) + row.get("otherEntries", []):
                if model.get("publicScore") is not None:
                    expected = format(model["publicScore"], f'.{row["precision"]}f')
                    self.assertIn(f"{model['name']} <b>{expected}</b>", section)
        sample = dict(rows[0], title="<b>unsafe</b>", direction="lower")
        self.assertIn("&lt;b&gt;unsafe&lt;/b&gt;", assets.summaries([sample]))
        self.assertIn("↓", assets.summaries([sample]))
        with self.assertRaises(ValueError):
            assets.stamp(assets.START + assets.START + assets.END)

    def test_published_assets_and_links(self):
        pages = {}
        expected = {
            "index.html",
            "iterations.html",
            "assets/iterations.css",
            "assets/iterations.js",
            "assets/housing.js",
            "data/bank.json",
            "data/checks.json",
            "data/housing.json",
            "journal.html",
            "ranking.html",
            "groups.html",
            "scale.html",
            "prices.html",
            "calibration.html",
            "assets/calibration.css",
            "assets/calibration.js",
            "blends.html",
            "assets/blends.css",
            "assets/blends.js",
            "devices.html",
            "assets/devices.js",
            "assets/devices.css",
            "precision.html",
            "assets/precision.css",
            "assets/precision.js",
            "followup.html",
            "assets/followup.css",
            "assets/followup.js",
            "balanced.html",
            "assets/balanced.js",
            "assets/balanced.css",
            "selection.html",
            "assets/selection.js",
            "assets/selection.css",
            "nested.html",
            "assets/nested.js",
            "assets/nested.css",
            "support.html",
            "assets/support.js",
            "assets/support.css",
            "source.html",
            "assets/source.js",
            "assets/source.css",
            "outcomes.html",
            "assets/outcomes.js",
            "assets/outcomes.css",
            "offset.html",
            "assets/offset.css",
            "assets/offset.js",
            "auc.html",
            "assets/auc.css",
            "assets/auc.js",
            "splits.html",
            "assets/splits.css",
            "assets/splits.js",
            "assets/prices.css",
            "assets/prices.js",
            "assets/scale.css",
            "assets/scale.js",
            "assets/groups.js",
            "assets/groups.css",
            "assets/ranking.css",
            "assets/ranking.js",
            "assets/hero.png",
            "assets/board.js",
            "assets/directory.css",
            "assets/lab.css",
            "assets/results.js",
            "data/competitions.json",
            "data/targets.json",
            "data/results.json",
            "data/round.json",
            "assets/progress.js",
            "assets/progress.css",
            "progress.html",
            "crossed.html",
            "assets/crossed.css",
            "assets/crossed.js",
            "references.html",
            "assets/references.css",
            "assets/references.js",
            "standings.html",
            "assets/standings.js",
            "assets/standings.css",
            "data/standings.csv",
            "draws.html", "assets/draws.js", "assets/draws.css",
            "takes.html",
            "assets/takes.js",
            "assets/takes.css",
            "ferry.html",
            "assets/ferry.js",
            "assets/ferry.css",
            "steps.html",
            "assets/steps.js",
            "assets/steps.css",
            "data/solver.csv",
            "data/attrition-checks.csv",
            "kits.html",
            "assets/evidence.js",
            "assets/evidence.css",
            "assets/kits.js",
            "assets/kits.css",
            "meter.html",
            "assets/meter.js",
            "assets/meter.css",
            "depots.html",
            "assets/depots.js",
            "assets/depots.css",
            "tickets.html",
            "assets/tickets.js",
            "assets/tickets.css",
            "parcels.html",
            "assets/parcels.css",
            "assets/parcels.js",
            "shifts.html",
            "assets/shifts.css",
            "assets/shifts.js",
            "choices.html",
            "assets/choices.css",
            "assets/choices.js",
            "transfers.html",
            "assets/transfers.css",
            "assets/transfers.js",
        }
        actual = {
            p.relative_to(DOCS).as_posix() for p in DOCS.rglob("*") if p.is_file()
        }
        self.assertEqual(expected, actual)
        for page in DOCS.glob("*.html"):
            parser = Links()
            parser.feed(page.read_text())
            self.assertEqual(len(parser.ids), len(set(parser.ids)))
            pages[page.name] = parser
        for name, parser in pages.items():
            for link in parser.links:
                u = urlsplit(link)
                if u.scheme:
                    self.assertEqual(u.scheme, "https")
                    continue
                path = u.path or name
                if path == "./":
                    path = "index.html"
                self.assertIn(path, expected)
                if u.fragment:
                    self.assertIn(u.fragment, pages[path].ids)


if __name__ == "__main__":
    unittest.main()
