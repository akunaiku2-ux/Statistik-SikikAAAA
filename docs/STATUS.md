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

- Perbandingan teks `docs/CHARTER.md` dengan Bagian A master prompt: identik. Tes integrasi guard rename diperluas untuk menolak pelanggaran pada ketiga prefix agen; `python3 -m unittest discover -s qa/guard -v` lulus 10 tes. Validasi ini berjalan pada repositori uji sementara, bukan PR uji GitHub dengan branch baru (dilarang aturan sesi).
- Verifikasi terbaru `49797706769` pada commit `b04d1c8`: guard, YAML/invarian dan actionlint semuanya lulus pada GitHub Actions; tes ELF dan kontrol ownership juga lulus. `49797706952` lulus tes alur release dengan tool pengujian, sedangkan job release nyata dilewati pada PR. Status Android hijau berarti deteksi proyek selesai, bukan build: wrapper dan settings belum tersedia.
- Run Rust `49797706852`: clippy, tes workspace dan NIST lulus; format CORE dan `cargo deny check` gagal. Kode 4 cargo-deny menunjukkan pemeriksaan lisensi gagal, dan run sebelumnya menunjukkan metadata lisensi `stat-linalg` hilang; issue #9/#10 sudah dibuat tanpa mengubah wilayah CORE. PR #8 tetap merah dan belum di-merge.
- Audit fase: P0 audit dasar tersedia; P1 belum tuntas karena PR belum hijau/merged dan build Android/cache Gradle serta APK release nyata belum dapat diuji; P2 guard dan tes lokal/CI lulus, tetapi uji PR pelanggaran pada branch prefix khusus tidak dilakukan karena aturan sesi melarang membuat atau berpindah branch lain. Tidak mengklaim ketiga fase selesai penuh.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 2 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] Cargo manifest lacks SPDX license metadata](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/10)
  - [\[CORE\] rustfmt check fails for rust-core on main](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
