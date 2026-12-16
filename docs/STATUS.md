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

- Telaah sumber Orion `Theme.kt`, Rhythm loading/empty state, dan Jetcaster `Loading.kt` menambah keputusan reduced motion, teks state kosong dan pemisahan progress nyata/indeterminate dalam spesifikasi. Tidak ada kode/font/aset GPL disalin; belum merupakan pengujian reduced-motion APP.
- Telaah tambahan komponen status Orion, toast/widget ArtCraft dan navigation drawer Material Design Kit dicatat dengan batas lisensi, tanpa menyalin kode atau aset; temuan memperkuat spesifikasi state dan hierarki aksi, bukan bukti audit UI APP.
- Navigasi utama memakai ikon garis vektor yang digambar sendiri untuk grid, analisis, model dan laporan, menggantikan inisial huruf; label tujuan tetap menjadi semantik. Tidak ada aset pihak ketiga atau emoji. Build/perangkat dan audit visual kontras ikon untuk commit ini masih perlu verifikasi.
- Memperbaiki validasi otomatis yang terputus ketika pengguna membuka inspector/halaman selama debounce: validasi dilanjutkan hanya bila form masih sama; pesan operasi gagal dipertahankan. Empat tes controller validasi lulus pada JVM dengan stub Android, termasuk pembacaan sukses dan gagal; CI Android untuk commit ini diperlukan.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Menambahkan inventaris Markdown deterministik dari audit POM runtime yang lulus; masukan gagal/asing/duplikat ditolak, inventaris lama dihapus sebelum audit, dan artefak menegaskan tidak mengandung teks lisensi atau membuktikan isi APK/distribusi. Sebelas tes Gradle lokal lulus dengan simulasi alur; CI Gradle nyata pada SHA baru masih menunggu. `THIRD_PARTY_LICENSES` lengkap tetap belum tersedia.
- CI `49827009328` pada `6be9b68` lulus unit/lint/debug Android serta audit POM dan pembuatan inventaris pendahuluan dari dependensi Gradle nyata; hasil tidak membuktikan teks lisensi/isi APK. Seluruh 118 tes Python lokal, validasi workflow dan actionlint lokal lulus; guard/actionlint upstream `49827009397`, Rust `49827009399`, oracle `49827009513` dan kontrak `49827009896` lulus. Main `670f933` (APP #24, dokumentasi dan perubahan validasi workspace) digabung ke PLATFORM.
- Memperluas guard oracle menjadi laporan JSON dan Markdown per ID: implemented yang punya seluruh fixture lulus, gagal, dan planned dibedakan; planned berasal dari katalog dan bukan kelulusan numerik. Laporan diunggah bila langkah coverage tercapai; jika pembanding gagal lebih awal, job gagal dan laporan coverage bisa tidak terbentuk. Tes lokal dan actionlint lulus, CI untuk perubahan laporan menunggu.
- Alur CI pembanding kini tetap mencoba membandingkan deskriptif dan menulis laporan cakupan setelah kegagalan pembanding lain (kecuali run dibatalkan), supaya status `fail` tidak hilang; kegagalan membuat probe/katalog tetap dapat mencegah laporan. Validasi YAML/actionlint lokal lulus, hasil CI masih menunggu.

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
