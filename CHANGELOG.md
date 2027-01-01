# Release notes

## v0.32.0 · 2027-01-01

- Explore [paired classification changes](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#paired-labels) and reproduce both examples in Rust. The January 1 snapshot tracks 103 issues, with 80 resolved by merged pull requests and 23 open.

- [Which queue comes second?](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#thread-shares) uses six fictional messages to show how class shares change when each conversation gets one vote.

## v0.31.0 · 2026-12-31

- Reproduce [a grouped bias that changes with row order](reproductions/tr-89/). Check 31,431 synthetic inputs against an independent rational calculation and compare 17,245 of them with the pinned TabRivet API.
- Enumerate [all 27 whole-service draws](reproductions/#one-minute-seven-gains) for a paired R² comparison. Two draws have constant targets.
- Link four new reports in the [issue register](LIBRARY-ISSUES.md). The December 30 snapshot at 08:26 UTC covers 97 issues, with 66 resolved and 31 open.

## v0.30.0 · 2026-12-30

- [The sound stayed the same](https://dmoliveira.github.io/kaggle-rust-lab/takes.html) shows how an equipment change can look like a difference between recordings. The [notebook](reproductions/takes.ipynb) and Rust checks cover 81 settings with three ways to count the same clips.
- [One forecast, two votes](https://dmoliveira.github.io/kaggle-rust-lab/ferry.html) now includes a [check with the merged estimator](reproductions/README.md#run-the-optional-library-checks). All 192 positive-penalty settings matched the formula within 0.000000000001. At the exact tie the floating-point answer landed just below one half on our run.
- [Standings](https://dmoliveira.github.io/kaggle-rust-lab/standings.html) include first scores for K-IPTAB, Bangla and Blackout Transfer. We track 21 open public boards and the DAL final here. The ten public scores held steady since the 04:54 UTC update. Four ranks moved as other teams submitted.
- The [library register](LIBRARY-ISSUES.md) tracks 93 issues. 42 merged pull requests resolved 66, leaving 27 open.

## v0.29.0 · 2026-12-30

- [One forecast, two votes](https://dmoliveira.github.io/kaggle-rust-lab/ferry.html) follows a bus waiting for a ferry. Copying one forecast changes a decision without adding any observations. Try the slider, then replay the [notebook](reproductions/ferry.ipynb) and the Rust and JavaScript checks.
- [Standings](https://dmoliveira.github.io/kaggle-rust-lab/standings.html) compare 18 open competitions with the early December 30 snapshot. Our best score in each of the first ten competitions stayed the same. Our rank changed in 5 of them. A dash marks the first results for Salary prediction and Tabular Arena.
- The [library register](LIBRARY-ISSUES.md) tracks 82 reproducible issues. 40 merged pull requests resolved 64 of them, leaving 18 open.

## v0.28.0 · 2026-12-30

- [Employee Attrition](https://dmoliveira.github.io/kaggle-rust-lab/steps.html#outcome) improved from 0.83730 to 0.83781 ROC AUC. The [five folds](docs/data/attrition-checks.csv) and the public leaderboard favored the new blend. The [standings](https://dmoliveira.github.io/kaggle-rust-lab/standings.html) show each score beside the previous release.
- [Can we fit the same model in fewer steps?](https://dmoliveira.github.io/kaggle-rust-lab/steps.html) shows where a different search direction saved 501 objective evaluations. Move the frequency slider, rerun the [illustrated notebook](reproductions/steps.ipynb) or try the [Rust example](reproductions/paired/src/bin/paired.rs).
- [Two changes stayed out](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#held-back) after tests on whole customers and successive time windows. The [issue register](LIBRARY-ISSUES.md) traces 60 of 74 reports to 36 merged pull requests.

## v0.27.0 · 2026-12-29

- [Housing](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#housing-distance) moved from sixth to third and [track popularity](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#guest-credits) from sixth to fifth. The [fold chart](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#paired-gains) shows how much each result depends on one large improvement. All 35 changes are available without JavaScript.
- [Can a kit count itself?](https://dmoliveira.github.io/kaggle-rust-lab/kits.html) follows five fictional inventory lines. Try all ten quantities, rerun the [notebook](reproductions/kits.ipynb) or check the [Rust example](reproductions/checks/kits.rs). The lesson grew out of a classification trial that lost on every fold.
- [Standings](https://dmoliveira.github.io/kaggle-rust-lab/standings.html) compare 16 open public boards with the previous release and show DAL separately. [The survey](CATALOG.md) covers 506 competitions. The [issue register](LIBRARY-ISSUES.md) links 59 of 72 issues to merged changes.

## v0.26.0 · 2026-12-29

- [When a better blend gets worse](https://dmoliveira.github.io/kaggle-rust-lab/meter.html) follows seven fictional readings. Compare fitting and scoring together with holding out each batch. Try 101 weights or repeat the calculation in the [notebook](reproductions/meter.ipynb) and [Rust](reproductions/checks/meter.rs).
- [Track popularity](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#track-calibration) separates the effect of matching history from performance on new recording families. The third submission improved on the second by 0.05890. Our best RMSE fell 29.8% from 9.60782 to 6.74420.
- [Schedule Delay](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#schedule-check) moved to second, 0.00002 minutes behind. Replaying the original forecasts across 6,000 trips ruled out a simple change of weights on those windows.
- [Standings](https://dmoliveira.github.io/kaggle-rust-lab/standings.html) refresh the ranks and field sizes for 16 open public boards. The [issue register](LIBRARY-ISSUES.md) links 55 of 70 library issues to merged changes.

## v0.25.0 · 2026-12-29

- [Where we stand](https://dmoliveira.github.io/kaggle-rust-lab/standings.html) puts opening scores and the latest rankings alongside the leader on 16 public boards. Filter by field size, deadlines and top-ten places or use the [dated CSV](docs/data/standings.csv). DAL has a separate final result.
- [Housing](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#housing-decision) shows how two better averages can hide five losses in ten folds. A [Track popularity check](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#catalog-check) measures how much complete counts mattered.
- [The library register](LIBRARY-ISSUES.md) connects 55 of 69 reports to merged changes. [Scikit-learn in Rust #859](https://github.com/dmoliveira/scikit-learn-in-rust/issues/859) uses two repair jobs to show why a forecast may need its own prior.

## v0.24.0 · 2026-12-29

- [Which models get a vote?](https://dmoliveira.github.io/kaggle-rust-lab/depots.html) explores 76 combinations of trips and delay forecasts. The [notebook](reproductions/depots.ipynb) and [Rust checks](reproductions/checks/depots.rs) also show how five parts can receive the same estimate with different training weights.
- [Track popularity](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#track-popularity) improved from 9.60782 to 6.80310 public RMSE. We separate the change in the full model from the effect of adding TabRivet, and report two experiments that stopped in validation.
- [The issue register](LIBRARY-ISSUES.md) links 55 of 68 requests to merged changes. We checked 7,812,574 encoded values across seven splits after weighted target encoding landed.
- Refresh public standings for our first ten and seven additional competitions. The final private DAL result remains separate.

## v0.23.0 · 2026-12-29

- [Three scans, one repair](https://dmoliveira.github.io/kaggle-rust-lab/tickets.html) shows how duplicating a job changes two time estimates. Move one technician across the split to see which jobs still belong in training.
- The [executed notebook](reproductions/tickets.ipynb), Rust and browser checks cover all 90 combinations of repeat counts, prior weights and held-out crews. The examples use invented tickets.
- The [issue register](LIBRARY-ISSUES.md) traces 54 of 65 reports to merged code. The latest examples cover weighted target encoding and holding out whole crews.
- [Leaderboard checks](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#results) show how ranks moved on 3 of the original ten competitions with no changes to the ten scores.

## v0.22.0 · 2026-12-29

- [Perfect ranking, higher log loss](https://dmoliveira.github.io/kaggle-rust-lab/parcels.html) traces the one pair that changes ROC AUC and the six forecasts that push log loss the other way. Rust and JavaScript reproduce all three blend comparisons on 256 route samples.
- [Additional scores](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#other-boards) include the December 30 bank churn and housing entries. The article explains why the bank result gave us little reason to resubmit. The original ten keep their separate score histories.
- The [issue register](LIBRARY-ISSUES.md) traces 54 of 63 reports to merged code. Two requests cover leaving one model out of a fixed blend and comparing probability losses across repeated customers.
- The [catalog](CATALOG.md) records the closed SCIRehab data registration and the verified Housing archive contents. The December 29 survey now has 132 direct Rust candidates within its planning budget.

## v0.21.0 · 2026-12-29

- The [library register](LIBRARY-ISSUES.md) traces 61 issues from our experiments to 53 fixes in merged pull requests and 8 open questions.
- [The morning that changed the winner](https://dmoliveira.github.io/kaggle-rust-lab/shifts.html) shows how a group can reverse a forecast comparison even when deleting a shop or a shift never changes the winner.
- [Reproduce the full sweep](reproductions/README.md#the-morning-that-changed-the-winner) with Rust and JavaScript. Compare weighted totals to the [merged intersection check](https://github.com/dmoliveira/scikit-learn-in-rust/pull/826) at all 17 customer counts and in both orders.
- The [score register](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#results) updates the standings for the original ten competitions. Four ranks moved without a change in score. The [earlier comparison](https://dmoliveira.github.io/kaggle-rust-lab/progress.html#ten) retains its original dates.

## v0.20.0 · 2026-12-29

- [Four hits, a bigger archive](https://dmoliveira.github.io/kaggle-rust-lab/choices.html) compares two compression policies at equal budgets. A second example separates the change in ROC AUC into 12 pairs within folds and 24 across folds.
- [The Rust checks](reproductions/README.md#four-hits-a-bigger-archive) cover all 306 size and budget settings and all five shifts. Separate JavaScript tests check the totals against closed forms and average ranks.
- [Run the same examples](reproductions/README.md#run-the-same-cases-with-the-library) through the merged Scikit-learn in Rust methods for [decision costs](https://github.com/dmoliveira/scikit-learn-in-rust/pull/825) and [AUC by group pair](https://github.com/dmoliveira/scikit-learn-in-rust/pull/823). The check keeps both methods on the same tie rule.
- The [catalog](CATALOG.md) covers 504 listings as of December 29 at 00:05 UTC. Three events closed since the last survey.

## v0.19.0 · 2026-12-29

- [One stop on both sides](https://dmoliveira.github.io/kaggle-rust-lab/transfers.html) follows six invented bus journeys. Find three shared stops that escape separate column checks, then try a transfer that makes three disjoint folds impossible.
- [The Rust example](reproductions/README.md#one-stop-on-both-sides) connects [Scikit-learn in Rust #820](https://github.com/dmoliveira/scikit-learn-in-rust/pull/820) and [TabRivet #64](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/64). It checks both rankings on all 27 ordered draws, including one without positive examples.

## v0.18.0 · 2026-12-28

- [The row that vanished](https://dmoliveira.github.io/kaggle-rust-lab/references.html) shows how changing a training mean can move a query even when the centered training matrix stays fixed. A second exercise changes the units of two covariance matrices.
- [Two Rust programs](reproductions/README.md#fitted-references-and-two-resampling-checks) check four library additions against independent calculations. These include all 108 factory draws and 729 charging-session draws, including draws with no data.
- [The ordered catalog](CATALOG.md) now covers 507 competitions. It gives a task type, score direction and source for each row, with six additions and 33 scoring rules flagged for review.

## v0.17.0 · 2026-12-28

- [A new charger at a new depot](https://dmoliveira.github.io/kaggle-rust-lab/crossed.html) lets you test two unfamiliar groups at once. Choose a depot and charger family to see what stays in training and when no test observation exists.
- [Nine invented sessions](reproductions/README.md#two-independent-groups) produce 729 ordered draws. MAE and RMSE favour different forecasts in 63 draws. Two yield no observations. The offline article and four CSV files let readers reproduce the counts.
- [TabRivet #62](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/62) proposes a two-way holdout plan. [Scikit-learn in Rust #814](https://github.com/dmoliveira/scikit-learn-in-rust/issues/814) proposes paired error comparisons on sparse tables. The Rust example checks the existing behaviour on pinned revisions.

## v0.16.0 · 2026-12-28

- [Our score rose. We lost six places.](https://dmoliveira.github.io/kaggle-rust-lab/progress.html) Compare the five Dal entries and separate movement on the public board from a change of test data. Scope D finished 146th of 294. Its private score was 0.88003 with a gap of 0.11129 to first.
- [Ten public histories](https://dmoliveira.github.io/kaggle-rust-lab/progress.html#ten) show opening scores, the first observed ranks, the previous check and the December 28 standings. The export preserves the original decision precision and the new figures released at closing.
- [Two feature design entries](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#sports) join the NFL study. The field notes also include results for Smart Buildings, MeDiTwin and two independent EEG competitions.

## v0.15.0 · 2026-12-28

- [Which pump fails first?](https://dmoliveira.github.io/kaggle-rust-lab/followup.html) shows how changing the weight assigned to each site can change which model wins. The [reproduction kit](https://github.com/dmoliveira/kaggle-rust-lab/releases/tag/v0.15.0) includes all 84,375 draws and a matched check of the merged Rust metrics.

## v0.14.0 · 2026-12-28

- [Who gets the last delivery?](https://dmoliveira.github.io/kaggle-rust-lab/precision.html) compares a single queue with store-by-store rankings. The [release](https://github.com/dmoliveira/kaggle-rust-lab/releases/tag/v0.14.0) records all 256 draws, including the one with no shortages.

## v0.13.0 · 2026-12-28

- [Six more right, one class gone](https://dmoliveira.github.io/kaggle-rust-lab/balanced.html) follows a classifier through eight epochs. A second experiment compares two fixed sets of predictions on 256 draws. Use [the Python exporter](scripts/balanced.py) to recover both tables offline.
- [Run the Rust examples](reproductions/README.md#recheck-the-merged-apis) on the merged libraries. They check the vocabulary error report, the paired AUC table and both multiclass examples. The next requests concern [checkpoint selection](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/54) and [paired balanced accuracy](https://github.com/dmoliveira/scikit-learn-in-rust/issues/797).
- [Our first judged entry](https://www.kaggle.com/competitions/nfl-big-data-bowl-2027/writeups/does-gauntlet-speed-carry-over-to-nfl-crossers) tests whether a Combine drill adds information to the standard measurements for 20 rookie receivers. The [notebook](https://www.kaggle.com/code/dmoliveira/gauntlet-speed-and-rookie-nfl-crossing-routes) includes a projection calculator and a check on how quickly game film becomes useful.

## v0.12.0 · 2026-12-28

- [House Prices](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#houses) improved from 0.11995 to 0.11892 RMSLE. The new entry won 14 of 15 matched folds and two of three individual sale years. Select a year to see how the conclusion changes.
- [Three candidates stayed local](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#decisions). The [release](https://github.com/dmoliveira/kaggle-rust-lab/releases/tag/v0.12.0) preserves all 36 public scores and includes the 15 housing folds, the three time splits and a Rust check for repeated splits.
- [Two synthetic examples](https://github.com/dmoliveira/kaggle-rust-lab/tree/v0.12.0/reproductions/previews) demonstrate the vocabulary limit and a faster way to recalculate paired AUC across repeated group draws.

## v0.11.0 · 2026-12-28

- [How much can luck add to a score?](https://dmoliveira.github.io/kaggle-rust-lab/selection.html) Pick the best of 20 independent coin-flip models on 20 examples. Its expected score is 70.58% on those examples and 50% on fresh ones. Change either count to see the effect of selecting a winner. These figures describe the exercise only.
- [Could the model see the answer?](https://dmoliveira.github.io/kaggle-rust-lab/nested.html#native) We changed the hidden labels in a synthetic example using both Rust libraries. All 65 held-out forecasts stayed the same. A feature that used those labels changed all 195 times we checked it. [Repeat the experiment](https://github.com/dmoliveira/kaggle-rust-lab/blob/v0.11.0/reproductions/README.md#change-the-hidden-labels-and-rerun-both-libraries).
- [Download both exercises](https://github.com/dmoliveira/kaggle-rust-lab/releases/tag/v0.11.0) to run them offline. The bundle includes 400 settings you can check with Python and two standalone Rust examples. The four competition exports retain the observations from v0.10.0.

## v0.10.0 · 2026-12-28

- [Dal Tabular Turing Test](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#dal) moved from 134th to 131st of 279 teams on the public board. Scope D raised our best score to 0.885. Focus F scored 0.872. The review explains why two promising validation tables left us uncertain and why we held a third entry back.
- [Did we recognize the item?](https://dmoliveira.github.io/kaggle-rust-lab/source.html) asks what happens when an item has multiple readings. [When a class gets no votes](https://dmoliveira.github.io/kaggle-rust-lab/support.html) changes a reference label outside the three closest neighbors. Both articles include interactive examples and [pinned Rust checks](https://github.com/dmoliveira/kaggle-rust-lab/blob/v0.10.0/reproductions/README.md#recheck-the-merged-libraries) on invented data.
- [Download the four CSVs](https://github.com/dmoliveira/kaggle-rust-lab/releases/tag/v0.10.0) for 35 public scores, nine follow-up entries, 75 paired comparisons and a closer look at the 15 Bank Churn folds. The two follow-ups for Dal update the public score history. The paired examples cover earlier experiments. All ranks refer to the observation times shown.

## v0.9.0 · 2026-12-28

- [GPU Hotspot](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#thermal) moved from third to second of 17 on the public board. Scikit-learn in Rust reduced RMSE from 0.81693 to 0.81464 and then 0.81118 °C. The gap to first is 0.00370 °C.
- [HackIEEE](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#hack-07) moved from 34th to 28th of 39. Cross V2 used both Rust libraries and raised public ROC AUC from 0.91904 to 0.91976. Tenth scored 0.92238.
- [Inspect all 27 bootstrap draws](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#resample) and find the one that reverses the result. [When a sensor goes quiet](https://dmoliveira.github.io/kaggle-rust-lab/outcomes.html) explains how to score incomplete observations. Both examples use invented data. The [replay guide](https://github.com/dmoliveira/kaggle-rust-lab/blob/v0.9.0/reproductions/README.md#recheck-the-merged-libraries) includes five Rust programs and links to the library work.
- [Download the four CSVs](https://github.com/dmoliveira/kaggle-rust-lab/releases/tag/v0.9.0) for 33 public scores, seven follow-up entries, 75 paired comparisons and 15 Bank Churn folds. The last file gives one study in more detail. All ranks are dated public observations.

## v0.8.0 · 2026-12-28

- [SECOM Defects](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#secom) moved from fourth to third, then first of 24 on the public board. Scikit-learn in Rust reached 0.83063 ROC AUC at 23:51 UTC on December 27. The next two teams scored 0.81133. This board covers about half the test set.
- Compare all [75 paired results](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#pairs), including a trial we held back and a Bank Churn model that improved locally and lost on Kaggle. The [four CSVs](https://github.com/dmoliveira/kaggle-rust-lab/releases/tag/v0.8.0) include 30 public scores and four follow-up entries.
- [Recheck both library updates](reproductions/README.md#recheck-the-merged-libraries) with `python3 scripts/verify_updates.py`. The two class-aware splitters covered both classes across 64 seeds. The synthetic replay checks 128 assignments against the [interactive example](https://dmoliveira.github.io/kaggle-rust-lab/groups.html#updates), plus the epochs selected by two TabRivet monitors.

## v0.7.0 · 2026-12-27

- [Bank Churn](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#bank) moved from seventh to sixth of 15 at 21:59 UTC. Wave V2 raised public ROC AUC from 0.92565 to 0.92568. We won 11 of 15 local comparisons, though the interval for the pooled gain included zero.
- [Download the first 27 scores, the iteration register and the 15 comparisons](https://github.com/dmoliveira/kaggle-rust-lab/releases/tag/v0.7.0). The chart lets readers leave out any repeat to see how the estimated improvement changes.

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
