// Synthetic reference for fixed forecasts with a common positive denominator.
// Each element is a whole site's baseline loss sum minus its candidate loss sum.
#[derive(Debug, PartialEq, Eq)]
struct Omissions {
    erase_lead: Option<usize>,
    reverse: Option<usize>,
}

fn omissions(gains: &[i64]) -> Option<Omissions> {
    if gains.is_empty() {
        return None;
    }
    let mut order = gains.to_vec();
    order.sort_unstable_by(|a, b| b.cmp(a));
    let mut remaining: i128 = gains.iter().copied().map(i128::from).sum();
    let mut result = Omissions {
        erase_lead: None,
        reverse: None,
    };
    // Check the current nonempty remainder before removing the next site.
    // Dropping the k largest gains minimizes the remaining sum for that k.
    for (k, gain) in order.into_iter().enumerate() {
        if remaining <= 0 {
            result.erase_lead.get_or_insert(k);
        }
        if remaining < 0 {
            result.reverse = Some(k);
            break;
        }
        remaining -= i128::from(gain);
    }
    Some(result)
}

fn main() {
    let gains = [7, 4, 3, -3, -4];
    let result = omissions(&gains).unwrap();
    println!("Sites to erase the lead: {:?}", result.erase_lead);
    println!("Sites to reverse the result: {:?}", result.reverse);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute(xs: &[i64], strict: bool) -> Option<usize> {
        (1usize..(1 << xs.len()))
            .filter_map(|mask| {
                let sum: i128 = xs
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, &x)| i128::from(x))
                    .sum();
                (sum < 0 || (!strict && sum == 0)).then_some(xs.len() - mask.count_ones() as usize)
            })
            .min()
    }

    #[test]
    fn matches_every_nonempty_remainder() {
        for n in 1..=6 {
            for mut code in 0..5usize.pow(n) {
                let v = (0..n)
                    .map(|_| {
                        let x = (code % 5) as i64 - 2;
                        code /= 5;
                        x
                    })
                    .collect::<Vec<_>>();
                assert_eq!(
                    omissions(&v),
                    Some(Omissions {
                        erase_lead: brute(&v, false),
                        reverse: brute(&v, true)
                    }),
                    "{v:?}"
                );
            }
        }
    }

    #[test]
    fn ties_and_boundary_cases() {
        assert_eq!(omissions(&[]), None);
        for (v, erase_lead, reverse) in [
            (vec![7, 4, 3, -3, -4], Some(1), Some(2)),
            (vec![8], None, None),
            (vec![0, 0], Some(0), None),
            (vec![1, -2], Some(0), Some(0)),
            (vec![i64::MAX, i64::MAX, -1], Some(2), Some(2)),
        ] {
            assert_eq!(
                omissions(&v),
                Some(Omissions {
                    erase_lead,
                    reverse
                })
            );
        }
    }
}
