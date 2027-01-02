# 🧪 Run the Rust issue examples

Use these small, synthetic examples to check the behavior described in the GitHub issues. Each example has a fixed input or seed and a short expected output. All examples run locally without a Kaggle account, competition files or saved models.

## Where does the error come from?

[Explore the five sales](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#error-share) · [Scikit-learn in Rust #1087](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1087)

The [Rust example](checks/error_share.rs) ranks the same five invented sales by price and absolute error. Use Rust with edition 2024 support. No dependencies or downloads are needed.

~~~sh
work=$(mktemp -d)
rustc --edition 2024 -D warnings reproductions/checks/error_share.rs -o "$work/share"
"$work/share"
rustc --edition 2024 --test reproductions/checks/error_share.rs -o "$work/share-test"
"$work/share-test"
~~~

At two rows, the largest misses account for 71.4% of the squared error. The highest prices account for 51.4%. A tie for the last slot splits its weight across the two rows, so one row’s worth of weight is common to both lists. The example uses small integers for transparent arithmetic. A production implementation would also need to handle extreme scales and a zero total.

## What if both sensors drift together?

[Try the controls](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#shared-drift) · [Scikit-learn in Rust #1086](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1086) · [TabRivet #92](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/92)

The [standalone check](checks/shared_drift.rs) fits two slopes and an unpenalized intercept. It needs Rust 2024 support and no extra crates. Run it from the lab root.

~~~sh
work=$(mktemp -d)
rustc --edition 2024 -D warnings reproductions/checks/shared_drift.rs -o "$work/drift"
"$work/drift"
~~~

The four input pairs are (8, 9), (9, 8), (11, 12) and (12, 11). The targets are 2, 2, 8 and 8. Both fits add twice the sum of squared slopes to the sum of squared errors. One also adds four times the square of the sum of the slopes. A penalty on their difference would leave the plain fit unchanged because the slopes are equal here.

For a shared shift d and equal slopes w, mean squared error is 9(1 − w)² + 4w²d². Put w = 9/10 and w = 9/14 into this expression. The errors meet when d² = 2/3. The Rust check obtains the slopes from the rows and measures each error directly.

There is a second way to get the same fit in this example. Give each record two views with shared shifts of ±0.5, and add three times the sum of squared prediction deviations from each record’s mean. Multiplying the input deviations by √(1 + 3) gives the same objective with shifts of ±1. Double the scalar Ridge penalty to match the doubled row count. The check asserts agreement on both coefficients and the intercept. The repeated views still represent four records.

## Does each reading or each site count equally?

[Interactive example](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#site-pairs) · [Scikit-learn in Rust #1080](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1080) · [Merged implementation](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1083) · [Rust source](checks/site_weights.rs)

Five invented sites supply six readings. The new model fixes both errors at the busiest site. The preferred model depends on how much influence that site has.

| Unit with equal weight | Original RMSE | New RMSE | Winner reversals | Tied on either side | Same winner |
|---|---:|---:|---:|---:|---:|
| Reading | 2.236 kW | 1.871 kW | 7 | 2 | 1 |
| Site | 1.871 kW | 2.049 kW | 8 | 2 | 0 |

The RMSE columns cover all five sites. For each of the ten ways to select two sites, the Rust example also checks whether the winner on those sites wins on the remaining three. It verifies both sides against direct sums of absolute and squared errors and checks ties before rounding the roots.

To give each site equal weight, we count each one-reading site twice and leave both readings of site A in place. This gives each site two rows while keeping the five original site IDs. The extra copies change the weights without adding evidence. For unequal site sizes in general, average each site’s mean squared error and take one square root.

Run from the lab root with Git, Cargo and Rust 2024 support.

~~~sh
work=$(mktemp -d)
git clone --quiet https://github.com/dmoliveira/scikit-learn-in-rust.git "$work/library"
git -C "$work/library" checkout --quiet --detach ef46da31fcac2633385e569d8895e724eeca1f25
cp reproductions/checks/site_weights.rs "$work/library/examples/"
(cd "$work/library" && cargo run --locked -p scikit-learn-in-rust --no-default-features --example site_weights)
~~~

## Does the same forecast win at every site?

[Scikit-learn in Rust #1068](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1068) · [Merged implementation](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1079) · [Source](checks/auc_mixes.rs)

Four invented sites each have one positive and one negative example. We keep two sets of predictions fixed and vary how much each site counts. A weight of zero leaves a site out. A weight of two counts both of its examples twice.

The [Rust example](checks/auc_mixes.rs) checks each result against a direct count of positive–negative pairs. A tied pair gets half credit. Two cases from the same site give the square of that site’s weight. The example subtracts the integer credits before division to check the reported AUC difference.

Run from the lab root with Git, Cargo and Rust 2024 support. The temporary checkout uses the revision we tested.

~~~sh
work=$(mktemp -d)
git clone --quiet https://github.com/dmoliveira/scikit-learn-in-rust.git "$work/library"
git -C "$work/library" checkout --quiet --detach 6b9e7c0ff10fcea473f7426db15b8119a07dabdd
cp reproductions/checks/auc_mixes.rs "$work/library/examples/"
(cd "$work/library" && cargo run --locked -p scikit-learn-in-rust --no-default-features --example auc_mixes)
~~~

Of the 625 combinations of weights from 0 to 4, the first ranking wins 297, the second wins 297 and 30 tie. All four weights are zero in the remaining case, so AUC is undefined. These counts describe this particular grid. They do not predict how often either model will win on future data.

## Same score, different mistakes

[Explore both examples](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#paired-labels) · [Scikit-learn in Rust #1064](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1064)

~~~sh
work=$(mktemp -d)
rustc --edition 2024 -D warnings reproductions/checks/changes.rs -o "$work/changes"
"$work/changes"
rustc --edition 2024 -D warnings --test reproductions/checks/changes.rs -o "$work/check"
"$work/check"
~~~

Two six-ticket confusion matrices match exactly. One decision improves, one regresses and two switch between wrong labels. On four imbalanced tickets, accuracy gains 25 percentage points while balanced accuracy loses 16.67 points. The standalone reference uses only observed true classes in the balanced denominator. Tests include all 19,683 ordered three-row combinations of truth and two predictions over three labels.

## Which queue comes second?

[Read the example](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#thread-shares) · [Scikit-learn in Rust #1046](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1046)

~~~sh
work=$(mktemp -d)
rustc --edition 2024 reproductions/checks/shares.rs -o "$work/shares"
"$work/shares"
rustc --edition 2024 --test reproductions/checks/shares.rs -o "$work/check"
"$work/check"
~~~

Billing receives 33.3% of messages and 22.2% of the equally weighted thread votes. Five tests cover exact fractions for both probabilities and winning classes, repeated messages, row order, ties and malformed scores.

## Where did the unit go?

[TabRivet #89](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/89) asks why a group with residuals 2⁶⁰, 1 and −2⁶⁰ can have a reported bias of zero. [Run the six orders, reference checks and storage comparison](tr-89/). The checks use synthetic values and include an ordinary weighted sample for context.

## One minute, seven gains

[Interactive timetable](https://dmoliveira.github.io/kaggle-rust-lab/draws.html) · [Illustrated notebook](draws.ipynb)

From the lab root, run the Rust and browser implementations on the same inputs. The library example uses a disposable checkout at the tested revision.

~~~sh
work=$(mktemp -d)
rustc --edition 2024 reproductions/checks/draws.rs -o "$work/draws"
"$work/draws" | node reproductions/checks/draws_compare.js
git clone https://github.com/dmoliveira/scikit-learn-in-rust.git "$work/library"
git -C "$work/library" checkout --detach c15c72619c6d2f5c852caf976512f68825c35f37
cp reproductions/checks/draws_library.rs "$work/library/examples/"
(cd "$work/library" && cargo run --locked -p scikit-learn-in-rust --no-default-features --example draws_library)
~~~

Expect 14,076 defined gains and 1,152 undefined draws. The library example also checks 162 draws with unequal errors, swapped forecasts, shifts and rescaling.

For [Scikit-learn in Rust #1020](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1020), imagine three train services. A has delays of 0 and 2 minutes, B has 10 and C has 102. Compare two invented sets of predictions. The first is one minute too high at every stop and the second is exact. We use these fixed predictions to isolate the score calculation.

Draw three services independently with equal probability. Repeating a service repeats every stop on it. MAE and RMSE each improve by one minute on all 27 ordered draws. On a draw with *n* stops, the R² gain equals *n* divided by the sum of squared deviations from that draw’s mean delay. The [Rust check](checks/draws.rs) computes the denominator from pairs of stops.

| Services in any order | Ordered draws | R² gain |
|---|---:|---:|
| ACC | 3 | 4/10203 |
| BBC or BCC | 6 | 9/16928 |
| ABC | 6 | 4/7259 |
| AAC | 3 | 25/40824 |
| ABB | 3 | 4/83 |
| AAB | 3 | 25/344 |
| AAA | 1 | 1 |
| BBB or CCC | 2 | Undefined |

The median of the 25 defined gains is 4/7259. Count the permutations to find the thirteenth draw. A repeated three times still has two different delays. B or C alone has zero target variance, so we keep those two draws separate. These frequencies describe the invented example only.

~~~sh
work=$(mktemp -d)
rustc --edition 2024 --test reproductions/checks/draws.rs -o "$work/tests"
"$work/tests"
rustc --edition 2024 reproductions/checks/draws.rs -o "$work/draws"
"$work/draws" | awk -F, 'NR == 1 || ($1 == 102 && $2 == 1)'
~~~

The full output varies C from 10 to 150 minutes and the first forecast's error from 0 to 3. A denominator of zero marks an undefined score. The Rust check runs without a library checkout. The issue links the separate library example.

## Which recorders appear in both takes?

[Field note 32](https://dmoliveira.github.io/kaggle-rust-lab/takes.html) follows two recorders with fixed, two-channel variance profiles. The [illustrated notebook](takes.ipynb) builds a log of the clips, draws the overlap and computes both eigenvalues for each weighting rule. It uses invented matrices. No audio files or competition data are needed.

Run in a Python 3.12 kernel with NumPy, Matplotlib and IPython. Change `extra` and `repeats` in the first code cell and run all cells. Two experiments give exactly the same result in the first column. Can you tell which is which before looking at the second column?

| Extra recorders per take | Busy clips | Per clip | Per recorder | Shared recorders only |
|---:|---:|---:|---:|---:|
| 0 | 1 | 0.500 | 0.500 | 0.500 |
| 0 | 9 | 0.820 | 0.500 | 0.500 |
| 8 | 1 | 0.820 | 0.820 | 0.500 |
| 4 | 1 | 0.767 | 0.767 | 0.500 |

Each entry measures take A’s share of channel 1 variance. “Busy clips” counts the clips taken by recorder 01 in A and 02 in B. The other shared recorder contributes one clip. Every extra recorder appears once and in only one take. The final column gives an equal vote to each device in the intersection. A tie leaves the choice of spatial directions undetermined.

From the repository root, check the full grid with a Rust 2024 compiler, Node and Python 3.11 or later. The commands below only need their standard libraries.

```sh
work="$(mktemp -d)"
rustc --edition 2024 -D warnings --test reproductions/checks/takes.rs -o "$work/test-takes"
"$work/test-takes"
rustc --edition 2024 -D warnings reproductions/checks/takes.rs -o "$work/takes"
"$work/takes" | node reproductions/checks/takes_compare.js
node --test tests/takes.test.js
python3 -m unittest discover -s tests -p test_takes.py
rm -- "$work/test-takes" "$work/takes"
rmdir "$work"
```

The [Rust check](checks/takes.rs) builds a log with each clip’s recorder and variance. The [browser comparison](checks/takes_compare.js) checks all 243 readings. For the optional library run below, Rust also fits common spatial patterns on synthetic covariance matrices and checks the eigenvalues. The library handles per-trial and per-group weighting. The example explicitly selects shared groups before the third fit.

## Can a copied forecast change a decision?

[Field note 31](https://dmoliveira.github.io/kaggle-rust-lab/ferry.html) asks whether the last bus should wait for a ferry. A delay probability of 50% or more means it waits. All four past trips and the next forecast are invented.

Run [the notebook](ferry.ipynb) from top to bottom in a Python 3.12 kernel with NumPy, Matplotlib and IPython. Set `penalty` to 0.04, 0.16 or 0.32 in the first code cell and rerun the whole notebook. It fits the weights from three evaluations of a quadratic loss. The last check removes exact copies from the same source and rejects a conflicting copy.

From the repository root, use Rust 2024, Node and Python 3.11 or later. These checks use the saved notebook outputs and need no third-party packages.

```sh
work="$(mktemp -d)"
rustc --edition 2024 -D warnings --test reproductions/checks/ferry.rs -o "$work/test-ferry"
"$work/test-ferry"
rustc --edition 2024 -D warnings reproductions/checks/ferry.rs -o "$work/ferry"
"$work/ferry" | node reproductions/checks/ferry_compare.js
node --test tests/ferry.test.js
python3 -m unittest discover -s tests -p test_ferry.py
```

At 0.16 the two sources predict a 45% chance of delay. Repeat the timetable column and the estimate rises to 52%. Repeat the weather column instead and it drops to 38%. The first copy changes the bus decision, even though the historical outcomes stay fixed. No outcome is available for the next crossing.

The [Rust example](checks/ferry.rs) decides the boundary with exact fractions. The [comparison](checks/ferry_compare.js) checks the share, probability, training Brier score and decision against the [interactive calculation](../docs/assets/ferry.js) for all 65 penalty settings and three column layouts. Zero is a reference case. The [fitted voting estimator](https://github.com/dmoliveira/scikit-learn-in-rust/issues/994) uses a strictly positive penalty for a unique optimum.

## Run the optional library checks

We checked the recorder and ferry examples with [this revision of Scikit-learn in Rust](https://github.com/dmoliveira/scikit-learn-in-rust/commit/4924381eca3b6df121feeab2362ba4ed35243f7b). To run both examples, start at the lab repository root. The temporary Cargo project fetches that revision and its dependencies. Its examples use only the synthetic data in this directory.

```sh
work="$(mktemp -d)"
mkdir -p "$work/examples" "$work/src"
touch "$work/src/lib.rs"
cp reproductions/checks/takes.rs reproductions/checks/ferry_weights.rs "$work/examples/"
cat >"$work/Cargo.toml" <<'TOML'
[package]
name = "kaggle-lab-checks"
version = "0.0.0"
edition = "2024"

[dependencies]
sklearn_rust = { package = "scikit-learn-in-rust", git = "https://github.com/dmoliveira/scikit-learn-in-rust.git", rev = "4924381eca3b6df121feeab2362ba4ed35243f7b", default-features = false }

[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ["cfg(with_csp)"] }
TOML
cargo rustc --target-dir "$work/target" --manifest-path "$work/Cargo.toml" --example takes -- --cfg with_csp
"$work/target/debug/examples/takes" | node reproductions/checks/takes_compare.js
cargo run --target-dir "$work/target" --manifest-path "$work/Cargo.toml" --example ferry_weights
```

The [voting check](checks/ferry_weights.rs) fits all 192 positive-penalty cases. The three unpenalized cases stay in the standalone reference. At a penalty of 0.08, copying the timetable puts the exact result right at the threshold. The check reports the floating-point result and verifies its distance from one half. The last bit can vary by platform and build. The bus policy treats an exact tie as a wait.

## How much work does one fit take?

[Field note 30](https://dmoliveira.github.io/kaggle-rust-lab/steps.html) follows two pairs of fits with and without the centered search in [Scikit-learn in Rust #889](https://github.com/dmoliveira/scikit-learn-in-rust/pull/889). The [four aggregate measurements](../docs/data/solver.csv) compare the work done before the same stopping rule was satisfied. The two training samples overlap. Open the [executed notebook](steps.ipynb) to see both charts and the per-fit checks. With Python 3.11+, NumPy, Matplotlib and IPython, change `active_rows` from 900 to 10 and rerun. The measurements are embedded and the notebook needs no network access.

The [paired Rust example](paired/src/bin/paired.rs) uses invented data throughout. It checks two changes in one checkout.

- **Counting visits** · Vary one quantity from 0 to 9. Require the new [count encoder](https://github.com/dmoliveira/scikit-learn-in-rust/pull/984) to match counts from all other visits and distinguish a checked zero from a missing part. Verify ordinary counts against the older support calculation.
- **Fitting a sparse model** · Generate 8,192 rows with 12 inputs. Require both optimizers to honor the requested mode and converge. Reconstruct the penalized logistic objective and its largest absolute gradient component from the returned coefficients. Report evaluations separately from accepted iterations.

Run from the repository root with Git, Python 3.11+ and Rust with edition 2024 support. The script checks out [0a96b3c](https://github.com/dmoliveira/scikit-learn-in-rust/commit/0a96b3c1dbe9ee8dd092af7a4c11a5cc892ce963) into a temporary folder and builds one binary with the committed lockfile. The first run needs access to GitHub and the Cargo registry.

```sh
python3 scripts/verify_paired.py
```

With the commit already present in a local Git repository and the dependency cache populated, use `python3 scripts/verify_paired.py --offline --sk /path/to/checkout`. The script leaves the source checkout untouched. The example checks agreement to within 0.000001 in the final objective per row. Its iteration counts can differ from those of the larger experiment.

## Can a kit count itself?

[Field note 29](https://dmoliveira.github.io/kaggle-rust-lab/kits.html) and its [illustrated notebook](kits.ipynb) count adapters from other visits. The example includes one repeated part, one empty visit and one checked zero. Change West’s quantity and watch how the two lines from North respond.

| Quantity in West | North sees elsewhere | West sees elsewhere | New kit sees |
|---:|---:|---:|---:|
| 0 | 0 | 3 | 3 |
| 3 | 3 | 3 | 6 |
| 9 | 9 | 3 | 12 |

From the repository root, check all ten integer settings in Rust and JavaScript. Python also verifies the notebook against independent calculations.

~~~sh
rustc --edition 2024 -D warnings --test reproductions/checks/kits.rs -o check-kits
./check-kits
node --test tests/kits.test.js tests/evidence.test.js
python3 -m unittest discover -s tests -p 'test_kits.py'
~~~

### Read the paired fold chart

The [journal](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#paired-gains) gives all 35 aggregate changes in a table. Each value subtracts the new error from the original error. Sort five changes within one row. Count values above zero, take the middle value and average the four smallest. The last calculation describes sensitivity to the best fold. We kept every fold for the submission decision. Housing uses MSE. Track popularity uses RMSE, so the mean change across folds can differ from the change in pooled RMSE.

## When a better blend gets worse

[Field note 28](https://dmoliveira.github.io/kaggle-rust-lab/meter.html) tracks a single forecast weight through two batches. Run the [illustrated notebook](meter.ipynb) from top to bottom in a Python 3.12 kernel with IPython and Matplotlib. We used Python 3.12.16, IPython 9.19.1 and Matplotlib 3.10.7. The notebook contains seven fictional electricity readings, two charts and two tables.

Use these commands from the root of the repository to repeat the checks in Rust 2024 and Node. No external crates, packages or data are needed.

~~~sh
rustc --edition 2024 -D warnings reproductions/checks/meter.rs -o meter
./meter
rustc --edition 2024 -D warnings --test reproductions/checks/meter.rs -o check-meter
./check-meter
node --test tests/meter.test.js
~~~

| Method | Station weight for A | Station weight for B | Total weighted squared error |
|---|---:|---:|---:|
| Main forecast | 0% | 0% | 16 |
| Equal when available | 50% | 50% | 8 |
| Fit and score on both | 35% | 35% | 6.2 |
| Fit on the other batch | 75% | 25% | 23 |

Python checks the two loss curves with fractions, Rust tests availability and held-out outcomes, and JavaScript checks every pair of integer weights. The fitted rule and the evaluation must use separate data. The example illustrates a reversal, without estimating how often it occurs.

### Reconstruct the Schedule Delay comparison

[The Schedule Delay check](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#schedule-check) needs only three validation RMSEs per window from [results.json](../docs/data/results.json). The five window sizes are 1,198, 1,232, 1,184, 1,191 and 1,195. Square the scores, weight by the number of trips, then divide by 6,000 to obtain each pooled mean squared error.

For weight w on the second forecast, the mean squared error has the form c + bw + aw². Use the Ridge error for c, the TabRivet error for the value at 1 and the recorded blend error for the value at 0.1. These three points determine the curve. The test checks the printed coefficients and an upper bound on what could have improved across the five windows. It uses rounded public aggregates and cannot reproduce the paired block resamples. Those require the private predictions.

~~~sh
python3 -m unittest discover -s tests -p 'test_meter.py'
~~~

## Which models get a vote?

[Field note 27](https://dmoliveira.github.io/kaggle-rust-lab/depots.html) asks which forecasts match a dispatcher's question. The [executed notebook](depots.ipynb) contains four fictional trips, nine workshop records, two figures and two result tables. Open the notebook in a Python 3.12 kernel with IPython and Matplotlib and run all cells. We used Python 3.12.16, IPython 9.19.1 and Matplotlib 3.10.7.

For a second implementation, run these commands from the repository root with Rust 2024 and Node. They need no external crates, downloads or competition files.

~~~sh
rustc --edition 2024 -D warnings reproductions/checks/depots.rs -o depots
./depots
rustc --edition 2024 -D warnings --test reproductions/checks/depots.rs -o check-depots
./check-depots
node --test tests/depots.test.js
~~~

| Request | Depot | All forecasts | Eligible forecasts | Votes |
|---|---|---:|---:|---:|
| R1 | East | 6 min | 12 min | 1 |
| R2 | New | 9 min | 9 min | 3 |
| R3 | North | 8 min | 14 min | 1 |
| R4 | East | 9 min | 15 min | 1 |

The [browser](../docs/assets/depots.js) and [Rust checks](checks/depots.rs) cover four trips under 19 changes to the other forecasts. Even when the numbers agree, eligibility still depends on what each model saw. Rust and Python remove each report in turn, check order and verify why five parts with different training weights all get a four-hour estimate. There are no observed trip delays to score.

## Three scans, one repair

[Field note 26](https://dmoliveira.github.io/kaggle-rust-lab/tickets.html) asks whether a bike shop’s next quote should change when a scanner repeats one repair. The [executed notebook](tickets.ipynb) contains both charts and all seven invented repair tickets. Open it in a Python 3.12 kernel with IPython and Matplotlib, then run all cells. We used Python 3.12.16, IPython 9.19.1 and Matplotlib 3.10.7.

From the repository root, use Rust 2024 and Node to check the arithmetic with no external data or crates.

~~~sh
rustc --edition 2024 -D warnings reproductions/checks/tickets.rs -o tickets
./tickets
rustc --edition 2024 -D warnings --test reproductions/checks/tickets.rs -o check-tickets
./check-tickets
node --test tests/tickets.test.js
~~~

| One vote per | Bike A | Bike C | Why C changes |
|---|---:|---:|---|
| Scan | 30 min | 40 min | Repeated jobs move the shop average. |
| Ticket | 50 min | 60 min | All three jobs carry equal weight. |

The [browser](../docs/assets/tickets.js) divides the weight across scans. The [Rust check](checks/tickets.rs) counts one copy after verifying that repeated values agree. Each implementation covers nine scan counts, five prior weights and two sets of held-out technicians. The notebook also changes all excluded and test durations to make sure that estimates hold. These checks measure sensitivity. No test labels are supplied.

## Perfect ranking, higher log loss

[Field note 25](https://dmoliveira.github.io/kaggle-rust-lab/parcels.html) uses eight invented parcels. Run these commands from the repository root. The Rust program needs only the standard library. The JavaScript tests use Node’s built-in test runner.

~~~sh
rustc --edition 2024 -D warnings reproductions/checks/parcels.rs -o parcels
./parcels
rustc --edition 2024 -D warnings --test reproductions/checks/parcels.rs -o check-parcels
./check-parcels
node --test tests/parcels.test.js
~~~

The [Rust program](checks/parcels.rs) counts copies of each route and compares integer numerators. The [browser](../docs/assets/parcels.js) expands the same draws into rows and compares probabilities. Each program enumerates 256 ordered route samples per comparison. The same draws feed both sides of each test. AUC gives half credit for a tied pair and skips two one-class draws.

| Add back | AUC improves / valid | Brier improves / valid | Log loss improves / valid | Both losses improve |
|---|---:|---:|---:|---:|
| A | 0 / 254 | 149 / 256 | 189 / 256 | 149 / 256 |
| B | 0 / 254 | 85 / 256 | 121 / 256 | 85 / 256 |
| C | 175 / 254 | 175 / 256 | 95 / 256 | 95 / 256 |

The full blend gives 1.0 AUC, 0.080956 Brier score and 0.309630 log loss on the original eight parcels. Use unrounded probabilities throughout. The [paired loss request](https://github.com/dmoliveira/scikit-learn-in-rust/issues/828) and [blend request](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/72) include independent examples. All rows in these checks are synthetic. The competition experiment is described separately in the article.

## The morning that changed the winner

[Field note 24](https://dmoliveira.github.io/kaggle-rust-lab/shifts.html) asks how much one shop on one morning changes the result. Each customer counts once. The standalone Rust program uses customer counts as weights and keeps the two North morning batches separate. The browser tests expand one row per customer. Both check every positive shop, shift and intersection at counts from zero to sixteen.

~~~sh
rustc --edition 2024 -D warnings reproductions/checks/shifts.rs -o shifts
./shifts
node --test tests/shifts.test.js
~~~

The standalone program checks 17 full comparisons and 203 omissions in two orders. At eight customers the new forecast saves 28 minutes of absolute error. Omitting North morning makes it 12 minutes worse. Two customers produce the only full comparison where MAE and RMSE disagree.

### Match the library by customer

The [second program](checks/shifts_library.rs) runs the new [Scikit-learn in Rust intersection iterator](https://github.com/dmoliveira/scikit-learn-in-rust/pull/826) with one row per customer. It checks the omitted and retained counts, the signs and the numerical differences to within 1e-12. The zero-weight batch produces no customer. The [TabRivet proposal](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/69) asks for direct weight support across batches.

Run from the lab root. The following commands fetch a fixed upstream revision in a fresh directory. Cargo may need to fetch dependencies the first time.

~~~sh
(
  set -eu
  checkout="$(mktemp -d)"
  git -C "$checkout" init -q
  git -C "$checkout" fetch -q --depth 1 https://github.com/dmoliveira/scikit-learn-in-rust.git 6c15d8ee7f15977888bc03b60e515d55dd9efdd9
  git -C "$checkout" checkout -q --detach FETCH_HEAD
  mkdir "$checkout/examples/lab_shifts"
  cp reproductions/checks/shifts.rs "$checkout/examples/lab_shifts/"
  cp reproductions/checks/shifts_library.rs "$checkout/examples/lab_shifts/main.rs"
  cargo run --manifest-path "$checkout/Cargo.toml" --locked --example lab_shifts
)
~~~

Expected output is `Matched 34 full comparisons and 406 omissions across two orders.`

## Four hits, a bigger archive

[Field note 23](https://dmoliveira.github.io/kaggle-rust-lab/choices.html) asks two questions about model selection. How much does the worst decision cost? How much of an AUC change comes from pairs scored by separate fits?

~~~sh
rustc --edition 2024 -D warnings reproductions/checks/choices.rs -o choices
./choices
node --test tests/choices.test.js
~~~

At one attempt per file the ranker keeps 122 KiB and the fixed method keeps 48. At two attempts the ranker keeps 41 and the fixed method keeps 47. With no fold shift the classifier gains six pair credits overall and loses two within folds. The test suite checks every slider setting. The Rust program uses only the standard library. The JavaScript check also calculates AUC from average ranks.

Scikit-learn in Rust merged [decision costs in #825](https://github.com/dmoliveira/scikit-learn-in-rust/pull/825) and [pair credits in #823](https://github.com/dmoliveira/scikit-learn-in-rust/pull/823). TabRivet tracks [ranked lists](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/68) and [out-of-fold predictions](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/67).

### Run the same cases with the library

The optional [library check](checks/choices_library.rs) exercises the merged methods on the same invented inputs. It covers two methods for 306 budget and size combinations, then checks all nine cells under five fold shifts. A positive AUC change favors the candidate. The library resolves a score tie toward the higher column index. Both cost and score columns are stored as C, B, A so the original A-first tie rule survives. The outcome of the tied file never determines which attempt to run.

Run this from the lab root. It fetches a fixed upstream revision into a fresh folder. Cargo may download dependencies the first time.

~~~sh
(
  set -eu
  checkout="$(mktemp -d)"
  git -C "$checkout" init -q
  git -C "$checkout" fetch -q --depth 1 https://github.com/dmoliveira/scikit-learn-in-rust.git 5a63344fbbe14c3e3805ae5540b34a6a24a337f7
  git -C "$checkout" checkout -q --detach FETCH_HEAD
  cp reproductions/checks/choices_library.rs "$checkout/examples/lab_choices.rs"
  cargo run --manifest-path "$checkout/Cargo.toml" --locked --example lab_choices
)
~~~

Expected output is `Matched 612 shortlist results, 5 AUC changes and 45 ordered fold pairs.`

## One stop on both sides

[Field note 22](https://dmoliveira.github.io/kaggle-rust-lab/transfers.html) uses six invented bus routes. A transfer stop can be the end of a training route and the start of a validation route. Checking the columns separately misses all three shared stops.

```sh
python3 scripts/verify_extensions.py --example transfers
```

[transfers.rs](previews/transfers.rs) uses Scikit-learn in Rust at `69df6b933e9d2795e23534020bdc3aaa92b671da` and TabRivet at `25d1f26b4fbf2992b3c5989d321439f093294472`. The command builds a temporary copy of each pinned revision. For an offline run with the Git checkouts and cached Rust dependencies, add `--offline --sk /path/to/sk --tr /path/to/tr`.

The first check finds three connected networks and verifies that a transfer leaves only two. The second check keeps the original three networks, pairs the model predictions on every ordered draw and checks weighted average precision against a direct threshold count. A leads 16 times, B leads 10 times and one draw has no positive example. The two tied scores enter together.

## Fitted references and two resampling checks

[Field note 21](https://dmoliveira.github.io/kaggle-rust-lab/references.html) asks why a training row can vanish from a centered matrix yet still affect a query. Run these commands from the repository root. Each uses its own checkout in a temporary directory. The examples need Python 3.11+, Git, Cargo, and network access on the first run. For cached dependencies and local repositories append `--offline --sk /path/to/scikit-learn-in-rust --tr /path/to/TabRivet`.

```sh
python3 scripts/verify_extensions.py --example references
python3 scripts/verify_extensions.py --example rechecks
```

- [references.rs](previews/references.rs) checks a covariance reference, scale changes, a singular input, and two kernels. For the first query, moving a lone observation changes the five contrasts from −2, 2, −9, 9, 0 to −1, 1, −7, 7, 0. The training contrasts stay fixed. The paired project uses [Scikit-learn in Rust #815](https://github.com/dmoliveira/scikit-learn-in-rust/pull/815) at `d53bd4b57515b59554ae7fab11278ab3c03234e6` and TabRivet at `31a717331ee76dbdb3d812767bf351502189be83`. The transforms come from Scikit-learn in Rust.
- [rechecks.rs](previews/rechecks.rs) exercises two subsequent additions to Scikit-learn in Rust at `a38fc3fe46a795a3cdc19e6d929d7fd63705ad15`, with TabRivet at `8339e1b1cc2851dc8ef5c4cfd872090823f6a994`. The [stratified rate check](https://github.com/dmoliveira/scikit-learn-in-rust/pull/816) has 28 wins, 3 ties, 76 losses and one undefined draw. The [crossed error check](https://github.com/dmoliveira/scikit-learn-in-rust/pull/817) compares the new implementation to an explicit enumeration of all 729 draws below. Two contain no observation. Of the remaining 727, 63 favor opposite models by MAE and RMSE.

Both programs use invented numbers. They check arithmetic and input handling. They make no predictions for a competition.

## Two independent groups

[Field note 20](https://dmoliveira.github.io/kaggle-rust-lab/crossed.html) uses nine invented sessions at three depots with three charger families. From the repository root, use Python 3.11 or later to print the data, four roles for each split, a count of outcomes and every ordered draw. Only the last command needs Rust, Git and access to the two pinned revisions and dependencies.

```sh
python3 scripts/crossed.py sessions
python3 scripts/crossed.py splits
python3 scripts/crossed.py summary
python3 scripts/crossed.py draws
python3 scripts/verify_extensions.py --example crossed
```

Holding out depot B and family Y puts 4 sessions in training, 2 in each single-group test and 1 in the joint test. Holding out A and Z leaves that last test empty. The forecast exercise uses fixed predictions. Of 729 draws, 2 have no data and 63 favour different forecasts on MAE and RMSE. Missing scores have blank numeric cells and an explicit `empty` outcome. The [Rust program](previews/crossed.rs) checks both libraries against these counts using only synthetic inputs.

## Original issue collection

From the root of the lab repository, list the issue keys and direct links with Python 3.10 or newer.

```sh
python3 scripts/reproduce.py --list
```

The first pair below compares two ways to measure regression. The second command runs the entire collection using two Rayon threads.

```sh
python3 scripts/reproduce.py TR-13 SK-756
python3 scripts/reproduce.py --all --threads 2
```

For the build, install Git, stable Rust with Cargo, and the usual system linker. The original reports used Rust 1.100.1 on Apple silicon. Cargo uses release mode, default features, the upstream lockfiles and at most two compiler jobs unless you set `CARGO_BUILD_JOBS`. Rayon uses one thread by default. The first build downloads the required crates.

## What a match means

The runner verifies the examples against the SHA-256 digests in [manifest.json](manifest.json), fetches each [TabRivet](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning) or [Scikit-learn in Rust](https://github.com/dmoliveira/scikit-learn-in-rust) commit into a temporary Git checkout, installs every selected example before the first Cargo invocation and checks the output of each run. Staging them together lets Cargo reuse a library build when the build script watches the source directory. No files in either source checkout change. Run only code and dependencies you trust.

A match means **the reported observation was reproduced**. For example, [SK-756](https://github.com/dmoliveira/scikit-learn-in-rust/issues/756) succeeds here when a sign-reversed forecast triggers the reported scoring bug at a small scale. A corrected library should return a different answer. An enhancement example can reproduce a limitation in an otherwise correct API.

The runner compares standard output line by line, including printed precision. A mismatch prints a diff and returns a nonzero status. Retain the diff, the issue key, `rustc -Vv`, `cargo -V`, platform and thread count when investigating a difference. Floating-point results may vary by architecture. Consult the issue for the expected invariant and the complete single-example command.

## Reuse local dependencies

Supply existing Git repositories that contain the pinned commits, plus a populated Cargo cache, to run offline. Uncommitted changes in those repositories are ignored. A separate target directory lets Cargo reuse compiled dependencies across invocations.

```sh
python3 scripts/reproduce.py --offline --all \
  --tr /path/to/tabrivet --sk /path/to/scikit-learn-in-rust \
  --target-dir "$HOME/.cache/kaggle-rust-lab/examples"
```

For a single project, provide only the matching path and select its issue key. Omitting `--target-dir` keeps build artifacts in the disposable checkout directory. The lab's regular Python tests check the manifest, output handling and checkout isolation without downloading either Rust project.

## Verify a correction for SK-756

The [eleven acceptance tests](checks/sk_756.rs) specify the mathematically correct results. On the [reported revision](https://github.com/dmoliveira/scikit-learn-in-rust/commit/19ceb1634f6d590695d2fc98608a6b8229e14ae7) two controls pass and nine tests fail. The separate upstream regression and checkpoint suites pass all 20 of their tests. The failure exit code in the last command is expected until the library is fixed.

```sh
lab="$PWD"
case_dir="$(mktemp -d)"
git -C "$case_dir" init -q
git -C "$case_dir" fetch --depth=1 https://github.com/dmoliveira/scikit-learn-in-rust.git 19ceb1634f6d590695d2fc98608a6b8229e14ae7
git -C "$case_dir" checkout -q --detach FETCH_HEAD
cp "$lab/reproductions/checks/sk_756.rs" "$case_dir/tests/"
cd "$case_dir"
cargo test --release --locked --features serde --test regression_metrics --test checkpoints
cargo test --release --locked --features serde --test sk_756 -- --test-threads=1
```

For a candidate revision, repeat in a fresh directory using its commit in the fetch command. A correct implementation should preserve both controls and pass all nine additional tests. The cases cover merging summaries, unequal weights, a zero-weight outlier, two output scales, constant targets, tiny residuals, serialized state and the public R² wrapper.

One case makes the distinction between an underflowing intermediate value and a representable result explicit. Use targets of ±2⁻⁴⁰⁰, reverse the predictions and assign equal weights of 2⁻³⁰⁰. Each weighted square is 2⁻¹⁰⁹⁸, below the smallest positive binary64 number. The weighted mean square is **2⁻⁷⁹⁸**, a normal binary64 result. Multiplying every sample weight by the same positive factor should leave this mean unchanged. [Try the scale experiment](https://dmoliveira.github.io/kaggle-rust-lab/scale.html).

The [prototype and timing study](sk-756/) includes the patch, both builds, all eleven outcomes and 640 measurements. Run both variants with `python3 scripts/check_underflow.py --output underflow-run.json` from the lab root.

## Check the proposed TabRivet correlation metric

The [six reference tests](checks/tr_13.rs) exercise TabRivet's current weighted error report. A separate calculation supplies the proposed signed Pearson correlation for [TR-13](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/13). The current API returns RMSE, MAE and R². The tests distinguish what the library already produces from the proposed result.

```sh
lab="$PWD"
case_dir="$(mktemp -d)"
git -C "$case_dir" init -q
git -C "$case_dir" fetch --depth=1 https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning.git 7677442ac0fd55df2424152bd5b9e192569b882a
git -C "$case_dir" checkout -q --detach FETCH_HEAD
mkdir -p "$case_dir/tests"
cp "$lab/reproductions/checks/tr_13.rs" "$case_dir/tests/"
cd "$case_dir"
RAYON_NUM_THREADS=1 cargo test --release --locked --test tr_13
RAYON_NUM_THREADS=2 cargo test --release --locked --test tr_13
```

All six tests pass on both runs. To evaluate a future streaming implementation, compare its return value with `reference(rows)` in the test helper. Keep the independent calculation and the analytic answers. A two-fold example gives a perfect correlation in each fold and a negative one in the pool. The test also checks when correlation is undefined, the permitted weight range, large offsets, small units and invariance to row order and splitting weights.

## Follow a logarithmic target through training and scoring

```sh
python3 scripts/reproduce.py TR-14 SK-757
```

[TR-14](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/14) writes a small, generated CSV in a new temporary directory, trains and reloads two synthetic regressors and removes that directory. The runner puts all temporary files under its disposable build root. No external inputs are required. The models see log1p labels. Inference correctly returns values in those units, so the caller must apply the matching inverse. The requested improvement would make this part of the saved model. Check the final example carefully. The arithmetic mean of 9 and 99 is 54, but the inverse of the mean transformed amount is about 30.6228.

[SK-757](https://github.com/dmoliveira/scikit-learn-in-rust/issues/757) checks the logarithmic error calculation for a target that includes zero. It uses two actions supported today, transforming the values in Rust and calling the existing streaming statistics. The ranking reverses. A second example checks weighted output aggregation and uneven shards.

## Split linked groups and choose an accuracy cutoff

```sh
python3 scripts/reproduce.py TR-15 SK-758
rustc --edition 2024 -D warnings --test reproductions/checks/linked.rs -o ./linked-tests
./linked-tests
```

[TR-15](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/15) uses four fictional sites. Each has two labs and two shared instruments. An exact pair can be unique even when both of its identifiers recur. Assigning whole sites to folds removes all overlap. Try the [small reference implementation](checks/linked.rs) to compute the grouping column from the links alone. Key columns have separate namespaces. Missing optional keys form no connections. Rows lacking every key, empty strings and untrimmed strings fail explicitly. The implementation is in memory and caps distinct keys. A production reader would also need to bound the total size of key text.

Its four tests include 1,296 ordered four-row configurations. In each, we compare connectivity with a separate exhaustive transitive closure. Each row has one of two primary IDs, plus one of two secondary IDs or an absent value. A fully connected graph must refuse a two-fold split. The test also covers duplicates, row order and transitive links that connect rows sharing no direct key.

[SK-758](https://github.com/dmoliveira/scikit-learn-in-rust/issues/758) holds all responses fixed. With two validation rows in one fold and ten in another, weighting folds equally chooses 0.5 and gets 9/12 right. Weighting the same accuracies by row count chooses 0.7 and gets 11/12 right. Reversing the grid preserves both winners. Row weighting recovers pooled accuracy for disjoint folds. It cannot generally recover pooled AUC or F1.

## Check which comparisons count in ROC AUC

```sh
python3 scripts/reproduce.py TR-16 SK-759
```

For [TR-16](per_class_ranking.rs), three of four classes have positives and negatives. The program checks each defined score against direct pair counting and prints two ways to average them.

For [SK-759](group_auc.rs), a shift on one production line takes pooled AUC from 0.775 to 0.725. Both within-line averages stay fixed. [Move the scores](https://dmoliveira.github.io/kaggle-rust-lab/auc.html) to see which comparisons changed.

## Calibration and sensitivity to related rows

~~~sh
python3 scripts/reproduce.py TR-17 SK-760
~~~

[TR-17](positive_calibration.rs) takes four delivery forecasts. Accuracy and confidence both equal 75%. The observed event rates exceed the probabilities of class 1 by 25 percentage points in both bins. The two error summaries answer different questions.

[SK-760](paired_deletion.rs) omits one group of two rows at a time from two fixed score vectors. Removing group 21 changes the AUC difference from +0.156250 to −0.166667. The weighted score, filtered score and independent pair count agree. [Try both examples](https://dmoliveira.github.io/kaggle-rust-lab/calibration.html).

### Check every omitted group with two sorts

The [Rust reference](checks/auc_groups.rs) for [SK-760](https://github.com/dmoliveira/scikit-learn-in-rust/issues/760) sorts each set of scores once. Within a tie, each positive and negative pair gets half credit. For a group that drops out, subtract all wins involving its negatives. Then subtract wins involving its positives only when the negative belongs to a different group. This counts pairs inside the omitted group exactly once. A remainder with only one label has no AUC.

Run from this repository with Rust 1.90 or later. The first check needs only the standard library. It verifies the counts by directly comparing every positive with every negative on small synthetic cases. Scores include ties and signed zeros. Group IDs include the largest possible unsigned index.

~~~bash
work=$(mktemp -d)
rustc --edition 2024 -D warnings --test reproductions/checks/auc_groups.rs -o "$work/counts"
"$work/counts"
~~~

The [second check](checks/auc_upstream.rs) calls the Rust API from [PR #765](https://github.com/dmoliveira/scikit-learn-in-rust/pull/765). To run against the complete source tree, continue in the same shell. This uses a disposable checkout and Cargo’s locked dependencies.

~~~bash
git clone --no-checkout https://github.com/dmoliveira/scikit-learn-in-rust.git "$work/library"
git -C "$work/library" checkout --detach a57fa7b54ca1184ce65f2ac6bdcb66584d152356
mkdir -p "$work/library/examples/auc_upstream"
cp reproductions/checks/auc_groups.rs "$work/library/examples/auc_upstream/"
cp reproductions/checks/auc_upstream.rs "$work/library/examples/auc_upstream/main.rs"
(cd "$work/library" && cargo run --release --locked --example auc_upstream)
~~~

We tested the ranking module and its two ranking helpers at this revision in isolation. Among 20,736 four-row inputs, 18,144 contained both classes. Every one of the 34,020 group omissions matched the reference, including 18,468 with an undefined result. Defined differences agreed to within 3 × 10⁻¹⁶. The first and second labels are 2 and 5. The two models always use the same rows. This comparison holds predictions fixed and tests sensitivity to a single group. Several groups changing together could still overturn the result.

## Category combinations and continuous targets

~~~sh
python3 scripts/reproduce.py TR-18 SK-761
~~~

[TR-18](novel_pairs.rs) creates a training file and a comparison file in a temporary directory using Rust's `tempfile` crate. Both category columns retain identical counts. A separate set of tuples shows that two of four observed combinations are new. The current row summary is correct for its documented per-column scope.

[SK-761](encoding_scale.rs) uses finite continuous targets. At 2⁻⁵³⁷, both output matrices of the target encoder contain NaNs. At 2⁻⁵³⁸, all values are finite but map both categories to the same prior. This case arose during a separate library check. The Bank Churn entries used binary labels. [Run the candidate repair and compare both builds](sk-761/README.md).

## Restore a known starting value and test a change of origin

~~~sh
python3 scripts/reproduce.py TR-19 SK-762
~~~

[TR-19](known_offset.rs) uses four synthetic meters to show why a known starting reading must travel with each row. Restoring the readings preserves both RMSE and MAE while R² changes. Reversing the readings produces four finite outputs with a much larger error. [Try the four settings](https://dmoliveira.github.io/kaggle-rust-lab/offset.html#meter-demo).

[SK-762](ridge_origin.rs) translates two adjacent inputs by powers of two. At 2⁵², both inputs remain distinct, while their mean falls between representable values. The single batch returns a slope of 1/3. Merging two singletons returns the exact reference to the displayed precision, 1/2.

The [Ridge correction study](sk-762/README.md) checks 2,304 combinations of row order, translation, regularization and batch boundaries. It includes a JSON round trip, the original test suites and [384 timing observations](sk-762/measurements.json). Run `python3 scripts/check_ridge.py` in the lab checkout. [Move the origin in the browser](https://dmoliveira.github.io/kaggle-rust-lab/offset.html#ridge-precision).

## Diagnose repeated measurements and isolate their histories

~~~sh
python3 scripts/reproduce.py TR-20 SK-763
~~~

[TR-20](group_error.rs) measures error within each instrument and between instruments. Three predictors score the same on the standard regression metrics. Only the first has zero variation within an instrument. The fixture includes unequal weights and a group with no positive weight.

The [streaming prototype](tr-20/README.md) preserves the ordinary TabRivet report and adds the two error components without retaining individual rows. Run `python3 scripts/check_grouped.py` to compare with an offline reference on 40,960 small streams and stress-test the numerical behavior. These nine checks use the original library as a dependency.

[SK-763](panel_filter.rs) holds out two instruments and filters readings with a half-life of one tick. A global filter can bring both an unrelated instrument and a future observation into the result. The reference updates each instrument in time order and returns results in input order. These are independent examples of requested features.

## Recheck the merged libraries

From the repository root, run the following synthetic checks with Python 3.10 or newer and Rust. We tested Rust 1.100.1 on Apple silicon. The command fetches the exact [TabRivet](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/commit/381ca7832298a93414700a0492a06d7c23a561f9) and [Scikit-learn in Rust](https://github.com/dmoliveira/scikit-learn-in-rust/commit/28ff92be63526f7f182c7535bd929f518be1cc14) commits. Cargo builds against the [locked dependencies](updates/Cargo.lock) in a temporary directory. The script removes that directory when it finishes.

```sh
python3 scripts/verify_updates.py
```

With local Git repositories containing those commits and the Cargo packages in your cache, use `python3 scripts/verify_updates.py --offline --tr /path/to/tabrivet --sk /path/to/scikit-learn-in-rust`. The script fetches into new temporary checkouts and leaves the source repositories alone.

The [grouped split check](updates/src/bin/group_replay.rs) exercises the requests in [TabRivet #12](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/12) and [Scikit-learn in Rust #755](https://github.com/dmoliveira/scikit-learn-in-rust/issues/755). For each seed from 0 to 63 it checks all training and validation counts, checks group integrity and reruns the same split. With exactly five positive-bearing groups both class-aware methods covered all five folds on all 64 seeds. The size-only methods missed a class on 58 seeds each. Both libraries reported a problem when only four groups carried positives. The runner also compares every one of the 128 class-aware assignments with the [interactive figure](https://dmoliveira.github.io/kaggle-rust-lab/groups.html#updates).

We then distributed 65 positives among 500 two-row groups. The example reports the minimum and maximum number of positives per 200-row validation fold. We observed 4–23 for TabRivet and 13–13 for Scikit-learn in Rust. Binary coverage ensures the scorer can run. A more even distribution can also help a comparison when few positives are available.

The [checkpoint check](updates/src/bin/stop_replay.rs) follows up on [TabRivet #11](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/11). It generates independent training, validation and evaluation inputs. It resumes a training run for each of 26 epochs, saves the validation trajectory and calculates which checkpoint each policy should choose with six epochs of patience. Fresh end-to-end fits must select the same epochs and reproduce the validation metrics when reloaded. The independent test input is scored only after both choices are fixed.

| Rule | Selected epoch | Validation log loss | Validation AUC | Evaluation log loss | Evaluation AUC |
|---|---:|---:|---:|---:|---:|
| Log loss | 25 | 0.178669 | 0.893029 | 0.179949 | 0.878853 |
| ROC AUC | 26 | 0.178889 | 0.895433 | 0.178903 | 0.881494 |

The assertion compares the selected model with the trajectory on your machine. The table is a reference from one run. Architecture and floating-point differences can change exact scores. [Read the separate SECOM results](https://dmoliveira.github.io/kaggle-rust-lab/groups.html#updates).

The [instrument checks](updates/src/bin/device_replay.rs) exercise the implementations from [TabRivet #20](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/20) and [Scikit-learn in Rust #763](https://github.com/dmoliveira/scikit-learn-in-rust/issues/763). The default command checks all 54 error decompositions against the reference, including groups with zero total weight. It compares batch and time-ordered smoothing while varying a later reading. [Try the examples](https://dmoliveira.github.io/kaggle-rust-lab/devices.html#merged).

### What changes when a group can appear twice?

[Inspect all 27 draws](https://dmoliveira.github.io/kaggle-rust-lab/iterations.html#resample) and [review the proposed API](https://github.com/dmoliveira/scikit-learn-in-rust/issues/768).

The [paired bootstrap check](updates/src/bin/resample_replay.rs) enumerates all 27 ordered samples of three groups, drawn with replacement. Each group contributes one positive and one negative. The paired AUC difference is +5/9 on all six rows. Removing any single group keeps it positive. In the bootstrap, the first score wins 23 times, ties three times and loses once. Sampling the first group three times gives −1/2.

A second case has unequal group sizes and two scores tied at signed zero. Nine of the 27 draws have only one class, so their AUC is undefined. The check explicitly counts them. Every draw is checked against physical row duplication, a cached ordering for each score and the weighted AUC in Scikit-learn in Rust.

Run `python3 scripts/verify_updates.py` for the library comparison. To run only the standalone tests with Rust and no dependencies, use a temporary build folder.

```sh
work=$(mktemp -d)
rustc --edition 2024 -D warnings --test reproductions/updates/src/bin/resample_replay.rs -o "$work/paired"
"$work/paired"
```

### A reference sample and a mixed population

Run `python3 scripts/verify_updates.py --example source_replay` to check the [synthetic Rust example](updates/src/bin/source_replay.rs). The two experiments answer different questions.

**Can we recognize where an item came from?** A certified sample and an unscreened pool supply four items each. The pool can contain positives. Each item has two readings 0.01 apart. Items come in pairs whose first readings differ by 0.2. The two members of a pair come from opposite sources. A one-neighbor classifier predicts source with AUC 1 on its training rows and 1 with one reading per item held out. Hold out whole items instead and the AUC is 0. Each query lost its near-duplicate. These deliberately paired positions make the reversal easy to check. Predicting the source can help rank a hidden class under sampling assumptions such as [random selection among positives](https://cseweb.ucsd.edu/~elkan/posonly.pdf). The score alone cannot tell us a calibrated probability of that class.

**When should a worker clip a negative contribution to the loss?** Suppose we know the positive fraction in a population is ½. Use positive logits 2 and 4, and a mixed sample with logits −1, −3, 2 and 4. The mixed sample was constructed with the same two positive logits so we can check the answer against its complete labels.

| Calculation | Logistic risk |
|---|---:|
| With the four complete labels | 0.126731745 |
| Combine both workers’ loss sums and counts, then clip | 0.126731745 |
| Clip each worker’s correction separately, then average | 0.568001488 |
| Give equal mass to the two samples and treat all mixed rows as negative | 0.849635357 |

The correction subtracts half the mean loss of positive examples scored as negatives from the mixed sample’s mean loss scored as negative. Take the larger of that correction and zero, then add half the positive sample’s mean loss scored as positive. Worker one sees 2 and the pair −1, −3. Worker two sees 4 and the pair 2, 4. Only the first worker has a negative correction. Clipping on each worker loses the cancellation in a single logical batch.

The example checks the [non-negative empirical risk](https://arxiv.org/abs/1703.00593) using three ordinary TabRivet loss reports and finite differences on both sides of the clipping point. It implements the objective only. The paper also discusses an optimizer that can actively reverse a step. An exact match to the complete-label loss is specific to this constructed mixture.

### What can a local reference tell us?

Try [the interactive example](https://dmoliveira.github.io/kaggle-rust-lab/support.html). Run `python3 scripts/verify_updates.py --example support_replay` from the repository root. The [example](updates/src/bin/support_replay.rs) uses two existing Rust APIs and two small, independent calculations. Everything is synthetic.

* **Keep the questions fixed.** Scikit-learn in Rust splits three sites. Each held-out site has eight readings from six items. Taking one reference row per class leaves two copies of those same items among the questions. Select entire items instead. Each site then has six fixed query readings and two possible reference readings. Hiding either class, both or neither gives twelve evaluations with zero shared items. The tests check every row, including the reference rows withheld from the model.
* **Distinguish absence from a zero vote.** TabRivet finds three nearest vectors. They vote twice for A, once for B and never for C. With network probabilities `[0.2, 0.3, 0.5]` and weight `0.6`, the ordinary blend gives `[0.48, 0.32, 0.20]`. If C was missing from the entire reference, an optional calculation can preserve C and divide only the other half of the mass. It gives `[0.28, 0.22, 0.50]`. Put one C outside the nearest three and the ordinary blend applies again. This policy needs an explicit statement of class availability. A small sample can omit a class by chance.

The split uses `group_k_fold` and the search uses `ranking::neighbors`. The reference code implements the masking, the documented vote equation and the alternative formula. No library default changes. The numerical checks demonstrate behavior without claiming improved accuracy.

## Three proposals for repeat measurements and partial observations

[Change one sensor reading](https://dmoliveira.github.io/kaggle-rust-lab/outcomes.html) or review the proposals for [masked binary targets](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/24), [censored observations](https://github.com/dmoliveira/scikit-learn-in-rust/issues/767) and [grouped ridge](https://github.com/dmoliveira/scikit-learn-in-rust/issues/766).

Run the [six-sensor and two-bench examples](updates/src/bin/module_replay.rs) from the repository root with the same pinned dependencies as above.

```sh
python3 scripts/verify_updates.py --modules-only
```

All inputs are invented. The runner exercises existing Ridge and classification scoring APIs and checks reference calculations for three proposed modules. It does not assume the libraries already implement them.

| Question | Input | Expected result |
|---|---|---|
| What changes when repeated measurements share an error? | Two benches with inputs (0, 1) and (2, 3), readings (0, 1) and (5, 6), penalty 1 | Ordinary ridge gives slope 11/6. With unit noise variance and unit shared variance per bench, generalized ridge gives slope 1.30 and intercept 1.05. |
| Which sensors contribute to each interval? | Failures in weeks 2, 3 and 9. Three other sensors last observed working in weeks 4, 5 and 9. | The three intervals ending at weeks 2, 5 and 9 contain 6, 4 and 2 usable observations, with one failure each. Multiplying the conditional survival fractions gives 5/6, 5/8 and 5/16. |
| Which cumulative outcomes can be scored? | The same observations with fixed failure probabilities 0.2, 0.4 and 0.6 by each endpoint | 6, 5 and 4 labels are known. The log loss over 15 known cells is 0.569265440. Filling the three unknown cells with zero changes it to 0.604577150. |

For the interval calculation, a sensor must be working at the start. A failure within the interval counts even if it happens before the endpoint. A sensor lost before the endpoint with no recorded failure drops out of that interval. This explicit convention discards partial exposure and can bias an estimate. It is a test of row membership, with no claim that it is the right estimator for every censoring mechanism.

### Can a prediction reveal the answer indirectly?

Run `python3 scripts/verify_updates.py --example nested_replay`. The [two checks](updates/src/bin/nested_replay.rs) use tiny invented arrays and the pinned Rust versions above.

1. **Hold out whole objects.** Measure four objects twice, in the same order. Provide only their identical readings as features. A deliberately simple base model copies an exact match and returns zero otherwise. Capture the training features that Scikit-learn in Rust passes to the final regressor with `folds: 2`. Every object has a training twin, so the column matches the labels. Keep both readings of an object in the same fold with `group_k_fold` and the column becomes eight zeros. The column’s RMSE rises from 0 to 1. Both numbers describe held-out base predictions.
2. **Check what trained the second model’s features.** Give six groups two rows each and label the groups 0 through 5. Use TabRivet’s `GroupFolds` to leave one group out at a time. The base model predicts a mean. For outer training we need features for groups 0 through 3. If we export once across all six groups, eight group-to-feature connections cross the outer boundary. Raising the last two labels by ten moves each of the first four predictions by four. Partitioning again inside the first four groups eliminates all eight connections. These predictions stay fixed as the last two labels change.

For the outer evaluation, fit the base model on groups 0 through 3 and predict for 4 and 5. Each gets 1.5. Use these as test features for the second regressor. The example checks inputs to the second stage and stops before making any claim about its accuracy. A full evaluation would repeat the procedure with each outer group held back in turn.

## Test the nine library additions

Use the earlier reference calculations to check what the new public APIs actually return. Each run uses the fixed revisions below, the same Cargo lock as the original examples, and invented inputs. These checks cover numerical behavior and data separation. They do not estimate a change in a competition score.

```sh
python3 scripts/verify_extensions.py
python3 scripts/verify_extensions.py --merged
python3 scripts/verify_extensions.py --example scikit
python3 scripts/verify_extensions.py --example tabrivet
python3 scripts/verify_extensions.py --example coverage
```

The first command runs all three programs at their original revisions. The second checks that all nine behaviors still hold together after the merges. It builds the same three programs in a single workspace with [TabRivet](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/commit/a013e3b6a8b7d5686d62f41fae5e97243508ec66) at `a013e3b6a8b7d5686d62f41fae5e97243508ec66` and [Scikit-learn in Rust](https://github.com/dmoliveira/scikit-learn-in-rust/commit/1afc513e85b79f4cda84ee9ea0e100cfc18e3d93) at `1afc513e85b79f4cda84ee9ea0e100cfc18e3d93`. Both runs passed on the same synthetic cases.

Git, Python 3.10 or newer, and Rust with edition 2024 support are required. Provide `--offline --tr /path/to/tabrivet --sk /path/to/scikit-learn-in-rust` if both local repositories contain the required revisions and Cargo has cached the dependencies. The runner uses a new temporary checkout and removes the synthetic files after success or failure. A failed check returns a nonzero exit code.

| Library and tested source | Pinned revision | Checks |
|---|---|---|
| [TabRivet #27](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/27) | `6c6de875c16e8cfdf56bb30039af7b55da38d921` | [Fold balance, masked labels and loss](previews/tabrivet.rs) |
| [TabRivet #28](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/28) | `6db1260d2b2f5e3aa31bb239bfdfb8d4d7624864` | [Neighbor votes](previews/coverage.rs) |
| [Scikit-learn in Rust #773](https://github.com/dmoliveira/scikit-learn-in-rust/pull/773) | `f9209328e3dd5621131b817815b1135cb3612fad` | [Ridge, survival, bootstrap, source ranking and label availability](previews/scikit.rs) |

These are snapshots of the proposed implementations. The tested source trees for #27 and #773 also match their respective merge commits [4266ddf](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/commit/4266ddf9e15bb5269aa5f2b2b79b7e8941174851) and [1afc513](https://github.com/dmoliveira/scikit-learn-in-rust/commit/1afc513e85b79f4cda84ee9ea0e100cfc18e3d93). The #28 snapshot is tested separately.

| Issue | Independent check | Observed result |
|---|---|---|
| [TR #23](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/23) | Split 500 two-row groups into five folds at each of 64 seeds. Compare row counts, group counts and both classes with the original defaults. | The default range was 4–23 positives. Class balancing gave 13 in each of 320 holdouts. |
| [TR #24](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/24) | Train three models, replacing masked targets with zeros, ones or text. Reload each model and score four new inputs. | All three prediction files matched byte for byte. The three outputs used 6, 5 and 4 known labels. |
| [TR #25](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/25) | Split six logits between two workers in all 64 possible ways and pool before clipping. Compare gradients to centered differences. | All allocations gave loss 0.126731745. Twelve derivatives agreed within 1e−9. |
| [TR #26](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/26) | Check all nonempty subsets of three classes, three network outputs and four mixing weights. | All 1,488 valid cases matched the independent rule. A vote for an absent class was rejected. |
| [SK #766](https://github.com/dmoliveira/scikit-learn-in-rust/issues/766) | Check the grouped normal equations with interleaved group sizes, three penalties and three shared variances. | Slope 1.30 and intercept 1.05 on the two-bench example. All 27 additional fits satisfied the equations. |
| [SK #767](https://github.com/dmoliveira/scikit-learn-in-rust/issues/767) | Enumerate complete intervals for failures and right censoring before, at and after the boundaries. | All 22 boundary cases agreed. Six devices gave final survival 0.3125. |
| [SK #768](https://github.com/dmoliveira/scikit-learn-in-rust/issues/768) | Compare grouped AUC differences to direct pair counting for all 62 two-class labelings of six rows and all 27 draws. | All 1,674 draws agreed, including undefined single-class draws. |
| [SK #769](https://github.com/dmoliveira/scikit-learn-in-rust/issues/769) | Score one-neighbor predictions with each class ordering. Hold out readings, then whole items. | Source AUC fell from 1 to 0 with either ordering. |
| [SK #770](https://github.com/dmoliveira/scikit-learn-in-rust/issues/770) | Rotate three sites, four reference masks per site. | The same six positions were scored in all twelve cases. |

## Change the hidden labels and rerun both libraries

Run `python3 scripts/verify_extensions.py --example crossfit`. This [synthetic example](previews/crossfit.rs) uses [TabRivet #33](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/33) at `589dc15be8312909f39e3f751826f246d4492400` and [Scikit-learn in Rust #775](https://github.com/dmoliveira/scikit-learn-in-rust/pull/775) at `85c6de7da7fe2351bf449a6364030f04fe6334f9`. These two revisions supply the fold APIs. To work offline, add the local repository arguments described above.

We interleave two to five readings from each of 19 objects. TabRivet plans four outer folds and three inner folds per outer training set. It fits on each inner training set and fits again on the whole outer training set. Four separate objects supply the fixed validation file. Scikit-learn in Rust receives the very same inner folds in reverse row order. A probe returns the training mean unless it recognizes an object, in which case it returns a sentinel. A Ridge regressor combines that feature with TabRivet’s predictions. This probe makes mistakes in group handling visible.

For each fold, add 40 to every outer test label and run both stages again. We expect the following results.

| Check | Observed result |
|---|---|
| Each source row gets an outer prediction exactly once | 65 of 65 |
| Outer predictions that change after the intervention | 0 of 65 |
| Training rows whose nested inputs change | 0 of 195 |
| Training rows whose deliberately unsafe mean changes | 195 of 195 |
| Group conflicts rejected before the first base fit | 32 of 32 |

Each row occurs in three outer training sets. The 195 comparisons are repeated uses of 65 readings. The unsafe mean excludes an object’s own readings but includes the outer test objects. The serial and bounded classification and regression probes also agree. This checks the tested paths for label flow. It does not rule out a different leak in feature preparation or dependence on the public leaderboard.

## Check two proposed modules with plain Rust

Run these checks in a fresh directory from the repository root. They use no third-party crates or competition data.

```sh
work=$(mktemp -d)
for example in ordinal paired_regression
do
  rustc --edition 2024 -D warnings --test "reproductions/checks/$example.rs" -o "$work/$example"
  "$work/$example" --nocapture --test-threads=1
done
```

**[TabRivet #34](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/34)** · The [ordinal decoder example](checks/ordinal.rs) uses four possible values of 0, 1, 3 and 7. If the predicted chances of exceeding the first three are 0.9, 0.2 and 0.8, subtracting consecutive forecasts gives a negative probability of −0.6 for the value 3. Pooling the last two forecasts with weights 2 and 4 makes both 0.6. The expected value stays 4.5. Equal weights give 3.9. The example checks 1,875 inputs against exhaustive pooling on three scales.

**[Scikit-learn in Rust #776](https://github.com/dmoliveira/scikit-learn-in-rust/issues/776)** · The [paired regression example](checks/paired_regression.rs) uses ten readings from four items. One model lowers average absolute error by 0.35 and root mean squared error by 0.598665. Removing the smallest item reverses both signs. Across 256 ordered draws of four items with replacement, both errors improve together in 162. The example checks every draw by physically repeating the corresponding readings.

### Verify the merged implementations

Run `python3 scripts/verify_extensions.py --example paired` to check the [Rust implementations against independent calculations](previews/paired.rs). For an offline run add `--offline --tr /path/to/TabRivet --sk /path/to/scikit-learn-in-rust` with both commits and the crate cache present.

| Library | Exact revision | What must agree |
| --- | --- | --- |
| [TabRivet #36](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/36) | `f3b935cced54ee7ef3310489aa2f2976b2930cec` | All 729 triples of probabilities in eighths under two weighting rules. Every output matches exhaustive pooling, including probability mass at each level. |
| [Scikit-learn in Rust #779](https://github.com/dmoliveira/scikit-learn-in-rust/pull/779) | `8162334f46245269e4bcce182212d7e5704d5306` | All 256 draws above, both metrics at every empirical quantile, all four item deletions and identical sequences for the same seed. |

The runner works in a fresh temporary folder. This revision of Scikit-learn in Rust uses the existing locked version of `num-bigint` directly. The runner checks the resulting lockfile against a digest generated with Cargo. The earlier programs keep their original dependencies.

The same command checks two ways a validation design can go wrong.

- **Which output selects the model?** A model predicts whether a gauge exceeds 0, 1 and 3. On the four possible readings, checkpoint A has lower log loss for the first question (0.01005 against 0.10536). Checkpoint B gives a much better mean reading (RMSE 0.35355 against 4.10725). The [worked example](https://dmoliveira.github.io/kaggle-rust-lab/selection.html#checkpoint) shows how a good first answer can conceal a poor final prediction.
- **Which group has been seen before?** Fit `GroupedRidge` on four readings from two devices. The population prediction at 4 is 6.25. A training-only adjustment for each device gives 5.45 and 7.05. A new device keeps 6.25. The example calculates these adjustments separately and verifies all four normal equations. Use whole-device holdouts to measure transfer to new devices. Use later readings from known devices to test the adjustment.

## Judge repeated predictions together

Run the [standalone Rust check](checks/repeated.rs) on the synthetic readings from [How much can luck add to a score?](https://dmoliveira.github.io/kaggle-rust-lab/selection.html#family).

```sh
work=$(mktemp -d)
rustc --edition 2024 -D warnings --test reproductions/checks/repeated.rs -o "$work/repeated"
"$work/repeated" --nocapture --test-threads=1
```

The four files represent a reference and three alternatives. Each file has three four-fold repeats of 16 readings. We match each prediction to its repeat, source row and planned fold. One item can have several readings. Each item must stay in one fold within a repeat. The four files have different orders. The check rejects duplicates, missing records, inconsistent targets and group assignments, misaligned folds and nonfinite errors.

Subtract the candidate’s absolute error from the reference error. Average the differences over each reading’s three repeats and then over the readings in each item. All eight items get the same weight. Model C gains 0.25 per item. Taking the mean across the 16 readings would give 0.125.

| Model | Items with a loss | Mean gain | Signs matching or beating this mean for this model | Signs where any of the three reaches it |
|---|---|---:|---:|---:|
| A | h | +0.75 | 9 | 27 |
| B | a, b | +0.50 | 37 | 99 |
| C | c, d, e | +0.25 | 93 | 193 |

Every other item gains one unit. Each listed item loses one. Under an illustrative null, the eight item vectors can each reverse all three signs with independent, equal probability. Enumerate all 256 assignments including the original and count ties. For A, matching or beating +0.75 means at most one loss. That gives one all-positive assignment and eight possible single losses. The neighborhoods of A, B and C do not overlap at that threshold. Three identical copies of A give nine hits altogether.

The reference requires joint sign symmetry within items and independence across items. It does not establish those assumptions for predictions that share training rows. These are fixed forecasts. Matching the exports does not verify the training procedure, account for unrecorded trials, or replace an independent confirmation set.

### Two limits worth measuring before training

Both examples use the two revisions above. They generate all inputs. The timing example includes construction and checks each answer before it reports the measurements.

```sh
python3 scripts/verify_extensions.py --example vocabulary
python3 scripts/verify_extensions.py --example auc_draws
```

**How can a column of singletons exhaust the vocabulary?** The [TabRivet example](previews/vocabulary.rs) sets the minimum frequency to three. Two columns each contribute 2,048 distinct six-byte strings. Every value is rare. A single new value still fails because the exact counts share a limit of 4,096 levels before pooling. A separate case uses 2,048 values of 128 bytes each to reach the 256 KiB byte limit. One more byte triggers the same error. Explicitly hashing the second column succeeds in each case. Hash collisions change what the model can distinguish, so compare candidate encodings on training folds.

**When is a second score ordering worth caching by group?** The [paired AUC example](previews/auc_draws.rs) compares the library with a small table of signed pair counts. For every positive in group *g*, count two points for each lower-scoring negative in group *h* and one for a tie. Subtract the second model’s count. A bootstrap draw multiplies that cell by the number of times *g* and *h* were drawn. This includes the diagonal, where the multiplier is the square of one count. Divide the sum by twice the number of positive-negative pairs in that draw. A missing class makes the statistic undefined.

The program compares all 256 ordered draws of four unequal groups with literal row repetition, then swaps the models and compares identical predictions. All 768 outcomes match, including six undefined cases. A second check alternates the two implementations on the same larger inputs for seven runs. A single draw can favor a scan. Hundreds of draws on a small number of groups can repay the extra work. The table grows quadratically in the number of groups. This example deliberately caps that number at 32 and retains the library as the reference.

### Recheck the merged APIs

Run the [joint check](previews/budgets.rs) to see how the libraries handle the same cases after [TabRivet #49](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/49) and [Scikit-learn in Rust #793](https://github.com/dmoliveira/scikit-learn-in-rust/pull/793) landed.

```sh
python3 scripts/verify_extensions.py --example budgets
```

The runner checks out TabRivet `83467c786a2490e30fd6f35fe66de83fc1ca0352` and Scikit-learn in Rust `b7e77cb6bc7521194b57f31aff57b34146f6be3a`. Pass `--tr`, `--sk` and `--offline` as above to use local repositories. The earlier commands keep their original commits.

* **Vocabulary.** A four-byte character pushes a pair of categorical columns over the distinct-level limit, the byte limit or both. Check the last accepted counts, the attempted counts, the failing feature and the row. The error must omit the raw value. Hashing one column explicitly permits all three inputs. Compare bucket occupancy with the number of keys to assess collisions. Evaluate prediction quality on held-out folds.
* **Paired AUC.** Compare the sorted scan and `prepare_draws()` with independent row duplication for all 768 cases, then match three seeded reports of 4,000 draws each. At 129 groups preparation must fail and the original scan must still work. Three timing cases alternate execution order over eight pairs. Each timed path starts from raw scores and includes setup. The program checks answers and prints timings without asserting that one path always wins.

### Choose a checkpoint and resample whole groups

Run the [two multiclass checks](previews/balanced.rs) on the same pinned revisions as the [merged API checks](#recheck-the-merged-apis).

```sh
python3 scripts/verify_extensions.py --example balanced
```

1. Give TabRivet 178 training rows and 106 validation rows. Train for eight epochs, then rerun each prefix with the same seed. Every prefix has a lower validation loss than the previous one on this fixture. This lets us recover each epoch’s predictions from the saved best model. Scikit-learn in Rust checks ordinary accuracy and the mean of the three recalls. The first epoch gets all four rare cases right. The second misses all four and fixes ten more common cases. Log loss picks epoch eight while balanced accuracy peaks at epoch one.
2. Start over with 19 invented observations in four groups. Compare B with A on the same draws. Class totals vary by group, so add up the correct counts and support for each class before dividing. The program checks a table of signed counts against literal row replication for all 256 ordered draws. B wins 194 times, ties six and loses 38. In 18 draws at least one class disappears. We report those as undefined because our question gives the same three classes equal weight every time.

[Try both experiments in your browser](https://dmoliveira.github.io/kaggle-rust-lab/balanced.html). The inputs illustrate two measurement choices. They give no estimate of how a model would perform on a competition.

### Retest the fixed set of classes after the merge

[Scikit-learn in Rust #800](https://github.com/dmoliveira/scikit-learn-in-rust/pull/800) implements the paired comparison described in [issue #797](https://github.com/dmoliveira/scikit-learn-in-rust/issues/797). The [new check](previews/fixed_recall.rs) pins `5ee942610a0194beb6f8c787bd9d138dc6e55f16` and keeps TabRivet at #49. The earlier `balanced` check retains its original revisions.

```sh
python3 scripts/verify_extensions.py --example fixed_recall
```

Compare the two sets of predictions on the same 19 rows. The change in mean recall is 1/9 for B minus A. Repeating the experiment over all 256 ordered draws of four groups gives 194 wins, 6 ties, 38 losses and 18 draws missing a class. The example checks each change against integer arithmetic. Swapping the predictions reverses the sign and leaves the unsupported draws unchanged. The experiment keeps the fitted predictions fixed, so the counts cannot tell us how much the result might vary after retraining.

### Compare average precision across stores

The [four-store exercise](https://dmoliveira.github.io/kaggle-rust-lab/precision.html) uses twelve invented requests. North, East and South have one shortage each. West has none. The score is non-interpolated average precision (AP) over the full ranking. Use the same pinned revisions and lockfile as the balanced accuracy exercise above.

```sh
python3 scripts/verify_extensions.py --example precision_draws
python3 scripts/precision.py forecasts > forecasts.csv
python3 scripts/precision.py draws > draws.csv
```

1. Sort each store separately. Over the three stores with shortages, mean AP is 1 for A and 5/6 for B. Now rank all 12 items. A gets 38/105 and B gets 29/36. Count tied scores together. The two East items at 80 give B one new shortage at precision 2/3.
2. Draw four stores with replacement. Include each selected store’s three rows once per appearance. Use the same picks for both models. The [Rust example](previews/precision_draws.rs) checks a single sort per model against TabRivet on repeated rows and Scikit-learn in Rust on both repeated and weighted rows. The [Python export](../scripts/precision.py) uses exact fractions and labels each ordered draw.
3. Expect 230 wins, six ties, 19 losses for B and one unsupported draw. On four copies of West the scalar Rust APIs report zero (Scikit-learn in Rust) and an absent value (TabRivet). Exclude that draw before counting wins. Positive-only inputs give AP of one. These figures describe fixed predictions on invented data.

The example is part of the proposals for [Scikit-learn in Rust #802](https://github.com/dmoliveira/scikit-learn-in-rust/issues/802) and [TabRivet #56](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/56).

Use `--offline --sk /path/to/scikit-checkout --tr /path/to/tabrivet-checkout` with locally available commits and a populated Cargo cache. The two CSV exports need only Python’s standard library.

Run `python3 scripts/verify_extensions.py --example fixed_precision` to repeat the matched comparison after [Scikit-learn in Rust #806](https://github.com/dmoliveira/scikit-learn-in-rust/pull/806). The new `PairedAveragePrecisionBootstrap` agrees with the independent calculation in both directions on all 255 usable draws and returns no difference on four copies of West. We check the endpoints and the 2.5th, 50th and 97.5th percentiles against sorted differences. The pins are the same as the next example.

### Compare failures with incomplete follow-up

The [two-site exercise](https://dmoliveira.github.io/kaggle-rust-lab/followup.html) uses eight invented pump records. Both `follow_up` and `fixed_precision` use Scikit-learn in Rust `e487a161e19f1ad7510a329afaddd45c4158ed5f` and TabRivet `31a717331ee76dbdb3d812767bf351502189be83`. From the repository root, run the examples separately. Each Rust command checks out the named revisions in a temporary directory. The CSV scripts use the Python standard library.

```sh
python3 scripts/verify_extensions.py --example follow_up
python3 scripts/follow_up.py pumps > pumps.csv
python3 scripts/follow_up.py pairs > pairs.csv
python3 scripts/follow_up.py draws > draws.csv
python3 -m unittest discover -s tests -p test_follow_up.py
node --test tests/followup.test.js
```

1. Compare pumps at the same site. A failure precedes another pump’s last working inspection on the same day. Exclude simultaneous failures. A larger risk score predicts an earlier failure. A tied score receives half credit. Of 13 possible pairs, nine have a known order. Blank fields mark the other four.
2. North contributes seven pairs with 5½ points for A and three for B. South contributes two with zero for A and two for B. Equal pairs gives A 11/18 and B 5/9. Equal sites gives A 11/28 and B 5/7.
3. Draw five pumps with replacement from North and three from South. Keep both scores and follow-up with each pump. For each ordered draw the CSV gives twice the number of points and the pair count per site. Use those integers to reproduce both results without rounding. A missing site makes the strict equal-site average undefined. For equal pairs, only a zero total pair count makes the result undefined.

| Weighting | B wins | Ties | A wins | Undefined | Total |
|---|---:|---:|---:|---:|---:|
| Equal sites | 46,980 | 7,560 | 0 | 29,835 | 84,375 |
| Equal pairs | 28,800 | 8,640 | 46,080 | 855 | 84,375 |

[Scikit-learn in Rust #805](https://github.com/dmoliveira/scikit-learn-in-rust/pull/805) supplies the grouped concordance calculation. Check the site coverage with `require_complete()` before reading the strict average. The Rust example also reconstructs event comparisons from risk sets and passes each failure and its eligible opponents to TabRivet’s `ranknet_pairs`. We compare the exact list of pairs for both risk scores, including repeated rows. The sampler covers these small queries completely. It can omit pairs in larger queries. [TabRivet #57](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/57) describes the library opportunity.

## What happens when long outages become more common?

A sensor forecast can win on the validation set and lose when the mix of outages changes. In this synthetic example three short outages each produce absolute errors of 1 for forecast A and 2 for B. One long outage produces errors of 4 for A and 3 for B.

| Share of long outages | RMSE for A ↓ | RMSE for B ↓ | Lower error |
|---|---:|---:|---|
| 25% | **2.179** | 2.291 | A |
| 50% | 2.915 | **2.550** | B |

At equal shares, averaging the group RMSEs gives 2.5 for both forecasts. That hides B’s advantage. Pool the **squared** errors first, then take one square root. A scores √((1² + 4²) / 2), while B scores √((2² + 3²) / 2).

Run the [Python example](target_mix.py) from the repository root with Python 3.10 or newer.

```sh
python3 reproductions/target_mix.py
```

The check compares 80 group mixes with repeated observations in both input orders. It rejects unsupported groups with positive target mass. [TabRivet #95](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/95) proposes the same comparison for streaming forecasts. The calculation assumes errors within each group transfer to the new setting. It cannot tell us whether that assumption holds.

## Do eight more readings mean eight more independent observations?

[Scikit-learn in Rust #1118](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1118) · [Synthetic Python example](group_calibration.py)

Run `python3 reproductions/group_calibration.py`. Four participants each have forecasts of 1/3 and 2/3. The average forecast and observed rate agree at 50%. The two observed rates are 25% and 75%, so both forecasts sit too close to the mean.

| Scenario | Participants | Rows | Calibration slope | Slope variance |
|---|---:|---:|---:|---:|
| Original | 4 | 8 | 1.585 | 0.925 |
| Repeat each reading | 4 | 16 | 1.585 | 0.925 |
| Assign the copies to new groups | 8 | 16 | 1.585 | 0.463 |

The example checks the uncorrected cluster sandwich covariance (CR0). Changing group IDs changes the assumed independence of the observations. Copies cannot supply new evidence. This tiny fixture tests arithmetic only.

## How does timing change AUC?

[Scikit-learn in Rust #1120](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1120) · [Run the synthetic comparison](local_auc.py)

A fixed calendar boundary can put consecutive days in different weeks. What happens if we limit the distance between observations instead?

| Day | Outcome | Score |
|---:|---|---:|
| 0 | Positive | 4 |
| 0 | Negative | 4 |
| 1 | Negative | 3 |
| 3 | Positive | 2 |

The four positive–negative pairs give one win, one tie and two losses. The global AUC is **3/8**. Excluding pairs three or more days apart removes one loss and raises the AUC to **1/2**.

Now split the timeline into three-day blocks and repeat for each possible starting day. Pool the credits and counts across those splits. The tie appears three times, the win twice and the remaining loss once. That gives **7/12**. Each pair contributes once for every block origin that keeps both observations together.

Run `python3 reproductions/local_auc.py` from the repository root. It checks 6,480 cases against explicit block shifts, including ties and empty comparisons. These results describe the same scores under different timing rules. Testing performance on future days requires a separate training split.

## Does a better average hide a worse peak?

[Scikit-learn in Rust #1121](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1121) · [Exact Python example](worst_days.py)

A controller can reduce average cost while making its worst day more expensive. Sort each controller’s daily costs from highest to lowest, then average its first *k* costs. The two controllers may have their worst days on different dates.

| Daily costs | Worst day | Worst two mean | Worst three mean | All four mean |
|---|---:|---:|---:|---:|
| Baseline · 9, 5, 1, 1 | 9 | 7 | 5 | 4 |
| A · 8, 4, 2, 0 | 8 | 6 | 4.67 | 3.5 |
| B · 10, 2, 1, 0 | 10 | 6 | 4.33 | 3.25 |

B has the lowest average and the highest peak. A improves on the baseline at every cutoff, even though its third most expensive day costs more.

Run `python3 reproductions/worst_days.py` from the repository root. It compares 22,251 sample pairs using exact fractions. A second check calculates the cost above every observed threshold. Both checks agree on whether the candidate is at least as good throughout. The cutoffs reuse the same days, so they cannot be counted as independent trials.

## Can the same passage receive a different prediction in another batch?

Run `python3 reproductions/class_mix.py` from the repository root. The four synthetic examples have fixed scores. Each is classified correctly before balancing.

| Positive to negative ratio | Mean positive probability | Balanced accuracy after one step | Decisions changed |
|---|---:|---:|---:|
| 1 to 1 | 0.50 | 1.00 | 0 |
| 9 to 1 | 0.70 | 0.75 | 1 |

The balancing step gives both classes equal total probability before normalizing each row. In the second batch the positive example scored at 0.60 changes sides. Its original probability stays fixed. Positive recall falls to 0.50 while negative recall stays at 1.00.

This example isolates the effect of batch composition. It makes no assumption about a hidden test set. See [TabRivet #96](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/96) for the proposed validation checks.

## How many sites can change the winner?

A forecast wins across five sites. Could one site account for its entire lead? The [standalone Rust example](checks/site_omissions.rs) for [scikit-learn in Rust #1125](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1125) separates a tie from a change of winner.

| Synthetic site | Baseline squared error sum | Candidate squared error sum | Gain |
|---|---:|---:|---:|
| A | 10 | 3 | +7 |
| B | 6 | 2 | +4 |
| C | 7 | 4 | +3 |
| D | 3 | 6 | −3 |
| E | 1 | 5 | −4 |

The candidate saves seven units overall. Remove A and the forecasts tie. Remove A and B and the baseline wins by four. The smallest counts are **one to erase the lead** and **two to reverse it**.

~~~sh
work=$(mktemp -d)
rustc --edition 2024 -D warnings reproductions/checks/site_omissions.rs -o "$work/sites"
"$work/sites"
rustc --edition 2024 -D warnings --test -O reproductions/checks/site_omissions.rs -o "$work/sites-test"
"$work/sites-test"
~~~

For a fixed number of omissions, removing the largest gains leaves the smallest total gain. Sort once and subtract each site's gain until the total reaches zero or falls below it. Always retain at least one site. The tests compare this shortcut with every nonempty subset for 19,530 small integer inputs.

Both forecasts must use identical observations and weights. Each retained site must have positive weight. The sign of the total gain determines the order of pooled MSE and RMSE because the denominator is shared and the square root preserves order. This check keeps predictions fixed. It cannot predict performance at a new site.
