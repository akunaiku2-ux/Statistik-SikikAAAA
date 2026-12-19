# Brown–Forsythe variance-homogeneity DGPs

Four deterministic fixtures use the shared generator in `tests/common/realistic_dgp.rs`, with independent seeded pseudo-random streams. Every saved CSV has 1,200 rows; blank values are explicit injected missing cases. Integration tests verify saved rows against the generator and evaluate the method through the public engine dispatch. The edge test uses small, unequal group subsamples with missing values.

- `baseline.csv`: three N(location, 1) groups with deliberately separated locations; equal variance is the null truth.
- `heterogeneous.csv`: Gaussian groups with standard deviations 0.55, 1.0, and 2.0; null false.
- `heavy_tailed.csv`: t(5)-style scale mixtures with unequal scales; null false.
- `edge_missing.csv`: equal-variance location-shift groups with deterministic missingness; runtime edge sample sizes are 24, 27, and 31 rows before omissions.

Brown–Forsythe is the one-way ANOVA F test on absolute deviations from each group median. The implementation delegates to the existing Levene engine's median-centered path, preserving its input checks, case-weight semantics, NA policy, and F-tail calculation; the result is exposed under the Brown–Forsythe method identity. The tests verify detection under unequal variances and robustness to group location shifts. DGP ground truth describes the generating process; finite-sample tests are stochastic and do not certify universal power or type-I error.

Reference: Brown & Forsythe (1974), “Robust tests for the equality of variances,” *Journal of the American Statistical Association*, 69(346), 364–367, DOI 10.1080/01621459.1974.10482955. The bibliographic reference is recorded; Scopus indexing was not independently checked in this environment.
