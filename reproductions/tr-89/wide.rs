// Synthetic diagnostic experiment. Each finite f64 is an integer mantissa
// times 2^e, with e >= -1074. For weights in [1e-6,1e6], e >= -72.
// Exact products align at 2^-1146. Before overflow rejection, < 2^64 terms
// of magnitude < 2^1044 still fit in a signed 2304-bit accumulator.
#[derive(Clone, Copy)]
struct SignedMass([u64; 36]);
impl Default for SignedMass {
    fn default() -> Self {
        Self([0; 36])
    }
}
impl SignedMass {
    fn unpack(x: f64) -> (u64, i32) {
        let raw = x.to_bits();
        let e = ((raw >> 52) & 2047) as i32;
        let bits = raw & ((1u64 << 52) - 1);
        if e == 0 {
            (bits, -1074)
        } else {
            (bits | (1u64 << 52), e - 1075)
        }
    }
    fn word(&mut self, start: usize, mut value: u64, subtract: bool) {
        if value == 0 {
            return;
        }
        for x in &mut self.0[start..] {
            let (new, carry) = if subtract {
                x.overflowing_sub(value)
            } else {
                x.overflowing_add(value)
            };
            *x = new;
            if !carry {
                return;
            }
            value = 1;
        }
    }
    fn add_product(&mut self, x: f64, w: f64) {
        debug_assert!(x.is_finite() && (1e-6..=1e6).contains(&w));
        if x == 0. {
            return;
        }
        let (a, ea) = Self::unpack(x);
        let (b, eb) = Self::unpack(w);
        let product = u128::from(a) * u128::from(b);
        let k = (ea + eb + 1146) as usize;
        let (lo, hi) = (product as u64, (product >> 64) as u64);
        let (base, offset) = (k / 64, k % 64);
        let negative = x.is_sign_negative();
        self.word(base, lo << offset, negative);
        if offset == 0 {
            self.word(base + 1, hi, negative);
        } else {
            self.word(base + 1, (hi << offset) | (lo >> (64 - offset)), negative);
            self.word(base + 2, hi >> (64 - offset), negative);
        }
    }
    // Take the magnitude only after the last cancellation.
    fn mean_abs(mut self, mass: u128, extra: usize) -> f64 {
        if self.0[35] >> 63 != 0 {
            for x in &mut self.0 {
                *x = !*x;
            }
            self.word(0, 1, false);
        }
        quotient(&self.0, extra, mass)
    }
}

// In this bounded probe, mass = Σw · 2^72 < 2^102 (at most 1024 weights).
// Its division remainder always fits in u128, even after the one-bit shift.
// The numerator is in units of 2^-1146. Dividing the integers therefore
// gives a count of the smallest binary64 unit, 2^-1074.
fn quotient(words: &[u64], offset: usize, mass: u128) -> f64 {
    assert!(mass > 0 && mass < (1u128 << 102));
    let Some(top) = words.iter().rposition(|&w| w != 0) else {
        return 0.;
    };
    let end = offset + 64 * top + (64 - words[top].leading_zeros() as usize);
    let mut remainder = 0u128;
    let mut q = 0u64;
    for bit in (0..end).rev() {
        let source = bit.checked_sub(offset);
        let next = source.map_or(0, |i| (words[i / 64] >> (i % 64)) & 1);
        remainder = (remainder << 1) | u128::from(next);
        q <<= 1;
        if remainder >= mass {
            q += 1;
            remainder -= mass;
        }
        // We now have the leading 53 significant bits and a rounding bit.
        // Any following 1, including a nonzero remainder, breaks a tie.
        if q >= 1 << 53 {
            let low = source.is_some_and(|i| {
                words[..i / 64].iter().any(|&w| w != 0)
                    || (words[i / 64] & ((1u64 << (i % 64)) - 1)) != 0
            });
            let up = q & 1 != 0 && (remainder != 0 || low || q & 2 != 0);
            let mantissa = (q >> 1) + u64::from(up);
            // The leading 1 contributes the first exponent unit. An extra
            // carry in the significand increments the exponent naturally.
            return f64::from_bits((((bit + 1) as u64) << 52) + mantissa);
        }
    }
    // Subnormals and the first normal bin have a spacing of one unit.
    let twice = remainder << 1;
    let up = twice > mass || (twice == mass && q & 1 != 0);
    f64::from_bits(q + u64::from(up))
}
