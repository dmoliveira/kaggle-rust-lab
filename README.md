[![Kaggle Rust Lab — a crab climbing a mountain of contour lines](docs/assets/hero.png)](https://dmoliveira.github.io/kaggle-rust-lab/)

# Kaggle Rust Lab 🦀

[![CI and Pages](https://github.com/dmoliveira/kaggle-rust-lab/actions/workflows/pages.yml/badge.svg)](https://github.com/dmoliveira/kaggle-rust-lab/actions/workflows/pages.yml)
[![Release](https://img.shields.io/github/v/release/dmoliveira/kaggle-rust-lab?color=bd441b)](https://github.com/dmoliveira/kaggle-rust-lab/releases/latest)
[![Competition explorer](https://img.shields.io/badge/Pages-competition_explorer-00776d?logo=github)](https://dmoliveira.github.io/kaggle-rust-lab/)
[![TabRivet](https://img.shields.io/badge/Rust-TabRivet-cc4c1e?logo=rust)](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning)
[![Scikit-learn in Rust](https://img.shields.io/badge/Rust-Scikit--learn-07354a?logo=rust)](https://github.com/dmoliveira/scikit-learn-in-rust)

**How close can TabRivet and Scikit-learn in Rust get to the best solution in each Kaggle competition?** We measure the gap for each library, study what the winning teams publish and test which ideas make our Rust libraries better.

**[Explore 506 competitions →](https://dmoliveira.github.io/kaggle-rust-lab/)** · [Ordered catalog](CATALOG.md) · [Field notes](https://dmoliveira.github.io/kaggle-rust-lab/journal.html) · [Results](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#results) · [Iterations](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html) · [Releases](https://github.com/dmoliveira/kaggle-rust-lab/releases)

**[Where we stand →](https://dmoliveira.github.io/kaggle-rust-lab/standings.html)** · Compare opening scores, current ranks and gaps to the leader across 21 open competitions. Switch to fields of 100 or more teams, sort by deadline or [download the dated scores](docs/data/standings.csv). The final DAL result is shown separately.

**[Two final results](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#january-finals)** · Schedule Delay finished third of 16, just 0.00017 RMSE behind first. Employee Attrition climbed 67 places on the private leaderboard.

[Where does the error come from?](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#error-share) · Explore five forecasts and see why the most expensive cases can miss the largest errors. [Run the Rust example](reproductions/checks/error_share.rs).

[What if both sensors drift together?](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#shared-drift) · Move two readings by the same amount and see when the better fit starts to lose. [Run the four-row Rust check](reproductions/checks/shared_drift.rs).

[One minute, seven gains](https://dmoliveira.github.io/kaggle-rust-lab/draws.html) · Draw three train services and see why a one-minute correction can have seven different effects on R². [Illustrated notebook](reproductions/draws.ipynb) · [Rust check](reproductions/checks/draws_library.rs)

[The sound stayed the same](https://dmoliveira.github.io/kaggle-rust-lab/takes.html) · Two recording setups give the same 0.820 variance share. Giving every device one vote brings just one of them back to 0.500. [Change the recording log](reproductions/takes.ipynb) or [run the Rust checks](reproductions/README.md#which-recorders-appear-in-both-takes).

[One forecast, two votes](https://dmoliveira.github.io/kaggle-rust-lab/ferry.html) · A timetable and a weather forecast put the chance of a late ferry at 45%. Copy one column and the estimate changes to 52% or 38%. [Explore the notebook](reproductions/ferry.ipynb) or [check all 195 settings](reproductions/README.md#can-a-copied-forecast-change-a-decision).

[Can we fit the same model in fewer steps?](https://dmoliveira.github.io/kaggle-rust-lab/steps.html) · Two sparse logistic fits used 234 evaluations instead of 735. Inspect the [four training runs](docs/data/solver.csv) in the [illustrated notebook](reproductions/steps.ipynb) or [run a synthetic Rust example](reproductions/paired/src/bin/paired.rs).

[Can a kit count itself?](https://dmoliveira.github.io/kaggle-rust-lab/kits.html) · Five invented lines show why removing a single row can still leak information. Change one quantity, then [run the illustrated notebook](reproductions/kits.ipynb) or [check the Rust example](reproductions/checks/kits.rs).

[Did one lucky fold carry the result?](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#paired-gains) · Compare the five changes in each of seven validation splits. See the median and the mean after setting aside the biggest gain.

[When a better blend gets worse](https://dmoliveira.github.io/kaggle-rust-lab/meter.html) · A 61% drop in error turns into a 44% increase on seven invented readings. [Try the notebook](reproductions/meter.ipynb) or [check the arithmetic in Rust](reproductions/README.md#when-a-better-blend-gets-worse).

[Which models get a vote?](https://dmoliveira.github.io/kaggle-rust-lab/depots.html) · Three forecasts average six minutes. Only the twelve-minute forecast simulates a first day at East. [Run the notebook](reproductions/depots.ipynb) or [check the calculation in Rust](reproductions/README.md#which-models-get-a-vote).

[Three scans, one repair](https://dmoliveira.github.io/kaggle-rust-lab/tickets.html) · Watch a repeated scan cut a repair quote by twenty minutes. Move a technician to the test crew, [run the notebook](reproductions/tickets.ipynb) or [check the arithmetic in Rust](reproductions/README.md#three-scans-one-repair).

[Perfect ranking, higher log loss](https://dmoliveira.github.io/kaggle-rust-lab/parcels.html) · Follow eight parcels through a change of forecast. Try adding each model, [reproduce the 256 route samples](reproductions/README.md#perfect-ranking-higher-log-loss) and see why the [bank churn experiment](https://dmoliveira.github.io/kaggle-rust-lab/parcels.html#churn) stopped after one submission.

[The morning that changed the winner](https://dmoliveira.github.io/kaggle-rust-lab/shifts.html) · One shop on one shift accounts for more than the entire improvement. Try changing the customer count, then [check all 203 omissions in Rust](reproductions/README.md#the-morning-that-changed-the-winner).

[Four hits, a bigger archive](https://dmoliveira.github.io/kaggle-rust-lab/choices.html) · What does one wrong choice cost? Give a ranker two attempts per file and the result flips. Then find the comparisons behind a misleading AUC gain. [Check the arithmetic in Rust](reproductions/README.md#four-hits-a-bigger-archive).

[One stop on both sides](https://dmoliveira.github.io/kaggle-rust-lab/transfers.html) · Can a stop appear in training and validation when both columns look clean? Connect six trips, then change the mix of networks to see which forecast leads. [Check both Rust libraries](reproductions/README.md#one-stop-on-both-sides).

[The row that vanished](https://dmoliveira.github.io/kaggle-rust-lab/references.html) · Move one reading without changing the centered training matrix. See why the next reading gets a different score, then try a change of units that should leave every coordinate alone. [Run the Rust checks](reproductions/README.md#fitted-references-and-two-resampling-checks).

[A new charger at a new depot](https://dmoliveira.github.io/kaggle-rust-lab/crossed.html) · Try holding out two groups at once. Then change which groups appear in a sample to see why two error measures can favour different forecasts. See the [holdout proposal](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/62) and the [merged error comparison](https://github.com/dmoliveira/scikit-learn-in-rust/pull/817).

## 🏁 The scores to beat

We prioritise smaller datasets so we can test more ideas and improve both Rust libraries faster.

The December 30 snapshot records rank and the time of each team count separately in the [results](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#results). The table compares each Rust library with **first place on the same public leaderboard**. Follow the competition name for the standings and, where we can share them, fold scores and resource use. We compare the private scores separately when Kaggle releases them.

**[How did our first ten competitions go?](https://dmoliveira.github.io/kaggle-rust-lab/progress.html#ten)** Five competitions improved between the December 27 and 28 checks. Four of those moved up. In [Dal’s final results](https://dmoliveira.github.io/kaggle-rust-lab/progress.html#dal), Scope D placed **146th of 294** with 0.88003 against 0.99132 for first. The gap was 0.11129. The same five files kept their order on both boards.

**[Employee Attrition gained 0.00051 ROC AUC](https://dmoliveira.github.io/kaggle-rust-lab/steps.html#outcome)** · Between the December 29 evening check and December 30 at 02:16 UTC, our public rank improved from 2,105th to 1,708th. All five validation folds improved. The [paired scores](docs/data/attrition-checks.csv) show why we submitted one new combination. Nine other scores in the opening ten held steady.

| Competition | Metric | First | TabRivet | Scikit-learn in Rust | Combined | Smallest gap |
|---|---|---:|---:|---:|---:|---:|
| [Employee Attrition](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#attrition-01) | ROC AUC ↑ | [0.84810](https://www.kaggle.com/competitions/playground-series-s6e12/leaderboard) | 0.83678 | 0.83698 | 0.83781 | 0.01029 |
| [SECOM Defects](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#secom-02) | ROC AUC ↑ | [0.83063](https://www.kaggle.com/competitions/secom-defect-detection-challenge/leaderboard) | 0.73536 | 0.83063 | 0.78019 | 0.00000 |
| [Strela Challenge](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#strela-03) | Host score ↑ | [0.21699](https://www.kaggle.com/competitions/strela-challenge/leaderboard) | 0.19319 | 0.19573 | 0.19702 | 0.01997 |
| [House Prices](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#house-04) | RMSLE ↓ | [0.00000](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques/leaderboard) | 0.12464 | 0.11995 | 0.11892 | 0.11892 |
| [Spaceship Titanic](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#space-05) | Accuracy ↑ | [0.96539](https://www.kaggle.com/competitions/spaceship-titanic/leaderboard) | 0.80664 | 0.80897 | 0.80991 | 0.15548 |
| [Dal Tabular Turing Test](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#dal-06) | Mean AUC ↑ | [0.99251](https://www.kaggle.com/competitions/dal-tabular-turing/leaderboard) | — | 0.88558 | 0.88463 | 0.10693 |
| [HackIEEE ML Challenge](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#hack-07) | ROC AUC ↑ | [0.92486](https://www.kaggle.com/competitions/hack-ieee-ml-challenge/leaderboard) | 0.91904 | 0.91818 | 0.91976 | 0.00510 |
| [Bank Churn](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#bank-08) | ROC AUC ↑ | [0.92838](https://www.kaggle.com/competitions/the-bank-churn-prediction-challenge/leaderboard) | 0.92548 | 0.92568 | — | 0.00270 |
| [Schedule Delay](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#delay-09) | RMSE (min) ↓ | [1.28969](https://www.kaggle.com/competitions/schedule-delay/leaderboard) | 1.29265 | 1.29003 | — | 0.00034 |
| [GPU Hotspot](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#thermal-10) | RMSE (°C) ↓ | [0.80748](https://www.kaggle.com/competitions/sefixzaglotask/leaderboard) | — | 0.81118 | — | 0.00370 |

Arrows mark the direction of improvement. A dash means there is no reviewed score to report. Each column shows the best submission in its category. We track changes to a single library’s model in its own column. The combined column covers cross-library blends and the original Dal ensembles. The gap uses our strongest entry and the public leader at the precision shown by Kaggle. [See each new score, including ties and misses](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#history).

A leaderboard tells us **how far behind we are**. A published solution can tell us **what to try next**. We distinguish the authors’ claims from our own results and leave undisclosed methods unknown. [Initial public targets](docs/data/targets.json) · [Comparison protocol](EXPERIMENTS.md#how-we-measure-the-gap) · [Results JSON](docs/data/results.json) · [First 26 scores as CSV](https://github.com/dmoliveira/kaggle-rust-lab/releases/download/v0.6.0/public-scores.csv) · [Original 70 paired folds](https://github.com/dmoliveira/kaggle-rust-lab/releases/download/v0.6.0/paired-folds.csv)

## 🛠️ From winning ideas to better Rust libraries

**[Housing rose from sixth to third](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#housing-distance)** · MSE fell 10.56%, from 7.87103 to 7.03999. One fold accounted for most of the gain when we held out similar areas together. The other four averaged a smaller improvement.

**[Track popularity rose from sixth to fifth](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#guest-credits)** · The fourth entry lowered public RMSE from 6.74420 to 6.69005, down 30.4% from 9.60782. Our largest unanswered question concerns artists with no history. Their predictions stayed the same.

[Why the first big improvement held up](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#track-popularity) · We moved from 12th of 19 to sixth of 20 on our second attempt. On unseen recording families, the revised tree scored 8.40451 locally. Adding TabRivet reduced RMSE to 8.36145.

[Twelve more public boards](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#other-boards) include Bank Churn · Zhenliu at 0.93192 ROC AUC against 0.94095 in first place. Our count features lost all five folds, so we kept the existing submission.

**[Why we skipped an earlier Housing forecast](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#housing-decision)** · Average error fell on both splits. Only five of ten folds improved, and resampling entire groups left room for a loss. [Track popularity](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#catalog-check) missed both thresholds in a separate trial. [Two recent tests](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#held-back) explain why we kept our Bank Churn and Schedule Delay entries.

**[Follow all 125 library issues](LIBRARY-ISSUES.md)** · As of January 2 at 04:10 UTC, 69 merged pull requests had resolved 93 issues. The register links each fix and describes the checks for the 32 open requests. [Test how many sites can change the winner](reproductions/#how-many-sites-can-change-the-winner). [Test how timing changes AUC](reproductions/#how-does-timing-change-auc). [Check calibration with repeated readings](reproductions/group_calibration.py). [Check which forecast wins when every site counts equally](reproductions/#does-each-reading-or-each-site-count-equally). [Check 625 changes in site weights](reproductions/#does-the-same-forecast-win-at-every-site). [Try all ten validation splits across five sites](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#site-pairs). [Explore changes hidden by identical accuracy](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#paired-labels). [See why six messages give two class rankings](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#thread-shares) or [reproduce a lost group mean](reproductions/tr-89/). Then [check how a repeated service changes R²](reproductions/#one-minute-seven-gains).

**Can weighting change the winner?** Three groups record changes of −3, +1 and +3 points. Their average gain is one third of a point. Double the weight of the first group and the average falls to −0.5. Double the last instead and it rises to +1. [Run the exact check](reproductions/group_weight_bounds.py) or follow [the Rust feature request](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1117). [See a forecast comparison where the winner changes as outages get longer](reproductions/#what-happens-when-long-outages-become-more-common).

1. **Study the best solution.** Read the team’s write-up or permitted notebook. Identify one technique worth testing, such as how it handles missing readings, categories or validation splits.
2. **Isolate the effect.** Run each library before and after that change on identical folds, seeds and compute budgets. Track score, training time and peak memory. Keep local validation separate from Kaggle scores.
3. **Improve the library.** Turn a reproducible gap into a synthetic test, issue and patch. Link the change and the measured outcome in a field note. Record what failed, too.

**[After the First Ball](https://www.kaggle.com/competitions/soccer-feature-design-hackathon/writeups/after-the-first-ball)** and **[One Pitch Later](https://www.kaggle.com/competitions/baseball-feature-design-hackathon/writeups/one-pitch-later)** are our two feature design entries. The first checks whether soccer statistics agree across providers. The second counts patterns across consecutive pitches. Both are with the judges.

**[Does gauntlet speed carry over to NFL crossers?](https://www.kaggle.com/competitions/nfl-big-data-bowl-2027/writeups/does-gauntlet-speed-carry-over-to-nfl-crossers)** We submitted this [notebook](https://www.kaggle.com/code/dmoliveira/gauntlet-speed-and-rookie-nfl-crossing-routes) and analysis to the judged NFL Big Data Bowl Open Track. Across 20 rookies and 560 routes in the held-out 2025 class, adding drill speed helped nine receivers and raised mean absolute error from 0.391 to 0.392 yards per second. We kept the simpler projection.

**[Which pump fails first?](https://dmoliveira.github.io/kaggle-rust-lab/followup.html)** asks how to compare alarms when some machines still work at the last check. Change the weight of each site and the winning model changes. [Reproduce all 84,375 draws](reproductions/README.md#compare-failures-with-incomplete-follow-up) on eight invented pumps.

**[Who gets the last delivery?](https://dmoliveira.github.io/kaggle-rust-lab/precision.html)** shows how the model with the best mean score across stores can lose on a shared ranking. [Reproduce all 256 draws](reproductions/README.md#compare-average-precision-across-stores) with both libraries using 12 invented forecasts.

**[Six more right, one class gone](https://dmoliveira.github.io/kaggle-rust-lab/balanced.html)** lets you choose between two checkpoints and see which predictions changed. [Run the Rust checks](reproductions/README.md#choose-a-checkpoint-and-resample-whole-groups) to compare all eight epochs, all 256 ways to draw four groups and two recently merged library changes.

**[House Prices improved in 14 of 15 folds](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#houses)** and in two of the next three sale years. One new entry reached **0.11892 RMSLE**, 473rd of 4,171 at 04:21 UTC on December 28. [Select 2010](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#sale-years) to see where the gain reversed. [Three more experiments](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#decisions) stayed local.

**[Schedule Delay listed us first of nine](https://dmoliveira.github.io/kaggle-rust-lab/offset.html#board)** at 17:37 UTC on December 27. Scikit-learn in Rust and the second team both displayed 1.29003 minutes RMSE. TabRivet scored 1.29265. The public board covers 30% of the trips. [Try all five time windows](https://dmoliveira.github.io/kaggle-rust-lab/offset.html) or [move the origin in a two-row Ridge example](https://dmoliveira.github.io/kaggle-rust-lab/offset.html#ridge-precision).

**HackIEEE follow-up · January 1.** Cross V3 improved ROC AUC in 14 of 15 validation folds and four of five folds after regrouping the same participants. Its public score was 0.91972, just below V2 at 0.91976. Both validation runs reused the training population, so they give limited evidence about new participants.

**[HackIEEE climbed six places](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#hack-07)** at 01:06 UTC on December 28. Cross V2 used both libraries and raised our public best from 0.91904 to **0.91976 ROC AUC**. We moved from 34th to 28th of 39. Tenth place scored 0.92238, leaving 0.00262 to close.

**[GPU Hotspot moved from ninth to second](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#thermal)** among 17 teams at 00:12 UTC on December 28. Two more Scikit-learn in Rust entries lowered RMSE from 0.81693 to 0.81464 and then **0.81118 °C**. The leader scored 0.80748, a gap of 0.00370 °C. This board covers about 30% of test devices.

**[SECOM moved from fourth to first on the public board](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#secom)** among 24 teams at 23:51 UTC on December 27. Scikit-learn in Rust scored 0.80136, then 0.80884 with same-day context. Giving more weight to nearby measurements and rare readings lifted AUC to **0.83063**, ahead of second by 0.01930. This board covers about half of the test data. [Try the validation splits](https://dmoliveira.github.io/kaggle-rust-lab/groups.html).

**[We changed all the held-out labels](https://dmoliveira.github.io/kaggle-rust-lab/nested.html#native)** in a synthetic test of both Rust libraries. All 65 predictions held steady. An unsafe feature changed on all 195 training occasions. [Rerun the test](reproductions/README.md#change-the-hidden-labels-and-rerun-both-libraries).

**[Nine new library checks](reproductions/README.md#test-the-nine-library-additions)** cover balanced folds, masked outcomes and seven other additions. On synthetic data, TabRivet placed 13 positives in each of 320 holdouts. Scikit-learn in Rust matched direct pair counting on all 1,674 bootstrap draws. Run the pinned examples with `python3 scripts/verify_extensions.py`.

**[Both updated Rust libraries covered every class](https://dmoliveira.github.io/kaggle-rust-lab/groups.html#updates)** in all 64 seeded splits of our synthetic test. Their earlier size-only methods missed a positive in at least one fold on 58 seeds. [Run the grouped split and checkpoint checks](reproductions/README.md#recheck-the-merged-libraries). We could assign 13 positives per fold, yet the counts ranged from four to 23 across the 64 seeds. [See the balancing proposal for TabRivet](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/23).

**[Bank Churn climbed from seventh to sixth of 15](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#bank)** at 21:59 UTC on December 27. Scikit-learn in Rust gained 0.00003 AUC, reaching 0.92568. The new model won [11 of 15 matched comparisons](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#folds). The [next trial](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#sensitivity) won 10 of 15 folds against it, yet lost 0.00040 AUC on Kaggle.

**[Dal exposed a weak validation check](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#dal)**. Focus F looked promising on two tables, but most of its gain came from one. It trailed Scope D by 0.01293 on the public board and by 0.01180 on the private board. Both entries used Scikit-learn in Rust.

**Tier progress.** None of the four initial target competitions is marked tier qualifying. [Novartis](https://www.kaggle.com/competitions/novartis-breastcancer) is the strongest table-oriented stretch goal among the [five tier-qualifying events](https://dmoliveira.github.io/kaggle-rust-lab/?tier=1#explore). Entry closes March 11, 2027. The metric and notebook workflow need separate validation.

## 🔭 What fits?

On December 29 at 23:16 UTC, Kaggle listed **23 main and 483 community events** under Active and Open to Everyone. We matched 502 with [Meta Kaggle](https://www.kaggle.com/datasets/kaggle/meta-kaggle) and checked four newer listings on Kaggle. [Four events appeared](https://dmoliveira.github.io/kaggle-rust-lab/?new=1#explore) and two closed since the 00:05 UTC check. The snapshot includes hackathons and course listings. A public listing gives no guarantee of enrollment or prize eligibility.

| One competition at a time | Listings | Interpretation |
|---|---:|---|
| [Fits](https://dmoliveira.github.io/kaggle-rust-lab/?storage=Fits#explore) | 467 | At most 24 GiB |
| [Stage](https://dmoliveira.github.io/kaggle-rust-lab/?storage=Stage&order=large#explore) | 3 | Over 24 and up to 48 GiB. Measure memory on one fold first. |
| [Over budget](https://dmoliveira.github.io/kaggle-rust-lab/?storage=Over+budget&order=large#explore) | 3 | AudioSet 95.74 GiB, ELIVA26 Ink 76.16 GiB, Decoding Phantom Sounds 48.27 GiB |
| [Unverified size](https://dmoliveira.github.io/kaggle-rust-lab/?storage=Unknown#explore) | 33 | Missing or placeholder file sizes |

The planning estimate is **archive + 2 × extracted bytes**. The reference budget describes one run at a time. Check current free space before committing to a run. Full staging, extra datasets, model weights and peak RAM are separate considerations. The explorer lets you adjust the budget and export any selection as CSV.

- [133 direct Rust candidates within budget](https://dmoliveira.github.io/kaggle-rust-lab/?fit=Direct&access=candidates&storage=Within+budget#explore) include 132 small fits and one larger staged run. Four more candidates have unverified sizes.
- [Check 35 scoring rules](https://dmoliveira.github.io/kaggle-rust-lab/?source=verify#explore) before fitting. In 19 cases the index and host describe the metric differently. Another 16 need formula checks. Each catalog entry gives the task, metric and direction of improvement.
- [Participation holds](https://dmoliveira.github.io/kaggle-rust-lab/?access=Hold#explore) and [course checks](https://dmoliveira.github.io/kaggle-rust-lab/?access=Course+check#explore) are separate from disk limits.
- [Methods and sources](SOURCES.md) describe the dates, classification judgments and limitations.

## 🔬 From the lab

**[Can the runner-up improve the best entry?](https://dmoliveira.github.io/kaggle-rust-lab/blends.html)** Scikit-learn in Rust led seven of the eight public head-to-head comparisons. Combining both libraries beat the stronger entry three times in four submissions. The losing blend had won 12 of 15 validation comparisons. Try changing the number of wins needed to keep a blend.

The first blend improved all five Employee Attrition folds, even though the models’ errors correlated at 0.99486. It gained **0.00032 AUC** on Kaggle. [Read the experiment log](EXPERIMENTS.md).

**[When lower loss costs a place](https://dmoliveira.github.io/kaggle-rust-lab/ranking.html)** · Move four synthetic predictions between checkpoints and watch one reversal change ROC AUC. Then reproduce the two Rust experiments.

**[How can a backwards forecast earn a perfect score?](https://dmoliveira.github.io/kaggle-rust-lab/scale.html)** · Change the units to reproduce a numerical failure. Then compare forecasts that miss by the same amount in opposite directions.

**[When is 30.62 closer than 54?](https://dmoliveira.github.io/kaggle-rust-lab/prices.html)** · The [latest combined forecast](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#houses) reduced our House Prices score from 0.11995 to 0.11892. That leaves a gap of 0.01276 to [Feiyang Chen’s self-reported 0.10616](https://chen-feiyang.github.io/posts/hpart/). Several teams tie at 0.00000 on the rolling leaderboard. The write-up gives us a separate reference with a documented method.

**[Who gets a vote in validation?](https://dmoliveira.github.io/kaggle-rust-lab/splits.html)** · Keeping travel parties together changed the order of the top two entries on one five-fold repeat. The Spaceship Titanic blend changed 52 test decisions for a net gain of four correct predictions.

**[Same order, different AUC](https://dmoliveira.github.io/kaggle-rust-lab/auc.html)** · Move the scores on one production line to see which pairs change the pooled result. Then change how much each class contributes when a fourth class has no observations.

**[Zero calibration error, 25 points off](https://dmoliveira.github.io/kaggle-rust-lab/calibration.html)** · Change four delivery outcomes to separate event probabilities from confidence. Then remove a pair of related observations to see an AUC comparison reverse.

**[Two instruments, the same error](https://dmoliveira.github.io/kaggle-rust-lab/devices.html)** · Keep the RMSE fixed and change how much comes from calibration. Move one reading in time to catch a feature that sees the future. [Test the grouped error prototype](reproductions/tr-20/README.md) against 40,960 synthetic streams.

**[When a sensor goes quiet](https://dmoliveira.github.io/kaggle-rust-lab/outcomes.html)** · Change the last reading, count which outcomes can be scored and see how a shared error changes a fitted line. The [synthetic checks](reproductions/updates/src/bin/module_replay.rs) illustrate [masked binary targets](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/24), [right-censored observations](https://github.com/dmoliveira/scikit-learn-in-rust/issues/767) and [grouped ridge](https://github.com/dmoliveira/scikit-learn-in-rust/issues/766). [Two previous requests now pass on merged code](https://dmoliveira.github.io/kaggle-rust-lab/devices.html#merged).

**[How much can three groups tell us?](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#resample)** · Inspect all 27 ordered bootstrap draws. See the one draw that reverses a comparison even though removing any one group leaves the first model ahead. [Run the Rust example](reproductions/updates/src/bin/resample_replay.rs) or [review the paired bootstrap proposal](https://github.com/dmoliveira/scikit-learn-in-rust/issues/768).

**[Did we recognize the item?](https://dmoliveira.github.io/kaggle-rust-lab/source.html)** · Switch from holding out readings to holding out entire items. Then send the same six scores to different workers. Try the proposals for [ranking from a reference sample](https://github.com/dmoliveira/scikit-learn-in-rust/issues/769) and [calculating loss with unlabeled examples](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/25).

**[When a class gets no votes](https://dmoliveira.github.io/kaggle-rust-lab/support.html)** · Change a catalog entry outside the three closest neighbors. Then hide labels while keeping the same six queries. Run the [Rust example](reproductions/updates/src/bin/support_replay.rs) behind [TabRivet #26](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/26) and [Scikit-learn in Rust #770](https://github.com/dmoliveira/scikit-learn-in-rust/issues/770).

**[Could the model see the answer?](https://dmoliveira.github.io/kaggle-rust-lab/nested.html)** · Change two hidden labels. Watch the training features move. Then rebuild the features inside the split. Run [the Rust checks](reproductions/updates/src/bin/nested_replay.rs) behind [Scikit-learn in Rust #774](https://github.com/dmoliveira/scikit-learn-in-rust/issues/774) and [TabRivet #31](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/31).

**[How much can luck add to a score?](https://dmoliveira.github.io/kaggle-rust-lab/selection.html)** · On 40 questions the best of 25 coin-flip models averages 65.4%. Try identical guesses, then check whether a regression win survives the loss of a single item.

**[Choose the checkpoint](https://dmoliveira.github.io/kaggle-rust-lab/balanced.html#train)** and compare a model that classifies more records correctly with one that recovers more of the rare class. Follow [TabRivet #54](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/54) for checkpoint selection and [Scikit-learn in Rust #797](https://github.com/dmoliveira/scikit-learn-in-rust/issues/797) for the uncertainty of a paired comparison.

**[Run the issue examples](reproductions/README.md)** with `python3 scripts/reproduce.py --all`. Each example uses synthetic inputs and checks the output against the original report on the exact Rust revision. Use `--list` to find an individual example.

| Finding | How to reproduce |
|---|---|
| Log loss and AUC choose different checkpoints in a four-row example. | [TabRivet #11](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/11) |
| On a seeded synthetic holdout, the best loss and AUC occur at different stages of histogram boosting. | [Scikit-learn in Rust #754](https://github.com/dmoliveira/scikit-learn-in-rust/issues/754) |
| On a synthetic batch split, row counts balance but 58 of 64 seeds give a fold with no positive. | [TabRivet #12](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/12) |
| Stratifying individual rows separates members of the same batch. Grouping alone can leave classes out. | [Scikit-learn in Rust #755](https://github.com/dmoliveira/scikit-learn-in-rust/issues/755) |
| Two weighted forecasts have identical RMSE, MAE and R², but opposite signed correlation. | [TabRivet #13](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/13) |
| Very small, nonconstant targets cause the streaming summary to report a perfect fit for sign-reversed predictions. | [Scikit-learn in Rust #756](https://github.com/dmoliveira/scikit-learn-in-rust/issues/756) |
| Reloaded regression models preserve the units of the labels. A log transform needs a matching inverse. | [TabRivet #14](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/14) |
| Two forecasts reverse their order under logarithmic error. Averaging across outputs needs an explicit convention. | [Scikit-learn in Rust #757](https://github.com/dmoliveira/scikit-learn-in-rust/issues/757) |
| In 64 synthetic splits, using the exact pair of IDs always left at least one shared ID across folds. | [TabRivet #15](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/15) |
| Changing the weight of unequal folds changes which cutoff gives the best accuracy. | [Scikit-learn in Rust #758](https://github.com/dmoliveira/scikit-learn-in-rust/issues/758) |
| One class has no observations. Averaging the other three by class or support gives 0.693056 or 0.704167. | [TabRivet #16](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/16) |
| The same within-line rankings give 0.472222 with equal line weights and 0.850000 with equal pair weights. | [Scikit-learn in Rust #759](https://github.com/dmoliveira/scikit-learn-in-rust/issues/759) |
| Four forecasts have zero calibration error for the predicted class and 0.25 for the probability of class 1. | [TabRivet #17](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/17) |
| Removing one group reverses a comparison of two ROC AUCs. No single row does. | [Scikit-learn in Rust #760](https://github.com/dmoliveira/scikit-learn-in-rust/issues/760) |
| Every category has the same frequency in both batches. Half the new rows contain pairs unseen during training. | [TabRivet #18](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/18) |
| Rescaling a continuous target can turn eight cross-fitted encodings and eight query values into NaNs. | [Scikit-learn in Rust #761](https://github.com/dmoliveira/scikit-learn-in-rust/issues/761) |
| Restoring each meter’s starting reading preserves RMSE while R² rises from −0.2 to 0.990083. | [TabRivet #19](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/19) |
| A large common offset changes a two-row Ridge slope from 1/2 to 1/3 in a single batch. | [Scikit-learn in Rust #762](https://github.com/dmoliveira/scikit-learn-in-rust/issues/762) |
| Two sets of measurements have the same RMSE, MAE and R². Only one has a fixed bias for each instrument. | [TabRivet #20](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/20) |
| A valid panel split still allows a global moving average to carry a future reading into the past. | [Scikit-learn in Rust #763](https://github.com/dmoliveira/scikit-learn-in-rust/issues/763) |

Two [standalone Rust checks](reproductions/README.md#check-two-proposed-modules-with-plain-rust) accompany the requests for [valid ordered probabilities](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/34) and [paired regression errors](https://github.com/dmoliveira/scikit-learn-in-rust/issues/776). Both use invented measurements. We [verified the merged implementations](reproductions/README.md#verify-the-merged-implementations) on 1,458 probability triples and 256 paired resamples. A [checkpoint example](https://dmoliveira.github.io/kaggle-rust-lab/selection.html#checkpoint) shows how the wrong validation metric can hide a large error.

## 🧪 Reproduce a comparison

1. Read the [experiment protocol and improvement queue](EXPERIMENTS.md). Review the host’s rules and data-use terms before entering.
2. Keep competition files, credentials, models, submissions and raw logs on a separate private volume. Configure it in ignored local settings. Run `python3 scripts/workspace.py playground-series-s6e12 --prepare` after loading those settings. This only creates directories. See [storage setup](SOURCES.md#private-storage).
3. Save a common split, run both Rust libraries and retain the full private records. Publish approved aggregates and a minimal synthetic reproduction when permitted. [Report a tool finding](https://github.com/dmoliveira/kaggle-rust-lab/issues/new/choose).

The explorer uses static HTML, CSS and JavaScript. Python 3.10+ and Node.js suffice for the local checks.

```sh
python3 -m unittest discover -s tests
python3 scripts/public_scores.py
python3 scripts/housing.py
python3 scripts/iterations.py
node --check docs/assets/board.js
node --check docs/assets/results.js
node --test tests/scores.test.js
python3 -m http.server 8000 --bind 127.0.0.1 --directory docs
```

[Changelog](CHANGELOG.md) · [Banner and prompt](ARTWORK.md) · [Sources and attribution](SOURCES.md)

An independent research log. Kaggle and the competition hosts are unaffiliated with this project.
