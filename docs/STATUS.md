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

- Menyiapkan workflow uji silang: checkout commit SHA sebagai checkout detached di runner sementara dengan `persist-credentials: false`, hanya izin baca saat menjalankan kode; uji APP dengan JDK 21, Gradle cache, unit/lint/debug, dan uji CORE fmt/clippy/test. Pada PR ini SHA tersebut dipin untuk satu siklus diagnostik; `workflow_dispatch` menerima target dan SHA 40 digit untuk penggunaan setelah workflow tersedia pada main. Job publikasi check terpisah dan tidak menjalankan kode kandidat; statusnya hanya merujuk SHA yang diuji.
- Validasi YAML lokal dan dua tes kebijakan workflow lulus. Hasil build nyata, publikasi check dan ketersediaan dependensi Android masih menunggu CI; belum ada klaim lulus.
- Uji silang CI `49798847259`: APP SHA `47fe430...` berhasil mengunduh Gradle 9.6.0 dan mengonfigurasi JDK/cache, tetapi perintah test/lint/debug keluar 1; anotasi awal hanya menampilkan banner, belum cukup menyimpulkan penyebab. CORE SHA `ba640f5...` gagal fmt di `stat-data/src/lib.rs:555`; clippy dan test juga dijalankan tanpa anotasi kegagalan. Hasil check diterbitkan pada kedua SHA, dan issue #12/#9 diperbarui. Head CORE bergerak sesudahnya; hasil lama tidak mewakili head baru.
- Workflow diperbarui untuk mencoba head CORE `0c6af4d...` dan memberikan `--stacktrace --info`, anotasi daemon dan artefak log APP; hasil baru masih harus diperiksa. Tidak ada perubahan pada branch atau file APP/CORE.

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
