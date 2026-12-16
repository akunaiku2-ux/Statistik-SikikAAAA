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

- Sel Data Studio kini dapat diketuk untuk melihat nilai dan status missing dalam dialog yang mendukung pemilihan teks; angka baris dan nama kolom terlihat. Grid tetap hanya membuat jendela terbatas. Nilai di atas 4.096 karakter diberi pemberitahuan pemotongan eksplisit, bukan diam-diam dianggap lengkap; ekspor untuk nilai lengkap tetap tergantung dukungan engine. Tes Compose untuk dialog ditambahkan namun belum diuji perangkat.
- Setelah sample dimuat, Data Studio menawarkan metode yang benar-benar `implemented` dan memiliki profil dari `suitable_for` katalog, menurut urutan katalog; pemilihan membuka form tanpa menebak variabel atau statistik. Identitas sample dibersihkan saat impor/skrip dan tidak dibawa ke dataset ber-ID lain. Ini mengurangi satu navigasi, namun belum membuktikan target 3 ketukan. Tes urutan/filter lulus; tes Compose alur disesuaikan dan masih menunggu emulator. Total 75 tes JVM lulus; tes Unicode preview 2 lulus dalam kelompok ini.
- Harness controller dengan kontrak sebenarnya dan stub Android lulus: rekomendasi sample membuka form metode yang terdaftar tanpa otomatis memilih variabel. Run 49823744506 untuk `e5a7cf6` lulus job unit/lint/assemble, audit paket dan release-flow; instrumentasi menunggu emulator software. Run 49824140821 gagal resolve plugin Kotlin 2.5.0 pada job release-flow (diagnostik repository), sementara job lain perlu diperiksa. SHA setelahnya belum tervalidasi penuh di CI.
- Sel berisi JSON non-skalar (di luar bentuk nilai dataset yang didukung) kini diberi label tidak didukung, bukan disamarkan sebagai missing `—`; tes Compose bentuk tersebut ditambahkan tetapi belum dijalankan.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Memperketat pemeriksaan prasyarat bridge agar tidak menyatakan siap hanya karena UniFFI transitif ada di lockfile: `stat-ffi` harus menyatakan `cdylib` dan dependensi UniFFI langsung. Tiga tes unit lulus; ini masih sekadar pemeriksaan prasyarat, bukan validasi binding atau ABI. Checkout main belum menyediakan `rust-core/Cargo.lock`.
- Menambah 12 referensi base-R deskriptif (nilai seri, panjang beragam, missing, quartile type 7) dan pembanding independen seluruh 11 statistik output engine. Fixture webR dan validasi aritmetika Python lulus lokal; comparator memiliki tes negatif, dan job CI PR serta dispatch CORE dipasang. Regenerasi native R dan perbandingan mesin nyata pada SHA baru masih menunggu CI; bukan JNI atau bukti semua kasus.
- CI `49825683820` lulus regenerasi 120 fixture pada native R Linux dan perbandingan 12/12 kasus deskriptif pada engine nyata, termasuk missing/type-7. Ditambah guard cakupan agar setiap ID katalog `implemented` harus memiliki adaptor dan seluruh laporan fixture lulus; tes negatif lokal lulus, CI guard cakupan terbaru menunggu.
- Main `aafb62d` menggabungkan CORE #23 dan APP #20 ke branch PLATFORM. Rust CI `49825683675` lulus fmt/Clippy/tests/NIST dan cargo-deny, tetapi checker metadata menolak `core_detect` dengan deklarasi lama `MIT/Apache-2.0`; anotasi `49825971307` mengidentifikasi penyebab. Cargo Book mendokumentasikan format slash lama sebagai deprecated. Checker kini menerima format slash hanya bila **setiap** komponen tepat berada dalam allowlist, menolak campuran GPL, sintaks kompleks dan nilai tak dikenal; enam tes lisensi lokal lulus, CI sesudah perubahan menunggu. Ini bukan audit teks/isi APK.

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
