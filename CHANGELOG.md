# Release notes

## v0.6.0 · 2026-12-27

- [Can the runner-up improve the best entry?](https://dmoliveira.github.io/kaggle-rust-lab/blends.html) Three of four submitted combinations beat both individual entries. The losing blend had won 12 of 15 validation comparisons. Try a different rule across six studies, then download the [70 paired folds](https://github.com/dmoliveira/kaggle-rust-lab/releases/download/v0.6.0/paired-folds.csv) and [26 public scores](https://github.com/dmoliveira/kaggle-rust-lab/releases/download/v0.6.0/public-scores.csv).
- The [Ridge candidate](https://github.com/dmoliveira/kaggle-rust-lab/tree/v0.6.0/reproductions/sk-762) recovered the expected slope for two adjacent inputs at 2⁵². It passed 14 additional tests including 2,304 comparisons, up from four on the original. The report includes 384 timings and describes the checkpoint compatibility limits. [Move the origin in the browser](https://dmoliveira.github.io/kaggle-rust-lab/offset.html#ridge-precision).
- The [TabRivet companion](https://github.com/dmoliveira/kaggle-rust-lab/tree/v0.6.0/reproductions/tr-20) separated instrument offsets from variation while preserving the ordinary weighted report. All nine tests passed with each worker count, including 40,960 small streams. [Change the weights and error pattern](https://dmoliveira.github.io/kaggle-rust-lab/devices.html#split).
- Extract the [Rust kit](https://github.com/dmoliveira/kaggle-rust-lab/releases/download/v0.6.0/rust-reproductions.zip) and enter `kaggle-rust-lab`. With Python 3.10+, Git, Cargo and stable Rust, run `python3 scripts/reproduce.py --all`, `python3 scripts/check_ridge.py` and `python3 scripts/check_grouped.py`. These studies use synthetic inputs and temporary checkouts. The competition runs used the original libraries. Standings remain dated public snapshots.

## v0.5.0 · 2026-12-27

- [Ten scored competitions](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#results) now have 26 public submissions and dated gaps to first. [Schedule Delay](https://dmoliveira.github.io/kaggle-rust-lab/offset.html#board) listed us first of nine, tied at the displayed 1.29003 minutes RMSE. [GPU Hotspot](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#thermal-10) moved from ninth to third with 0.81693 °C RMSE. Both public boards cover about 30% of their test sets. Final standings remain open.
- The [score CSV](https://github.com/dmoliveira/kaggle-rust-lab/releases/download/v0.5.0/public-scores.csv) links every entry to the board and both library issues. Only the team’s best score carries its rank. Rebuild it with `python3 scripts/public_scores.py > public-scores.csv` in the [release checkout](https://github.com/dmoliveira/kaggle-rust-lab/tree/v0.5.0).
- Explore [AUC weighting](https://dmoliveira.github.io/kaggle-rust-lab/auc.html), [calibration and group sensitivity](https://dmoliveira.github.io/kaggle-rust-lab/calibration.html) and [errors by instrument](https://dmoliveira.github.io/kaggle-rust-lab/devices.html). The [experiment log](https://github.com/dmoliveira/kaggle-rust-lab/blob/v0.5.0/EXPERIMENTS.md) covers the full ten.
- The [Rust kit](https://github.com/dmoliveira/kaggle-rust-lab/releases/download/v0.5.0/rust-reproductions.zip) contains 20 synthetic issue examples and two candidate numerical fixes. Extract the archive, enter `kaggle-rust-lab` and run `python3 scripts/reproduce.py --all` with Python 3.10+, Git, Cargo and stable Rust. This checks the observations at the reported revisions. Competition inputs, trained models and prediction files stay private.

## v0.4.0 · 2026-12-27

- Recorded [14 public scores across five competitions](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#results), with each library, the combined entry where submitted, and the gap to first. The best placing was fourth of 23 teams on SECOM at the time recorded.
- Compared [whole travel groups](https://dmoliveira.github.io/kaggle-rust-lab/splits.html) with random passengers. The blend improved the best Spaceship Titanic entry by four correct decisions. On [House Prices](https://dmoliveira.github.io/kaggle-rust-lab/prices.html), the best local mean failed a reserved test and stayed off the board.
- Added [ten reproducible Rust examples](https://github.com/dmoliveira/kaggle-rust-lab/tree/v0.4.0/reproductions), a [numerical correction study](https://dmoliveira.github.io/kaggle-rust-lab/scale.html) and a linked-group prototype tested against 1,296 synthetic cases. Run `python3 scripts/reproduce.py --all` in the release checkout.
- Made public score summaries readable without JavaScript and included the separate [experiment log](https://github.com/dmoliveira/kaggle-rust-lab/blob/v0.4.0/EXPERIMENTS.md). Rankings are dated snapshots. Competition inputs and individual predictions stay private.

## v0.3.0 · 2026-12-27

- Published [three scored Employee Attrition entries](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#attrition-01). The strongest reached 0.83730 ROC AUC, 0.00981 behind first on the public board.
- Added a [checkpoint experiment](https://dmoliveira.github.io/kaggle-rust-lab/ranking.html), five-fold selection study, batch-size replay and two independently reproducible Rust enhancement requests.
- Added separate library and combined results, expandable folds, measured resource use and tests that check the README against the scored register.

## v0.2.0 · 2026-12-27

- Changed the [README](https://github.com/dmoliveira/kaggle-rust-lab#readme) to track both Rust libraries against first place in each competition.
- Added separate public-leader and verified-winner gaps, with tests for both metric directions and pending scores.
- Added a [solution review protocol](https://github.com/dmoliveira/kaggle-rust-lab/blob/main/EXPERIMENTS.md) connecting published techniques to reproducible fixes for each library.
- Versioned the explorer’s assets so a previous visit cannot mix old filters with a new dataset.

## v0.1.0 · 2026-12-27

- Surveyed 506 active public listings across both Kaggle directories, with 23 ranked opportunities for the Rust lab.
- Published the [competition explorer](https://dmoliveira.github.io/kaggle-rust-lab/) with an adjustable working budget, eligibility flags, deadline filters and CSV export.
- Recorded public standings for four targets and published [our first field note](https://dmoliveira.github.io/kaggle-rust-lab/journal.html).
- Added a private storage check, matched three-model protocol and feedback queue. No competition submissions or model results are part of this release.
