# Progres CORE

**Diperbarui:** 2026-12-16 (UTC)
**Fase aktif:** C1 — fondasi numerik awal tersedia; walking skeleton FFI belum dimulai.
**Status keseluruhan:** belum selesai; source Rust ditulis tetapi belum dikompilasi atau dites oleh Rust.

## Ruang kerja dan hasil

- Branch sesi: `arena/d83567af-statistik-sikikaaaa` (branch aktif yang diwajibkan lingkungan; tidak berpindah branch).
- Remote: `origin https://github.com/akunaiku2-ux/Statistik-SikikAAAA.git`; `git fetch --all --prune` selesai dengan exit 0. Remote yang terlihat saat audit hanya `main` pada commit awal `ac628e575059ab64a558ac4e43b67a1c407213e2`.
- `gh repo view akunaiku2-ux/Statistik-SikikAAAA --json nameWithOwner,defaultBranchRef,url` mengonfirmasi repo dan default branch `main`.
- Pada lanjutan sesi, PR #1 CORE dilaporkan `MERGED` oleh GitHub. `git fetch --all --prune` lalu `git merge --ff-only origin/main` memperbarui branch aktif (tanpa pindah branch) ke merge commit `8c693d1`; PR APP #3 dan PLATFORM #2 juga sudah berada di riwayat `origin/main`.
- `gh issue list --repo akunaiku2-ux/Statistik-SikikAAAA --label for:core --state open --limit 100` dan daftar seluruh issue terbuka kosong. Label `for:core`/`for:platform` belum tersedia; permintaan lintas-agen memakai fallback file sesuai A.6.
- Master prompt asli disalin tanpa perubahan ke `docs/progress/core-master-prompt.md`. `sha256sum` sumber dan salinan sama: `48e9ce5685f4dc250273d828ecdfd9af36fdec7ec128d1de531f5b448ff1b42e`.
- Keputusan bootstrap dan konfigurasi awal target 16 KB dicatat di `docs/adr/CORE-0001-arsitektur.md` dan `rust-core/.cargo/config.toml`.
- Fondasi awal `rust-core/stat-linalg` dibuat tanpa dependency: Matrix row-major, operasi transpose/multiply, Householder thin QR, pemeriksaan rank/non-finite, dan solusi least-squares; enam tes unit ditulis, termasuk skala campuran `1e-9`/`1e9`. Workspace saat ini hanya memuat crate ini, bukan walking skeleton A.7.1.
- Audit lingkungan dan jalur pemulihan toolchain diperbarui di `docs/blockers/core.md`.
- Temuan lisensi GPLv3 dikirim ke PLATFORM melalui `docs/requests/from-core/20261216T113154Z-to-platform-license-policy.md`; tidak ada file di wilayah PLATFORM yang diubah.

## Bukti pemeriksaan lingkungan

- `rustc --version`, `cargo --version`, `cargo ndk --version`, `rustup target list --installed`, dan `R --version`: executable tidak ditemukan.
- `ANDROID_NDK_HOME`/`ANDROID_NDK_ROOT`: tidak diset. Cache `${CARGO_HOME:-$HOME/.cargo}/registry/src`: tidak tersedia.
- `dpkg-query -W rustc cargo`: paket tidak ditemukan; `apt-get install --dry-run --no-download rustc cargo`: `E: Unable to locate package rustc` dan `cargo`.
- Parser `tree-sitter==0.25.2` + grammar `tree-sitter-rust==0.24.2` mengenali `rust-core/stat-linalg/src/lib.rs` sebagai `source_file`, dengan 0 node syntax error/missing. Python `tomllib` mem-parsing dua `Cargo.toml` dan `.cargo/config.toml`.
- `python3 -m unittest discover -s qa/guard -p 'test_*.py' -v`: 3 tes PLATFORM lulus. Ini bukan tes CORE.
- Aritmetika Householder yang direplikasi independen di Python (bukan Rust): contoh umum memberi galat rekonstruksi relatif `7.22e-16` dan ortogonalitas `6.66e-16`; kasus kolom berskala campuran memberi koefisien `[9.999999999999996e-10, 1000000000.0]` dan galat rekonstruksi relatif `8.27e-25`; skala seragam `1e-9` dan `1e9` menghasilkan koefisien `[5.5, 0.5000000000000001]`.
- `cargo fmt`, `cargo clippy`, `cargo test`, `cargo ndk`, dan `readelf` pada binary CORE **belum dijalankan**; gerbang B.8 tetap belum diverifikasi.

## Tahapan

| Fase | Status | Catatan |
|---|---|---|
| C0 — Audit sandbox & fondasi keputusan | **Sebagian selesai** | Repo, branch, issue, toolchain, NDK, dan lisensi diaudit. ADR/progres/traceability dibuat. Pemilihan versi dependensi dan validasi 16 KB masih terblokir. |
| C1 — Walking Skeleton | **Dimulai; belum selesai / belum terverifikasi** | Satu crate numerik tanpa dependency (Matrix, QR, least-squares) dan enam tes unit tertulis. Belum ada compiler untuk menjalankan tes; empat crate, UniFFI, JSON contract, dataset, Job, katalog, deskriptif, dan OLS end-to-end belum ada. |
| C2 — Mesin data & I/O | Belum dimulai | Bergantung pada toolchain, pemilihan dependensi, dan keputusan lisensi. |
| C3 — Statistik umum/multivariat | Belum dimulai | Riset sitasi dan fixture belum dilakukan; tidak ada klaim metode. |
| C4 — Ekonometrika & kausal | Belum dimulai | Riset dan implementasi belum dilakukan. |
| C5 — PLS-SEM/PLSc/CB-SEM | Belum dimulai | Riset dan implementasi belum dilakukan. |
| C6 — Bahasa skrip & ekspor | Belum dimulai | Belum ada interpreter atau ekspor. |
| C7 — Pengerasan & Completion Audit | Belum dimulai | Belum ada tes/benchmark biner; traceability saat ini adalah audit awal, bukan DoD selesai. |

## Publikasi Git

- Commit `e4e00f9` (`core: persist master prompt and record bootstrap audit`) dan `0df90ca` (`core: record initial bootstrap publication`) dibuat dan berhasil dipush ke branch aktif.
- `git push origin arena/d83567af-statistik-sikikaaaa` selesai dengan exit 0; GitHub mengonfirmasi branch baru di origin.
- `gh pr view 1` melaporkan PR #1 berstatus `MERGED` pada `2026-12-16T11:36:14Z`, merge commit `8c693d14d78ae1646613f2313aeb17d54171c8ab`. Branch aktif di-fast-forward ke `origin/main`; perintah merge PR tidak dijalankan dari sesi ini.
- Commit `358a884` (`core: add pure Rust QR and least-squares foundation`) dipush. PR #5 dibuka sebagai draft; `gh pr checks 5 --watch --interval 5` menghasilkan `guard pass` (6 detik). Ini hanya guard repositori, bukan build/test Rust.

## Langkah kerja berikutnya

1. Saat Rust/Cargo tersedia, jalankan `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, dan `cargo test --workspace` pada crate numerik; perbaiki semua temuan sebelum menyatakan crate terverifikasi.
2. Verifikasi target Android, akses registry, versi crate, lisensi transitif, dan kompilasi ARM64 sebelum menambahkan dependency atau memulai UniFFI.
3. Lanjutkan C1 dengan crate data/engine/FFI, kontrak JSON, katalog jujur, dataset, Job/cancel, dan uji API end-to-end; lalu lanjutkan C2–C7 tanpa menunggu respons agen lain.
4. Selesaikan keputusan lisensi melalui permintaan ke PLATFORM tanpa mengubah file di luar wilayah CORE.
5. Perbarui file ini dengan perintah dan keluaran nyata setiap unit kerja; jangan menandai tes/DoD lulus sebelum bukti tersedia.
