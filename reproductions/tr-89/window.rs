// A sliding exact window for common ranges. Storage is little-endian magnitude
// in units of 2^(offset - 1146). Only the large dynamic ranges need a box.
enum FirstMoment {
    Inline {
        magnitude: [u64; 4],
        offset: u16,
        negative: bool,
    },
    Wide(Box<SignedMass>),
}
impl Default for FirstMoment {
    fn default() -> Self {
        Self::Inline {
            magnitude: [0; 4],
            offset: 0,
            negative: false,
        }
    }
}
impl FirstMoment {
    fn shift(a: [u64; 4], bits: usize) -> Option<[u64; 4]> {
        if bits == 0 || a == [0; 4] {
            return Some(a);
        }
        if bits >= 256 {
            return None;
        }
        let (d, r) = (bits / 64, bits % 64);
        let mut v = [0; 4];
        for (i, word) in a.into_iter().enumerate() {
            if word == 0 {
                continue;
            }
            if i + d >= 4 {
                return None;
            }
            v[i + d] |= word << r;
            if r != 0 {
                let hi = word >> (64 - r);
                if hi != 0 {
                    if i + d + 1 >= 4 {
                        return None;
                    }
                    v[i + d + 1] |= hi;
                }
            }
        }
        Some(v)
    }
    fn join(
        a: [u64; 4],
        a_base: usize,
        a_neg: bool,
        b: u128,
        b_base: usize,
        b_neg: bool,
    ) -> Option<Self> {
        let base = if a == [0; 4] {
            b_base
        } else {
            a_base.min(b_base)
        };
        let mut lhs = if a == [0; 4] {
            a
        } else {
            Self::shift(a, a_base - base)?
        };
        let mut rhs = Self::shift([b as u64, (b >> 64) as u64, 0, 0], b_base - base)?;
        let sub = a_neg != b_neg;
        let mut negative = a_neg;
        if sub && lhs.iter().rev().cmp(rhs.iter().rev()).is_lt() {
            std::mem::swap(&mut lhs, &mut rhs);
            negative = b_neg;
        }
        let mut carry = false;
        for j in 0..4 {
            let (part, c1) = if sub {
                lhs[j].overflowing_sub(rhs[j])
            } else {
                lhs[j].overflowing_add(rhs[j])
            };
            let (sum, c2) = if sub {
                part.overflowing_sub(carry as u64)
            } else {
                part.overflowing_add(carry as u64)
            };
            lhs[j] = sum;
            carry = c1 || c2;
        }
        if carry {
            return None;
        }
        Some(Self::Inline {
            magnitude: lhs,
            offset: base as u16,
            negative,
        })
    }
    fn add_product(&mut self, x: f64, w: f64) {
        if x == 0. {
            return;
        }
        match self {
            Self::Wide(total) => total.add_product(x, w),
            &mut Self::Inline {
                magnitude,
                offset,
                negative,
            } => {
                let (a, ea) = SignedMass::unpack(x);
                let (b, eb) = SignedMass::unpack(w);
                let term = (a as u128) * (b as u128);
                let start = (ea + eb + 1146) as usize;
                let base = usize::from(offset);
                if let Some(next) =
                    Self::join(magnitude, base, negative, term, start, x.is_sign_negative())
                {
                    *self = next;
                    return;
                }
                // Commit only after all old words have been translated.
                let mut total = Box::<SignedMass>::default();
                let (j, r) = (base / 64, base % 64);
                for (i, val) in magnitude.into_iter().enumerate() {
                    total.word(i + j, val << r, negative);
                    if r > 0 {
                        total.word(i + j + 1, val >> (64 - r), negative);
                    }
                }
                total.add_product(x, w);
                *self = Self::Wide(total);
            }
        }
    }
    fn mean_abs(&self, mass: u128, extra: usize) -> f64 {
        match self {
            Self::Wide(a) => a.mean_abs(mass, extra),
            Self::Inline {
                magnitude, offset, ..
            } => quotient(magnitude, usize::from(*offset) + extra, mass),
        }
    }
}
