//! Small in-memory reference for the linked grouping proposal in TabRivet #15.
//! Only explicit nonempty keys can form links. Columns have separate namespaces.
use std::collections::BTreeMap;
type Key<'a> = (usize, &'a str);

#[derive(Default)]
struct Sets {
    parent: Vec<usize>,
    size: Vec<usize>,
}
impl Sets {
    fn add(&mut self) -> usize {
        let i = self.parent.len();
        self.parent.push(i);
        self.size.push(1);
        i
    }
    fn root(&mut self, mut i: usize) -> usize {
        while i != self.parent[i] {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }
    fn join(&mut self, a: usize, b: usize) {
        let (mut i, mut j) = (self.root(a), self.root(b));
        if i == j {
            return;
        }
        if self.size[i] < self.size[j] {
            std::mem::swap(&mut i, &mut j);
        }
        self.parent[j] = i;
        self.size[i] += self.size[j];
    }
}

/// Assign a deterministic dense key to each connected component. The caller
/// can feed counts of these keys to GroupFolds. Omitted cells do not link rows.
pub fn components<const N: usize>(
    rows: &[[Option<&str>; N]],
    folds: usize,
    key_limit: usize,
) -> Result<Vec<usize>, &'static str> {
    if folds < 2 {
        return Err("invalid fold count");
    }
    let mut sets = Sets::default();
    let mut index: BTreeMap<Key, usize> = BTreeMap::new();
    let mut anchors = Vec::with_capacity(rows.len());
    for row in rows {
        let mut a = None;
        for (col, cell) in row.iter().enumerate() {
            let Some(s) = cell else { continue };
            if s.is_empty() || s.trim() != *s {
                return Err("untrimmed or empty key");
            }
            if index.len() == key_limit && !index.contains_key(&(col, s)) {
                return Err("key limit exceeded");
            }
            let id = *index.entry((col, s)).or_insert_with(|| sets.add());
            if let Some(prev) = a {
                sets.join(prev, id)
            } else {
                a = Some(id)
            }
        }
        anchors.push(a.ok_or("row lacks every key")?);
    }
    // BTreeMap traversal orders components by their smallest (column, value).
    // Representatives selected by union order never escape into the result.
    let mut canonical = BTreeMap::new();
    for id in index.values() {
        let next = canonical.len();
        canonical.entry(sets.root(*id)).or_insert(next);
    }
    if canonical.len() < folds {
        return Err("fewer components than folds");
    }
    Ok(anchors
        .into_iter()
        .map(|a| canonical[&sets.root(a)])
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_are_transitive_and_ignore_row_order() {
        let mut rows = [
            [Some("a"), Some("x")],
            [Some("b"), Some("x")],
            [Some("b"), Some("y")],
            [Some("z"), Some("a")],
            [Some("z"), Some("a")],
        ];
        // "a" in the other column belongs to a separate namespace.
        let first = components(&rows, 2, 6).unwrap();
        assert_eq!(first, [0, 0, 0, 1, 1]);
        rows.reverse();
        let mut second = components(&rows, 2, 6).unwrap();
        second.reverse();
        assert_eq!(first, second);
        assert_eq!(components(&rows, 3, 6), Err("fewer components than folds"));
    }
    #[test]
    fn missing_secondary_values_never_link_rows() {
        let rows = [[Some("a"), None], [Some("b"), None], [Some("a"), Some("z")]];
        assert_eq!(components(&rows, 2, 3).unwrap(), [0, 1, 0]);
        assert_eq!(components(&rows, 2, 2), Err("key limit exceeded"));
        assert_eq!(components(&[[None]], 2, 3), Err("row lacks every key"));
        for key in ["", " a", "x "] {
            assert_eq!(
                components(&[[Some(key)]], 2, 3),
                Err("untrimmed or empty key")
            );
        }
    }
    #[test]
    fn the_four_site_example_recovers_the_supplied_partition() {
        let names = ["0", "1", "2", "3", "4", "5", "6", "7"];
        let rows: Vec<_> = (0..16)
            .map(|i| [Some(names[i / 2]), Some(names[2 * (i / 4) + i % 2])])
            .collect();
        let result = components(&rows, 4, 16).unwrap();
        for i in 0..16 {
            assert_eq!(result[i], i / 4);
        }
    }
    #[test]
    fn exhaustive_small_graphs_match_pairwise_transitive_closure() {
        // Each row has a required primary key, and an optional secondary key.
        // There are 6^4 graphs with ordered rows, including repeated rows.
        for mut code in 0..6usize.pow(4) {
            let rows: [_; 4] = std::array::from_fn(|_| {
                let n = code % 6;
                code /= 6;
                [Some(["a", "b"][n % 2]), [None, Some("a"), Some("b")][n / 2]]
            });
            let mut seen: [[bool; 4]; 4] = std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    (0..2).any(|c| rows[i][c].is_some() && rows[i][c] == rows[j][c])
                })
            });
            for k in 0..4 {
                for i in 0..4 {
                    for j in 0..4 {
                        seen[i][j] |= seen[i][k] && seen[k][j];
                    }
                }
            }
            let result = components(&rows, 2, 4);
            if seen[0].iter().all(|&b| b) {
                assert_eq!(result, Err("fewer components than folds"));
                continue;
            }
            let x = result.unwrap();
            for i in 0..4 {
                for j in 0..4 {
                    assert_eq!(seen[i][j], x[i] == x[j]);
                }
            }
        }
    }
}
