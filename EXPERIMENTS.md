# Experiment log 🧪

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

These are questions to test. No defect has been established.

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
