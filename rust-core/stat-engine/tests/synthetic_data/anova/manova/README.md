# One-way MANOVA synthetic fixtures

Four deterministic, 750-row (600-row edge) fixtures exercise correlated multivariate outcomes under balanced group allocation. `realistic_dgp.rs` is the seeded generator; `ground_truth.json` records group mean vectors and residual structure. The edge fixture includes listwise missingness and highly correlated but nonsingular outcomes. A separate test checks exact singularity rejection.

CSV columns: `group` (nominal), `first`, and `second` (scale responses).
