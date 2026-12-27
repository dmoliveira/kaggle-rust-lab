use sklearn_rust::model_selection::panel::{History, PanelRow, Window, panel_folds};
use std::collections::BTreeMap;

fn main() {
    // The fourth reading sorts before the third. Some instruments share times.
    let readings = [
        (111, 1, 0, 100.0),
        (222, 1, 1, 80.0),
        (333, 2, 4, 8.0),
        (444, 2, 2, 0.0),
        (555, 3, 2, 20.0),
        (666, 3, 3, 12.0),
    ];
    let rows = readings.map(|(id, group, time, _)| PanelRow {
        id,
        group,
        time,
        label_time: (time < 2).then_some(time),
    });
    let windows = [Window {
        start: 2,
        end: 5,
        groups: &[2, 3],
    }];
    let folds = panel_folds(&rows, &windows, History::Unseen).unwrap();
    let split = &folds[0].split;
    assert_eq!(split.train, [0, 1]);
    assert_eq!(split.test, [2, 3, 4, 5]);
    let mut naive = [0.0; 6];
    naive[0] = readings[0].3;
    for i in 1..6 {
        naive[i] = 0.5 * naive[i - 1] + 0.5 * readings[i].3;
    }
    let mut order = split.test.clone();
    order.sort_by_key(|&i| (rows[i].group, rows[i].time));
    let mut causal = [0.0; 6];
    let mut state: BTreeMap<usize, (i64, f64)> = BTreeMap::new();
    for i in order {
        let (id, group, time, x) = readings[i];
        let y = if let Some(&(previous, value)) = state.get(&group) {
            let dt = i32::try_from(time - previous).unwrap();
            assert!(dt > 0);
            let decay = 0.5_f64.powi(dt);
            value * decay + x * (1. - decay)
        } else {
            x
        };
        assert_eq!(rows[i].id, id);
        state.insert(group, (time, y));
        causal[i] = y;
    }
    assert_eq!(&causal[2..], &[6., 0., 20., 16.]);
    for &i in &split.test {
        println!(
            "id={} t={} global={:.3} grouped={:.3}",
            rows[i].id, rows[i].time, naive[i], causal[i]
        );
    }
}
