# How much error stays with each instrument?

[TabRivet #20](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/20) asks for a diagnostic that can distinguish a fixed offset from variation. [Try the two instruments](https://dmoliveira.github.io/kaggle-rust-lab/devices.html#split) or inspect the [streaming prototype](grouped.rs).

In the mixed example there are two readings per instrument. The first has errors +2, +2 with unit weights. The second has errors +2, −2 with weight three each. A third instrument has weight zero. The ordinary RMSE is 2. The group means are +2 and 0. The first instrument therefore contributes 8 of the 32 weighted squared error units as a fixed offset. The rest is variation within the second instrument.

| Error pattern | RMSE | MAE | R² | RMS of group biases | Within-group RMS |
|---|---:|---:|---:|---:|---:|
| Fixed offsets | 2 | 2 | 0.995282 | 2 | 0 |
| Alternating readings | 2 | 2 | 0.995282 | 0 | 2 |
| One of each | 2 | 2 | 0.995282 | 1 | √3 |

## Run it

From the research checkout with Python 3.10+, Git, stable Rust and Cargo, run the [original observation](../group_error.rs) and then the prototype.

~~~sh
python3 scripts/reproduce.py TR-20
python3 scripts/check_grouped.py
~~~

With cached dependencies, add `--offline --tr /path/to/tabrivet`. A reusable Cargo directory can be selected using `--target-dir /path/to/cache`. The [test runner](../../scripts/check_grouped.py) creates a temporary checkout of [7677442](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/commit/7677442ac0fd55df2424152bd5b9e192569b882a), adds two files under its test directory and runs the suite with one and two Rayon workers. The accumulator itself consumes a serial stream. The upstream checkout stays untouched.

## What the prototype returns

Each call accepts a group key, an observed value, a prediction and a weight. Use one accumulator for the entire stream, including across batches. A key can recur after any number of unrelated rows. The final report includes TabRivet’s original `WeightedReport`, counts of contributing groups and groups with no positive weight, and two errors in the same units as the target. It discards the keys.

Let *e* equal prediction minus observation, *w* the weight, *M* the group mass and *b* the group mean error. Compute Σ M × b² over groups and Σ w × (e − b)² over rows. Divide each by the total positive mass and take a square root. The two squared components sum to the ordinary weighted mean squared error. The cross term vanishes because the weighted deviations have zero sum in each group.

When a group of mass *M* receives a new reading with weight *w*, its within-group sum of squares increases by (*e* − *b*)² × *w M* / (*M* + *w*). This avoids subtracting nearly equal raw second moments. Each group uses an origin and a relative mean. Each component uses its own scale for accumulating squares. The state costs O(*g*) memory for *g* distinct keys, including zero-mass keys, and O(log *g*) per row in an ordered map. A group that starts with weight zero becomes active as soon as a positive weight arrives.

## Stress tests and limits

All nine tests passed with each worker count. The [suite](suite.rs) compares every ordinary report with an independent call to `WeightedScores::regression()`. A separate two-pass calculation checks the components on bounded inputs. It enumerates 16 key assignments, 16 sign patterns, 80 nonempty weight assignments and two stream orders, giving **40,960 streams**. Other checks cover interleaved batches, all 24 orders of four positive rows, zero weights, invalid rows, scales from 2⁻⁷⁴⁰ to 2⁷⁴⁰ and a weight ratio of 10¹². Adding 2⁵² to two adjacent residuals still leaves a within-group RMS of ½.

Positive weights must lie in [10⁻⁶, 10⁶]. Invalid observations leave the stream unchanged. The ordinary report must be representable. The prototype also rejects a group whose residual difference overflows, even if the two individual residuals are finite. An all-zero stream has no score. This implementation does not handle distributed merges or bound the number of groups. Use the ordinary scorer alone if retaining a summary per key is unsuitable.

**Use this on held predictions.** A large between-instrument component can motivate a calibration experiment. Estimate any correction using training groups and test it on separate groups. Reusing a held group’s mean error to adjust its own predictions leaks the target.
