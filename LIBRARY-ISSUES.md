# Library changes from the competition lab

GitHub snapshot · 2027-01-01 23:19 UTC

We count only issues we filed in the two library repositories during the Kaggle experiments. Each completed issue links to a merged pull request that references it. One pull request can resolve several issues. Merge counts describe changes to the default branch. A release, a successful reproduction and a higher competition score each need separate evidence.

| Library | Filed | Merged | Open | Pull requests |
|---|---:|---:|---:|---:|
| TabRivet | 51 | 26 | 25 | 15 |
| Scikit-learn in Rust | 69 | 65 | 4 | 52 |
| All | 120 | 91 | 29 | 67 |

## Open experiments

| Issue | Test case | What it would check |
|---|---|---|
| [Scikit-learn in Rust #1120](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1120) | Measure ranking over short time spans | Count only pairs less than a given number of days apart and check the results across every possible block start. |
| [Scikit-learn in Rust #1118](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1118) | Check calibration for repeated observations | Recover a known slope and intercept, then check how uncertainty changes when repeated measurements belong to the same participant. |
| [TabRivet #95](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/95) | Compare forecasts at a different group mix | Pool losses under specified group weights, flag missing groups and check the winner against repeated rows. |
| [Scikit-learn in Rust #1117](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1117) | Stress-test group weights | Find the lowest and highest paired mean when some groups can count up to twice as much as others. |
| [Scikit-learn in Rust #1116](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1116) | Correct a frozen classifier | Fit a logistic correction with known baseline log odds. Verify probabilities against a six-row example. |
| [TabRivet #94](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/94) | Measure error by coverage | Keep tied uncertainty scores together and report MAE and RMSE as coverage rises. |
| [TabRivet #93](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/93) | Compare classifiers by participant | Count every possible whole-group swap for two predictions on the same observations. Show when row and participant averages disagree. |
| [TabRivet #92](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/92) | Keep predictions consistent across views | Use the repeated views of each record during Ridge fitting. Check sparse predictions against an independent dense calculation. |
| [TabRivet #91](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/91) | Exclude every row for an entity | Compute the category mean, support and prior with the same entity removed. Changing all its labels must leave its own training features unchanged. |
| [TabRivet #90](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/90) | Explain fixed regression blends | Measure prediction disagreement and the change in RMSE when each member is omitted. |
| [TabRivet #89](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/89) | Preserve small group biases | Three large and small residuals gave two different bias values when reordered. |
| [TabRivet #88](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/88) | Detect unfamiliar combinations of gaps | Flag new patterns of missing inputs even when each column looks familiar. |
| [TabRivet #87](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/87) | Show distance to a fitted logit cutoff | Return the raw score with a thresholded decision. Saturated probabilities can hide which side of the cutoff a score was on, or how close it was. |
| [TabRivet #86](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/86) | Track intermittent measurements | Count valid readings while keeping missing readings in the time window. Track elapsed ticks since the last observed value separately from a break in the timeline. |
| [TabRivet #85](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/85) | Keep terms exactly as supplied | Fit, restore and apply a bounded binary vocabulary to rows of literal strings. Retain one phrase as one term and count each term once per document. |
| [TabRivet #84](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/84) | Track macro F1 during training | Keep the epoch with the best mean class F1 and retain validation history to compare against log loss. |
| [TabRivet #83](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/83) | Keep one weight per event | Build connected groups from a separate table of links while counting each original observation once. Retain events with no links. |
| [TabRivet #82](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/82) | Render an ordinal probability formula | Protect the subscript from rustdoc link parsing and rerun the strict documentation check. |
| [TabRivet #80](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/80) | Restore fitted column weights | Keep the full document count and selected frequencies so a fresh inference process reproduces the same sparse feature values. |
| [TabRivet #79](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/79) | Separate familiar and new cases | For each chronological test window, check whether a case or its parent appeared during fitting or checkpoint selection. |
| [TabRivet #77](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/77) | Pool uneven groups | Reduce each block of measurements to its minimum, mean, maximum and count. Keep empty blocks distinct from observed zeros and check memory limits before allocation. |
| [TabRivet #76](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/76) | An optional second forecast | Fit a weight on independent calibration data. Keep the main prediction when the other forecast is unavailable. |
| [TabRivet #75](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/75) | Model choice for new queries | Use only the model that excluded a familiar group, with votes from every model for a genuinely new group. |
| [TabRivet #74](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/74) | Separate unfamiliar teams | Keep whole cases together and drop cases involving both groups when testing on a chosen set of people. |
| [TabRivet #72](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/72) | Fixed probability blends | Remove each member in turn and compare ranking, Brier score and log loss at the original weights after renormalization. |
| [TabRivet #69](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/69) | Simulator comparisons | Check whether removing one building in one climate changes the result, even with unequal weights. |
| [TabRivet #67](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/67) | Employee Attrition | Separate pairs that share a fitted model from pairs scored in different folds. |
| [TabRivet #68](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/68) | Choosing a small set of methods | Compare the actual cost of the best options tried under an equal budget. |
| [TabRivet #57](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/57) | Time to an event | Create valid ranking pairs when the end of observation precedes the event. |

## TabRivet

| Issue | Change | Result |
|---|---|---|
| [#11](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/11) | Allow binary checkpoints and patience to use validation ROC AUC | [Merged in #21](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/21) |
| [#12](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/12) | Offer class-aware group folds and flag undefined validation AUC before training | [Merged in #21](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/21) |
| [#13](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/13) | Expose signed, weighted Pearson correlation alongside regression evaluation | [Merged in #21](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/21) |
| [#14](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/14) | Support a persisted log1p target transform and return regression predictions in their original units | [Merged in #21](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/21) |
| [#15](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/15) | Audit linked grouping columns and keep connected records in the same fold | [Merged in #21](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/21) |
| [#16](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/16) | Add opt-in per-class one-vs-rest ranking to multiclass reports | [Merged in #21](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/21) |
| [#17](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/17) | Show the calibration of class 1 probabilities alongside winning confidence | [Merged in #21](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/21) |
| [#18](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/18) | Let describe_csv flag new combinations of otherwise familiar categories | [Merged in #21](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/21) |
| [#19](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/19) | Support a row-specific known offset for point regression at fit, scoring and prediction time | [Merged in #21](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/21) |
| [#20](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/20) | Separate persistent group bias from within-group variation in weighted regression reports | [Merged in #21](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/21) |
| [#23](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/23) | Add opt-in class balancing to grouped binary folds after coverage is guaranteed | [Merged in #27](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/27) |
| [#24](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/24) | Add a shared model with multiple binary outputs and masks for missing labels | [Merged in #27](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/27) |
| [#25](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/25) | Add a positive-unlabeled risk primitive with a single clipping decision across worker shards | [Merged in #27](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/27) |
| [#26](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/26) | Offer a neighbor vote that preserves probability for classes missing from a local reference | [Merged in #28](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/28) |
| [#31](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/31) | Plan nested group folds and audit which labels can affect exported predictions | [Merged in #33](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/33) |
| [#34](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/34) | Support ordered binary thresholds with valid class probabilities on uneven scales | [Merged in #36](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/36) |
| [#38](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/38) | Align repeated out-of-fold predictions across recipes and report one change per item | [Merged in #40](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/40) |
| [#42](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/42) | Select a multi-binary checkpoint by RMSE of the decoded ordinal mean | [Merged in #45](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/45) |
| [#47](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/47) | Explain the training vocabulary budget before fitting or selecting a categorical encoding | [Merged in #49](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/49) |
| [#54](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/54) | Allow the matrix classifier to keep the checkpoint with the best balanced accuracy | [Merged in #63](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/63) |
| [#56](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/56) | Support optional weighted binary average precision without repeating rows | [Merged in #64](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/64) |
| [#57](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/57) | Construct comparable ranking pairs from right-censored times without copying feature rows | Open |
| [#59](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/59) | Add robust column centering for complete groups in DenseMatrix | [Merged in #71](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/71) |
| [#60](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/60) | Provide gap-aware sliding windows across chunks of ordered events | [Merged in #73](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/73) |
| [#61](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/61) | Fit a bounded column filter and frequency weights on existing CSR count matrices | [Merged in #78](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/78) |
| [#62](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/62) | Add a two-way holdout plan for testing two unseen groups on sparse tables | [Merged in #81](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/81) |
| [#65](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/65) | Let linked CSV folds treat several ID columns as the same kind of entity | [Merged in #70](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/pull/70) |
| [#67](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/67) | Audit binary out-of-fold ROC AUC across two aligned exports and identify fold offset reversals | Open |
| [#68](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/68) | Evaluate a ranked shortlist on the realized cost column of each grouped CSV query | Open |
| [#69](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/69) | Compare two weighted regression streams and count reversals when a whole group is omitted | Open |
| [#72](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/72) | Show what each member contributes to a fixed blend of binary probability exports | Open |
| [#74](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/74) | Add a whole-case holdout that drops mixed memberships for a predefined set of people | Open |
| [#75](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/75) | Let a grouped ensemble use only the models that excluded each query group | Open |
| [#76](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/76) | Fit a bounded weight for an optional second regression forecast on held-out data | Open |
| [#77](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/77) | Reduce variable-length groups of DenseMatrix rows to one bounded feature row per case | Open |
| [#79](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/79) | Report which test entities and cases appeared in fitting or checkpoint selection for each time window | Open |
| [#80](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/80) | Restore a fitted CSR frequency filter from validated training statistics | Open |
| [#82](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/82) | Fix the broken rustdoc link in the ordinal probability expression | Open |
| [#83](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/83) | Balance linked folds by original observations when associations come from a separate table | Open |
| [#84](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/84) | Select the best multiclass matrix checkpoint by macro F1 | Open |
| [#85](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/85) | Fit and restore a bounded binary vocabulary from caller-supplied tokens | Open |
| [#86](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/86) | Summarize intermittent readings in rolling windows without rescanning every tick | Open |
| [#87](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/87) | Expose the raw logit and signed distance for a thresholded binary prediction | Open |
| [#88](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/88) | Count new combinations of missing inputs in a comparison CSV | Open |
| [#89](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/89) | GroupedRegressionScores can lose a nonzero bias in four of six row orders | Open |
| [#90](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/90) | Explain fixed regression blends with squared-error decomposition and member omission | Open |
| [#91](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/91) | Encode binary category means with the entire entity excluded from both support and prior | Open |
| [#92](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/92) | Support a bounded-memory disagreement penalty for repeated views in matrix Ridge | Open |
| [#93](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/93) | Compare grouped classification accuracy with exact paired swaps for small group counts | Open |
| [#94](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/94) | Report regression error by retained coverage with tied uncertainty scores kept together | Open |
| [#95](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/95) | Compare paired regression forecasts at a caller-specified mix of groups | Open |

## Scikit-learn in Rust

| Issue | Change | Result |
|---|---|---|
| [#754](https://github.com/dmoliveira/scikit-learn-in-rust/issues/754) | Support ROC AUC validation and reusable best stages in histogram boosting | [Merged in #765](https://github.com/dmoliveira/scikit-learn-in-rust/pull/765) |
| [#755](https://github.com/dmoliveira/scikit-learn-in-rust/issues/755) | Add a native stratified group split for rare classes and report per-fold coverage | [Merged in #765](https://github.com/dmoliveira/scikit-learn-in-rust/pull/765) |
| [#756](https://github.com/dmoliveira/scikit-learn-in-rust/issues/756) | RegressionStats can report R² = 1 and RMSE = 0 for sign-reversed, nonconstant targets at tiny scales | [Merged in #764](https://github.com/dmoliveira/scikit-learn-in-rust/pull/764) |
| [#757](https://github.com/dmoliveira/scikit-learn-in-rust/issues/757) | Add native MSLE and RMSLE with explicit domain and weighted multi-output semantics | [Merged in #765](https://github.com/dmoliveira/scikit-learn-in-rust/pull/765) |
| [#758](https://github.com/dmoliveira/scikit-learn-in-rust/issues/758) | Let TunedThresholdClassifierCV select cutoffs by pooled row accuracy on unequal folds | [Merged in #765](https://github.com/dmoliveira/scikit-learn-in-rust/pull/765) |
| [#759](https://github.com/dmoliveira/scikit-learn-in-rust/issues/759) | Report within-group binary ROC AUC with pair counts and coverage in Rust | [Merged in #765](https://github.com/dmoliveira/scikit-learn-in-rust/pull/765) |
| [#760](https://github.com/dmoliveira/scikit-learn-in-rust/issues/760) | Compare two ROC AUCs after leaving out each group of related observations | [Merged in #765](https://github.com/dmoliveira/scikit-learn-in-rust/pull/765) |
| [#761](https://github.com/dmoliveira/scikit-learn-in-rust/issues/761) | TargetEncoder returns NaNs or a collapsed prior for finite small continuous targets | [Merged in #764](https://github.com/dmoliveira/scikit-learn-in-rust/pull/764) |
| [#762](https://github.com/dmoliveira/scikit-learn-in-rust/issues/762) | RidgeStats returns slope 1/3 instead of 1/2 when two exactly distinct inputs share a large origin | [Merged in #764](https://github.com/dmoliveira/scikit-learn-in-rust/pull/764) |
| [#763](https://github.com/dmoliveira/scikit-learn-in-rust/issues/763) | Add a group-aware time-decay transform that preserves row identity across panel folds | [Merged in #765](https://github.com/dmoliveira/scikit-learn-in-rust/pull/765) |
| [#766](https://github.com/dmoliveira/scikit-learn-in-rust/issues/766) | Support generalized ridge regression with a shared error term per group | [Merged in #773](https://github.com/dmoliveira/scikit-learn-in-rust/pull/773) |
| [#767](https://github.com/dmoliveira/scikit-learn-in-rust/issues/767) | Add a survival module for discrete-time risk sets and right-censored observations | [Merged in #773](https://github.com/dmoliveira/scikit-learn-in-rust/pull/773) |
| [#768](https://github.com/dmoliveira/scikit-learn-in-rust/issues/768) | Add a paired cluster bootstrap for ROC AUC differences at fixed predictions | [Merged in #773](https://github.com/dmoliveira/scikit-learn-in-rust/pull/773) |
| [#769](https://github.com/dmoliveira/scikit-learn-in-rust/issues/769) | Add cross-fitted positive-unlabeled ranking with group exclusion and per-row coverage | [Merged in #773](https://github.com/dmoliveira/scikit-learn-in-rust/pull/773) |
| [#770](https://github.com/dmoliveira/scikit-learn-in-rust/issues/770) | Add support and query splits that keep repeated items together across label masks | [Merged in #773](https://github.com/dmoliveira/scikit-learn-in-rust/pull/773) |
| [#774](https://github.com/dmoliveira/scikit-learn-in-rust/issues/774) | Accept group-disjoint folds when fitting native Rust stacking estimators | [Merged in #775](https://github.com/dmoliveira/scikit-learn-in-rust/pull/775) |
| [#776](https://github.com/dmoliveira/scikit-learn-in-rust/issues/776) | Resample whole items once for paired MAE and RMSE changes at fixed predictions | [Merged in #779](https://github.com/dmoliveira/scikit-learn-in-rust/pull/779) |
| [#778](https://github.com/dmoliveira/scikit-learn-in-rust/issues/778) | Add an exact shared sign-flip diagnostic for several paired candidates on the same items | [Merged in #781](https://github.com/dmoliveira/scikit-learn-in-rust/pull/781) |
| [#784](https://github.com/dmoliveira/scikit-learn-in-rust/issues/784) | Offer training-only conditional offsets for known groups in GroupedRidge | [Merged in #786](https://github.com/dmoliveira/scikit-learn-in-rust/pull/786) |
| [#789](https://github.com/dmoliveira/scikit-learn-in-rust/issues/789) | Speed up repeated paired ROC AUC draws when there are few groups | [Merged in #793](https://github.com/dmoliveira/scikit-learn-in-rust/pull/793) |
| [#797](https://github.com/dmoliveira/scikit-learn-in-rust/issues/797) | Add a paired cluster bootstrap for balanced accuracy with a fixed set of classes | [Merged in #800](https://github.com/dmoliveira/scikit-learn-in-rust/pull/800) |
| [#802](https://github.com/dmoliveira/scikit-learn-in-rust/issues/802) | Add paired whole-group resampling for binary average precision at fixed scores | [Merged in #806](https://github.com/dmoliveira/scikit-learn-in-rust/pull/806) |
| [#803](https://github.com/dmoliveira/scikit-learn-in-rust/issues/803) | Report Harrell’s concordance within strata, including tied times and pair counts | [Merged in #805](https://github.com/dmoliveira/scikit-learn-in-rust/pull/805) |
| [#810](https://github.com/dmoliveira/scikit-learn-in-rust/issues/810) | Add a fitted covariance transform for symmetric log coordinates | [Merged in #813](https://github.com/dmoliveira/scikit-learn-in-rust/pull/813) |
| [#811](https://github.com/dmoliveira/scikit-learn-in-rust/issues/811) | Support paired rates resampled by whole groups within strata | [Merged in #816](https://github.com/dmoliveira/scikit-learn-in-rust/pull/816) |
| [#812](https://github.com/dmoliveira/scikit-learn-in-rust/issues/812) | Support within-group centering of training kernels with independent query transforms | [Merged in #815](https://github.com/dmoliveira/scikit-learn-in-rust/pull/815) |
| [#814](https://github.com/dmoliveira/scikit-learn-in-rust/issues/814) | Support paired MAE and RMSE comparisons with two independently resampled group keys | [Merged in #817](https://github.com/dmoliveira/scikit-learn-in-rust/pull/817) |
| [#818](https://github.com/dmoliveira/scikit-learn-in-rust/issues/818) | Build cross-validation groups from entities that can occur in either endpoint column | [Merged in #820](https://github.com/dmoliveira/scikit-learn-in-rust/pull/820) |
| [#821](https://github.com/dmoliveira/scikit-learn-in-rust/issues/821) | Expose the contribution of within-group and between-group pairs to paired ROC AUC changes | [Merged in #823](https://github.com/dmoliveira/scikit-learn-in-rust/pull/823) |
| [#822](https://github.com/dmoliveira/scikit-learn-in-rust/issues/822) | Measure realized cost and regret for a decision or top-k shortlist using per-row action costs | [Merged in #825](https://github.com/dmoliveira/scikit-learn-in-rust/pull/825) |
| [#824](https://github.com/dmoliveira/scikit-learn-in-rust/issues/824) | Report the effect of leaving out one observed intersection in paired regression | [Merged in #826](https://github.com/dmoliveira/scikit-learn-in-rust/pull/826) |
| [#828](https://github.com/dmoliveira/scikit-learn-in-rust/issues/828) | Resample whole groups once for paired binary log loss and Brier score changes | [Merged in #833](https://github.com/dmoliveira/scikit-learn-in-rust/pull/833) |
| [#832](https://github.com/dmoliveira/scikit-learn-in-rust/issues/832) | TargetEncoder: support sample weights for fixed-smoothing regression with assigned folds | [Merged in #834](https://github.com/dmoliveira/scikit-learn-in-rust/pull/834) |
| [#835](https://github.com/dmoliveira/scikit-learn-in-rust/issues/835) | Explore implicit centering and diagonal scaling for sparse L2 logistic regression | [Merged in #889](https://github.com/dmoliveira/scikit-learn-in-rust/pull/889) |
| [#836](https://github.com/dmoliveira/scikit-learn-in-rust/issues/836) | Expose per-category training weight alongside assigned-fold target encodings | [Merged in #888](https://github.com/dmoliveira/scikit-learn-in-rust/pull/888) |
| [#859](https://github.com/dmoliveira/scikit-learn-in-rust/issues/859) | Support a per-query prior for fixed-smoothing continuous TargetEncoder maps | [Merged in #888](https://github.com/dmoliveira/scikit-learn-in-rust/pull/888) |
| [#980](https://github.com/dmoliveira/scikit-learn-in-rust/issues/980) | Return category frequencies outside each assigned fold without requiring a target | [Merged in #984](https://github.com/dmoliveira/scikit-learn-in-rust/pull/984) |
| [#988](https://github.com/dmoliveira/scikit-learn-in-rust/issues/988) | model_selection · Generate stratified circular block draws for paired regression bootstraps | [Merged in #996](https://github.com/dmoliveira/scikit-learn-in-rust/pull/996) |
| [#991](https://github.com/dmoliveira/scikit-learn-in-rust/issues/991) | decomposition · Add binary common spatial patterns with group-balanced class covariances | [Merged in #999](https://github.com/dmoliveira/scikit-learn-in-rust/pull/999) |
| [#994](https://github.com/dmoliveira/scikit-learn-in-rust/issues/994) | Learn nonnegative soft-voting weights from out-of-fold binary probabilities | [Merged in #1010](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1010) |
| [#998](https://github.com/dmoliveira/scikit-learn-in-rust/issues/998) | Join fitted text, categorical and numeric feature blocks directly into a finite CSR matrix | [Merged in #1026](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1026) |
| [#1001](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1001) | Fit and score indicator Ridge directly from compact categorical codes | [Merged in #1049](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1049) |
| [#1002](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1002) | Report eigenvalue gaps at common spatial pattern selection boundaries | [Merged in #1022](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1022) |
| [#1003](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1003) | Expose row-weighted MSE changes on paired whole-item regression draws | [Merged in #1025](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1025) |
| [#1005](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1005) | Expose group overlap by class for fitted common spatial patterns | [Merged in #1023](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1023) |
| [#1007](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1007) | Compute cosine similarity for specified dense or CSR row pairs without the full kernel matrix | [Merged in #1021](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1021) |
| [#1009](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1009) | Compare paired macro F1 by resampling whole groups with fixed class coverage | [Merged in #1050](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1050) |
| [#1011](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1011) | Hash a stream of literal tokens with the same binary and normalization options as documents | [Merged in #1051](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1051) |
| [#1013](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1013) | Solve standardized Ridge from merged training statistics without replaying the original rows | [Merged in #1054](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1054) |
| [#1016](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1016) | Report when a bounded score change can flip a fitted binary decision | [Merged in #1052](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1052) |
| [#1019](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1019) | Select a reading from ordered backup columns before imputation and flag disagreements | [Merged in #1053](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1053) |
| [#1020](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1020) | Report paired R² changes with each resampled group draw’s own target variance | [Merged in #1055](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1055) |
| [#1046](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1046) | Report multiclass prediction shares by row and by group with within-group disagreement counts | [Merged in #1062](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1062) |
| [#1057](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1057) | model_selection: report selection optimism with paired negative controls and disjoint confirmation | [Merged in #1065](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1065) |
| [#1059](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1059) | metrics: report how paired mean loss changes when each group is omitted | [Merged in #1063](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1063) |
| [#1061](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1061) | model_selection · Exclude nearby training points from fixed geographic validation splits | [Merged in #1069](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1069) |
| [#1064](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1064) | metrics · Count fixes, regressions and changed errors between paired multiclass predictions | [Merged in #1077](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1077) |
| [#1068](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1068) | metrics · Reuse ordered ROC AUC pairs to compare two rankings under changing group weights | [Merged in #1079](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1079) |
| [#1074](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1074) | Support optional square-root (Hellinger) pooling of aligned class probabilities | [Merged in #1082](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1082) |
| [#1076](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1076) | Preprocessing: build selected tensor-product spline interactions with optional training-only centering | [Merged in #1084](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1084) |
| [#1080](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1080) | Compare paired regression losses on a subset of groups and its complement | [Merged in #1083](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1083) |
| [#1085](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1085) | Find an optimal one-to-one assignment in a rectangular pairwise score matrix | [Merged in #1088](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1088) |
| [#1086](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1086) | Fit dense Ridge with a rectangular penalty factor for correlated feature shifts | [Merged in #1090](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1090) |
| [#1087](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1087) | Measure how much squared error comes from the largest residuals, including cutoff ties | [Merged in #1091](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1091) |
| [#1092](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1092) | Report corrected, lost and tied positive–negative pairs when comparing two ROC AUC rankings | [Merged in #1098](https://github.com/dmoliveira/scikit-learn-in-rust/pull/1098) |
| [#1116](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1116) | Support fixed per-row logit offsets for binary logistic regression | Open |
| [#1117](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1117) | Bound paired mean score changes under limited group reweighting | Open |
| [#1118](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1118) | Report logistic calibration intercept and slope with cluster-robust uncertainty | Open |
| [#1120](https://github.com/dmoliveira/scikit-learn-in-rust/issues/1120) | Measure binary ROC AUC for pairs within a specified time distance | Open |

[Run the initial reproductions](reproductions/README.md) · [Read the field notes](https://dmoliveira.github.io/kaggle-rust-lab/journal.html)
