# Can very small errors survive a streaming regression summary?

With targets ±2⁻⁴⁰⁰, reversed predictions and equal sample weights of 2⁻³⁰⁰, every weighted squared error is 2⁻¹⁰⁹⁸. Each rounds to zero in binary64. Dividing the exact sum by the total weight gives **MSE = 2⁻⁷⁹⁸**, which binary64 can store exactly. The order of the arithmetic matters.

This is an independent experiment for [Scikit-learn in Rust #756](https://github.com/dmoliveira/scikit-learn-in-rust/issues/756). It uses synthetic inputs throughout. The [patch](underflow.patch) is a prototype against [19ceb16](https://github.com/dmoliveira/scikit-learn-in-rust/commit/19ceb1634f6d590695d2fc98608a6b8229e14ae7). The competition entries used the original library.

## What changed

For very small sums of squares, the prototype carries a binary exponent alongside a floating-point value. It aligns exponents when merging partial results. It takes ratios and square roots before rescaling, and preserves relative target variance across outputs. Streaming updates use the protected arithmetic. The batch path first tries the ordinary reduction, checks for small scatter or squared error below 2⁻⁹⁰⁰ and repeats the reduction when needed. An extra scan distinguishes exact zero from a rounded zero in constant columns.

Both builds passed 85 existing tests with three ignored across the library, regression metrics and checkpoint suites. Of the [eleven additional tests](../checks/sk_756.rs), the original passed the two controls and failed the other nine. The prototype passed all eleven.

## How much did it cost?

The [probe](probe.rs) times construction of the summary and retrieval of RMSE. In the last row, both inputs use the same factor of 2⁻⁶⁰⁰. Dividing the reported RMSE by that factor should recover the first row's result.

| Synthetic case | Normalized RMSE, original → prototype | Median ns/row, original → prototype | p95 ns/row, original → prototype |
|---|---:|---:|---:|
| Variable errors | 1.5715892074 → 1.5715892074 | 3.89 → 3.96 | 3.99 → 4.18 |
| Exact fit | 0 → 0 | 3.58 → 5.35 | 3.96 → 5.39 |
| Fixed +0.5 error | 0.5 → 0.5 | 3.79 → 5.34 | 3.97 → 5.40 |
| Very small inputs | 0 → 1.5715892074 | 3.83 → 58.28 | 4.19 → 58.84 |

The median cost for ordinary variable errors changed by about 2% on this shared machine. That small difference may be noise. Checking constant cases cost 41–49% more. Recovering the tiny result cost about 15× as much as computing the incorrect zero. This is the main tradeoff to investigate before adopting a fix.

These are **block averages**. A block processes the same 150,000 rows five times. Each of four rounds discards two warm-up blocks and records twenty per case and build. Build order alternates by round, giving 80 measured blocks per cell and 640 overall. Percentiles use nearest ranks over blocks. There are no per-row latency measurements. The [full record](measurements.json) includes p99, each observation, checksums and test outcomes. We used Rust 1.100.1 in release mode with one Rayon thread on an Apple M5 Pro running macOS.

## Repeat the experiment

Run from the lab root with Python 3.10+, Git and stable Rust. The script creates a temporary checkout at the exact upstream revision, checks the source digest, builds both variants in separate Cargo directories and rejects identical probe executables. It expects the original nine failures, then verifies the patched answers. Use a fresh output filename.

```sh
python3 scripts/check_underflow.py --output underflow-run.json
```

With a local Git repository containing the pinned revision and cached Cargo dependencies, use the offline command below. A persistent build directory is optional.

```sh
python3 scripts/check_underflow.py --offline --sk /path/to/scikit-learn-in-rust \
    --target-dir /path/to/isolated-builds --output underflow-offline.json
```

## Limits

The design adds state and a heuristic for repeating batch calculations. These tests exercise JSON checkpoint round trips and a rejected update. A checkpoint that already lost precision cannot recover that information. Other serializers, older readers, all extreme combinations of weights and scales, and the performance of single-row streaming updates need separate study. The numbers here cover one processor and these specific synthetic vectors.

The [MIT license](LICENSE) accompanies the upstream code in the patch. [Try a smaller example in your browser](https://dmoliveira.github.io/kaggle-rust-lab/scale.html).
