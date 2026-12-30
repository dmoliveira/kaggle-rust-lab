//! Optional probe of the public TabRivet API using the same generated stream.
use std::io::{self, Read, Write};
use tabrivet::GroupedRegressionScores;
fn main() -> anyhow::Result<()> {
    let mut raw = Vec::new();
    io::stdin()
        .take(32 * 1024 * 1024 + 1)
        .read_to_end(&mut raw)?;
    assert!(raw.len() <= 32 * 1024 * 1024 && raw.len() % 8 == 0);
    let mut input = raw
        .chunks_exact(8)
        .map(|b| f64::from_le_bytes(b.try_into().unwrap()));
    let mut out = io::BufWriter::new(io::stdout().lock());
    while let Some(n) = input.next() {
        assert!((1.0..=1024.0).contains(&n) && n.fract() == 0.);
        let mut score = GroupedRegressionScores::new(4)?;
        for _ in 0..n as usize {
            let g = input.next().expect("group");
            let value = input.next().expect("residual");
            let weight = input.next().expect("weight");
            assert!((0.0..=3.0).contains(&g) && g.fract() == 0.);
            score.push(g as u8, 0., value, weight)?;
        }
        out.write_all(&score.finish()?.bias_rms.to_le_bytes())?;
    }
    out.flush()?;
    Ok(())
}
