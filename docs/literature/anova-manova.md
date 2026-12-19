# One-way MANOVA: Pillai-Bartlett test

## Scope

The engine method `general.anova.manova` compares group mean vectors for 2–64 numeric scale responses and one nominal/ordinal factor. It reports the Pillai-Bartlett trace, Rao's approximate F transformation, effective sample size, and listwise-deletion warnings. It is a one-factor multivariate general linear model; it does not claim factorial MANOVA, covariate-adjusted MANCOVA, Box's M, canonical discriminant follow-ups, or robust covariance tests.

For complete cases, let \(\bar y_g\) and \(\bar y\) denote group and grand mean vectors. The hypothesis and error sums-of-squares-and-cross-products matrices are

\[
H=\sum_g n_g(\bar y_g-\bar y)(\bar y_g-\bar y)^T,
\qquad E=\sum_g\sum_{i\in g}(y_i-\bar y_g)(y_i-\bar y_g)^T.
\]

For nonzero roots \(\lambda_j\) of \(E^{-1}H\), the reported statistic is

\[
V=\operatorname{tr}\{H(E+H)^{-1}\}
 = \sum_j\frac{\lambda_j}{1+\lambda_j}.
\]

With response dimension \(p\), hypothesis degrees of freedom \(h=G-1\), error degrees of freedom \(v_E=N-G\), \(s=\min(p,h)\), \(m=(|p-h|-1)/2\), and \(n=(v_E-p-1)/2\), the Rao transformation used here is

\[
df_1=s(2m+s+1),\quad df_2=s(2n+s+1),\quad
F=\frac{df_2}{df_1}\frac{V}{s-V}.
\]

The upper-tail probability is evaluated as the regularized incomplete beta function at \(x=df_2/(df_2+df_1F)\), with parameters \((df_2/2,df_1/2)\). Eigenvalues are obtained from the symmetric generalized problem using a Cholesky whitening transform; the implementation does not form \(E^{-1}\) and rejects a singular residual SSCP matrix instead of silently regularizing it. Integer frequency weights use replicated-case SSCP contributions and effective N.

## Assumptions and boundary behavior

- Independent observations and multivariate normal errors with common within-group covariance matrices provide the classical finite-sample model.
- Pillai's trace is selected as the sole default omnibus statistic because comparative robustness studies support it as a broadly conservative option under covariance heterogeneity and nonnormality; that does not make it robust to arbitrary violations.
- Missing values fail by default; `na_action=omit` applies complete-case deletion.
- At least two observed groups and positive-definite residual SSCP are required. Exact or numerically singular response combinations, insufficient residual degrees of freedom, overflow, and undefined F approximations fail explicitly.
- Outcome transformations or dimension reduction may be needed for highly correlated responses. No univariate follow-up p-values are emitted, avoiding an implicit multiple-testing policy.

## Search log (2026-12-18)

1. Query: `MANOVA Wilks 1932 Pillai 1955 journal DOI exact test criteria Rao approximation`. Opened Project Euclid's Annals of Mathematical Statistics record and publisher references; verified Pillai's citation/DOI 10.1214/aoms/1177728599 and the characteristic-root basis of the criteria. Verified Wilks' Biometrika citation/DOI 10.1093/biomet/24.3-4.471.
2. Query: `MANOVA robustness Pillai trace Wilks lambda sample size heteroscedasticity review journal DOI`. Opened the JASA publisher record for Olson (1974); verified DOI 10.1080/01621459.1974.10480224 and the simulation conclusion that Pillai-Bartlett trace is comparatively robust to nonnormality and heterogeneous covariance matrices.
3. Query: `R stats documentation manova summary.manova Pillai Wilks Hotelling Rao degrees of freedom`. Opened the R stats manual page for `summary.manova`; verified its default Pillai statistic, the four traditional test choices, approximate-F reporting, and the tolerance warning for rank-deficient residual responses. The implementation uses the documented one-way Pillai transformation, not package source code.

## References

- Wilks, S. S. (1932). Certain generalizations in the analysis of variance. *Biometrika*, 24(3–4), 471–494. <DOI: 10.1093/biomet/24.3-4.471>
- Pillai, K. C. S. (1955). Some new test criteria in multivariate analysis. *The Annals of Mathematical Statistics*, 26(1), 117–121. <DOI: 10.1214/aoms/1177728599>
- Olson, C. L. (1974). Comparative robustness of six tests in multivariate analysis of variance. *Journal of the American Statistical Association*, 69(348), 894–908. <DOI: 10.1080/01621459.1974.10480224>
- R Core Team. `summary.manova` documentation, R `stats` package. <R `stats::summary.manova` documentation (ETH Zurich mirror)>

## Scopus coverage verification (2026-12-18)

- The official Scopus Preview source record for the *Journal of the American Statistical Association* (Source ID 12094; ISSN 0162-1459, E-ISSN 1537-274X) lists coverage from 1922 through 2026. The publisher record confirms Olson's cited MANOVA robustness article (DOI 10.1080/01621459.1974.10480224) appeared in volume 69 (1974), which is within the Scopus source coverage. This verifies journal-level coverage for the cited publication year, not a separate article-level Scopus EID.
- The official Scopus Preview profile for *Biometrika* (Source ID 15049) did not list 1932 in its source-coverage years; accordingly, the Wilks (1932) reference is not treated as covered by that source-year evidence.
- Pillai (1955) appeared in *The Annals of Mathematical Statistics* (ISSN 0003-4851). The official Scopus Sources search by that ISSN returned zero source rows in the query checked; this source-list result does not establish whether an individual historical document record exists. Neither legacy paper is counted as a Scopus-indexed method reference on the evidence available.

Official Scopus Preview source profile (copyable URL): JASA Source 12094 `https://www.scopus.com/sourceid/12094`. Publisher article record was checked by DOI 10.1080/01621459.1974.10480224. The source record was viewed directly; this check is at journal/source coverage level, not article-record level.

## Article-record lookup attempt (2026-12-19)

A Scopus Preview document search was attempted separately for each reference DOI: `10.1093/biomet/24.3-4.471`, `10.1214/aoms/1177728599`, and `10.1080/01621459.1974.10480224`. All three Scopus Preview DOI searches redirected to the Elsevier sign-in page before showing document results or an EID. The source finder query `https://www.scopus.com/sources?issn=00034851` returned zero results for the Annals of Mathematical Statistics ISSN. A subsequent DOI-exact lookup in OUCI surfaced matching article metadata and OUCI’s article-level Scopus-indexing field for all three; this secondary aggregator result is recorded below and does not replace a first-party Scopus record.

| DOI | Citation identity | Official Scopus source/year observation | OUCI article-level field | Direct Scopus Preview lookup |
|---|---|---|---|---|
| `10.1093/biomet/24.3-4.471` | Wilks (1932), *Biometrika* | Source 15049 coverage listing does not include 1932 | OUCI reports “Indexed in Scopus: Yes” (record URL: `https://ouci.dntb.gov.ua/en/works/4YYg5584/`); title, author, DOI, journal, and year match | Redirected to sign-in; no result/EID |
| `10.1214/aoms/1177728599` | Pillai (1955), *The Annals of Mathematical Statistics* | Source finder query for ISSN 0003-4851 returned zero source rows | OUCI reports “Indexed in Scopus: No” (record URL: `https://ouci.dntb.gov.ua/en/works/9jDjZeN4/`); title, author, DOI, journal, and year match | Redirected to sign-in; no result/EID |
| `10.1080/01621459.1974.10480224` | Olson (1974), *Journal of the American Statistical Association* | Source 12094 coverage 1922–2026 includes 1974 | OUCI reports “Indexed in Scopus: Yes” (record URL: `https://ouci.dntb.gov.ua/en/works/4zNJ0XV4/`); title, author, DOI, journal, and year match | Redirected to sign-in; no result/EID |

Interpretation: OUCI presents DOI-matched article records and reports “Yes” for Wilks and Olson and “No” for Pillai. This is article-level secondary evidence, but OUCI is not Scopus and no first-party Scopus document page/EID was accessible for confirmation. Record the secondary status as **2 reported yes, 1 reported no; first-party EID verified: 0/3**. Neither the source-year gap/zero-row query nor the login redirect proves an individual document absent; likewise source coverage alone does not prove that an article has a record.

OUCI record URLs are shown as copyable code because the hosted repository link checker received HTTP 403 responses for all six OUCI pages; the records were fetched and reviewed manually. This access behavior does not change the recorded metadata or its secondary-source status.


## Scopus article-record verification update (2026-12-18)

No first-party Scopus EID was verified for the three MANOVA references in this continuation. Exact-title/DOI searches, including Scopus/KISTI-indexed page searches, returned no matching records; unrelated results were rejected as non-evidence. Further searches combined the three DOIs with `Scopus - Document Details`/`EID`, titles with `2-s2.0`/ORCID, and the historical titles with author/page-range and EID queries. Results were publisher citation pages, secondary references, or unrelated Scopus items; no matching first-party EID surfaced. Direct DOI searches previously redirected to Elsevier sign-in. Neither outcome establishes article absence. OUCI's DOI-matched fields remain secondary reports (“Yes” for Wilks and Olson; “No” for Pillai), not first-party Scopus records. Thus first-party EID verification remains **0/3** for MANOVA.

## Follow-up search (2026-12-18)

Exact-title/DOI queries targeted Scopus Document Details pages for Wilks (1932), Pillai (1955), and Olson (1974), including `site:scopus.com/pages/publications`, `EID`, and `2-s2.0`. The searches returned the Oxford publisher page for Wilks, a Wiley article citing Pillai's DOI (not a record for Pillai), and the Taylor & Francis publisher page for Olson, but no matching Scopus document page or EID. A Scopus-targeted Olson query also surfaced unrelated Scopus document pages, rejected because their titles/DOIs did not match the target. These publisher pages confirm citation identity only; the Wiley citation and OUCI fields are secondary. No EID count changes: MANOVA remains **0/3**.

## Scopus/KISTI access follow-up (2026-12-18)

Ran exact-DOI searches scoped to Scopus-hosted Document Details URLs, university repository records carrying Scopus links/EIDs, and `scopus.kisti.re.kr/noregist` pages for Wilks, Pillai, and Olson. The returned KISTI/university repository records were unrelated; none matched the target title and DOI. I also opened Scopus Preview DOI-search URLs directly for all three references. Each redirected to the Elsevier sign-in prompt before displaying results. These are access/search outcomes only—not evidence that any article is absent, and not first-party EID verification. EID status remains **0/3**. I also fetched the DOI-matched OUCI pages for Wilks, Pillai, and Olson directly: OUCI reports “Yes” for Wilks and Olson and “No” for Pillai, but provides no Scopus EID or first-party document page. These secondary fields do not change the verification count.

## Exact-DOI Scopus-page search follow-up (2026-12-18)

Ran exact DOI web searches restricted to `site:scopus.com/pages/publications/` for Wilks (`10.1093/biomet/24.3-4.471`), Pillai (`10.1214/aoms/1177728599`), and Olson (`10.1080/01621459.1974.10480224`). Results included Scopus Document Details records for unrelated documents, with different titles and DOIs; none matched a target citation. No EID is accepted from these results. Search-engine results that do not match the target article, including pages that do not expose their record metadata, are not evidence of article absence. All three remain unresolved at first party; MANOVA stays **0/3**. I fetched the returned Scopus Document Details candidates as a cross-check. For Wilks, fetched candidates `85087068641`, `0017133178`, `105040018128`, `0038183179`, `1542291026`, and `0021773569` all displayed other titles/DOIs. For Pillai, `85131294309`, `51549090039`, and `105039256012` likewise displayed different records; candidate `84864984665` returned “Page could not be loaded” and remains unassessed. For Olson, candidate pages `85117587678` and `79951745351` displayed unrelated records. The mismatches and the load failure do not establish absence and no candidate EID is attributed to any target.

## EID-search continuation (2026-12-18)

Repeated title-and-DOI searches asking explicitly for “Scopus ID” or EID did not produce DOI-matched Scopus Document Details pages for Wilks (1932), Pillai (1955), or Olson (1974). Search results again surfaced the publisher records—Oxford Academic for Wilks, Project Euclid for Pillai, and Taylor & Francis for Olson—which confirm bibliographic identity, not Scopus article indexing. The OUCI DOI-matched fields (“Yes” for Wilks and Olson; “No” for Pillai) remain secondary aggregator claims. Unrelated Scopus results and citation/reference-list mentions were rejected as not being first-party records for these targets. No absence inference is warranted. MANOVA remains **0/3 first-party EIDs verified**.

## Broad EID discovery attempt (2026-12-18)

To maximize discovery, I ran exact DOI searches for Wilks, Pillai, and Olson with `2-s2.0`, “Scopus EID/ID,” “AN - SCOPUS,” Scopus publication/inward-record URL patterns, and repository-export metadata patterns; I also ran exact-title searches for the same URL and record markers. These returned unrelated Scopus identifiers, citation mentions, or publisher metadata, not a candidate first-party record for any target. The Scopus Preview `results/results.uri?...st1=<DOI>` URL was opened directly for each DOI; all three resolved to Elsevier's “Welcome / Enter your email to continue with Scopus” identity page before showing document results. This confirms an access limitation only. Publisher records verify bibliographic identity (Oxford Academic for Wilks, Project Euclid for Pillai, Taylor & Francis for Olson); OUCI remains secondary (“Yes” for Wilks and Olson, “No” for Pillai). **No EID count change: 0/3**.

## Elsevier Pure portal discovery check (2026-12-18)

Searched Elsevier Pure-hosted institutional research portals for the exact titles of Wilks, Pillai, and Olson, and separately searched exact titles with Scopus-record terms. Results included unrelated Pure entries and third-party pages citing the historical works, not target publication records with Scopus EIDs. In particular, a DOI-matched OUCI item for a 1998 history article merely cites Wilks (1932), and ScienceDirect/PubMed-style references likewise mention Pillai or Olson in bibliographies; none is a Scopus record for the cited target. No target EID verified; all three remain unresolved.

## Google/Google Scholar discovery pass (2026-12-18)

At the user's direction, discovery used Google-indexed web results and Google Scholar rather than publisher pages. Exact-title searches included target title + `2-s2.0`, “Scopus EID/ID,” and `site:scopus.com/pages/publications`; additional Scholar lookup queries were attempted. Google surfaced Scopus Document Details candidates for Wilks (`85052632777`) and Pillai (`105028862629`), but first-party pages showed unrelated records: “Metabolic syndrome and weight management programs in primary care” (DOI `10.1071/PY18021`) and “The Influence of Nanodiamonds and Aluminum Oxide Nanoparticles on the Structure and Properties of High-Strength Concrete” (DOI `10.28991/CEJ-2025-011-12-08`). Rejected as mismatches. For Olson, Google results returned a Semantic Scholar summary and a MaRDI/zbMATH entry, not a target Scopus EID. Other Google/Scholar results were citation mentions or unrelated records. Therefore **no count change (0/3)**; third-party metadata is discovery context only, not Scopus verification.

## Software-manual and GitHub discovery continuation (2026-12-18)

Following the request to search statistical-software documentation and GitHub, exact titles/DOIs were searched with Stata, EViews, SPSS, and GitHub terms; additional DOI-only GitHub searches were made. Stata's official MANOVA manual indexes a reference to Wilks (1932); IBM SPSS Statistics documentation cites Olson (1974) as a methodological reference. These are software documentation citations to the articles, not Scopus document records. Searches also returned third-party bibliography entries mentioning Pillai and Olson, and Scopus-related GitHub code/examples unrelated to the target EIDs. No DOI-matched target EID was found through these routes. **Count unchanged: 0/3**.

## User-supplied article PDFs reviewed (2026-12-19)

Received `wilks1932.pdf`, `pillai1955.pdf`, and `olson1974.pdf`. Extractable text from Wilks and Olson confirms the target article identities and Olson DOI. The supplied `pillai1955.pdf` appears to be image/scanned-only for text extraction (only JSTOR boilerplate extracted); its identity is consistent with the filename and requested Pillai (1955) reference, but could not be independently confirmed from its text layer. No Scopus/EID string was found in the extractable text layers. These PDFs corroborate article identity, not Scopus indexing. No count change (0/3 MANOVA).

## First-party Scopus EID verified from supplied PDF's DOI (2026-12-19)

Elsevier's API DOI retrieval returned a Scopus document identifier for Olson's exact DOI; the corresponding official Scopus Document Details page was opened and its title, DOI, author, journal, volume/issue/pages, and year all match the target:

- Olson (1974), DOI `10.1080/01621459.1974.10480224`: EID `2-s2.0-84919348797`; official record `https://www.scopus.com/pages/publications/84919348797`.

MANOVA first-party verification is now **1/3**. The official record provides positive first-party evidence for Olson; OUCI's secondary field also says yes but is not the basis for the EID. Wilks and Pillai remain unresolved at first party; failed lookups do not establish absence. OUCI currently reports Wilks “Yes” and Pillai “No,” but neither field is first-party.

The user has directed that no further searches are needed. Accordingly, no more Scopus searches will be performed in this audit. Keep Wilks and Pillai labelled unresolved (not absent), and do not promote MANOVA to 100% complete until acceptable evidence for these two references is already available.
