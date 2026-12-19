# Exploratory descriptives DGP assets

These deterministic CSVs correspond to `descriptive_values` in `tests/common/realistic_dgp.rs` (fixed xorshift64* seeds). They contain 500–1,000 stored rows per scenario; the edge case has only 18 valid observations and 482 missing values. `ground_truth.json` indexes scenario-specific population/design truths. Each scenario is exercised through the full engine JSON-independent typed API and checks table, histogram, and Q-Q output.

| Scenario | DGP | Ground truth |
|---|---|---|
| baseline | Normal location-scale, N(2, 3²) | mean 2, SD 3 |
| heterogeneous | Lognormal exp(0.45Z) with 8% multiplier-4 contamination | mixture mean and variance in JSON |
| heavy_tailed | 1.5 × Student-t(5) | mean 0, variance 3.75 |
| edge_missing | 18 tied integer observations preceded by 482 missing cases | valid N 18; 8 histogram bins; 18 Q-Q points |

The equal-width histogram assigns the maximum to the last bin. The normal Q-Q output uses plotting positions `(rank + 0.5)/N`, a standard-normal inverse CDF, a quartile-based reference line, and at most 512 plotted points. The catalog cites Wilk & Gnanadesikan (1968), *Biometrika*, 55(1), 1–17, for probability plotting methods. Scopus indexing is not claimed as independently verified in this repository.
