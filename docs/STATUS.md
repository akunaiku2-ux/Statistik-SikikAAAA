# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

2. Verifikasi target Android, akses registry, versi crate, lisensi transitif, dan kompilasi ARM64 sebelum menambahkan dependency atau memulai UniFFI.
3. Lanjutkan C1 dengan crate data/engine/FFI, kontrak JSON, katalog jujur, dataset, Job/cancel, dan uji API end-to-end; lalu lanjutkan C2–C7 tanpa menunggu respons agen lain.
4. Selesaikan keputusan lisensi melalui permintaan ke PLATFORM tanpa mengubah file di luar wilayah CORE.
5. Perbarui file ini dengan perintah dan keluaran nyata setiap unit kerja; jangan menandai tes/DoD lulus sebelum bukti tersedia.

## APP

[Progres lengkap](progress/app.md)

- `gh issue list --state open --label for:app --limit 50` tidak menampilkan issue; direktori request sebelumnya belum ada.
- Audit sandbox: `java`, `gradle`, `sdkmanager`, `adb`, `emulator` tidak ditemukan; `ANDROID_HOME` dan `ANDROID_SDK_ROOT` kosong. Android SDK belum tersedia.
- Studi referensi baru parsial: halaman ArtCraft dan README/struktur beberapa repo diperiksa; Orion-Store dan Rhythm menyatakan GPL-3.0; jangan salin kode/aset. Pernyataan sebelumnya bahwa versi Material 3 Expressive telah terverifikasi terlalu kuat: baru dilihat di konfigurasi repo pihak ketiga, belum diverifikasi di Google Maven atau dokumentasi resmi.
Selesaikan studi A0 beserta referensi dan ADR; verifikasi artefak dari sumber resmi dan siapkan toolchain yang sesuai. Tambahkan Gradle wrapper/proyek Android, parser bertipe dan tes kontrak; lalu implementasikan UI sesuai prompt. Belum ada APK, UI, hasil statistik, tes Gradle, atau audit penyelesaian.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Guard ditambah validasi YAML dan invarian anti-run-ganda; `PYTHONPATH=/tmp/statforge-yaml python3 scripts/validate_workflows.py` membaca 7 workflow, dan dua tes validasi lulus lokal. Tes alur release memakai tool palsu: `python3 -m unittest discover -s qa/release -v` menghasilkan 5 tes lulus, bukan uji signing kriptografis. Alur menolak secret parsial dan tidak meneruskan secret ke Gradle.
- Run guard `49797413236` pada commit `2167cd6` lulus validasi tujuh YAML/invarian, tes kepemilikan, tes ELF/APK dan actionlint sebenarnya. Run `49797413521` lulus tes alur release memakai tool uji; job release nyata sengaja dilewati pada PR. Run Android bersyarat tidak membangun APK karena wrapper/settings belum ada, jadi status hijau bukan bukti build Android.
- Run Rust `49797413167`: cache Rust, clippy, tes workspace, tiga tes NIST, dan pemeriksa metadata berhasil; fmt dan `cargo deny check` gagal. Issue #9 memuat lokasi fmt; issue #10 memuat peringatan metadata lisensi dan kode cargo-deny 4 (pemeriksaan lisensi). PR #8 tetap terbuka dan tidak di-merge dalam keadaan merah.
- Perbandingan teks `docs/CHARTER.md` dengan Bagian A master prompt: identik. Tes integrasi guard rename diperluas untuk menolak pelanggaran pada ketiga prefix agen; `python3 -m unittest discover -s qa/guard -v` lulus 10 tes. Validasi ini berjalan pada repositori uji sementara, bukan PR uji GitHub dengan branch baru (dilarang aturan sesi).

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 2 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] Cargo manifest lacks SPDX license metadata](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/10)
  - [\[CORE\] rustfmt check fails for rust-core on main](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 0 (maksimum 100 issue terbaru diperiksa)
