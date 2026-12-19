# Frequency distributions (`general.descriptives.frequencies`)

## Scope for this implementation

Produce one univariate table per selected variable. Rows are sorted by the underlying value, then localized value labels are used only for display. The table reports raw or frequency-weighted counts, percent of all cases with usable weights, valid percent, cumulative valid percent for ordinal/scale variables, and missing totals. Nominal variables do not receive a cumulative percentage because their order is arbitrary. This method does not claim to reproduce the optional SPSS statistics, charts, multiple-response tables, grouped bins, or survey-design standard errors.

Missing system values and values declared in `Column::user_missing` are combined into a missing row; valid-percent denominators exclude them. Percent uses all cases with usable weights, matching the distinction between total-case and valid-case denominators in the IBM guide. Active integer frequency weights represent replicated cases; zero-weight rows are omitted and missing-weight rows are not in the denominator.

## Mathematical definition and invariants

For each observed value/category `j`, let `f_j` be the count or sum of active integer frequency weights. Let `n_valid = sum_j f_j`, `n_missing` the summed missing count, and `n_total = n_valid + n_missing`. Then `percent_j = 100*f_j/n_total`, `valid_percent_j = 100*f_j/n_valid`, and, only for ordered measurement levels, `cumulative_valid_percent_j = 100*sum_{k<=j} f_k/n_valid`. The final valid cumulative percentage is 100 when at least one valid case exists. Output counts use checked integer arithmetic; percentages are computed only after the exact totals are validated.

## Assumptions and edge cases

- A one-way frequency table is descriptive and makes no distributional assumption.
- Categories are mutually exclusive values. This implementation handles one variable per table and does not treat multiple-response sets as a one-way variable.
- For nominal data, cumulative percentage is undefined and serialized as null rather than assigning an arbitrary order.
- An all-missing variable still yields a missing-only table; its valid percentages remain null.
- A variable with no rows yields a clear `E_EMPTY_SAMPLE`-equivalent engine error rather than division by zero.
- Numeric -0.0 and +0.0 are one category. Finite numeric values are required by `stat-data`; strings are compared lexically and booleans/dates use their native order.
- Category output can grow with the number of distinct values. The implementation reserves storage fallibly and checks cooperative cancellation in row loops; high-cardinality values are not silently binned or discarded.

## Search log (2026-12-18 UTC)

1. **Primary statistical definition** — Query: “frequency tables categorical data absolute relative cumulative frequencies missing values weighted counts statistical reference DOI”. Opened OpenStax, *Introductory Statistics*, §1.3, [Frequency, Frequency Tables, and Levels of Measurement](https://openstax.org/books/introductory-statistics/pages/1-3-frequency-frequency-tables-and-levels-of-measurement). Verified frequency as the number of occurrences, relative frequency as count divided by total, cumulative relative frequency as the running sum, and the published work-hours example counts 3, 5, 3, 6, 2, 1 (n=20). The page explicitly notes rounding can prevent displayed proportions from summing exactly to one.
2. **Recent conventions and edge cases** — Query: “frequency tables weighted observations categorical statistics recent correction missing data frequency table software conventions”. Opened SAS documentation on `PROC SURVEYFREQ` and the R `declared` weighted summary reference. Verified weighted counts are sums of case weights, ordinary frequency weights are distinct from survey-design inference, and missing categories affect percentage denominators. This implementation supports only integer frequency weights; it does not claim survey standard errors or design-based inference.
3. **Reference software/default behavior and known-answer source** — Query: “official documentation SPSS Frequencies procedure frequency tables missing values cumulative percent”. Opened IBM, *SPSS Statistics Base 26*, “Frequencies” and “Frequencies Statistics” (official manual, pp. 4–6), plus IBM’s official ordinal-frequency example. Verified support for categorical and quantitative variables, value/frequency order, counts, percentages and cumulative percentages, and optional quantitative summary statistics. The present increment intentionally implements only the basic univariate table; value-label rendering, missing denominator distinctions, and known-answer counts are covered, while the optional statistics/charts remain outside this ID increment.

## References

- OpenStax. *Introductory Statistics*, §1.3, “Frequency, Frequency Tables, and Levels of Measurement.” https://openstax.org/books/introductory-statistics/pages/1-3-frequency-frequency-tables-and-levels-of-measurement (opened 2026-12-18; textbook identity and example verified on page; no DOI asserted).
- IBM. *IBM SPSS Statistics Base 26*, “Frequencies” and “Frequencies Statistics,” pp. 4–6. https://www.ibm.com/docs/en/SSLVMB_26.0.0/pdf/en/IBM_SPSS_Statistics_Base.pdf (official product manual opened 2026-12-18).
- SAS Institute. *SAS/STAT 14.2 User’s Guide*, “The SURVEYFREQ Procedure.” https://support.sas.com/documentation/onlinedoc/stat/142/surveyfreq.pdf (official documentation; used to distinguish weighted frequency totals from design-based survey estimates).
