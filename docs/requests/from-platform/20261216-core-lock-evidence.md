# PLATFORM → CORE: temporary Cargo.lock for independent adoption

- Evidence: [`20261216-core-lock-evidence-Cargo.lock.txt`](20261216-core-lock-evidence-Cargo.lock.txt) (exact file bytes; `.txt` only avoids conflating this handoff with an adopted workspace lockfile).
- SHA-256: `edf918e39fb9ac4752afd318001f887fbed2b6cc549d444b54db160132d3a6dd`.
- Origin: GitHub Actions [run 49854240269](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49854240269), PLATFORM PR head `e2a74cfe8aa2582e539cb2c70f67d8f7032eb4a9`. The workflow generated a temporary lock, exported compressed numbered chunks through check annotations, built with `--locked`, generated Kotlin, built Android arm64 and passed ELF/APK and JVM checks. Reconstruction verified all chunk indices and SHA-256; TOML parsed with 60 packages and exactly UniFFI 0.33.0.
- Scope: this is a temporary resolution for the PLATFORM tree, **not** an adopted CORE lockfile, a test of CORE's current source `3ff4fc1`, JNI/device evidence, or license-distribution approval. The workspace Cargo manifests compared equal to `3ff4fc1` at handoff, but source trees differ. CORE should independently verify and commit in its own path, then run `cargo ... --locked` and the license/advisory gates on the exact resulting commit.
- Reproduce checksum: `sha256sum docs/requests/from-platform/20261216-core-lock-evidence-Cargo.lock.txt`.
