# Sources and refresh guide

## What the snapshot represents

At 23:16 UTC on December 29, 2026, we finished checking both pages of [Active, Open to Everyone](https://www.kaggle.com/competitions?listOption=active&participationFilter=open) and 25 pages of [Community competitions](https://www.kaggle.com/competitions?listOption=active&participationFilter=open&hostSegmentIdFilter=10). The two directories listed 23 and 483 distinct events respectively, including 29 hackathons and two simulations overall. Public visibility does not guarantee eligibility. Invitation-only events and completed listings are outside this snapshot.

Kaggle publishes [Meta Kaggle](https://www.kaggle.com/datasets/kaggle/meta-kaggle) under [Apache License 2.0](META-KAGGLE-LICENSE.txt). We selected active records from the December 29 update of Competitions.csv at 12:24:26 UTC. The 502 indexed slugs have a sorted, lowercase checksum of 1759038090. Including four new listings gives 1967964296, the same value as the live directory. This checks membership only. We publish selected facts, normalized titles, scoring objectives, working estimates and editorial notes. The source CSV and participant records stay out of Git.

Between the [00:05 UTC survey](https://github.com/dmoliveira/kaggle-rust-lab/blob/v0.26.0/CATALOG.md) and this check, two listings expired and a course changed its deadline. The four new entries are [The NX Malicious Prompt Challenge](https://www.kaggle.com/competitions/nx-malicious-prompt-challenge), [The Voshti Tablets](https://www.kaggle.com/competitions/the-voshti-tablets-63), [Sip, Score, Predict](https://www.kaggle.com/competitions/sip-score-predict) and [Smoking](https://www.kaggle.com/competitions/smoking-challenge). Kaggle's file lists give extracted totals. We leave archive sizes blank until verified. The [wine evaluation](https://www.kaggle.com/competitions/sip-score-predict/overview/evaluation) specifies quadratic weighting, which the generic kappa label omits. Template terms remain in the [wine](https://www.kaggle.com/competitions/sip-score-predict/rules), [smoking](https://www.kaggle.com/competitions/smoking-challenge/rules) and [RxGuard](https://www.kaggle.com/competitions/rx-guard-sprint-serious-drug-side-effect-prediction/rules) rules.

Each row records the task, scoring objective, preferred direction and source of the metric. A host description can be more specific than an index label. We flag conflicting sources and formulas that need verification separately. Neither flag certifies the scorer. A judged entry has no optimisation direction. The team counts in this register can lag the separate timestamped leaderboard observations.

We used the directory’s ongoing label for Getting Started, the Playground overview’s explicit matching entry and submission dates, the Strela rules’ solo limit over its generic team setting and the host’s evaluation description for custom objectives. We simplified a few course titles. An absent entry field means no separate date was available in the index. See the host timeline. Team counts in the index can lag the website. The separate [public targets](docs/data/targets.json) come from the visible boards on December 27 around 11:59 UTC.

- [Employee Attrition](https://www.kaggle.com/competitions/playground-series-s6e12/leaderboard), [SECOM](https://www.kaggle.com/competitions/secom-defect-detection-challenge/leaderboard), [Strela](https://www.kaggle.com/competitions/strela-challenge/leaderboard) and [Loan Repayment](https://www.kaggle.com/competitions/large-scale-loan-repayment-modeling-challenge/leaderboard) are public reference scores only.
- The [SECOM rules](https://www.kaggle.com/competitions/secom-defect-detection-challenge/rules) limit teams to three people and participants to five submissions per day. We used these host limits in the explorer. The directory listed ten people and 100 submissions.
- The [GPU Hotspot rules](https://www.kaggle.com/competitions/sefixzaglotask/rules) give five team members and five daily submissions. We use those limits here. The directory gave ten and 100 respectively. The [data page](https://www.kaggle.com/competitions/sefixzaglotask/data) lists CC BY-NC-SA 4.0. Some sections of the host’s rules still include unfilled options.
- [Strela](https://www.kaggle.com/competitions/strela-challenge/rules) restricts sharing code and data outside its forum. [Soccer](https://www.kaggle.com/competitions/soccer-feature-design-hackathon) and [Baseball](https://www.kaggle.com/competitions/baseball-feature-design-hackathon) require private notebooks and features until the winners are announced. [HackIEEE](https://www.kaggle.com/competitions/hack-ieee-ml-challenge/rules) has an additional registration requirement for awards.
- The [ASIA organizer](https://asia-spinalinjury.org/annualscientificmeeting/) and [Kaggle data page](https://www.kaggle.com/competitions/asia-2027-sci-rehab-recovery-prediction-challenge/data) require a separate registration to receive the training data. On December 29 at 03:51 UTC the [challenge registration form](https://na.eventscloud.com/esurvey/134648) was closed. The directory still listed a later submission deadline. We placed the event on hold.
- We checked the archives for [Bank Customer Churn · Zhenliu](https://www.kaggle.com/competitions/bank-customer-churn-prediction-challeng-zhenliu/data) and [Housing Price Prediction-2026](https://www.kaggle.com/competitions/housing-price-prediction-2026/data) on December 29. Housing expands to 38,209 bytes across three files. The earlier directory estimate was 11,766 bytes. Archive checks update the storage estimate while the survey retains its original team counts and dates.
- We verified the listed sizes against the [Track popularity archive](https://www.kaggle.com/competitions/predict-spotify-track-popularity/data) on December 29. The bike shop in [field note 26](https://dmoliveira.github.io/kaggle-rust-lab/tickets.html) uses seven invented tickets. Its charts and examples are independent of the competition files.
- The depot and workshop examples in [field note 27](https://dmoliveira.github.io/kaggle-rust-lab/depots.html) use invented readings. Their API questions come from [grouped forecasts](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/75) and [training weights](https://github.com/dmoliveira/scikit-learn-in-rust/issues/836). The [competition scores](https://www.kaggle.com/competitions/predict-spotify-track-popularity/leaderboard) are public snapshots. The validation results in the journal are local measurements.
- [Field note 28](https://dmoliveira.github.io/kaggle-rust-lab/meter.html) uses seven fictional readings. The notebook, chart and checks calculate weighted sums of squared errors directly. [TabRivet #76](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/76) and [Scikit-learn in Rust #859](https://github.com/dmoliveira/scikit-learn-in-rust/issues/859) describe the proposed interfaces. The journal identifies which observations are competition results.
- [Field note 29](https://dmoliveira.github.io/kaggle-rust-lab/kits.html) uses five invented inventory records. [Scikit-learn in Rust #980](https://github.com/dmoliveira/scikit-learn-in-rust/issues/980) and [TabRivet #77](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/issues/77) describe two related API proposals. The [fold comparison](https://dmoliveira.github.io/kaggle-rust-lab/journal.html#paired-gains) uses aggregate local error changes. Each change compares two fixed methods on matching held rows. The two public scores come from the [housing](https://www.kaggle.com/competitions/housing-price-prediction-2026/leaderboard) and [track popularity](https://www.kaggle.com/competitions/predict-spotify-track-popularity/leaderboard) boards.
- [Field note 30](https://dmoliveira.github.io/kaggle-rust-lab/steps.html) compares the [centered solver change](https://github.com/dmoliveira/scikit-learn-in-rust/pull/889) with the previous search direction. We measured both at [434f69f](https://github.com/dmoliveira/scikit-learn-in-rust/commit/434f69f1d3e310132bc60b2ea09e8a24090bc423). The [training measurements](docs/data/solver.csv) come from two overlapping samples. The category example and [Rust replay](reproductions/paired/src/bin/paired.rs) use invented observations. The replay pins [0a96b3c](https://github.com/dmoliveira/scikit-learn-in-rust/commit/0a96b3c1dbe9ee8dd092af7a4c11a5cc892ce963) to include the [group count encoder](https://github.com/dmoliveira/scikit-learn-in-rust/pull/984).
- The [held-out scores](docs/data/attrition-checks.csv) record a separate prediction study. The five folds cover the same rows as development and reserve together. The pooled scores use all out-of-fold predictions at once. We calculated changes before rounding. The [public score](https://www.kaggle.com/competitions/playground-series-s6e12/leaderboard) was 0.83781 with a rank of 1,707 at 02:08 UTC on December 30. The later [standings](docs/data/standings.csv) use the [prior release](https://github.com/dmoliveira/kaggle-rust-lab/blob/v0.27.0/docs/data/standings.csv) as the previous observation. We recorded score and field size separately because the live board can move while we check it.
- Reviewed capabilities come from [TabRivet](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/tree/369a5d0a964382f21549b67597c6e6445a49892e) and [Scikit-learn in Rust](https://github.com/dmoliveira/scikit-learn-in-rust/tree/1472e28f26cc3d497faf41ce3c9ac7bd3c32f08c). These are inspection revisions. No timing or predictive claims are implied.

## Interpreting the flags

The 22 priorities are editorial. We kept the order of the first survey and removed Dal after its deadline. The [score history](https://dmoliveira.github.io/kaggle-rust-lab/progress.html#ten) keeps Dal’s private result. They balance the deadline, expected value for the two libraries, quality of the evaluation design, field size, execution constraints and potential for publication. The rest group by space, participation, Rust suitability and cutoff. A small field is a reason to investigate, never a prediction of success.

The direct, adaptation, specialist and review labels are an initial screen using titles, modalities, metadata and targeted overview checks. Most community tasks have not had a line-by-line rules review. A course flag signals possible cohort restrictions. A hold includes apparently obsolete listings, explicit restrictions or incompatibility with an assisted workflow. A conditions flag calls out an additional check. Before joining, confirm the host rules, age and location eligibility, verification, team and tool limits, data license, outside data, public sharing, code format and actual deadlines.

The disk budget is per job. A missing size or either component at most 300 bytes is unverified. A compressed-size field can refer to a different file packaging or version. Hidden test sets, optional external corpora, runtime environments, network transfer time and peak memory are outside the estimate. Use the smaller of 48 GiB and measured free space less 20 GiB. Never add the fits together as a batch download plan.

## Private storage

Use a dedicated folder on a separately mounted data volume. Store the two environment variables below in a private, ignored `.local/settings` file, substituting actual paths. Keep personal mount names and host paths out of commits.

```sh
export RUST_LAB_MOUNT="/path/to/mounted-volume"
export RUST_LAB_DIR="$RUST_LAB_MOUNT/Kaggle-Rust-Lab"
```

```sh
source .local/settings
python3 scripts/workspace.py --prepare
python3 scripts/workspace.py playground-series-s6e12 --prepare
```

The script checks the mounted volume, path containment, live free space and estimated job footprint. It prints locations for datasets, runs, cache and temporary files. It never joins events, downloads competition inputs or submits predictions. After confirming access and the rules, direct any permitted download to `$RUST_LAB_DIR/datasets/<slug>`. Keep all extracted files, scratch and private outputs there or under the corresponding sibling directories. Set tool cache paths and TMPDIR explicitly before a run. Refuse to fall back to the system drive when the share is absent.

## Refreshing public facts

With the mount validated, use the small single-table export instead of the full Meta Kaggle archive. The working copy below stays off Git. The official [Kaggle CLI documentation](https://github.com/Kaggle/kaggle-cli/blob/main/docs/competitions.md) also describes listing competition files when authenticated.

```sh
set -euo pipefail
source .local/settings
python3 scripts/workspace.py --prepare
stamp=$(date -u +%Y%m%dT%H%M%SZ)
file="$RUST_LAB_DIR/cache/Competitions-$stamp.csv"
curl --fail --location --max-filesize 350000000 --output "$file" \
  https://api.kaggle.com/v1/datasets/download/kaggle/meta-kaggle/Competitions.csv
python3 scripts/scan.py "$file" > ".local/candidates-$stamp.json"
```

1. Compare the candidate set to the two live directories. Check the dataset’s update time and any new, missing or changed slugs. The scanner filters enabled and deadline dates. Review any expired entry deadline independently.
2. Update the reviewed rows in [competitions.json](docs/data/competitions.json) by slug. Retain the original dates in older release tags. Review sizes, estimated space, notes, access, format, fit, priority, metadata overrides and any publishing constraints. The script deliberately emits candidate facts only. It cannot decide eligibility.
3. Refresh the board snapshot, article, counts and regression tests together. Run `python3 scripts/catalog.py` and `python3 scripts/assets.py` followed by the README checks. The second command versions asset and data URLs by content so browsers refresh changed files. Inspect the staged diff for sensitive material before publishing.

Apache 2.0 applies to the cited Meta Kaggle source. Competition-specific licenses and rules continue to govern source data and submissions. This project does not redistribute those materials.
