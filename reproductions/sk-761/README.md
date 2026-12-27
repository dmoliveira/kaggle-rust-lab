# When two distinct levels collapse into one mean

[Scikit-learn in Rust #761](https://github.com/dmoliveira/scikit-learn-in-rust/issues/761) documents a problem in the continuous target encoder with automatic smoothing. The [original example](../encoding_scale.rs) has two folds and two categories. Each fold includes two copies of each category. Every row of category A has target zero. Every row of B has target *s*. The conditional variance within each level is zero. Each category's conditional mean should survive encoding for any of these positive scales.

| Scale *s* | Original result in each eight-row matrix | Candidate |
|---|---|---|
| 1 or 2⁻⁵³⁶ | Eight correct | Eight correct |
| 2⁻⁵³⁷ | Eight NaNs | Eight correct |
| 2⁻⁵³⁸ | Eight finite errors | Eight correct |
| 2⁻⁵³⁷ with explicit zero smoothing | Eight correct | Eight correct |

The [affected function](https://github.com/dmoliveira/scikit-learn-in-rust/blob/19ceb1634f6d590695d2fc98608a6b8229e14ae7/src/preprocessing/target.rs#L98-L114) divides a sum of squared deviations by the count. For four training rows at *s* = 2⁻⁵³⁷ the sum is 2⁻¹⁰⁷⁴, the smallest positive binary64 value. The variance is one quarter of that, which rounds to zero. The smoothing calculation divides zero by zero. Halving *s* makes the sum itself round to zero. The encoder treats the prior as constant and the predictions collapse to *s*/2.

## Candidate and scope

The [patch](encoder.patch) keeps the response mean in its original units. For small centered differences it multiplies both factors by 2⁷⁶⁸ before forming the square and remembers those units in each partial summary. Merging summaries or comparing conditional and global moments requires the same units. A sufficiently large difference switches the accumulator back to ordinary units. Separate summaries let a held-out fold have extreme values without choosing a common input scale from its labels. Nonfinite results are rejected before a fitted table or training matrix can escape.

The change is a research prototype against [19ceb16](https://github.com/dmoliveira/scikit-learn-in-rust/commit/19ceb1634f6d590695d2fc98608a6b8229e14ae7). The competition models used the pinned library unchanged. The new tests cover small finite scales, the direct failure, nonconstant category variances, missing categories, explicit smoothing, a constant prior, binary control, separate refits and replacing the entire held-out fold with very large values. Running means still have binary64 precision. The patch does not recover an already unrepresentable conditional mean or guarantee finite moments for enormous responses.

## Reproduce

Use the lab checkout with Python 3.10 or newer, Git, Cargo and Rust. The two workspaces and build caches are separate. The original test failures are intentional. The runner checks the exact set of failed tests so compilation or infrastructure errors cannot look like successful reproductions.

~~~sh
python3 scripts/check_encoder.py
python3 scripts/check_encoder.py --measure my-run.json
~~~

With the dependency cache already populated, pass `--offline --sk /path/to/scikit-learn-in-rust`. A fresh temporary Git checkout protects the supplied source. The optional `--target-dir` names a parent for two separate Cargo caches. The report file must be new.

The original and candidate both passed 65 library tests, 12 preprocessing tests and five target-encoding tests. Three pre-existing library tests were ignored. Of the [ten new checks](../checks/sk_761.rs), the original passed three controls and failed seven. The candidate passed all ten.

## What the change cost

Each release build encoded 8,192 synthetic rows with three features using five fixed folds, then transformed the same matrix with the fitted encoder. The [probe](probe.rs) times both operations together. The first feature exactly determines the response so we can count mistakes in both outputs after stopping the timer. This deliberately simple relationship tests the encoder's arithmetic.

| Target | Original median | Candidate median | Original p95 | Candidate p95 |
|---|---:|---:|---:|---:|
| Binary | 131.13 | 135.34 | 174.68 | 160.99 |
| Continuous, 0 or 1 | 116.37 | 122.01 | 136.10 | 136.65 |
| Continuous, 0 or 2⁻⁶⁰⁰ | 115.23 | 120.67 | 146.59 | 152.80 |

All times are nanoseconds per input row. Each of four rounds reversed the previous order of the executables. Each process discarded one warm-up per target and recorded 16 trials. The [384 measurements](measurements.json) give 64 observations per cell, with p95 taken at the 61st ordered observation. On this shared 64 GiB Apple M5 Pro running macOS with Rust 1.100.1 and one Rayon worker, the candidate's median rose by about 3% on binary targets and 5% on ordinary continuous targets. Tail latency varied. These timings describe a single machine and a single synthetic shape.

For the tiny target, every original trial returned 16,384 incorrect values across the two first columns. The candidate returned zero mismatches. Both controls had zero mismatches in both builds. The tiny-target comparison includes the cost of computing correct outputs when the original takes the constant-prior path.
