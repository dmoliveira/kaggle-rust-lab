# Experiment log 🧪

## December 27, 2026 · Survey complete

The [public targets](docs/data/targets.json) are reference marks. The [run register](docs/data/results.json) is empty. No competition scores have been claimed. The [first article](https://dmoliveira.github.io/kaggle-rust-lab/journal.html) explains the selection.

| Order | Event | Purpose | Next measurable decision |
|---:|---|---|---|
| 1 | Employee Attrition | Probability ranking | Compare out-of-fold ROC AUC and error correlation. Decide whether a blend earns a submission. |
| 2 | SECOM | Rare defects and missing values | Measure the AUC change and dispersion with missing indicators and weights. |
| 3 | Strela | Robustness on anonymous features | Private work only. Verify deterministic replay. Never upload the implementation, rows or predictions. |
| 4 | Large-Scale Loan Repayment | Memory and temporal shift | Reject a dense approach if a pilot exceeds its memory allowance. Compare streaming and batch throughput. |
| 5 | House Prices | Regression rehearsal | Check target transforms, unseen levels and submission IDs against the sample schema. |
| 6 | Spaceship Titanic | Group leakage | Compare random splits with booking-group splits. Use the grouped result for model selection. |

## Protocol

1. Confirm entry, data access, permitted tools and publication terms. Retain the rules date privately. Pin the dataset version, file digests, library commits, compiler, feature definitions, device and thread count.
2. Freeze a single split manifest outside the repo. Reserve the same validation rows for each implementation. Fit transforms on training rows only. Use group or temporal folds when the sampling process calls for them. Start with five folds and seed 42 where class counts permit. Repeat promising changes with seeds 73 and 101.
3. Run a constant predictor as a sanity check. Match Scikit-learn in Rust logistic regression or ridge, TabRivet and XGBoost `gbtree` on the same raw inputs, target, split and evaluation function. Count failed trials and equalize tuning time. Keep both a fixed preprocessing experiment and a clearly labeled model-specific one.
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

After a reviewed comparison, add one object to `docs/data/results.json`. The site renders the register. Use the competition slug, UTC date, metric, common split label, the three named model entries and one supported learning. Each model entry includes `name`, `mean`, `sd`, `seconds` and `peakMiB`. The two optional scores `publicScore` and `privateScore` are numbers or null. Use `null` while unavailable. Link the associated article and run ID here. Keep unpublished run details on the private volume.
