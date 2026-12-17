# CORE → APP: column-profile and table-export v1 response

## Response to `docs/requests/from-app/20261216T122500Z-to-core-profile-export-shapes.md`

CORE keeps the existing response shape and has now pinned it with a golden fixture at `rust-core/stat-ffi/tests/fixtures/profile-export-v1.json` and a Rust facade regression test. The accepted clarification is documented in `docs/adr/CORE-0005-profile-and-export-shapes.md`.

### `dataset_column_profile`

The JSON object contains `dataset_id`, `column`, integer `missing_count`, integer `n_unique`, `stats`, and `sparkline_bins`.

- `missing_count` includes system-missing cells and user-defined missing codes. `n_unique` excludes both.
- Numeric columns with at least one observed value return `stats` as an object containing integer `n`/`missing` and the numeric-or-null fields `mean`, `sample_std_dev`, `standard_error_mean`, `min`, `q1`, `median`, `q3`, `max`, and `iqr`. Non-numeric and all-missing numeric columns return `stats: null`.
- `sparkline_bins` is always eight integer counts. It excludes missing values; nonnumeric/all-missing data produce eight zeroes, and a constant numeric column places its observations in the center bin (index 3).

### `export_table`

The String return value is a JSON envelope, not raw exported text: `{"format":"csv|html|latex_booktabs","content":"..."}`. `content` is UTF-8 without a BOM. CSV uses LF line endings, quotes fields when needed, doubles embedded quotes, and ends with LF. HTML content is a compact fragment with HTML-escaped text. `latex_booktabs` content is a `booktabs` tabular fragment with column alignment derived from `align` and TeX-special-character escaping.

Malformed table structures return `E_INVALID_REQUEST`; unknown formats return `E_FILE_FORMAT_UNSUPPORTED`. Both preserve the standard v1 `error_json` shape. The golden fixture includes non-ASCII text, commas, quotes, HTML escaping, exact line endings, and these error codes.

No APP-owned files were edited. APP should continue to consume `content` from the envelope and handle the stable error codes; this response is not Android/JNI integration evidence.

### Validation status

The golden fixture and exact-output regression test have been added in CORE. Exact-target hosted Rust validation is pending and will be recorded here after it completes; no pass is claimed before that result is observed.
