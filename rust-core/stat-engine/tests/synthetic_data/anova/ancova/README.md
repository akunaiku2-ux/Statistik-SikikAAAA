# ANCOVA synthetic fixtures

Four deterministic, 750-row (600-row edge) three-group fixtures exercise the common-slope adjusted linear model. `realistic_dgp.rs` is the seeded generator; `ground_truth.json` records the analytic DGP parameters. The edge fixture contains missing outcomes and an exactly collinear duplicate covariate to test listwise omission and rank-deficiency rejection separately.

CSV columns: `group` (nominal), `x` (scale), `duplicate_x` (exactly `2*x`), and `outcome` (scale).
