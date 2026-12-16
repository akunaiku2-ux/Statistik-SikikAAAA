# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- Commit CORE awal `e4e00f9`, `0df90ca`, `0c7cf7b`, `d782824` berada di riwayat branch aktif. PR #1 dan PR #5 sudah merged; PR PLATFORM #8 masih terbuka pada branch terpisah.
- PR #11 merged at `c4740f4` with then-head `7226a17`; subsequent session-branch commits add Rust format fixes and OLS coefficient standard errors. Exact-target run `49810878517` tested CORE SHA `c311aff1ecf404ed6b7f9954e5fd6c06d927a11b`; `core-integration`, `core-contract` and `core-oracle-ols` all passed (12/12 fixtures). Follow-up `49811542833` tested docs-only target `9f81f5a8d9258c8ff3cb9a2ce6ac7f98c4039b62`; all three CORE jobs passed again. PR #17 then merged at `3f8a80f`; current documentation corrections are post-merge and on the same session branch. Earlier Cargo-deny step passed on CORE SHA `1f0656943939f8035b407f12de14b3d6a81fbf1d` in run `49806301415`, but that workflow failed formatting and is not evidence for the later exact head. Run `49809813225` previously passed on source SHA `18e484c20df18ef857c344d8d88a4f596a987bff`. Run `49808532313` on `76a3108` had OLS partial because SE fields were absent; `49809686732` on `8927512` found one rustfmt layout after the SE change, fixed before passing runs. Run `49799433675` is PLATFORM tree Cargo-deny/rustfmt only. Current exact-head Cargo-deny and Android gates remain outstanding; Issue #14 is closed for the passing OLS SE comparison. CI request/evidence history remains in `docs/requests/from-core/20261216T123335Z-to-platform-rust-ci-for-core.md`.
- Lanjutkan C1: review statis seluruh jalur, tambah uji kontrak pada boundary, catat/atasi semua kekurangan yang dapat dikerjakan tanpa toolchain; jangan menyebut C1 selesai sampai seluruh entrypoint A.7.1, Cargo-deny pada CORE, UniFFI/Kotlin, Android `.so`, dan alignment 16 KB memiliki bukti nyata.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- Tombol batal job kini tersedia sejak operasi analisis/skrip dimulai, termasuk sebelum progress pertama; permintaan batal yang datang sebelum runner terpasang diteruskan ke runner yang tepat. Tes pembatalan segera dan 12 tes controller/fake lain lulus dengan stub Android. Native cancellation dan tampilan pada perangkat tetap memerlukan pengujian.
- Pembatalan juga ditandai secara sinkron saat runner sedang memanggil validasi engine; tes dengan latch memastikan job belum dimulai setelah batal sebelum validasi kembali. 19 tes controller/runner lulus dengan stub Android. Pengujian UI tombol sebelum progress ditambahkan tetapi belum dijalankan pada perangkat.
- Output tabel kini membedakan nilai non-skalar/tidak terwakili dari null, memperingatkan kolom/baris berbentuk tidak dikenal atau tidak persegi, dan menonaktifkan ekspor untuk bentuk yang tidak lengkap (juga divalidasi kembali di controller). Lima tes JVM bentuk/format lulus; tes Compose peringatan belum diuji perangkat.
- Hasil CI: run 49827767973 (`e06093a`) dan 49828148957 (`cd27e64`) lulus integrasi unit/lint/assemble, audit paket, dan release-flow debug-signed; instrumentasi masing-masing masih menunggu emulator pada pemeriksaan terakhir. Harness langsung terbaru lulus 79 tes JVM lintas modul, 19 tes controller/format dengan stub Android, dan 9 guard. Run 49829308835 menargetkan `8282bb5`; jangan menyamakan hasil SHA berbeda.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Menambah empat probe perilaku batas summary melalui job engine langsung: satu observasi, konstanta, seluruh missing, dan overflow; memeriksa bentuk hasil/null serta kode error tanpa hasil parsial. Tes validator lokal dan YAML/actionlint lulus; hasil terhadap engine asli di CI masih menunggu, bukan fixture R atau JNI.
- CI `49829838111` pada `754cc86` lulus empat probe batas summary nyata, pembanding R dan snapshot status. Ditambah empat probe OLS langsung (listwise deletion/warning, singular, observasi kurang dan semua missing); tes negatif lokal dan validasi workflow/actionlint lulus, hasil aktual engine untuk probe baru menunggu CI.
- CI oracle `49830201227` pada `7f2f26c` lulus pembanding R, empat kasus batas summary dan empat kasus batas OLS melalui job engine langsung, guard cakupan serta snapshot status; ini bukan cakupan JNI atau seluruh edge-case. Guard `49830200914`, Rust `49830201142`, kontrak `49830201088` dan Android `49830201051` juga lulus pada tree tersebut. Main maju ke `c33ec1f` (APP #25) dan digabung tanpa konflik; bukti Android pada head APP terdahulu tidak otomatis membuktikan SHA terakhir.
- Exact APP main `c33ec1fa339423b694a7f5edfcf77747134cbec8` lulus unit/lint/debug, audit ABI/ELF 16 KiB/zipalign/signature dan release-flow debug-signed pada dispatch `49831175068`; instrumen/emulator tidak dijalankan dan tidak ada klaim bridge atau rilis produksi. Hasil dibagikan pada issue #12.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
