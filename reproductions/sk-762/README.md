# When a half disappears from the mean

[Scikit-learn in Rust #762](https://github.com/dmoliveira/scikit-learn-in-rust/issues/762) concerns the slope of dense Ridge regression. [Try the two rows](https://dmoliveira.github.io/kaggle-rust-lab/offset.html#ridge-precision) or [read the Rust case](../ridge_origin.rs).

Let the two feature values be *b* and *b* + 1, and the two targets be 0 and 1. The centered values on both axes are −½ and ½. Their cross product and the scalar Gram entry are both ½. With an unpenalized intercept and α = ½, the exact slope is ½ / (½ + ½) = **½**.

At *b* = 2⁵² both feature values survive conversion to binary64. The absolute mean *b* + ½ rounds to *b*. The [original implementation](https://github.com/dmoliveira/scikit-learn-in-rust/blob/19ceb1634f6d590695d2fc98608a6b8229e14ae7/src/linear_model.rs#L198-L270) subtracts the rounded mean, leaving 0 and 1. That doubles the Gram entry to 1 while the cross product stays at ½. The slope becomes ⅓.

A two-way merge of singleton summaries happens to get this example right. Adding a third point (*b* + 2, 2) needs the fractional mean from the first merge. The original gives 0.681818 for that three-point stream. The correct slope is 2 / (2 + ½) = **0.8**.

## Run the correction study

From the lab checkout with Python 3.10+, Git, stable Rust and Cargo, run the following commands. The last one writes a new file and refuses to overwrite an earlier run.

~~~sh
python3 scripts/reproduce.py SK-762
python3 scripts/check_ridge.py
python3 scripts/check_ridge.py --measure ridge-trials.json
~~~

With both dependencies and the pinned revision cached locally, add `--offline --sk /path/to/scikit-learn-in-rust` to the last two commands. Use `--target-dir /path/to/cache` for two reusable build directories. The [runner](../../scripts/check_ridge.py) prepares two fresh checkouts, verifies the original and changed file digests, uses the committed lockfile and checks the exact test names, outcomes and process statuses. A compiler failure cannot count as evidence.

## What changed

The [one-file candidate](ridge.patch) uses the TwoSum operation to keep the rounding remainder when adding a mean deviation to its origin. It subtracts both parts before forming the Gram matrix and right-hand side. It also accounts for remainders when comparing and updating two means during a merge. For *p* features the added state is *p* + 1 floating-point values plus the vector metadata. The existing Gram matrix still takes O(*p*²) space.

| Tests on the pinned revision | Original | Candidate |
|---|---:|---:|
| Existing library and seven integration suites with serde | 103 passed, 3 ignored | 103 passed, 3 ignored |
| [Additional tests](../checks/sk_762.rs), default features | 3 of 11 passed | 11 of 11 passed |
| Same tests with three JSON checks added | 4 of 14 passed | 14 of 14 passed |

One test checks 2,304 slopes against small integer sums after clearing the denominator. It covers 24 row orders, all eight ways of putting boundaries between four rows, four translations and three regularizers. Other tests reverse rows, add a constant feature, translate the target alone, compare a parallel batch with a short final shard and resume updates after JSON serialization.

## Timing and accuracy

The [probe](probe.rs) times one summary and solve over 16,384 rows with a binary signal. The 16-column versions add 15 orthogonal nuisance columns. Moving the signal by 2⁵² changes neither the labels nor the exact optimum. The penalty is 4,096, equal to the centered sum of squares for the signal.

| Shape | Original slope | Candidate slope | Median ns/row, original → candidate | p95 ns/row, original → candidate |
|---|---:|---:|---:|---:|
| One column | ½ | ½ | 7.50 → 7.42 | 8.69 → 7.91 |
| 16 columns | ½ | ½ | 24.45 → 24.19 | 27.49 → 25.11 |
| 16 columns with a translated signal | ⅓ | ½ | 24.77 → 24.29 | 26.84 → 25.18 |

[All 384 observations](measurements.json) come from two release binaries on a shared Apple M5 Pro, macOS arm64, Rust 1.100.1 and one Rayon worker. Four rounds alternated executable order. Each process discarded one warm-up per shape and timed 16 runs, giving 64 observations per cell. The p95 is the 61st ordered time. Other work and memory pressure varied during the session. The small median differences are insufficient to establish a speed advantage.

## Limits

- The prototype targets dense, unweighted positive-alpha fits using `RidgeStats` at [19ceb16](https://github.com/dmoliveira/scikit-learn-in-rust/commit/19ceb1634f6d590695d2fc98608a6b8229e14ae7). The Kaggle runs used the original library with standardized features. This synthetic example gives no evidence of a score change.
- A missing JSON remainder means zero for legacy checkpoints. A corrected reader can resume a new checkpoint and rejects malformed corrections. A checkpoint written by an older implementation cannot recover information already lost. An older reader may ignore the new field. The added positional slot changes binary serialization. Binary migration still needs a versioning decision and testing before adoption.
- At *b* = 2⁵³ the inputs themselves coincide in binary64. The correct slope for the stored inputs is zero. No change to the mean can recover this distinction. Very large intercepts, extreme products, conditioning and general summation error remain separate concerns. Retaining an exactly representable origin for preprocessing can also protect predictions from cancellation.
