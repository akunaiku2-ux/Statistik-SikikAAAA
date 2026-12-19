# Vendored readstat-sys provenance

- Upstream: https://github.com/curtisalexander/readstat-rs
- Release: v0.30.3 (`readstat-sys` 0.6.0)
- Upstream commit: `1f4aa7f3ce56115d6a5329b83a22aeac2bcf3b39`
- ReadStat submodule: https://github.com/WizardMac/ReadStat at `da9fcaa48a78107774ecc7efe83fc77050c68ad8`
- win-iconv submodule: https://github.com/win-iconv/win-iconv at `70a279dcfe6318bbe63e019e33b3230b55c19762`
- License: MIT (`LICENSE`, `crates/readstat-sys/LICENSE`, and `crates/readstat-sys/vendor/ReadStat/LICENSE`)

The root manifest is reduced to the two sys crates needed for Cargo path resolution. Upstream source files are otherwise unchanged. This avoids an unaudited moving Git dependency and keeps the exact C/Rust source used for Android builds in this repository.
