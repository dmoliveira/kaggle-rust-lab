[![Kaggle Rust Lab — a crab climbing a mountain of contour lines](docs/assets/hero.png)](https://dmoliveira.github.io/kaggle-rust-lab/)

# Kaggle Rust Lab 🦀

[![CI and Pages](https://github.com/dmoliveira/kaggle-rust-lab/actions/workflows/pages.yml/badge.svg)](https://github.com/dmoliveira/kaggle-rust-lab/actions/workflows/pages.yml)
[![Release](https://img.shields.io/github/v/release/dmoliveira/kaggle-rust-lab?color=bd441b)](https://github.com/dmoliveira/kaggle-rust-lab/releases/latest)
[![Competition explorer](https://img.shields.io/badge/Pages-competition_explorer-00776d?logo=github)](https://dmoliveira.github.io/kaggle-rust-lab/)
[![TabRivet](https://img.shields.io/badge/Rust-TabRivet-cc4c1e?logo=rust)](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning)
[![Scikit-learn in Rust](https://img.shields.io/badge/Rust-Scikit--learn-07354a?logo=rust)](https://github.com/dmoliveira/scikit-learn-in-rust)

**Can two experimental Rust libraries earn a top finish on Kaggle?** We’re testing TabRivet and Scikit-learn in Rust against XGBoost `gbtree` on identical folds. We want to learn where each model wins, which failures deserve a fix and what another researcher can reproduce.

**[Explore 506 competitions →](https://dmoliveira.github.io/kaggle-rust-lab/)** · [Ordered catalog](CATALOG.md) · [Field notes](https://dmoliveira.github.io/kaggle-rust-lab/journal.html) · [Results](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#results) · [Releases](https://github.com/dmoliveira/kaggle-rust-lab/releases)

## 🏁 Where we would start

December 27, 2026 snapshot. These scores are public reference marks from other competitors. The lab has recorded **zero submissions** so far.

| Priority | Competition | Final cutoff (UTC) | Working space | Public target | Research question |
|---|---|---|---:|---:|---|
| 1 | [Employee Attrition](https://www.kaggle.com/competitions/playground-series-s6e12) | Dec 31, 2026 · 23:59 | 323.22 MiB | 10th · 0.84576 | Do the two models make complementary ranking errors? |
| 2 | [SECOM Defects](https://www.kaggle.com/competitions/secom-defect-detection-challenge) | Mar 6, 2027 · 17:00 | 13.38 MiB | 3rd · 0.80386 | Can missingness indicators improve rare-defect ranking? |
| 3 | [Strela](https://www.kaggle.com/competitions/strela-challenge/rules) | Mar 31, 2027 · 23:59 | 528.97 MiB | 3rd · 0.21401 | Can a private solo solution generalize to unseen rows? |
| 4 | [Loan Repayment](https://www.kaggle.com/competitions/large-scale-loan-repayment-modeling-challenge) | Apr 22, 2027 · 04:00 | 28.52 GiB | 3rd · 0.74226 | How much memory does a wide table cost per fold? |

**Closest deadline.** [Dal Tabular Turing Test](https://www.kaggle.com/competitions/dal-tabular-turing) closes December 28 at 20:59:59 UTC. Its 38 tables and two-part evaluation make it a high-effort sprint. For a rehearsal without deadline pressure, [House Prices](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques) needs about 2 MiB of working space.

**Tier progress.** None of the first four is marked tier qualifying. [Novartis](https://www.kaggle.com/competitions/novartis-breastcancer) is the strongest table-oriented stretch goal among the [five tier-qualifying events](https://dmoliveira.github.io/kaggle-rust-lab/?tier=1#explore). Entry closes March 11, 2027. The metric and notebook workflow need separate validation.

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

## 🧪 Reproduce a comparison

1. Read the [experiment protocol and improvement queue](EXPERIMENTS.md). Review the host’s rules and data-use terms before entering.
2. Keep competition files, credentials, models, submissions and raw logs on a separate private volume. Configure it in ignored local settings. Run `python3 scripts/workspace.py playground-series-s6e12 --prepare` after loading those settings. This only creates directories. See [storage setup](SOURCES.md#private-storage).
3. Save one common split, run the three model families and retain the full private records. Publish approved aggregates and a minimal synthetic reproduction when permitted. [Report a tool finding](https://github.com/dmoliveira/kaggle-rust-lab/issues/new/choose).

The explorer uses static HTML, CSS and JavaScript. Python 3.10+ and Node.js suffice for the local checks.

```sh
python3 -m unittest discover -s tests
node --check docs/assets/board.js
node --check docs/assets/results.js
python3 -m http.server 8000 --bind 127.0.0.1 --directory docs
```

[Changelog](CHANGELOG.md) · [Banner and prompt](ARTWORK.md) · [Sources and attribution](SOURCES.md)

An independent research log. Kaggle and the competition hosts are unaffiliated with this project.
