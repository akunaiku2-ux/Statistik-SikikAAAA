# Descriptive summary DGP assets

These deterministic CSVs correspond to `descriptive_values` in `tests/common/realistic_dgp.rs` (fixed xorshift64* seeds). They contain 500–1,000 stored rows per scenario; the edge case has only 18 valid observations and 482 missing values. `ground_truth.json` indexes scenario-specific population/design truths. These analytic truths are not output copied from the Rust implementation.

| Scenario | DGP | Ground truth |
|---|---|---|
| baseline | Normal location-scale, N(2, 3²) | mean 2, SD 3 |
| heterogeneous | Lognormal exp(0.45Z) with 8% multiplier-4 contamination | mixture mean and variance in JSON |
| heavy_tailed | 1.5 × Student-t(5) | mean 0, variance 3.75 |
| edge_missing | 18 tied integer observations preceded by 482 missing cases | valid N 18; tests null shape diagnostics where undefined |

The summary uses sample standard deviation (denominator n−1), Hyndman–Fan type-7 quantiles, adjusted Fisher–Pearson skewness and bias-corrected excess kurtosis, normal-theory standard errors, and a two-sided Student-t 95% mean interval. References recorded in the catalog include Hyndman & Fan (1996), *The American Statistician*, 50(4), 361–365, DOI `10.1080/00031305.1996.10473566`, and Joanes & Gill (1998), *The Statistician*, 47(1), 183–189. Scopus indexing is not claimed as independently verified in this repository.
