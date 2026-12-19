

## 2026-12-18 — Cohen kappa engine increment

- Added `general.crosstabs.cohens_kappa` for two raters over shared categorical coding: unweighted nominal/ordinal kappa plus optional linear/quadratic weighted kappa for ordinal columns, a confusion matrix, observed/chance agreement, frequency-weighted paired counts, complete-case `na_action`, input validation, and cancellation checkpoints.
- Registered role/option/reference descriptors, dispatch, `na_action` and weighting validation, and the FFI implemented-method count. Added nominal known-answer (κ=0.70) and weighted-option/ordinal-input tests, descriptor test, and literature documentation. The checklist now records 25/283 implemented paths and 258 planned.
- Journal references: Cohen (1960), *Educational and Psychological Measurement*, DOI `10.1177/001316446002000104`; Cohen (1968), *Psychological Bulletin*, DOI `10.1037/h0026256`; Fleiss, Cohen & Everitt (1969), *Psychological Bulletin*, DOI `10.1037/h0028106`. The engine currently reports descriptive agreement statistics only, not SE, hypothesis tests, or confidence intervals. No Scopus-index claim is made.
- Per the user's instruction, no local Rust build/test/format commands were run. GitHub Actions verification is pending after the code is pushed. C-002 remains `IN_PROGRESS`.


## 2026-12-18 — Cohen kappa engine increment

- Added `general.crosstabs.cohens_kappa` for two raters over shared categorical coding: unweighted nominal/ordinal kappa plus optional linear/quadratic weighted kappa for ordinal columns, a confusion matrix, observed/chance agreement, frequency-weighted paired counts, complete-case `na_action`, input validation, and cancellation checkpoints.
- Registered role/option/reference descriptors, dispatch, `na_action` and weighting validation, and the FFI implemented-method count. Added nominal known-answer (κ=0.70) and weighted-option/ordinal-input tests, descriptor test, and literature documentation. The checklist now records 25/283 implemented paths and 258 planned.
- Journal references: Cohen (1960), *Educational and Psychological Measurement*, DOI `10.1177/001316446002000104`; Cohen (1968), *Psychological Bulletin*, DOI `10.1037/h0026256`; Fleiss, Cohen & Everitt (1969), *Psychological Bulletin*, DOI `10.1037/h0028106`. The engine currently reports descriptive agreement statistics only, not SE, hypothesis tests, or confidence intervals. No Scopus-index claim is made.
- Per the user's instruction, no local Rust build/test/format commands were run. GitHub Actions verification is pending after the code is pushed. C-002 remains `IN_PROGRESS`.
