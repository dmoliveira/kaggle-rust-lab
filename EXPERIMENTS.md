# Experiment log 🧪

## December 28, 2026 · When the private labels arrived

[Compare the five Dal entries](https://dmoliveira.github.io/kaggle-rust-lab/progress.html#pairing) · [Leaderboard](https://www.kaggle.com/competitions/dal-tabular-turing/leaderboard)

Scope D gained 0.00095 over C on the public rows and 0.00135 on the private rows. Focus F lost 0.01293 and 0.01180 against D respectively. All five files kept their order. The final private rank of 146 among 294 teams belongs to D. First on that board scored 0.99132. We have no verified description of the first-place method yet.

Kaggle showed three digits after the decimal point during the event. We preserved those values for the decision history. After closing, we matched the same files by name, submission time and all three original digits. We checked the team's private score separately against the private board. Only one file matched. The team count excludes a benchmark row. More precision and the change of evaluation set both need to be kept separate from gains caused by changing models.

Use the following exports from the v0.16.0 checkout. The first covers ten public score histories. The second compares the five Dal files. The last two retain the public submission register and the ten decisions as originally observed.

```bash
python3 scripts/progress.py > progress.csv
python3 scripts/progress.py dal > dal.csv
python3 scripts/public_scores.py > public-scores.csv
python3 scripts/iterations.py > iterations.csv
```

## December 27, 2026 · When the blend helped

[Try the selection rule](https://dmoliveira.github.io/kaggle-rust-lab/blends.html) · [Public score CSV](https://github.com/dmoliveira/kaggle-rust-lab/releases/download/v0.5.0/public-scores.csv) · [70 paired folds](https://github.com/dmoliveira/kaggle-rust-lab/releases/download/v0.6.0/paired-folds.csv)

Rebuild the two CSV files in the release checkout with `python3 scripts/public_scores.py > public-scores.csv` and `python3 scripts/blend_summary.py > paired-folds.csv`. A positive fold difference favours the combination for either metric direction. The fold labels follow the scorecards, including the seed and fold number when available.

Eight competitions have an individual public score from each library. Scikit-learn in Rust led seven and TabRivet led HackIEEE. Four have a submitted combination of both tools. Relative to the stronger individual score the changes were +0.00032 AUC for Employee Attrition, −0.02117 AUC for SECOM, +0.00129 on Strela’s host metric and +0.00094 accuracy for Spaceship Titanic. These entries had different tuning budgets and the tasks were selected for this lab.

A strict majority of validation wins would have kept four of six combinations with publishable fold results. Two improved on the stronger individual entry on Kaggle. One lost. The fourth was the House Prices blend that missed the reserved check and stayed local. Its public outcome is unknown. This retrospective exercise cannot validate a new threshold. Repeated folds share data, and the private standings remain open.

The [Ridge study](reproductions/sk-762/README.md) adds 14 tests and 384 timing observations. The [grouped error companion](reproductions/tr-20/README.md) checks 40,960 small streams. Neither change was included in a scored submission.

## December 27, 2026 · GPU Hotspot

[Leaderboard](https://www.kaggle.com/competitions/sefixzaglotask/leaderboard) at 18:21 UTC · 3 of 17 teams · [public scores](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#thermal-10)

| Scikit-learn in Rust entry | Public RMSE ↓ | Gap to first (0.80748) |
|---|---:|---:|
| First | 5.05112 | 4.24364 |
| Second | 5.01451 | 4.20703 |
| Third | 0.81693 | 0.00945 |

The second entry placed ninth of 16 teams at 18:01 UTC. Twenty minutes later the third entry placed third, 0.00467 behind second. This comparison covers about 30% of the test devices. The other devices determine the final standings. We evaluated TabRivet locally and keep both pipelines private. The [instrument examples](https://dmoliveira.github.io/kaggle-rust-lab/devices.html) use synthetic readings.

## December 27, 2026 · Schedule Delay

[Leaderboard](https://www.kaggle.com/competitions/schedule-delay/leaderboard) at 17:37 UTC · 1 of 9 teams · [five windows](https://dmoliveira.github.io/kaggle-rust-lab/offset.html)

| Entry | Mean RMSE ↓ | Pooled RMSE ↓ | Reserved RMSE ↓ | Public RMSE ↓ |
|---|---:|---:|---:|---:|
| TabRivet | 1.304626 | 1.305081 | 1.347228 | 1.29265 |
| Scikit-learn in Rust | 1.299512 | 1.299964 | 1.342472 | 1.29003 |

The 1,198 reserved trips come from the intervals closest to a gap in the timetable. In a separate controlled comparison on those intervals, predicting the delay reduced histogram regression error from 235.77 to 1.43 minutes. We restored the scheduled time before scoring. A blend beat Ridge on only one of five pairs of intervals, so we kept the two independent submissions. Second place also displayed 1.29003. The public board covers 1,200 trips and the private board covers 2,800.

## December 27, 2026 · Bank Churn

[Leaderboard](https://www.kaggle.com/competitions/the-bank-churn-prediction-challenge/leaderboard) at 17:22 UTC · 7 of 15 teams · [group sensitivity check](https://dmoliveira.github.io/kaggle-rust-lab/calibration.html#bank)

| Entry | Mean AUC ↑ | Pooled AUC ↑ | Reserved AUC ↑ | Public AUC ↑ |
|---|---:|---:|---:|---:|
| TabRivet | 0.937561 | 0.937738 | 0.941748 | 0.92548 |
| Scikit-learn in Rust | 0.938281 | 0.938261 | 0.941881 | 0.92565 |
| 12.5% TabRivet blend | 0.938273 | 0.938247 | 0.941985 | Withheld |

We grouped all folds and stopping splits by customer key and omitted names and keys as features. The best blend on the reserved split fell behind the stronger independent model on both mean and pooled AUC. One group out of 1,266 reversed the reserved order on deletion. The first-place public score was 0.92838. Only about 20% of test rows counted.

## December 27, 2026 · HackIEEE

[Leaderboard](https://www.kaggle.com/competitions/hack-ieee-ml-challenge/leaderboard) at 17:09 UTC · 33 of 37 teams · [public scores](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#hack-07)

TabRivet scored 0.91904 AUC and Scikit-learn in Rust scored 0.91818. We fixed both files before checking the public labels supplied by the host. Tenth place scored 0.92238, second 0.92486 and first 1.00000. The gap to tenth was 0.00334. We keep implementation and local comparisons private.

## December 27, 2026 · Dal Tabular Turing Test

[Leaderboard](https://www.kaggle.com/competitions/dal-tabular-turing/leaderboard) at 16:52 UTC · 133 of 271 teams · [public scores](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#dal-06)

The three Scikit-learn in Rust entries scored 0.874, 0.882 and 0.884 mean AUC. TabRivet stayed local. Tenth scored 0.984 and first scored 0.989. The 0.010 improvement closed less than a tenth of the gap from our first entry to the leader. The public board covers about one fifth of the test data. The [host’s clarification](https://www.kaggle.com/competitions/dal-tabular-turing/discussion/773090) describes the code publication condition for the final top ten.

## December 27, 2026 · Spaceship Titanic

[Rolling leaderboard](https://www.kaggle.com/competitions/spaceship-titanic/leaderboard) at 16:19 UTC · 368 of 2,322 teams · [folds and resources](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#space-05) · [two interactive examples](https://dmoliveira.github.io/kaggle-rust-lab/splits.html)

| Entry | Random, seed 42 | Grouped, seed 42 | Grouped, all seeds | Reserved | Public ↑ | Gap to 0.96539 |
|---|---:|---:|---:|---:|---:|---:|
| TabRivet | 0.81698 | 0.81491 | 0.81491 | 0.82509 | 0.80664 | 0.15875 |
| Scikit-learn in Rust | 0.82020 | 0.81525 | 0.81729 | 0.82624 | 0.80897 | 0.15642 |
| Combined | 0.81974 | 0.81732 | 0.81809 | 0.82969 | 0.80991 | 0.15548 |

All scores are accuracies. We split by complete travel groups because no travel group or known cabin crossed between training and test files. After a descriptive audit, we kept a fold of 1,738 passengers out of selection. We repeated grouped validation at seeds 42, 73 and 101. Random passenger folds permitted group overlap for 3,530 observations. The two seed-42 experiments each cover the same 8,693 passengers, with five training partitions per model. Differences between individual folds do not isolate the effect of related passengers.

The five TabRivet configurations use different encodings of location and spending. The five Scikit-learn in Rust configurations vary tree capacity and input features. Extra neighborhood statistics fitted inside the training folds failed to improve the strongest tree result on development. All three submissions used a cutoff of 0.5 on the averaged probabilities. At 25% TabRivet the blend beat each library on the reserved fold, in pooled and average accuracy, and in 10 and 8 of the 15 paired folds respectively.

The gap to the [self-reported 0.82020 approach](https://github.com/jclopezsDS/kaggle-spaceship-titanic) is 0.01029. The leader’s implementation remains unknown. Public reproducibility material includes [TR-15, SK-758 and the linked-ID checks](reproductions/README.md#split-linked-groups-and-choose-an-accuracy-cutoff).

## December 27, 2026 · House Prices

[Practice leaderboard](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques/leaderboard) at 15:57 UTC · 604 of 4,215 teams · [fold scores and costs](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#house-04) · [interactive example](https://dmoliveira.github.io/kaggle-rust-lab/prices.html)

| Entry | Mean RMSLE ↓ | Pooled ↓ | Reserved ↓ | Later year ↓ | Kaggle ↓ |
|---|---:|---:|---:|---:|---:|
| TabRivet | 0.11754 | 0.11932 | 0.10814 | 0.10582 | 0.12464 |
| Scikit-learn in Rust | 0.11576 | 0.11686 | 0.11123 | 0.10349 | 0.11995 |
| 25% TabRivet blend | 0.11523 | 0.11651 | 0.10941 | 0.10314 | Withheld |

We reserved 20% of labels before any model selection. The blend beat TabRivet in ten of fifteen folds and Scikit-learn in Rust in nine. It missed our required improvement over both on the reserved split. Only that split was independent of development. We also held out an entire later year for a time-based check. Comparing mean log predictions with mean price predictions on the same folds reduced mean RMSLE by 0.00001 for TabRivet and 0.00025 for Scikit-learn in Rust. All validation rows count.

The top several teams displayed 0.00000 on the full test set. Our best entry was 0.01379 above the separately [documented 0.10616](https://chen-feiyang.github.io/posts/hpart/). That figure comes from the author. We have no verified winning solution for this ongoing competition.

A clean build repeated all 90 primary fits and 18 controls, matching four split files, 108 prediction arrays and both submitted CSVs byte for byte. The public [TR-14 and SK-757 reproductions](reproductions/README.md) isolate target inversion and logarithmic error on invented inputs. We keep the competition pipeline and original outputs private.

## December 27, 2026 · Strela Challenge

[Kaggle standings](https://www.kaggle.com/competitions/strela-challenge/leaderboard) at 15:39 UTC · 193 of 286 teams · [public comparison](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#strela-03)

| Entry | Public score ↑ | Gap to tenth (0.21190) | Gap to first (0.21493) |
|---|---:|---:|---:|
| TabRivet | 0.19319 | 0.01871 | 0.02174 |
| Scikit-learn in Rust | 0.19573 | 0.01617 | 0.01920 |
| Combined | 0.19702 | 0.01488 | 0.01791 |

Combining the entries closed 0.00129 of the 0.01920 gap to first. Kaggle shows about 37% of test rows on this leaderboard. The metric and the leading method are undisclosed. We report official public scores only and keep the implementation and local results private under the [event rules](https://www.kaggle.com/competitions/strela-challenge/rules).

## December 27, 2026 · Regression score checks

[Field note 04](https://dmoliveira.github.io/kaggle-rust-lab/scale.html) uses two independent synthetic examples. Both were built in locked release mode and rechecked with one and two Rayon threads.

- **Correctness.** At scales 2⁻⁵⁴⁰ and 2⁻⁶⁰⁰, the [streaming summary](https://github.com/dmoliveira/scikit-learn-in-rust/issues/756) returned R² = 1 for a signal with all signs reversed. Its true value is −3. The independent batch RMSE stayed correct in all four cases. This reproduces a floating-point edge case. We have no evidence of an effect on submitted results.
- The [weighted regression checks](reproductions/README.md#verify-a-correction-for-sk-756) include a case where each weighted square rounds to zero and the weighted mean square has a representable answer. The original build passed two controls and failed nine additional checks. An [experimental patch](reproductions/sk-756/) passed all eleven. It recovered normalized RMSE of 1.57159 from a reported zero on tiny inputs, with a 15× cost on that case.
- **Diagnostics.** The [weighted TabRivet example](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/13) shows that two different forecasts can have exactly the same errors while one follows the signal and the other reverses it. Signed correlation would distinguish these cases, subject to a clear rule for constant targets or predictions. [Six reference checks](reproductions/README.md#check-the-proposed-tabrivet-correlation-metric) include two folds with perfect individual correlations and a negative pooled correlation.


## December 27, 2026 · SECOM Defects

[Kaggle standings](https://www.kaggle.com/competitions/secom-defect-detection-challenge/leaderboard) at 14:19 UTC · 4 of 23 teams · [validation folds and resources](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#secom-02) · [interactive study](https://dmoliveira.github.io/kaggle-rust-lab/groups.html)

| Entry | Timestamp AUC | Whole-day AUC | Kaggle public | Gap to 0.81133 |
|---|---:|---:|---:|---:|
| TabRivet | 0.74174 | 0.66283 | 0.73536 | 0.07597 |
| Scikit-learn in Rust | 0.76865 | 0.65726 | 0.80136 | 0.00997 |
| Combined | 0.78061 | 0.67186 | 0.78019 | 0.03114 |

Five folds kept repeated timestamps together. We used seeds 42, 73 and 101. The day-level test grouped entire dates for five folds at seed 42. Comparing the columns shows how much the choice of holdout can change our expectations. The local development scores reuse observations. The public result covers only part of the test set.

- In the missing-data pilot, adding indicators to median-filled inputs gave +0.01571 AUC to Extra Trees and −0.00074 to TabRivet. The trees scored 0.75163 with native handling and 0.75146 with flags.
- The tree entry averaged three representations. Adding 25% TabRivet improved the local mean by 0.01196 and won 12 of 15 paired folds. On the public board the same blend lost 0.02117. The strongest of our entries trailed third by 0.00250. The leading solution is undisclosed.
- Rare positives made group assignment worth testing independently. [TabRivet #12](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/12) and [Scikit-learn in Rust #755](https://github.com/dmoliveira/scikit-learn-in-rust/issues/755) reproduce the class-coverage problem on 20 synthetic batches. Each includes the exact Rust program and a feasible five-fold allocation.


## December 27, 2026 · Employee Attrition

[Kaggle standings](https://www.kaggle.com/competitions/playground-series-s6e12/leaderboard) at 13:59 UTC · 1,925 of 3,064 teams · [fold scores and resource use](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#attrition-01) · [analysis](https://dmoliveira.github.io/kaggle-rust-lab/ranking.html)

| Entry | Mean fold AUC | Pooled AUC | Kaggle public | Gap to 0.84711 |
|---|---:|---:|---:|---:|
| TabRivet | 0.83387 | 0.83358 | 0.83678 | 0.01033 |
| Scikit-learn in Rust | 0.83565 | 0.83565 | 0.83698 | 0.01013 |
| Combined | 0.83587 | 0.83585 | 0.83730 | 0.00981 |

We used five stratified folds with seed 42. Both libraries and a separate tie-aware scorer agreed on ROC AUC. Per-fold AUC averages five rankings. Pooled AUC ranks all held-out predictions together, including pairs scored by different fits. The two quantities need not match. The comparison measures these specific pipelines. They received different preprocessing and tuning budgets.

- The two libraries’ errors correlated at 0.99486. Before submitting, we required the blend to gain more than 0.0001 on average, win a majority of folds, increase pooled AUC and beat the other component on average. It won five of five and gained 0.00032 on the public board. Those same folds guided selection, so they are development evidence.
- We kept the loss-based training default. Selecting by AUC gave mixed results on the pilot. The [checkpoint study](https://dmoliveira.github.io/kaggle-rust-lab/ranking.html) describes the inner and outer splits. Reloading ten pilot models and changing prediction batches and threads reproduced all 200,000 probabilities exactly.
- A [participant’s own models](https://www.kaggle.com/competitions/playground-series-s6e12/discussion/765737) reached a self-reported 0.83849 public AUC. Our combined entry trails that mark by 0.00119. A [larger ensemble](https://www.kaggle.com/competitions/playground-series-s6e12/discussion/770649) reports 0.837522 in its own cross-validation. Those folds differ from ours. A [higher public result](https://www.kaggle.com/competitions/playground-series-s6e12/discussion/772421) uses feedback from the public board. We selected combinations on our own training folds. First place is provisional and the winning method remains unknown.

### How often did it help?

Each pilot drew 100,000 rows and changed the training and split seeds together. Samples overlap, so the 15 fold results are useful stability checks and are statistically dependent.

| Pilot seed | Extra categorical representation in TabRivet | Shallow correction in Scikit-learn in Rust | Adding TabRivet to the two-model Rust entry |
|---|---:|---:|---:|
| 42 | +0.00054 | +0.00045 | +0.00028 |
| 73 | +0.00053 | +0.00039 | +0.00038 |
| 101 | +0.00121 | +0.00054 | +0.00025 |

Values are paired changes in mean fold AUC. The first change won 13 of 15 folds. Each of the other two won 15. On the original pilot, a piecewise numeric alternative averaged 0.82891 against 0.83002 with categorical inputs. We kept the latter.

The 21-model study above inspired a separate test of changing the blend weight with the predicted risk. Our own simple rule lost 0.000043 AUC on the full five-fold comparison and did worse in every fold. Averaging log odds instead of probabilities lost 0.000003 on average. We kept the fixed probability blend and submitted neither alternative.

## December 27, 2026 · Checkpoint selection

[Field note 02](https://dmoliveira.github.io/kaggle-rust-lab/ranking.html) shows why a binary model selected by log loss may rank pairs differently. Both requests are enhancements. Each issue contains a self-contained Rust program, output, source links and acceptance tests.

| Project | Evidence | Proposed change |
|---|---|---|
| [TabRivet 7677442](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/tree/7677442ac0fd55df2424152bd5b9e192569b882a) | [#11](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/11) · On fixed synthetic probabilities, log loss selects the second checkpoint. ROC AUC selects the first. | Allow a binary AUC monitor while preserving loss as the default. |
| [Scikit-learn in Rust 19ceb16](https://github.com/dmoliveira/scikit-learn-in-rust/tree/19ceb1634f6d590695d2fc98608a6b8229e14ae7) | [#754](https://github.com/dmoliveira/scikit-learn-in-rust/issues/754) · On a synthetic validation set of 301 rows, minimum loss occurs at stage 51. Maximum AUC occurs at 77. | Expose a reusable fitted prefix and an optional AUC monitor. |

## December 27, 2026 · Initial survey

The [public targets](docs/data/targets.json) are reference marks. The [run register](docs/data/results.json) records reviewed comparisons as they finish. The [first article](https://dmoliveira.github.io/kaggle-rust-lab/journal.html) explains the selection.

| Order | Event | Purpose | Next measurable decision |
|---:|---|---|---|
| 1 | Employee Attrition | Probability ranking | Compare out-of-fold ROC AUC and error correlation. Decide whether a blend earns a submission. |
| 2 | SECOM | Rare defects and missing values | Measure the AUC change and dispersion with missing indicators and weights. |
| 3 | Strela | Robustness on anonymous features | Private work only. Verify deterministic replay. Never upload the implementation, rows or predictions. |
| 4 | Large-Scale Loan Repayment | Memory and temporal shift | Reject a dense approach if a pilot exceeds its memory allowance. Compare streaming and batch throughput. |
| 5 | House Prices | Regression rehearsal | Check target transforms, unseen levels and submission IDs against the sample schema. |
| 6 | Spaceship Titanic | Group leakage | Compare random splits with booking-group splits. Use the grouped result for model selection. |

## How we measure the gap

For each library, submit its own predictions where permitted. Record the leading score, board URL, metric, observation time, our score and place together. An ensemble gets a separate record. Never attribute its score to either library. During a competition use public standings. After official verification use the winning private score and our private score. If the event has no comparable numerical score, write a qualitative assessment against the judging criteria instead.

| Metric | Points behind the best solution |
|---|---|
| Higher is better, such as ROC AUC | Leading score minus our score |
| Lower is better, such as RMSE | Our score minus leading score |

Zero means tied at displayed precision. A negative gap means the comparison needs a refreshed leader or a review of the board and timestamp. Missing scores stay pending. Local validation never fills a missing leaderboard score.

**Study the method separately.** Cite a first-party solution write-up or an openly licensed notebook with a verifiable placing. Record the place and whether the finish is provisional or final. If the winner does not publish a method, use the best documented approach and label its actual rank. Never infer a technique from a score. Respect competition-specific restrictions on code and data.

For each idea, record the source, the improvement hypothesis for each Rust library, a one-change experiment, the previous and revised commits, paired score changes, performance costs and a decision to adopt, revise or reject. Link a synthetic regression test and upstream issue or pull request when a gap is reproducible. Measure how much of the competition gap closed on the same board when there is a new submission.

## Protocol

1. Confirm entry, data access, permitted tools and publication terms. Retain the rules date privately. Pin the dataset version, file digests, library commits, compiler, feature definitions, device and thread count.
2. Freeze a single split manifest outside the repo. Reserve the same validation rows for each implementation. Fit transforms on training rows only. Use group or temporal folds when the sampling process calls for them. Start with five folds and seed 42 where class counts permit. Repeat promising changes with seeds 73 and 101.
3. Run a constant predictor as a sanity check. Evaluate Scikit-learn in Rust and TabRivet on the same raw inputs, target, split and evaluation function. Count failed trials and equalize tuning time. Keep both a fixed preprocessing experiment and a clearly labeled model-specific one.
4. Record per-fold and pooled out-of-fold scores, means and sample standard deviations. Use paired fold differences. Do not compare leaderboard values with validation as if the samples were identical. Keep the final evaluation separate from model selection.
5. Time cold I/O, preprocessing, fitting and prediction separately. Record CPU threads, peak resident memory, cache state, batch size, rows/second, and p50, p95 and p99 latency after warm-up. Do one run at a time. Preserve failures and all full configurations privately alongside raw JSONL measurements.
6. Track the public score, public place and team count with a timestamp when allowed. Add the private result after final scoring. Retest fixes against the previous implementation on the same observations. Give articles the original hypothesis, evidence, measured limitations and follow-up test.

## Library feedback queue

These questions guide the next experiments. The checkpoint proposals above are enhancements.

| Tool | Test | Evidence for an improvement |
|---|---|---|
| TabRivet | Compare missing readings, all-missing columns and unseen categories across streaming batches and a saved-model reload. | A reproducible prediction drift or undocumented fallback, reduced to synthetic input. |
| Scikit-learn in Rust | Check probability column order, class weights, tied-score AUC and rank stability on tiny positive classes. | A discrepancy against hand-scored fixtures or the agreed reference. |
| Both | Change batch size on a fixed wide table, then compare throughput and peak RSS at the same score. | A measured memory or speed change with a matching accuracy report. |
| Both | Evaluate regression on the log scale and verify inverse-transform conventions. | A tested example covering zero, missing and extreme targets. |

## Publication boundary

Keep nonpublic results, fold assignments, code under sharing restrictions and all row-level artifacts off GitHub. A public issue must contain only a minimal independently constructed example. Do not report sample-level errors, protected feature names or participant identities. Use the issue template after verifying the event's rules.

After a reviewed comparison, add a record to `docs/data/results.json`. The site displays each library’s public and private gaps independently. Include these fields.

- `competition` is the catalog slug. Supply `date` in UTC, `metric`, `direction` (`higher` or `lower`), `split` and `learning`.
- `publicLeader` and `privateWinner` are the matching scores on those boards, or null. Use the record date as the score snapshot date. Only set the private winner once the final result is verified.
- `models` contains one entry each for `TabRivet` and `Scikit-learn in Rust`. Each has `name`, local `mean`, `sd`, `seconds` and `peakMiB`, plus optional `publicScore` and `privateScore`. Leave missing scores null.
- When available, include a verified `solutionUrl` and a `solutionLabel` describing the author’s placing and board. Summarize the tested change and its effect in `learning`.

Link the article, run ID, submission dates and relevant issue here. Keep unpublished run details on the private volume.
