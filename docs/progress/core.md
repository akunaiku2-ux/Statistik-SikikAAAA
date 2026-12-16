# Progres CORE

**Diperbarui:** 2026-12-16 (UTC)
**Fase aktif:** C1 — lima crate, registry 121 ID, kalkulasi summary/OLS, facade JSON/job, dan jalur cancellation kooperatif; **belum selesai atau terverifikasi Rust**.
**Status keseluruhan:** belum selesai. Tidak ada klaim bahwa compiler, tes unit Rust, UniFFI, build Android, atau alignment `.so` lulus.

## Ruang kerja dan hasil saat ini

- Branch wajib sesi: `arena/d83567af-statistik-sikikaaaa`. Kode C1 ada pada commit `bbe6035`; pembaruan terakhir saat ini `ba640f5`. Branch berbasis `origin/main=190bb7d`, dipush, dan PR #11 terbuka pada head aktif.
- `git fetch --all --prune` menyelaraskan ref remote; `origin/main` `190bb7d`, yang memuat merge PR CORE #5. PR CORE #11 terbuka; run terbaru `49797955213` pada head `ba640f5` lulus `guard`, `ownership`, dan `actionlint`, tetapi tidak ada job Rust/format. Issue #9 tetap terbuka karena koreksi arm `VectorLengthMismatch` pada PR #11 belum diverifikasi dengan rustfmt. Issue #10 melaporkan metadata lisensi crate; seluruh lima manifest kini menyatakan SPDX `GPL-3.0-only` mengikuti teks LICENSE akar dan arahan PLATFORM. Percobaan `cargo deny check` berhenti exit 127 karena `cargo` tidak tersedia.
- `docs/progress/core-master-prompt.md` tetap salinan master prompt; SHA-256 sumber/lampiran dan file tersimpan: `48e9ce5685f4dc250273d828ecdfd9af36fdec7ec128d1de531f5b448ff1b42e`.
- `rust-core/Cargo.toml` kini menyatakan lima anggota wajib: `stat-linalg`, `stat-data`, `stat-engine`, `stat-lang`, `stat-ffi`; semua lima manifest dan jalur dependency lokal terparse oleh Python `tomllib`.
- `stat-data`: penyimpanan kolom bertipe (`f64`, `i64`, teks, bool, date/datetime), metadata measure/label, system-missing dan user-missing terpisah, validasi finite/tipe/baris/nama, metadata dataset, lookup kolom, dan row window selektif.
- `stat-engine`: deskriptif numerik (mean online, SD sampel, SE mean, kuantil Hyndman–Fan tipe 7) dan OLS neutral via Householder QR; OLS menangani complete cases, intercept opsional, R² terpusat/tidak terpusat dan tabel koefisien/kecocokan. API cancellable memeriksa flag tiap paling banyak 1.024 langkah pada scan, akumulasi, pengurutan kuantil (bottom-up merge sort), QR, proyeksi, diagnostik, dan prediksi. Inferensi koefisien/SE/p-value serta opsi profil belum tersedia; deskripsi katalog menyebut batasan tersebut.
- `stat-engine/src/registry.rs` memetakan **121 ID kanonis** dari A.8. Hanya `general.descriptives.summary` dan `general.reg.ols` berstatus `implemented`; 119 lainnya `planned`, tanpa klaim dukungan profil. Daftar lokal dibandingkan secara urut dengan teks A.8 memakai skrip Python dan cocok 121/121.
- `stat-lang`: parser aman subset `summarize`/`regress` Stata, `DESCRIPTIVES`/`REGRESSION METHOD=ENTER` SPSS, serta `equation.ls`/`show … .stats` EViews. Pilihan yang belum didukung (contoh: opsi detail/qualifier Stata, klausa statistik SPSS, metode regresi selain ENTER, atau target `show` tambahan) ditolak secara eksplisit; source tidak dievaluasi sebagai kode.
- `stat-ffi`: parser/serializer JSON standar-library, output engine/catalog/dataset/window/result/error, session in-memory, validasi peran/tipe dasar, ekspor tabel CSV/HTML/LaTeX, Job thread-safe dengan polling, pembatalan diteruskan ke engine dan panic catch di worker. Engine cancellation dipetakan ke `E_CANCELLED`; entry point API yang belum tersedia (codec file, mutasi/history, sampel, impor model/proyek) mengembalikan galat eksplisit.
- **Batas penting:** facade tersebut belum memakai UniFFI, belum menghasilkan binding Kotlin, belum menjadi `cdylib` Android, dan belum menyelesaikan seluruh entry point A.7.1. `stat-ffi/Cargo.toml` sengaja belum menebak versi crate UniFFI.
- `rust-core/stat-linalg` menyediakan Matrix/Householder thin QR/least-squares dan titik pemeriksaan cancellation; semua masih menunggu Cargo. Inventaris tes tertulis: `stat-data` 5, `stat-engine` 14 + registry 3, `stat-linalg` 8, `stat-lang` 5, JSON pada `stat-ffi` 4, facade `stat-ffi` 10, dan smoke-test integrasi 1 (total 50). Tes facade kini juga mencakup pembatalan job summary nyata dengan target <=1 dtk. Semua tes Rust tetap **belum dikompilasi/dijalankan**.

## Bukti yang benar-benar dijalankan pada unit ini

- Tree-sitter Rust (`tree-sitter==0.25.2`, `tree-sitter-rust==0.24.2`) mem-parsing seluruh 8 file `*.rs` setelah perbaikan sumber: `syntax errors/missing nodes: 0`. Ini hanya parsing grammar, bukan type-check/kompilasi.
- Python `tomllib` mem-parsing lima manifest crate dan memverifikasi masing-masing `license = "GPL-3.0-only"`, nama crate, dan edition 2021; seluruh lima anggota memiliki `src/lib.rs` serta path dependency yang dirujuk tersedia.
- Python mirror algoritma bottom-up merge pass cocok dengan `sorted()` untuk panjang 0–2.048 (seed `20261216`). Ini mengecek logika contoh secara terpisah, bukan mengeksekusi implementasi Rust.
- Skrip Python membandingkan registry sumber dengan A.8: tepat 121 ID, urutannya cocok. Ini bukan eksekusi tes unit Rust.
- `grep` pada `rust-core`: tidak menemukan `unsafe`, `todo!()` atau `unimplemented!()`.
- `git diff --check`: exit 0.
- `python3 -m unittest discover -s qa/guard -p 'test_*.py' -v`: 9 tes guard/platform lulus. Ini bukan tes engine CORE.
- `gh pr checks 11 --watch` pada run `49797399096`: `guard`, `ownership`, dan `actionlint` lulus. Tidak ada Rust check pada run tersebut; status Guard GitHub bukan bukti compile/test engine.
- Awalnya `python3 -m unittest discover -s qa/contract-tests -p 'test_*.py' -v` gagal import karena `jsonschema` tidak ada. Setelah memasang wheel sementara `jsonschema==4.23.0` ke `/tmp/arena-jsonschema` (tanpa mengubah dependency repo), perintah yang sama lulus 4 tes schema kontrak. Schema yang diuji adalah file PLATFORM; belum ada output mesin Rust yang dibandingkan terhadap schema.
- Audit npm compiler tambahan: paket `rustc@1.74.0` membundel binary Mach-O macOS (teridentifikasi dari loader `/usr/lib/dyld`), bukan Linux; installer-nya mengunduh dari host Rust yang tidak diizinkan. Kandidat `@rusttonpm/rustc-linux-x64` memiliki repository `https://example.com/placeholder.git`, author kosong, dan tidak menyediakan provenance sumber upstream yang dapat diverifikasi; binary tidak dipasang/dijalankan karena tidak layak dijadikan toolchain tepercaya.
- Pemeriksaan `command -v` sebelumnya tidak menemukan `rustc`, `cargo`, `rustup`, `cargo-ndk`, `Rscript`; NDK dan cache Cargo tetap tidak tersedia.

## Gerbang Rust/Android yang belum dijalankan

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, dan `cargo deny check` dicoba dari `rust-core`; semuanya berhenti exit 127 karena `/bin/bash: cargo: command not found`. Karena itu, format/clippy/test Rust, pemeriksaan license dengan Cargo-deny, `proptest`, known-answer NIST/oracle, UniFFI binding generation, Android ARM64 build, dan `readelf` alignment 16 KB tetap belum terverifikasi. Parsing Tree-sitter, TOML/Python, Guard, dan schema CI bukan pengganti gerbang tersebut. Rust/registry/NDK tetap blocker aktif.

## Status fase

| Fase | Status | Catatan |
|---|---|---|
| C0 — Audit sandbox & keputusan | **Sebagian selesai** | Branch, prompt, guard, toolchain, registry, lisensi dan NDK diaudit. PLATFORM menjawab via request-file: jangan relisensi tanpa otorisasi; kewajiban distribusi APK tetap belum dibuktikan. |
| C1 — Walking Skeleton | **Berjalan; belum selesai / belum terverifikasi** | Lima crate, API facade dasar, dan titik pembatalan pada jalur numerik tersedia sebagai source. Ada tes sumber untuk cancellation <=1 dtk, tetapi belum dapat dikompilasi atau dijalankan. UniFFI, type-check/Rust tests, binding Kotlin, `.so` arm64 16 KB, dan sejumlah entry point data/file/model tetap belum tersedia. |
| C2 — Mesin data & I/O | Belum dimulai | CSV/TSV/Parquet/SAV/Zsav/DTA/SForge, mutasi/history, 4 sample tertanam, dan I/O belum ada. |
| C3 — Statistik umum/multivariat | Belum dimulai | Deskriptif summary dan estimasi OLS dasar adalah cakupan C1; metode lain masih planned. Riset sitasi/profil belum dilakukan. |
| C4 — Ekonometrika & kausal | Belum dimulai | Seluruh ID tetap planned. |
| C5 — PLS-SEM/PLSc/CB-SEM | Belum dimulai | Seluruh ID tetap planned. |
| C6 — Bahasa skrip & ekspor | Sebagian fondasi dipercepat untuk API C1 | Parser subset tiga bahasa dan ekspor tabel ada, tetapi script IR penuh/eksekusi interaktif dan ekspor produksi belum selesai. |
| C7 — Pengerasan & Completion Audit | Belum dimulai | Tidak ada fuzzing, benchmark, binary audit, atau tes Rust. Traceability tetap interim. |

## Publikasi Git dan urutan lanjut

- Commit CORE awal `e4e00f9`, `0df90ca`, `0c7cf7b`, `d782824` berada di riwayat branch aktif. PR #1 dan PR #5 sudah merged; PR PLATFORM #8 masih terbuka pada branch terpisah.
- Commit C1 `bbe6035` berisi lima crate, kontrak/tes, pembetulan format `VectorLengthMismatch` dan cancellation kooperatif. Commit `ba640f5` menambahkan request Rust CI dan pembaruan bukti; run `49797955213` lulus `guard`, `ownership`, `actionlint` saja. Kelima manifest kini menyatakan `GPL-3.0-only` untuk mencerminkan LICENSE akar tanpa relisensi; pemeriksaan `cargo deny` belum tersedia. Workflow Rust belum ada; request fallback PLATFORM ada di `docs/requests/from-core/20261216T123335Z-to-platform-rust-ci-for-core.md`. Jangan menyatakan CI sebagai pengganti Rust tests.
- Lanjutkan C1: review statis seluruh jalur, tambah uji kontrak pada boundary, catat/atasi semua kekurangan yang dapat dikerjakan tanpa toolchain; jangan menyebut C1 selesai sampai UniFFI, Rust gate, cancellation, dan Android alignment memiliki bukti nyata.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.
