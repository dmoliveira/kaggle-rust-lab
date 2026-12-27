[![Kaggle Rust Lab — a crab climbing a mountain of contour lines](docs/assets/hero.png)](https://dmoliveira.github.io/kaggle-rust-lab/)

# Kaggle Rust Lab 🦀

[![CI and Pages](https://github.com/dmoliveira/kaggle-rust-lab/actions/workflows/pages.yml/badge.svg)](https://github.com/dmoliveira/kaggle-rust-lab/actions/workflows/pages.yml)
[![Release](https://img.shields.io/github/v/release/dmoliveira/kaggle-rust-lab?color=bd441b)](https://github.com/dmoliveira/kaggle-rust-lab/releases/latest)
[![Competition explorer](https://img.shields.io/badge/Pages-competition_explorer-00776d?logo=github)](https://dmoliveira.github.io/kaggle-rust-lab/)
[![TabRivet](https://img.shields.io/badge/Rust-TabRivet-cc4c1e?logo=rust)](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning)
[![Scikit-learn in Rust](https://img.shields.io/badge/Rust-Scikit--learn-07354a?logo=rust)](https://github.com/dmoliveira/scikit-learn-in-rust)

**How close can TabRivet and Scikit-learn in Rust get to the best solution in each Kaggle competition?** We measure the gap for each library, study what the winning teams publish and test which ideas make our Rust libraries better.

**[Explore 506 competitions →](https://dmoliveira.github.io/kaggle-rust-lab/)** · [Ordered catalog](CATALOG.md) · [Field notes](https://dmoliveira.github.io/kaggle-rust-lab/journal.html) · [Results](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#results) · [Releases](https://github.com/dmoliveira/kaggle-rust-lab/releases)

## 🏁 The scores to beat

We prioritise smaller datasets so we can test more ideas and improve both Rust libraries faster.

The table compares each Rust library with **first place on the same public leaderboard**. Follow the competition name for fold scores, resource use, rank and the time of observation. We’ll add the private gap to the verified winning solution after final scoring.

| Competition | Metric | First | TabRivet | Scikit-learn in Rust | Combined | Smallest gap |
|---|---|---:|---:|---:|---:|---:|
| [Employee Attrition](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#attrition-01) | ROC AUC ↑ | [0.84711](https://www.kaggle.com/competitions/playground-series-s6e12/leaderboard) | 0.83678 | 0.83698 | 0.83730 | 0.00981 |

Arrows mark the direction of improvement. A dash means there is no reviewed score to report. The gap is the distance from our strongest entry to first place at the precision shown by Kaggle. A combined score belongs to the blend alone.

A leaderboard tells us **how far behind we are**. A published solution can tell us **what to try next**. We distinguish the authors’ claims from our own results and leave undisclosed methods unknown. [Initial public targets](docs/data/targets.json) · [Comparison protocol](EXPERIMENTS.md#how-we-measure-the-gap) · [Results JSON](docs/data/results.json)

## 🛠️ From winning ideas to better Rust libraries

1. **Study the best solution.** Read the team’s write-up or permitted notebook. Identify one technique worth testing, such as how it handles missing readings, categories or validation splits.
2. **Isolate the effect.** Run each library before and after that change on identical folds, seeds and compute budgets. Track score, training time and peak memory. Keep local validation separate from Kaggle scores.
3. **Improve the library.** Turn a reproducible gap into a synthetic test, issue and patch. Link the change and the measured outcome in a field note. Record what failed, too.

For SECOM, our first question is whether missing sensor readings themselves carry signal. We’ll compare TabRivet’s treatment of missing values with explicit missingness indicators, then run the same test in Scikit-learn in Rust. This is our hypothesis until a team documents its approach.

**Closest deadline.** [Dal Tabular Turing Test](https://www.kaggle.com/competitions/dal-tabular-turing) closes December 28 at 20:59:59 UTC. Its 38 tables and two-part evaluation make it a high-effort sprint. For a rehearsal without deadline pressure, [House Prices](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques) needs about 2 MiB of working space.

**Tier progress.** None of the four initial target competitions is marked tier qualifying. [Novartis](https://www.kaggle.com/competitions/novartis-breastcancer) is the strongest table-oriented stretch goal among the [five tier-qualifying events](https://dmoliveira.github.io/kaggle-rust-lab/?tier=1#explore). Entry closes March 11, 2027. The metric and notebook workflow need separate validation.

## 🔭 What fits?

Kaggle listed **23 main and 483 community events** under Active and Open to Everyone. We matched those links with [Meta Kaggle](https://www.kaggle.com/datasets/kaggle/meta-kaggle). The snapshot includes hackathons and course listings. A public listing gives no guarantee of enrollment or prize eligibility.

| One competition at a time | Listings | Interpretation |
|---|---:|---|
| [Fits](https://dmoliveira.github.io/kaggle-rust-lab/?storage=Fits#explore) | 471 | At most 24 GiB |
| [Stage](https://dmoliveira.github.io/kaggle-rust-lab/?storage=Stage&order=large#explore) | 3 | Over 24 and up to 48 GiB. Measure memory on one fold first. |
| [Over budget](https://dmoliveira.github.io/kaggle-rust-lab/?storage=Over+budget&order=large#explore) | 3 | AudioSet 95.74 GiB, ELIVA26 Ink 76.16 GiB, Decoding Phantom Sounds 48.27 GiB |
| [Unverified size](https://dmoliveira.github.io/kaggle-rust-lab/?storage=Unknown#explore) | 29 | Missing or placeholder file sizes |

The planning estimate is **archive + 2 × extracted bytes**. Even the largest known extracted set fits alone on the reference share. Full staging, extra datasets, model weights and peak RAM are separate considerations. The explorer lets you adjust the budget and export any selection as CSV.

- [134 direct Rust candidates within budget](https://dmoliveira.github.io/kaggle-rust-lab/?fit=Direct&access=candidates&storage=Within+budget#explore) include 133 small fits and one larger staged run. Four more candidates have unverified sizes.
- [Participation holds](https://dmoliveira.github.io/kaggle-rust-lab/?access=Hold#explore) and [course checks](https://dmoliveira.github.io/kaggle-rust-lab/?access=Course+check#explore) are separate from disk limits.
- [Methods and sources](SOURCES.md) describe the dates, classification judgments and limitations.

## 🔬 From the lab

The first blend improved all five Employee Attrition folds, even though the models’ errors correlated at 0.99486. It gained **0.00032 AUC** on Kaggle. [Read the experiment log](EXPERIMENTS.md).

**[When lower loss costs a place](https://dmoliveira.github.io/kaggle-rust-lab/ranking.html)** · Move four synthetic predictions between checkpoints and watch one reversal change ROC AUC. Then reproduce the two Rust experiments.

| Finding | How to reproduce |
|---|---|
| Log loss and AUC choose different checkpoints in a four-row example. | [TabRivet #11](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/11) |
| On a seeded synthetic holdout, the best loss and AUC occur at different stages of histogram boosting. | [Scikit-learn in Rust #754](https://github.com/dmoliveira/scikit-learn-in-rust/issues/754) |

## 🧪 Reproduce a comparison

1. Read the [experiment protocol and improvement queue](EXPERIMENTS.md). Review the host’s rules and data-use terms before entering.
2. Keep competition files, credentials, models, submissions and raw logs on a separate private volume. Configure it in ignored local settings. Run `python3 scripts/workspace.py playground-series-s6e12 --prepare` after loading those settings. This only creates directories. See [storage setup](SOURCES.md#private-storage).
3. Save a common split, run both Rust libraries and retain the full private records. Publish approved aggregates and a minimal synthetic reproduction when permitted. [Report a tool finding](https://github.com/dmoliveira/kaggle-rust-lab/issues/new/choose).

The explorer uses static HTML, CSS and JavaScript. Python 3.10+ and Node.js suffice for the local checks.

```sh
python3 -m unittest discover -s tests
node --check docs/assets/board.js
node --check docs/assets/results.js
node --test tests/scores.test.js
python3 -m http.server 8000 --bind 127.0.0.1 --directory docs
```

[Changelog](CHANGELOG.md) · [Banner and prompt](ARTWORK.md) · [Sources and attribution](SOURCES.md)

An independent research log. Kaggle and the competition hosts are unaffiliated with this project.
