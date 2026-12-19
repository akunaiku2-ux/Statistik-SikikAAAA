# Cohen's kappa method notes

## Scope implemented

`general.crosstabs.cohens_kappa` computes chance-corrected agreement between exactly two raters using a square paired-rating table. The default is unweighted nominal Cohen kappa. For two ordinal columns, the engine also supports linear and quadratic disagreement weights. Both columns must use the same underlying `stat_data` category type; cases with missing/user-missing values are listwise omitted by default or rejected using `na_action=fail`. Frequency weights are treated as replicated paired ratings.

For cell proportions `pᵢⱼ`, row marginals `pᵢ·`, and column marginals `p·ⱼ`, the unweighted coefficient is

`κ = (Pₒ − Pₑ)/(1 − Pₑ)`,

where `Pₒ = Σᵢ pᵢᵢ` and `Pₑ = Σᵢ pᵢ· p·ᵢ`. Weighted versions replace the diagonal agreement indicator with agreement weights `wᵢⱼ`: unweighted `1(i=j)`, linear `1−|i−j|/(k−1)`, or quadratic `1−(|i−j|/(k−1))²`; both observed and chance-expected agreement use those weights.

The current engine reports usable N, observed agreement, chance-expected agreement, kappa, and the selected weighting. It does **not** report standard errors, significance tests, or confidence intervals. Category order for weighted methods follows ascending typed category values. String categories are rejected for weighted kappa because this engine currently has no explicit ordinal-order metadata; unweighted kappa remains available for string labels. Kappa's dependence on the marginal category distributions remains an interpretation caveat.

## References

- Cohen, J. (1960). A coefficient of agreement for nominal scales. *Educational and Psychological Measurement, 20*(1), 37–46. https://doi.org/10.1177/001316446002000104. Primary definition of chance-corrected nominal agreement; publisher metadata and article details were checked.
- Cohen, J. (1968). Weighted kappa: Nominal scale agreement with provision for scaled disagreement or partial credit. *Psychological Bulletin, 70*(4), 213–220. https://doi.org/10.1037/h0026256. Primary reference for weighting ordinal disagreement.
- Fleiss, J. L., Cohen, J., & Everitt, B. S. (1969). Large sample standard errors of kappa and weighted kappa. *Psychological Bulletin, 72*(5), 323–327. https://doi.org/10.1037/h0028106. Large-sample variance reference; inferential quantities are not included in this engine increment.
- Martín Andrés, A., & Álvarez Hernández, M. (2020). Hubert's multi-rater kappa revisited. *British Journal of Mathematical and Statistical Psychology, 73*(1), 1–22. https://doi.org/10.1111/bmsp.12167. Peer-reviewed discussion distinguishes the two-rater Cohen coefficient (weighted or unweighted) from extensions to more raters. It is not used to claim Scopus indexing.

## Numerical check authored

An engine unit test uses the paired-count table `[[40, 10], [5, 45]]` (N=100). Its observed agreement is 0.85, chance-expected agreement is 0.50, and Cohen kappa is 0.70. The same two-category ordinal table is used to exercise the quadratic-weight option, for which the normalized two-level weights reduce to the unweighted result. Test execution is pending in GitHub Actions; this note does not claim Rust runtime verification.
