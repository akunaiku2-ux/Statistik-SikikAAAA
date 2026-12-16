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

- CORE SHA `59952e5` CI `49803517109`: katalog nyata lulus; OLS tetap 12 partial; fmt dan clippy gagal. Clippy mencatat dua error `stat-data`, tiga `stat-lang`, satu `stat-linalg`; satu diagnostik yang terlihat `unnecessary_map_or`. Pemformatan clippy disingkat dan ringkasan memprioritaskan baris error agar lokasi tidak terpotong; belum ada bukti run sesudah perubahan ini.
- APP SHA `0265f1a` gagal menyelesaikan resolusi plugin Kotlin Android 2.5.0 di runner `49803522545`; SHA `4433107` sebelumnya lulus dengan versi plugin yang sama, sehingga penyebab belum dipastikan. Audit APK tidak berjalan karena build gagal; issue #12 diperbarui.
- APP SHA `289c0f96c591b5c7633d422e6e441cf8d6c9527a`: run `49803946884` lulus test/lint/debug dan mengunggah APK debug nyata. Job audit `153445262132` menjalankan pemeriksaan terpisah: ABI gagal karena APK berisi empat ABI, bukan hanya arm64; pemeriksaan ELF, ZIP alignment dan signature tidak mengeluarkan anotasi kegagalan. APK ini standalone debug, bukan release. Issue #12 meminta opsi build kandidat arm64 tanpa menghapus ABI debug.
- Pada CORE SHA `d26c13e`, run `49803941084` membuktikan katalog valid, OLS masih partial, fmt dan enam error clippy `unnecessary_map_or` (stat-data 263/446, stat-linalg 577, stat-lang 363/371/408); lokasi disampaikan ke #9. Hasil untuk SHA lain tidak disimpulkan otomatis.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 3 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] OLS oracle: standard error koefisien belum tersedia dalam output](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/14)
  - [\[CORE\] Cargo manifest lacks SPDX license metadata](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/10)
  - [\[CORE\] rustfmt check fails for rust-core on main](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
