# 🧪 Run the Rust issue examples

Use these small, synthetic examples to check the behavior described in the GitHub issues. Each example has a fixed input or seed and a short expected output. All examples run locally without a Kaggle account, competition files or saved models.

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

The runner verifies the examples against the SHA-256 digests in [manifest.json](manifest.json), fetches each [TabRivet](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning) or [Scikit-learn in Rust](https://github.com/dmoliveira/scikit-learn-in-rust) commit into a temporary Git checkout, adds the selected examples there and runs Cargo. No files in either source checkout change. Run only code and dependencies you trust.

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
