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

- Menambah uji bahwa hasil sukses job tetap tersedia dan identik pada poll berikutnya, disamping uji determinisme seed. Delapan belas tes kontrak lokal lulus; probe Rust yang diperluas belum dibuktikan di CI saat dicatat.
- Memperbarui panduan `qa/contract-tests` agar membedakan tes sintetis dari probe mesin nyata, 119 ID planned, cakupan pembatalan terbatas dan kegagalan script #16; tidak mengklaim JNI.
- Run CORE exact main `49821291082` pada probe `f48ce99` lulus fmt/Clippy/workspace, OLS dan kontrak termasuk 119 planned serta retensi hasil pada poll berikutnya. CI `49821305279` Rust/cargo-deny dan performa `49821305535` juga lulus pada tree itu; tes script #16 tetap gagal secara terpisah.
- Menambah pemeriksaan status bootstrap pada katalog engine nyata di CI performa: ketika `sem.pls.bootstrap` masih planned, ringkasan menyatakan benchmark 5.000× NOT RUN; bila berubah menjadi implemented, job gagal sampai workload nyata disiapkan. Sepuluh tes performa lokal lulus; ini belum benchmark bootstrap dan perubahan CI belum diverifikasi.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] Hasil run_script tidak sesuai bentuk Result pada job v1](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/16)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
