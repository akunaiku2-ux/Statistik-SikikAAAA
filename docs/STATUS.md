# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- Commit CORE awal `e4e00f9`, `0df90ca`, `0c7cf7b`, `d782824` berada di riwayat branch aktif. PR #1 dan PR #5 sudah merged; PR PLATFORM #8 masih terbuka pada branch terpisah.
- PR #11 merged at `c4740f4` with then-head `7226a17`; subsequent session-branch commits add the remaining Rust format fixes and OLS coefficient standard errors. Latest exact-target source is `c311aff1ecf404ed6b7f9954e5fd6c06d927a11b`. Run `49810878517` tested that CORE SHA via workflow dispatch from PLATFORM head `fe0e679dac2e0ca8c64145fd5b9af8a7991b6374`; `core-integration`, `core-contract` and `core-oracle-ols` all passed. Run `49809813225` previously passed on source SHA `18e484c20df18ef857c344d8d88a4f596a987bff`. Run `49808532313` on `76a3108` had OLS partial because SE fields were absent; `49809686732` on `8927512` found one rustfmt layout after the SE change, fixed before the final passing run. Run `49799433675` is PLATFORM tree Cargo-deny/rustfmt only. Cargo-deny on CORE and Android gates are still outstanding; CI request/evidence history remains in `docs/requests/from-core/20261216T123335Z-to-platform-rust-ci-for-core.md`.
- Lanjutkan C1: review statis seluruh jalur, tambah uji kontrak pada boundary, catat/atasi semua kekurangan yang dapat dikerjakan tanpa toolchain; jangan menyebut C1 selesai sampai seluruh entrypoint A.7.1, Cargo-deny pada CORE, UniFFI/Kotlin, Android `.so`, dan alignment 16 KB memiliki bukti nyata.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- Form analisis menjaga field lanjutan yang tidak valid tetap terlihat ketika mode ahli dimatikan, termasuk seed, sehingga tombol Run yang nonaktif tidak menyembunyikan sumber kesalahan. Belum diuji melalui perangkat.
- Checkbox pemilihan variabel kini memiliki nama aksesibel berisi slot, label dan nama kolom aktual; switch mode ahli dan opsi boolean memiliki label aksesibel. Tes Compose memeriksa semantik checkbox; tes tersebut masih menunggu eksekusi perangkat, bukan klaim audit TalkBack.
- Penyalinan dokumen SAF ke cache tetap streaming tanpa batas ukuran dataset arbitrer, tetapi memeriksa ruang tersedia sebelum setiap blok dan menjaga cadangan 32 MiB. Jika cadangan tidak tersedia, impor dibatalkan dengan pesan bahasa lokal; file sementara parsial dibersihkan melalui `finally` yang sudah ada. Ini mitigasi best-effort, bukan jaminan terhadap perubahan ruang oleh proses lain atau kegagalan I/O perangkat.
- Harness JVM lulus 58 tes termasuk penyalinan, batas cadangan dan stream yang mengembalikan nol byte; tes Gradle/Android untuk SHA baru masih menunggu CI.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Setelah perubahan workflow, fork actionlint `actionlint.kjanat.dev 1.17.1` dari paket npm diperiksa lokal dan lulus. Ini berbeda dari actionlint upstream yang lulus pada CI sebelum perubahan; CI actionlint upstream untuk perubahan terbaru masih belum diverifikasi karena GitHub tidak terjangkau.
- Audit Gradle kini diuji pula untuk penghapusan laporan usang saat resolusi gagal, escaping anotasi dari POM tak tepercaya, serta urutan gate sebelum signing. Total enam tes audit dan tiga tes validasi workflow lulus; 74 tes lokal lintas 12 suite lulus. Actionlint fork lokal tetap lulus. Audit POM Gradle nyata dan upstream CI masih belum dibuktikan karena GitHub terputus; alternatif npm WASM actionlint yang dicoba mengalami runtime trap dan tidak dihitung sebagai validasi.
- GitHub pulih: commit lokal dipush, `origin/main` (`142b2739604221e5c085ba85c082d0bf16947760`) digabung tanpa konflik ke branch sesi. CORE sebelumnya lulus fmt/Clippy/workspace/contract dan 12/12 OLS untuk SHA `c311aff` di `49810878517`; hasil tersebut tidak otomatis membuktikan merge terbaru. Issue #14 untuk OLS SE telah ditutup; #9 masih tercatat terbuka.
- Emulator software `49811219767` timeout saat boot; kompilasi APK instrumentasi dan audit debug lulus tetapi tes perangkat belum berjalan. Issue #12 diperbarui. POM Gradle audit pertama `49816489886/job/153487271765` gagal pada resolusi; penyebab belum diketahui karena API GitHub mengembalikan HTTP 403 rate limit. Menambahkan ringkasan error dan log artefak agar run berikutnya diagnostik, tanpa melonggarkan gate.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

Daftar issue tidak diambil.
