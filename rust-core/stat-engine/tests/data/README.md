# NIST StRD polynomial regression fixtures

These fixtures are embedded only in the `stat-engine` test binary; they are not runtime assets and are not packaged into the Android library. The regression test uses the full observation sets and certified coefficient estimates/standard errors for the high-difficulty polynomial examples:

- `Wampler1.dat`: 21 observations, intercept plus powers x¹ through x⁵.
- `Filip.dat`: 82 observations, intercept plus powers x¹ through x¹⁰.

The source snapshots and their provenance are recorded in `tools/oracle_r/nist/README.md`: copies from `mathnet-numerics` commit `572ac3a74b09b227360549b80b2d065fd05cda2a`, with SHA-256 `6e86af8620ba02368f0c61ee4065bf00e63e828a1b4914979747195c41e7a976` (Wampler1) and `1e8cb9a4644b1c6a8b1038eb46c59543814fa2a8d1ca31cb833040a75bf6a151` (Filip). Trailing whitespace was removed for the CORE-owned copies; their normalized SHA-256 values are `230d314c3f1b81437ec0b9c4849300fc8b4785e484cfbd4eddb771eea9bb63c9` (Wampler1) and `5447c3d3e114ac2e1e7dfeb0f646edd903a97e6d500ffb5b5b5437f9e91b75d3` (Filip).

The existing NIST source-verification workflow compared the polynomial snapshots' numeric observations and certified values against the NIST source in run `50043004839`; this is not byte-for-byte verification of the entire files. The tests compare every OLS coefficient estimate and classical standard error with the certified values using the unchanged diagnostic bound `1e-10 * max(1, abs(certified))`, including the `1e-10` absolute floor for Wampler1's zero standard errors.
