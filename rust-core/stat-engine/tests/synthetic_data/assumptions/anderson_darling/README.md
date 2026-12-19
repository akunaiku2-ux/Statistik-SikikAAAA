# Anderson–Darling normality DGPs

Four deterministic fixtures use the shared, dependency-free generator in `tests/common/realistic_dgp.rs` (fixed 64-bit xorshift state and Box–Muller normal draws). The CSVs contain 500–1,000 rows each; blank `value` fields are injected missing observations. The integration tests verify the committed CSV rows against the generator before running the real engine.

- `baseline.csv`: N(0,1), null true.
- `skewed_mixture.csv`: 12% high-variance shifted component, null false (nonlinear mixture / skewed tails).
- `heavy_tailed.csv`: standardized t(5)-style scale mixture, null false.
- `edge_missing.csv`: normal sample with deterministic missingness; the runtime edge test evaluates the first 80 rows, including eight missing values, after the full saved asset is checked.

The statistic is the Stephens finite-sample adjustment of the normal Anderson–Darling EDF statistic, with mean and sample standard deviation estimated from the same observations. The piecewise p-value approximation is approximate, not an exact finite-sample probability. The DGP labels are ground truth about how each sample was generated; they do not guarantee a particular p-value on every seed.

Reference basis: Anderson & Darling (1952), *The Annals of Mathematical Statistics*, 23(2), 193–212, DOI 10.1214/aoms/1177729437; Stephens (1974), *Journal of the American Statistical Association*, 69(347), 730–737, DOI 10.1080/01621459.1974.10480196. Bibliographic DOI strings are recorded in the engine catalogue; Scopus indexing was not independently checked in this environment.
