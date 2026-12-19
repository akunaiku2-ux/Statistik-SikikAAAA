# ANCOVA: model and inference

## Scope

The engine method `general.anova.ancova` implements a one-factor, fixed-effects ANCOVA with one or more scale covariates, a common-slope mean model, listwise handling, integer frequency weights, partial F tests, coefficient tests, and adjusted group means. The API tests homogeneity of regression slopes by comparing the common-slope model with the same model augmented by every group-by-covariate interaction. It does not claim robust covariance inference or causal identification for observational groups.

For complete observations, the estimable common-slope model is

\[
Y_i = \beta_0 + \sum_{g=2}^{G}\tau_g 1(A_i=g)
      + \sum_{j=1}^{q}\gamma_j X_{ij} + \epsilon_i.
\]

The implementation fits uncentered covariate columns; this is the same fitted subspace as a centered parameterization. Therefore, treatment coefficients are contrasts at the zero point of the covariates, while the separately reported adjusted means are predictions at the analysis-sample weighted covariate means.

The joint null for the factor is \(H_0:\tau_2=\cdots=\tau_G=0\). The reported statistic is the nested-model extra-sum-of-squares test

\[
F_A = \frac{(SSE_R-SSE_F)/(G-1)}{SSE_F/(N-r_F)},
\qquad \eta_p^2 = \frac{SSE_R-SSE_F}{SSE_R},
\]

where `R` contains the covariates and intercept, `F` additionally contains treatment contrasts, and `r_F` is the full-model rank. The coefficient table uses classical homoskedastic OLS standard errors and Student-t reference distributions. Adjusted means are predictions at the weighted analysis-sample covariate means. Frequency weights are handled by square-root weighted QR and effective replicated-case degrees of freedom.

The slope-homogeneity diagnostic tests all group-by-covariate terms jointly against the common-slope model using a nested-model F test. A small p-value means that a single adjusted group effect is not an adequate summary; the engine reports the diagnostic and does not hide the assumption.

## Assumptions and boundary behavior

- Independent rows and a correctly specified linear conditional mean are required for the classical F/t inference.
- Within-group covariate relations must be adequately linear; the slope interaction test is a diagnostic for parallel slopes, not proof of model correctness.
- Classical p-values assume homoskedastic normal errors for exact finite-sample calibration. Heavy-tailed and heteroskedastic data are included in stress tests, not silently treated as exact-normal theory.
- A covariate affected by treatment, or selected after observing outcomes, can change the estimand. ANCOVA is not a substitute for randomization and does not remove unmeasured confounding.
- Singular designs, non-positive residual degrees of freedom, and zero residual variance fail explicitly. Missing rows fail by default; `na_action=omit` performs complete-case analysis.
- The group factor must have 2–64 observed levels; role names must be distinct; at most 512 expanded slope-model parameters are admitted.

## Search log (2026-12-18)

1. Query: `ANCOVA analysis of covariance Cochran 1957 Biometrics DOI assumptions homogeneity regression slopes`. Opened the original citation record and its quoted model description; verified Cochran's Biometrics citation and DOI 10.2307/2527916, common-slope linear adjustment, and the requirement that the covariate be unaffected by treatment.
2. Query: `ANCOVA recent review 2024 2025 heterogeneous slopes robust standard errors treatment effects`. Opened the 2024 BMC Medical Research Methodology comparative study (DOI 10.1186/s12874-024-02375-3); it compares ANCOVA with interaction-augmented ANHECOVA and robust sandwich variance, motivating explicit disclosure that this engine supplies classical covariance only and reports slope heterogeneity rather than claiming robust inference.
3. Query: `"Misunderstanding analysis of covariance" Miller Chapman 2001 DOI Journal of Abnormal Psychology`. Opened the APA record; verified the article, journal, pages, and DOI 10.1037/0021-843X.110.1.40. It supports the restriction that adjustment is not a remedy for nonrandomized group differences.

## References

- Cochran, W. G. (1957). Analysis of covariance: Its nature and uses. *Biometrics*, 13(3), 261–281. <DOI: 10.2307/2527916>
- Miller, G. A., & Chapman, J. P. (2001). Misunderstanding analysis of covariance. *Journal of Abnormal Psychology*, 110(1), 40–48. <DOI: 10.1037/0021-843X.110.1.40>

## Scopus coverage verification (2026-12-18)

- The official Scopus Preview source record for *BMC Medical Research Methodology* (Source ID 28110; ISSN 1471-2288) lists coverage from 2001 through 2026. The cited Gao, Liu, and Matsouaka (2024) article's publisher record confirms the journal, publication date, and DOI 10.1186/s12874-024-02375-3; 2024 falls within the Scopus source coverage. This verifies journal-level coverage for the cited publication year, not a separate article-level Scopus EID.
- The official Scopus source record for *Journal of Abnormal Psychology* (Source ID 15370; ISSN 0021-843X) lists coverage through 2021, which includes the cited Miller and Chapman (2001) publication year, and identifies coverage as discontinued. This is historical coverage, not a claim of current indexing.
- Important boundary: Scopus lists *Biometrics* coverage as 1946–1951 and 1965–2026, so 1957 is a source-year gap. That source-level observation alone did not establish an article record. A DOI-specific EID was later corroborated from a Scopus-derived reference listing and a matching Scopus Document Details page (see below); it supersedes the earlier source-only inference for this article.

Official Scopus Preview source profiles (copyable URLs): Source 28110 `https://www.scopus.com/sourceid/28110`, Source 15370 `https://www.scopus.com/sourceid/15370`, and Biometrics Source 28861 `https://www.scopus.com/sourceid/28861`. Publisher article record: [Gao et al. (2024)](https://link.springer.com/article/10.1186/s12874-024-02375-3). Source records were viewed directly; this check is at journal/source coverage level, not article-record level.

## Article-record lookup attempt (2026-12-19)

A Scopus Preview document search was attempted separately for each reference DOI: `10.2307/2527916`, `10.1037/0021-843X.110.1.40`, and `10.1186/s12874-024-02375-3`. All three DOI searches redirected to the Elsevier sign-in page before showing results. A separate Scopus-derived reference list (KISTI mirror) associated Cochran’s exact title, author, year, journal, volume, and pages with identifier `0000904703`; opening the corresponding Scopus Document Details URL loaded the matching article and displayed EID `2-s2.0-0000904703`. Thus Cochran now has a directly checked Scopus page/EID; Miller–Chapman and Gao still have no first-party EID verified. Further searches combined the two unresolved DOIs with `Scopus - Document Details`/`EID`, titles with `2-s2.0`/ORCID, and the Gao paper title with Scopus EID/KISTI terms. These surfaced generic identifier guidance, the DOI-matched OUCI secondary flag, or unrelated items, but no matching first-party EID. OUCI’s matching article pages and indexing fields remain secondary evidence for all three.

| DOI | Citation identity | Official Scopus source/year observation | OUCI article-level field | Direct Scopus Preview lookup |
|---|---|---|---|---|
| `10.2307/2527916` | Cochran (1957), *Biometrics* | Source 28861 coverage has a gap at 1957 | OUCI reports “Indexed in Scopus: Yes” (record URL: `https://ouci.dntb.gov.ua/en/works/98dLyDr9/`); title, author, DOI, journal, and year match | DOI search redirected; direct Scopus Document Details URL `https://www.scopus.com/pages/publications/0000904703` displays this article and EID `2-s2.0-0000904703` |
| `10.1037/0021-843X.110.1.40` | Miller & Chapman (2001), *Journal of Abnormal Psychology* | Source 15370 coverage through 2021 includes 2001; source is discontinued | OUCI reports “Indexed in Scopus: Yes” (record URL: `https://ouci.dntb.gov.ua/en/works/4zGA8QEl/`); title, authors, DOI, journal, and year match | Redirected to sign-in; no result/EID |
| `10.1186/s12874-024-02375-3` | Gao et al. (2024), *BMC Medical Research Methodology* | Source 28110 coverage 2001–2026 includes 2024 | OUCI reports “Indexed in Scopus: Yes” (record URL: `https://ouci.dntb.gov.ua/en/works/962vrvr9/`); title, authors, DOI, journal, and year match | Redirected to sign-in; no result/EID |

Interpretation: OUCI reports “Yes” for all three article-specific fields, but that remains secondary evidence. For Cochran, the Scopus Document Details page itself displays the matching title, author, journal, year, and EID `2-s2.0-0000904703`; this supports **1 first-party EID verified out of 3**. Miller–Chapman and Gao remain unverified at first party (their DOI searches redirected to sign-in). Source/year coverage alone is neither proof of a record nor proof of its absence.

OUCI record URLs are shown as copyable code because the hosted repository link checker received HTTP 403 responses for those pages; the records were fetched and reviewed manually. The KISTI Scopus-derived reference-list page that exposes the legacy numeric identifier is `https://scopus.kisti.re.kr/noregist/viewScopus.jsp?eid=0036188782`; its reference 8 names Cochran’s exact paper and lists `0000904703`. The KISTI page itself returned HTTP 500 when opened, so it is only corroborating discovery evidence. The corresponding first-party Scopus Document Details page at `https://www.scopus.com/pages/publications/0000904703` was independently fetched and shows the matching article with EID `2-s2.0-0000904703`.

## Follow-up search (2026-12-18)

Exact-title/DOI searches targeted Scopus Document Details pages for Miller and Chapman (2001) and Gao et al. (2024), including `site:scopus.com/pages/publications`, `EID`, and `2-s2.0` terms. The Miller search returned unrelated Scopus document pages and publisher/full-text citation records, but none matched the target article as a Scopus record. The Gao search confirmed the publisher/PubMed article identity and again surfaced OUCI's DOI-matched “Indexed in Scopus: Yes” field; no Scopus document page or EID matched Gao's DOI. Publisher, PubMed, and OUCI results are identity/secondary evidence only, not first-party Scopus article-record verification. No EID count changes: ANCOVA remains **1/3**, with Miller–Chapman and Gao unresolved.

## Scopus/KISTI access follow-up (2026-12-18)

Ran exact-DOI searches scoped to Scopus-hosted Document Details URLs, university repository records carrying Scopus links/EIDs, and `scopus.kisti.re.kr/noregist` pages for Miller–Chapman and Gao. The repository/KISTI search results were unrelated records; none matched either DOI and title. I also opened Scopus Preview DOI-search URLs for both references directly. Both redirected to the Elsevier sign-in prompt before displaying results. These are access/search outcomes only—not evidence that either article is absent, and not first-party EID verification. EID status remains **1/3** (Cochran only). I also fetched the DOI-matched OUCI pages for Miller–Chapman and Gao directly: they show secondary “Indexed in Scopus: Yes” fields, but provide no Scopus EID or first-party document page. Those fields therefore do not change the verification count.

## Exact-DOI Scopus-page search follow-up (2026-12-18)

Ran exact DOI web searches restricted to `site:scopus.com/pages/publications/` for Miller–Chapman (`10.1037/0021-843X.110.1.40`) and Gao et al. (`10.1186/s12874-024-02375-3`). The search engine returned Scopus Document Details URLs for unrelated documents, including a BMC Medicine article with a different DOI; none of the returned pages matched either target’s DOI/title/authors. No EID is accepted from these results. These search results do not establish absence: Miller–Chapman and Gao remain unresolved at first party, and the count remains **1/3**. I fetched the returned official Scopus Document Details candidates as a cross-check (Miller query: EIDs `105038693123`, `84933556240`, `33845981875`; Gao query: `85168563853`, `85051087421`). Every fetchable page showed a different title and DOI. These are rejected as mismatches, not evidence that either target is absent. No new target EID verified.

## EID-search continuation (2026-12-18)

Repeated title-and-DOI searches asking explicitly for a “Scopus ID” or EID did not produce a DOI-matched Scopus Document Details page for Miller–Chapman (2001) or Gao et al. (2024). This is a failed discovery attempt, not evidence of absence. Primary publisher pages independently confirm the article metadata (APA PsycNET for Miller–Chapman; Springer/BMC for Gao), but neither provides a Scopus EID. The OUCI “Yes” flags remain secondary claims. One recent article's reference list reports a Scopus citation count for Gao's paper, but this is a third-party/citing-article reference-list statement and is not a first-party document record or EID for Gao; it does not change the count. ANCOVA remains **1/3 first-party EIDs verified** (Cochran only).

## Broad EID discovery attempt (2026-12-18)

To maximize discovery without using third-party indexing claims as verdicts, I ran exact DOI searches for both unresolved ANCOVA references with `2-s2.0`, “Scopus EID/ID,” “AN - SCOPUS,” Scopus publication/inward-record URL patterns, and repository-export metadata patterns; I also ran exact-title searches for the same Scopus URL and record markers. Results included generic Scopus API documentation, citation references to the papers, or EIDs for other publications; none tied a candidate Scopus document page/EID to either target. The Scopus Preview results URI was then opened directly for each DOI (`results/results.uri?...st1=<DOI>`). Both URLs resolved to Elsevier's “Welcome / Enter your email to continue with Scopus” identity page, so no result list or article-level metadata was available. This is an access block and not an absence result. Publisher metadata remains independently confirmed (APA for Miller–Chapman; Springer/BMC for Gao); OUCI reports “Yes” for each but is secondary. **No EID count change: 1/3**.

## Elsevier Pure portal discovery check (2026-12-18)

Searched Elsevier Pure-hosted institutional research portals for the exact Miller–Chapman title and Gao's title/DOI as a further route to Scopus-linked publication records. Results returned unrelated Pure records; no exact target entry with a Scopus document link or EID was surfaced. An exact-title web result for Miller–Chapman again led to APA/third-party bibliographic metadata only. No target EID verified; both remain unresolved.

## Google/Google Scholar discovery pass (2026-12-18)

At the user's direction, discovery used Google-indexed web results and Google Scholar rather than publisher pages. Exact-title searches included target title + `2-s2.0`, “Scopus EID/ID,” and `site:scopus.com/pages/publications`; additional Scholar lookup queries were attempted. Google surfaced Scopus Document Details candidates for Miller–Chapman (`85049670418`) and Gao (`0000057635`), but opening those first-party records showed different articles/DOIs (“Accessibility: measurement and application in transportation planning,” DOI `10.1080/01441647.2018.1492778`; “The Randomization Theory of Experimental Inference,” DOI `10.1080/01621459.1955.10501979`). Rejected as unrelated. Google/Scholar also surfaced bibliographic/abstract entries and repository/aggregator copies, none with a target EID. Therefore **no count change (1/3)**; do not treat Google Scholar or aggregator listings as Scopus verification.

## Software-manual and GitHub discovery continuation (2026-12-18)

Following the request to search statistical-software documentation and GitHub, exact titles/DOIs were searched with Stata, EViews, SPSS, and GitHub terms; additional DOI-only GitHub searches were made. Google-indexed results included Semantic Scholar/PMC/repository copies of bibliographic metadata, but no target-specific Scopus EID. The Scopus snapshot extraction GitHub repository explains EID data structure generally; it does not expose the target documents' records. No Scopus candidate for these two targets was found through these routes. **Count unchanged: 1/3**.

## User-supplied article PDFs reviewed (2026-12-19)

Received `cochran1957.pdf`, `miller2001.pdf`, and `s12874-024-02375-3.pdf`. Text extraction confirms Cochran's title/author and JSTOR stable ID, Miller & Chapman's title/authors/DOI, and Gao, Liu & Matsouaka's actual title, “When does adjusting covariate under randomization help? A comparative study on current practices,” with DOI `10.1186/s12874-024-02375-3`. Correction to an earlier conversational response: I incorrectly supplied a different Gao title; the supplied paper's correct title is the one above. No Scopus/EID string was found in these PDF text layers. These article files corroborate bibliographic identity, not article-level Scopus indexing. No count change (1/3 ANCOVA).

## First-party Scopus EIDs verified from supplied PDFs' DOI identifiers (2026-12-19)

A new direct-first-party route succeeded: Elsevier's API DOI retrieval returned an EID for the exact Miller, Gao, and Olson DOI values, and each corresponding official Scopus Document Details page was opened and checked against the target title, DOI, authors, journal, and year:

- Miller & Chapman (2001), DOI `10.1037/0021-843X.110.1.40`: EID `2-s2.0-0035095424`; official record `https://www.scopus.com/pages/publications/0035095424`.
- Gao, Liu & Matsouaka (2024), DOI `10.1186/s12874-024-02375-3`: EID `2-s2.0-85207999886`; official record `https://www.scopus.com/pages/publications/85207999886`.

These official Scopus pages display the matching titles and DOIs. ANCOVA first-party verification is now **3/3** (Cochran `2-s2.0-0000904703`, Miller–Chapman `2-s2.0-0035095424`, and Gao `2-s2.0-85207999886`). This is positive evidence of inclusion, independent of OUCI's secondary fields. The user has directed that no further searches are needed; no additional lookup is being performed.
