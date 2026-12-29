# Sources and refresh guide

## What the snapshot represents

On December 29, 2026, we visited both pages of the [Active, Open to Everyone directory](https://www.kaggle.com/competitions?listOption=active&participationFilter=open) and all 25 pages of the [separate Community directory](https://www.kaggle.com/competitions?listOption=active&participationFilter=open&hostSegmentIdFilter=10). At 00:05 UTC we counted 504 distinct public slugs, including 29 hackathons and two simulations. We excluded invitation-only directories, completed events and unlisted internal events. Some publicly listed challenges still restrict participation in the fine print.

The [Meta Kaggle dataset](https://www.kaggle.com/datasets/kaggle/meta-kaggle) is published by Kaggle under [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0). See the [license copy](META-KAGGLE-LICENSE.txt). We used the public Competitions.csv table from the December 28 update at 05:46:54 UTC. After three more deadlines passed, 500 indexed rows remained. Removing the four new listings below from the live directory reproduces the same sorted lowercase slug checksum of 2035246215. With all 504 the checksum is 3147543968. This checks membership only. The catalog is a dated derivative containing selected facts, normalized titles and metric names, working estimates, access flags and editorial notes. The source CSV, competition records, participant handles and private files are excluded from Git.

Four hosts appeared after the index update. We checked [Bureaucratic Tenure Risk](https://www.kaggle.com/competitions/tabular-arena-s-1-e-1-bureaucratic-tenure-risk), [MCML](https://www.kaggle.com/competitions/mcml-26-27-lab-2-intrusion-detection-in-io-t), [Promethean](https://www.kaggle.com/competitions/promethean-challenge) and [RxGuard](https://www.kaggle.com/competitions/rx-guard-sprint-serious-drug-side-effect-prediction) against the live catalog and Kaggle client through December 28 at 22:02 UTC. The file listings supply extracted sizes where available. The archive sizes remain unknown. The index already included [Food Matching](https://www.kaggle.com/competitions/2027-food-matching-challenge) and [Grinch](https://www.kaggle.com/competitions/grinch-brings-back-christmas). These six additions and eight closures account for the change from the [December 27 register](https://github.com/dmoliveira/kaggle-rust-lab/blob/v0.17.0/CATALOG.md).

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
