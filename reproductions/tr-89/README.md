# When one unit vanishes from a group mean

**Three residuals. One group. Six orders.** Let H = 2⁶⁰. The exact mean of H, 1 and −H is ⅓. The [pinned TabRivet implementation](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/blob/bce4a9bd7c83636909b666bd1a9d8adf30c870d3/src/metrics/weighted/diagnostics.rs#L138-L153) reports a group bias RMS of zero in four orders. [Issue #89](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/89) contains the short Rust reproduction. Every number here comes from invented data.

| First | Second | Third | API bias RMS | Both experiments |
|---:|---:|---:|---:|---:|
| H | 1 | −H | 0 | ⅓ |
| H | −H | 1 | ⅓ | ⅓ |
| 1 | H | −H | 0 | ⅓ |
| 1 | −H | H | 0 | ⅓ |
| −H | H | 1 | ⅓ | ⅓ |
| −H | 1 | H | 0 | ⅓ |

## Why the overall score can look fine

The large errors dominate RMSE. Their signs matter to the group mean. After division by H the signed terms are 1, 2⁻⁶⁰ and −1. A correction small enough to disappear when added to −1 can carry the entire answer after the two large terms cancel. Check the signed mean directly and permute the rows. The [earlier group diagnostic](../tr-20/) explains what the two components measure.

## Replay the experiments

Run from the lab root with Python 3.10+ and Rust supporting edition 2024. No network or Python dependencies are needed for the standalone checks. The recorded run used Python 3.12.16 and rustc 1.100.1 on Apple silicon. Each table prints a SHA-256 digest of the generated observations for comparing environments.

~~~sh
python3 -m unittest discover -s tests -p test_group_bias.py
python3 reproductions/tr-89/check.py
~~~

The optional API comparison uses a fresh checkout at the exact revision tested. This requires Git, Cargo, network access and space for a Rust build. Use a trusted probe binary. It runs with your permissions.

~~~sh
work=$(mktemp -d)
git clone --no-checkout https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning.git "$work/tr"
git -C "$work/tr" checkout --detach bce4a9bd7c83636909b666bd1a9d8adf30c870d3
mkdir -p "$work/tr/examples"
cp reproductions/tr-89/upstream.rs "$work/tr/examples/group_bias.rs"
cargo build --locked --manifest-path "$work/tr/Cargo.toml" --target-dir "$work/build" --example group_bias
python3 reproductions/tr-89/check.py --upstream "$work/build/debug/examples/group_bias"
~~~

Remove the temporary checkout and build directory after review. [The API probe](upstream.rs) uses zero as the true value, so each prediction equals its residual. It calls the upstream public interface. The other two columns in the replay use [standalone Rust code](probe.rs). The checker exits with an error for a prototype miss and reports the upstream observations separately, so a future upstream fix can be compared directly.

## What passed

A miss is a nonfinite result or an absolute error greater than 10⁻¹³ times the absolute reference value. Zero must match exactly. All 31,431 cases met this tolerance in both standalone experiments. We ran the public API on 17,245 of those cases.

| Input family | Cases | API misses | Full-width misses | Sliding-window misses |
|---|---:|---:|---:|---:|
| Ordinary random weighted rows | 1,000 | 0 | 0 | 0 |
| Other permutations and precision tests | 7,484 | 6,201 | 0 | 0 |
| Changes in exponent range, products and group order | 3,560 | 2,880 | 0 | 0 |
| Halfway values and their neighbors | 1,105 | 98 | 0 | 0 |
| Two groups with very small means | 4,096 | 0 | 0 | 0 |
| Extra trials at the limits of binary64 and probe capacity | 186 | — | 0 | 0 |
| Further randomized mixtures and binary weights | 14,000 | — | 0 | 0 |

The deliberately difficult permutations are highly correlated. For example, 5,040 orders come from a single seven-row set. These counts **cannot estimate how often the error occurs in practice**. The final two rows exercise only the experimental accumulator. A full regression report can reject other arithmetic overflows on these inputs. No competition outcome is attributed to this issue.

## How to check the answer

For group *g*, let S be its sum of weighted residuals and W its total weight. The squared bias RMS is the sum of S²/W over positive-mass groups, divided by their total mass. The [Python reference](check.py) uses rational arithmetic for every input, product and sum. It compares the squared answer with the exact squared midpoint between two binary64 values and rounds ties to even.

That final detail matters. Take two equally weighted groups with residuals of one and two units of the smallest positive binary64 value. The answer is √2.5 units, which rounds to **two**. Our first reference rounded both contributions before combining them and returned **one**. The pinned API was correct on that example. The [reference tests](../../tests/test_group_bias.py) cover both sides of halfway cases.

Both Rust experiments decode each finite residual and weight into an integer and a power of two. Positive weights range from 10⁻⁶ to 10⁶. Products are exact multiples of 2⁻¹¹⁴⁶. Zero weights contribute nothing. The probe accepts at most 1,024 rows and four group IDs. At least one row needs positive weight. Those bounds let it store the weight sum in a 128-bit integer in units of 2⁻⁷².

- [Full width](wide.rs) keeps a signed sum in 36 words. Each scaled product has magnitude below 2²¹⁹⁰. Even a sum of fewer than 2⁶⁴ such products fits in the 2,304-bit signed representation.
- [Sliding window](window.rs) keeps four words and a shared exponent. If shifting or adding would lose a bit, it transfers the old sum to full width before accepting the new product.
- Both use integer division with a rounding bit and the remaining lower bits to recover the absolute group mean. The combined RMS still uses floating point and rescales before squaring. The tests do not establish correct rounding for every possible combination.

## What the extra precision costs

[The isolated cost check](cost.rs) rotates the order of three implementations over 262,144 contributions per trial. It times insertion and extraction of absolute means. The checksum consumes those means. The sum storage below excludes the mass array, allocator overhead and group keys. All three methods share the mass calculation.

~~~sh
work=$(mktemp -d)
rustc --edition 2024 -D warnings -O reproductions/tr-89/cost.rs -o "$work/cost"
"$work/cost"
~~~

For 4,096 groups, the measured storage and count of widened groups were as follows.

| Workload | Groups widened | Window bytes per group | Full bytes per group |
|---|---:|---:|---:|
| Unit weights | 0 | 40 | 288 |
| Varying weights | 0 | 40 | 288 |
| Exponents spread across 1,600 powers of two | 4,096 | 328 | 288 |
| An unusually small value every 1,237 rows | 212 | 54.9 | 288 |

On the varying-weight workload the medians of the six runs after warm-up were roughly 10, 101 and 114 ns per observation for the simple compensated loop, window and full accumulator. These are local, load-sensitive microbenchmarks. The compensated loop is a reference implementation for cost. No upstream library timing is implied.

The window saves memory on the ordinary inputs tested and costs extra when every group widens. An implementation needs to account for that worst case.

## Would a smaller correction be enough?

I also tried [a scaled Neumaier sum](corrected.rs) inside a disposable copy of the pinned crate. Its three floating-point fields occupy the same 24 bytes as the scaled, compensated state tested here. It kept the low correction apart from the running value until the group closed.

| Cases | Pinned API misses | Small correction misses |
|---|---:|---:|
| 96 wide triples | 64 | 0 |
| 360 nested five-row orders | 312 | 192 |
| 5,040 nested seven-row orders | 4,688 | 4,096 |
| 1,000 ordinary weighted draws | 0 | 0 |
| All 17,245 shared cases | 9,179 | 6,305 |

To repeat this variant, use the temporary API checkout from above. Append the contents of `corrected.rs` to `src/metrics/weighted/diagnostics.rs`. In `Residual`, replace the `scale` and `signed` fields with `signed: Corrected`. In `Residual::update`, replace the two blocks after `within.add` with `self.signed.add(error, weight);`. In `GroupedRegressionScores::finish`, obtain the absolute mean with `group.signed.mean(group.mass.value)`. Keep the original mass calculation, group checks and RMS aggregation. Run `cargo test --locked --test group_error` in the temporary checkout, rebuild the API example and repeat the comparison.

All four existing group-error tests passed in this variant. A simple three-row test would have missed the remaining failures. Include at least one nested cancellation case in any acceptance test.
