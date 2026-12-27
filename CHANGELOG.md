# Release notes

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
