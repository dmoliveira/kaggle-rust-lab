// Fully synthetic. No files, network, trained weights, or randomness.
use tabrivet::{config::Training, ClassificationScores, Task};

fn main() {
    let plan = Training { epochs: 2, patience: 1, ..Default::default() };
    let mut losses = [0.0; 2];
    let mut errors = [0.0; 2];
    let labels = [0, 0, 1, 1];
    for (i, ps) in [[0.45, 0.46, 0.54, 0.55], [0.01, 0.55, 0.45, 0.99]].into_iter().enumerate() {
        let mut acc = ClassificationScores::new(2).unwrap();
        for (y, p) in labels.into_iter().zip(ps) {
            acc.push_probabilities_f64(y, &[1.0 - p, p]).unwrap();
        }
        let r = acc.finish().unwrap();
        losses[i] = r.metrics.score();
        let auc = r.roc_auc.unwrap();
        errors[i] = 1.0 - auc;
        println!("epoch={} loss={:.9} auc={:.2}", i+1, losses[i], auc);
    }
    let loss_pick = plan.preview_stopping(losses).unwrap();
    let rank_pick = plan.preview_stopping(errors).unwrap();
    println!("{} selects {} | 1-AUC selects {}", Task::Binary.selection_metric(),
             loss_pick.best_epoch, rank_pick.best_epoch);
    assert_eq!((loss_pick.best_epoch, rank_pick.best_epoch), (2, 1));
    assert_eq!(errors, [0.0, 0.25]);
}
