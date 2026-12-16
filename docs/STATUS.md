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

- Blok hasil bertipe baru tidak lagi disaring diam-diam: urutan blok asli dipertahankan, dan blok yang belum didukung mendapat kartu dengan penjelasan. Indeks ekspor tetap diverifikasi terhadap blok dan digest hasil saat ini. Tes Compose untuk blok asing ditambahkan; belum dijalankan di emulator.
- PR #15 dimerge ke main pada `142b273` dengan head `1d5d341`; perubahan APP sesudahnya diteruskan di PR #18 pada branch sesi yang sama. Run 49815506465 lulus unit/lint/debug, audit APK dan release-flow pada `1dea168`. Emulator software run 49811219767 gagal boot sebelum timeout; tidak ada tes perangkat lulus. Run terhadap merge-head `b77ef38` masih berlangsung saat dicatat.
- Pesan human-readable dari engine kini memiliki guard konservatif untuk payload yang tampak seperti JSON, stack frame Java, panic/backtrace, karakter kontrol dan pesan lebih dari 1.000 karakter. Ini mengurangi kebocoran detail teknis, bukan jaminan sanitasi semua teks sewenang-wenang. Tes JVM untuk fallback lulus; total harness 61 tes. Konten asli error tetap tidak ditampilkan langsung.
- Setelah PR #15 dimerge, PR #18 dibuka untuk perubahan berikutnya. Untuk `b77ef38`, job hosted unit/lint/debug dan release-flow terlihat lulus, APK tes instrumentasi telah dikompilasi dan emulator software masih berjalan pada run 49815762437 saat terakhir diperiksa; audit paket saat itu masih antre. Workflow 49816793533 untuk `ca7a800` dimulai, tetapi status akhir belum dapat diverifikasi: GitHub REST mengembalikan batas laju 403. Tes guard 9 lulus; empat tes `HumanErrorTest` lulus ulang setelah refaktor guard.

## PLATFORM

[Progres lengkap](progress/platform.md)

- CORE #21 masuk main `12789e5`, digabung ke PLATFORM. Exact CORE `1c60845` telah lulus `49822081462`; issue #9 ditutup, CI pada main baru masih harus dipantau.
- Exact main `12789e5` lulus fmt/Clippy/workspace, kontrak termasuk planned dan oracle OLS pada dispatch `49822891377`; Rust/cargo-deny PR tree lulus `49822911163`. Meminta prasyarat UniFFI/cdylib yang dapat diuji di issue #22 dan request lintas agen; bridge dan JNI belum dibuat atau dibuktikan.
- Memperketat pemeriksaan prasyarat bridge agar tidak menyatakan siap hanya karena UniFFI transitif ada di lockfile: `stat-ffi` harus menyatakan `cdylib` dan dependensi UniFFI langsung. Tiga tes unit lulus; ini masih sekadar pemeriksaan prasyarat, bukan validasi binding atau ABI. Checkout main belum menyediakan `rust-core/Cargo.lock`.
- Menambah 12 referensi base-R deskriptif (nilai seri, panjang beragam, missing, quartile type 7) dan pembanding independen seluruh 11 statistik output engine. Fixture webR dan validasi aritmetika Python lulus lokal; comparator memiliki tes negatif, dan job CI PR serta dispatch CORE dipasang. Regenerasi native R dan perbandingan mesin nyata pada SHA baru masih menunggu CI; bukan JNI atau bukti semua kasus.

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
