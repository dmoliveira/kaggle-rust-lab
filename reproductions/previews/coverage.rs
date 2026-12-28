//! Compare the public blend function against a direct allocation of probability mass.
use tabrivet::ReferenceSupport;

fn main() {
    let p = [0.2, 0.3, 0.5];
    let votes = [2, 1, 0];
    for (last, target) in [(1, [0.28, 0.22, 0.5]), (2, [0.48, 0.32, 0.2])] {
        let index = ReferenceSupport::new(3, &[0, 0, 1, last]).unwrap();
        let result = index.blend(&p, &votes, 0.6).unwrap();
        for (v, t) in result.iter().zip(target) {
            assert!((v - t).abs() < 1e-12);
        }
    }
    let mut count = 0;
    // Every nonempty subset of three classes and every valid distribution of up to 3 votes per class.
    for mask in 1..8 {
        let labels: Vec<u8> = (0..3).filter(|i| mask & (1 << i) != 0).collect();
        let index = ReferenceSupport::new(3, &labels).unwrap();
        assert_eq!(index.represented(), labels.len());
        for p in [p, [0., 0., 1.], [0.95, 0.05, 0.]] {
            let mass = labels.iter().map(|&i| p[i as usize]).sum::<f64>();
            for code in 0..64 {
                let v = [code / 16, code / 4 % 4, code % 4];
                let total = v.iter().sum::<u32>();
                for w in [0., 0.25, 0.6, 1.] {
                    let check = index.blend(&p, &v, w);
                    if (0..3).any(|i| v[i] > 0 && !labels.contains(&(i as u8))) {
                        assert!(check.is_err());
                        continue;
                    }
                    let q = check.unwrap();
                    assert!((q.iter().sum::<f64>() - 1.).abs() < 1e-12);
                    for j in 0..3 {
                        if total == 0 || !labels.contains(&(j as u8)) {
                            assert_eq!(p[j], q[j]);
                        } else {
                            let local = mass * v[j] as f64 / total as f64;
                            assert!((q[j] - (p[j] + w * (local - p[j]))).abs() < 1e-12);
                        }
                    }
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 1488);
    println!(
        "Neighbor coverage. C stays at 0.50 without a reference and falls to 0.20 when represented. {count} valid blends."
    );
}
