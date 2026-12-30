"""Check the signed first moment used in a grouped regression diagnostic.

Only synthetic inputs. Requires Python 3.10+ and rustc with edition 2024.
Optional --upstream takes a trusted local binary built from upstream.rs.
"""

import argparse
import hashlib
import itertools
import math
import random
import struct
import subprocess
import tempfile
from collections import defaultdict
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent


def generate():
    rng = random.Random(44791)

    def unit(z):
        return [(0, x, 1.0) for x in z]

    for e in [20, 40, 52, 53, 54, 55, 60, 100, 250, 500, 800, 980]:
        for s in [-1.0, 1.0]:
            h = 2.0**e * s
            for z in itertools.permutations([h, s, -h]):
                yield (
                    "ordinary triple" if e <= 53 else "wide triple",
                    [(k, x, w) for v in z for k, x, w in [(0, v, 1.0), (1, 0.0, 0.0)]],
                )
    for e in [60, 141, 450]:
        h = 2.0**e
        for z in itertools.permutations([h * h, h, 1.0, -h * h, -h]):
            yield "nested five", unit(z)
    h = 2.0**60
    for z in itertools.permutations([h * h * h, h * h, h, 1.0, -h * h * h, -h * h, -h]):
        yield "nested seven", unit(z)
    for e in [650, 840, 990]:
        h = 2.0**e
        for z in itertools.permutations([h, 1.0 / h, -h]):
            yield "scale span", unit(z)
    for e in [56, 140, 900]:
        h = 2.0**e
        for z in itertools.permutations([2 * h, 3 * h, -5 * h, 1.0]):
            yield "changing scale", unit(z)
    for factors in [(1e6, 1e-6), (1e-6, 1e6), (0.11, 0.13), (2.0**-19, 2.0**19)]:
        a, b = factors
        for e in [30, 80, 400]:
            h = 2.0**e
            for z in itertools.permutations(
                [(0, h, a), (0, -h, a), (0, 1.0, b), (1, -3.0, b), (1, 3.0, b)]
            ):
                yield "two weighted groups", z
    # A mass too small to leave a representable product can still have a
    # normalised nonzero mean. Include both signs and the exact-zero boundary.
    for e in [-1074, -1068, -1060, -1054, -1042]:
        for weight in (1e-6, 2.0**-18, 0.25, 1.0, 1e4):
            for sign in [-1.0, 1.0]:
                yield "subnormal residual", [(0, sign * 2.0**e, weight)]
    for j in range(180):
        h = 2.0 ** rng.randint(70, 895)
        levels = [h * 0.5, h / 32, h * 0.125, h * 0.0625, h * 0.1875]
        z = levels + [-v for v in levels] + [float(j + 1)]
        rng.shuffle(z)
        yield "opposite pairs", unit(z)
    for j in range(180):
        z = []
        for exp in [0, 62, 123, 184, 245, 306]:
            e = 2.0**exp
            w = 1.0
            z.extend([(0, e, w), (0, -e, w)])
        z.append((0, 3.0, 1.0))
        rng.shuffle(z)
        yield "nested thirteen", z
    for j in range(1000):
        z = [
            (
                rng.randrange(3),
                rng.uniform(-1, 1) * rng.choice([1.0, 50.0, 500.0, 20000.0]),
                rng.choice([1.0, 1e-6, 1e6, 0.1, 0.75, 1.3, 7.0]),
            )
            for _ in range(2 + j % 24)
        ]
        yield "random weighted", z


def root(value):
    """Round sqrt(Fraction) once to binary64 using integer comparisons."""
    if not value:
        return 0.0
    # Work in multiples of the smallest subnormal, 2^-1074.
    numerator = value.numerator << 2148
    denominator = value.denominator
    floor = math.isqrt(numerator // denominator)
    shift = max(0, floor.bit_length() - 53)
    lower = floor >> shift
    # Compare the squared midpoint with the exact squared norm. An exact
    # halfway case rounds to the neighbor with the even significand.
    gap = (4 * numerator) - (((2 * lower + 1) ** 2 * denominator) << (2 * shift))
    up = gap > 0 or (gap == 0 and lower % 2 == 1)
    return math.ldexp(float(lower + up), shift - 1074)


def exact(z):
    """One weight per observation, one signed mean per positive-mass group."""
    se = defaultdict(F)
    sw = defaultdict(F)
    for k, v, w in z:
        se[k] += F(v) * F(w)
        sw[k] += F(w)
    total = sum(sw.values())
    return root(sum(se[k] ** 2 / w for k, w in sw.items() if w) / total)


def smallest():
    u = math.ulp(0.0)
    for w in [1.0, 1e-6, 0.1, 1e5, 1.999, 0.7777]:
        for b in [math.nextafter(w, -math.inf), w, math.nextafter(w, math.inf)]:
            if b < 1e-6:
                continue
            for j in range(1, 130, 2):
                yield "halfway and neighbors", [(0, j * u, b), (0, 0.0, w)]
    for j in range(1, 33):
        for k in range(1, 33):
            for w in [1.0, 1e-6, 0.1, 1e6]:
                yield "tiny groups", [(0, j * u, 1.0), (1, k * u, w)]


def extremes():
    """Probe-only inputs. Full regression reports can reject other overflows."""
    u = math.ulp(0.0)
    m = float.fromhex("0x1.fffffffffffffp+1023")
    for middle in range(1, 6):
        for p in itertools.permutations([m, middle * u, -m]):
            yield "maximum cancellation", [(0, x, 1.0) for x in p]
    for w in [1e-6, 0.1, 0.3, 0.618, 12.005, 17.0, 1e6]:
        for b in [1.3e-6, 1e-4, 0.1, 1.0, 1e6]:
            for k in [1, 3, 4, 8]:
                yield "maximum weighted", [(0, m, w)] * k + [(1, m, b)] * k
    for w in [0.1, 1.3, 1e-6, 1e6]:
        for t in [2.0 * u, 17.0 * u, 99.0 * u, m]:
            yield "full probe capacity", [(0, t, w)] * 1024


def boundary():
    rng = random.Random(7726941)
    for band in (
        0,
        45,
        104,
        127,
        136,
        149,
        150,
        151,
        169,
        192,
        220,
        239,
        253,
        255,
        256,
        257,
        285,
        309,
        510,
        700,
        1000,
        1500,
        1940,
    ):
        for j in range(120):
            bottom = rng.randint(-992, 965 - band)
            top = bottom + band
            w1 = rng.choice([1e-6, 0.1, 1.0, 1.5, 1e6])
            w2 = rng.choice([0.9, 1.0, 1.3, 1e-4, 1e5])
            w3 = rng.choice([0.7, 1.05, 2.0])
            a = 2.0**top * rng.uniform(0.7, 1.4)
            b = 2.0**bottom * rng.uniform(0.7, 1.4)
            m = 2.0 ** ((top + bottom) // 2) * rng.uniform(-1.5, 1.5)
            items = [
                (0, a, w1),
                (0, -a, w1),
                (0, m, w2),
                (0, -m, w2),
                (0, b, w3),
                (1, 30.0, 0.0),
            ]
            if j % 4 == 0:
                items.append((0, -b, w3))
            if j % 7 == 0:
                items.extend([(1, -a, w1), (1, a, w1), (1, -b, w2)])
            rng.shuffle(items)
            yield "broad span" if band >= 256 else "boundary", items
    # Pairs that must cancel as exact weighted products despite rounding.
    for j in range(600):
        e = rng.randint(-722, 922)
        r = 2.0**e * rng.uniform(0.5, 1.25)
        a = rng.uniform(1.0, 1.95)
        w = rng.uniform(0.2, 0.7)
        vals = [
            (0, r, a),
            (0, -2 * r, a * 0.5),
            (0, r, w),
            (0, -r, w),
            (0, 2.0 ** (e - 223), 1.0),
        ]
        rng.shuffle(vals)
        yield "equal products", vals
    for shift in range(1, 201):
        vals = []
        for j in range(18):
            a = 2.0 ** rng.randint(-990, 970) * rng.uniform(0.25, 1.0)
            w = rng.choice([0.723, 0.2, 0.5, 2.0**-19, 2.0**19, 800000.0])
            vals.extend([(j % 3, a, w), (j % 3, -a, w)])
        for j in range(3):
            vals.append((j, (-1.0) ** j * (j + 1) * 2.0 ** (-shift), 1.0))
        rng.shuffle(vals)
        yield "interleaved", vals


def additional():
    """Additional prototype checks on mixed signs and very small groups."""
    rng = random.Random(4002062)
    u = math.ulp(0.0)
    for _ in range(1600):
        w = rng.choice([1e-6, 1.0, 0.1, 1e6, rng.uniform(0.1, 3.0)])
        g = rng.randint(2, 4)
        t = [
            (
                i,
                rng.choice([-1, 1]) * rng.randrange(0, 64) * u,
                rng.choice([w, w, 1.0, 0.25, 0.5, 1e-6, 1e6]),
            )
            for i in range(g)
            for _j in range(rng.randint(1, 6))
        ]
        yield "mixed tiny groups", t
    for _ in range(2400):
        a = []
        for i in range(rng.randint(1, 4)):
            w = rng.uniform(1e-6, 1e6)
            x = 2.0 ** rng.randint(-1074, 1023) * rng.uniform(-1.0, 1.0)
            v = 2.0 ** rng.randint(-1074, 1023) * rng.uniform(-1.0, 1.0)
            a.extend([(i, v, w), (i, -v, w), (i, x, rng.uniform(1e-6, 1e6))])
        rng.shuffle(a)
        yield "both edges", a
    for _ in range(10000):
        a = []
        for i in range(rng.randint(2, 4)):
            w = rng.choice([1.0, 2.0, 0.5, 0.25])
            m = rng.choice([1, 2])
            for j in range(m):
                a.append((i, rng.choice([-1, 1]) * rng.randrange(0, 24) * u, w))
        yield "binary weights", a


def encode(cases):
    stream = bytearray()
    for _, points in cases:
        stream.extend(struct.pack("<d", len(points)))
        for row in points:
            stream.extend(struct.pack("<ddd", *row))
    return bytes(stream)


def measure(binary, layout, data, count):
    out = subprocess.check_output([binary], input=data)
    if len(out) != struct.calcsize(layout) * count:
        raise ValueError(f"Unexpected output length from {binary}")
    return list(struct.iter_unpack(layout, out))


def misses(value, ref):
    return (not math.isfinite(value)) or abs(value - ref) > 1e-13 * abs(ref)


def compare(binary, upstream, cases):
    stream = encode(cases)
    print(f"\n{len(cases):,} cases · SHA-256 {hashlib.sha256(stream).hexdigest()}")
    test = measure(binary, "<ddd", stream, len(cases))
    api = measure(upstream, "<d", stream, len(cases)) if upstream else None
    counts = defaultdict(lambda: [0] * 5)
    bad = 0
    for i, (kind, points) in enumerate(cases):
        ref = exact(points)
        full, small, promoted = test[i]
        if not math.isfinite(ref) or promoted not in range(5):
            raise ValueError(f"Invalid result at case {i}")
        row = counts[kind]
        row[0] += 1
        row[1] += misses(api[i][0], ref) if api else 0
        row[2] += misses(full, ref)
        row[3] += misses(small, ref)
        row[4] += promoted > 0
        if misses(full, ref) or misses(small, ref):
            if bad < 3:
                print(f"Case {i} ({kind}) expected {ref}, got {full}, {small}")
            bad += 1
    print(
        f"{'Family':<23} {'Cases':>6} {'API':>6} {'Full':>6} {'Window':>6} {'Widened':>8}"
    )
    totals = list(map(sum, zip(*counts.values())))
    for kind, (n, actual, wide, short, boxed) in [*counts.items(), ("All", totals)]:
        print(
            f"{kind:<23} {n:6d} {actual if api else '—':>6} {wide:6d} {short:6d} {boxed:8d}"
        )
    return bad


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--upstream",
        type=Path,
        help="Trusted local API probe compiled from upstream.rs",
    )
    args = parser.parse_args()
    upstream = args.upstream.resolve(strict=True) if args.upstream else None
    with tempfile.TemporaryDirectory() as tmp:
        binary = Path(tmp) / "probe"
        tests = Path(tmp) / "tests"
        cmd = ["rustc", "--edition", "2024", "-D", "warnings", HERE / "probe.rs"]
        subprocess.run([*cmd, "--test", "-o", tests], check=True)
        subprocess.run([tests], check=True)
        subprocess.run([*cmd, "-O", "-o", binary], check=True)
        print(
            "API, Full and Window count misses. Widened counts cases with at least one promoted group."
        )
        bad = 0
        for generate_cases, expected in [
            (generate, 8484),
            (boundary, 3560),
            (smallest, 5201),
            (extremes, 186),
            (additional, 14000),
        ]:
            cases = list(generate_cases())
            if len(cases) != expected:
                raise ValueError("Unexpected case count")
            bad += compare(
                binary,
                None if generate_cases in (extremes, additional) else upstream,
                cases,
            )
        if bad:
            raise SystemExit(
                f"{bad} cases missed tolerance in the standalone experiment."
            )


if __name__ == "__main__":
    main()
