# NIST StRD linear-regression fixtures

These two small datasets are embedded only in the `stat-linalg` test binary; they are not runtime assets and are not packaged into the Android library.

- `Norris.dat`: 36 observations, intercept plus one predictor; NIST certified `B0` and `B1` values.
- `NoInt1.dat`: 11 observations, no intercept; NIST certified `B1` value.

The source copies were verified against [`mathnet-numerics` at commit `572ac3a74b09b227360549b80b2d065fd05cda2a`](https://github.com/mathnet/mathnet-numerics/tree/572ac3a74b09b227360549b80b2d065fd05cda2a/data/NIST): their upstream SHA-256 values were `cc3fd14d1c5fa891d5653000c9d7732c30db842cca49fc051abde1c19d67ab7d` (`Norris.dat`) and `4fc3255e9f2553e8961aafb23d0fa2b50899e898c43a29d486d80c4a28049913` (`NoInt1.dat`). The committed copies have only trailing whitespace and the final blank line removed to satisfy the repository's whitespace checks; their normalized SHA-256 values are:

- `Norris.dat`: `1064c688e781de9da3e71171fcf7bde5ba70e647bc8fc356ebb02d117ebb2f66`
- `NoInt1.dat`: `f89662e87c3b08425294c61c0d333364919be5c120031b4852aca9f44edd4653`

The copied files identify the underlying NIST/ITL Statistical Reference Datasets and cite their procedures. This sandbox did not retrieve either file from the NIST primary host or verify byte identity against that host. The tests compare fitted coefficients with the certified values in each fixture using the Charter's absolute tolerance of `1e-10`; this does not establish all NIST statistics or a Rust-vs-R comparison.
