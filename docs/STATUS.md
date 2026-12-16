# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

1. Saat sesi/toolchain memungkinkan, jalankan `rustc --version`, `cargo --version`, cek target Android dan akses registry; verifikasi versi crate, lisensi transitif, serta kompilasi ARM64 sebelum menambah dependensi.
2. Selesaikan keputusan lisensi melalui permintaan ke PLATFORM tanpa mengubah file di luar wilayah CORE.
3. Mulai C1 dengan source yang dapat dibangun dan tes yang benar-benar dijalankan; setelah itu lanjutkan urutan C2–C7 tanpa menunggu konfirmasi.
4. Perbarui file ini dengan perintah dan keluaran nyata setiap unit kerja; jangan menandai tes/DoD lulus sebelum bukti tersedia.

## APP

[Progres lengkap](progress/app.md)

- `gh issue list --state open --label for:app --limit 50` tidak menampilkan issue; direktori request sebelumnya belum ada.
- Audit sandbox: `java`, `gradle`, `sdkmanager`, `adb`, `emulator` tidak ditemukan; `ANDROID_HOME` dan `ANDROID_SDK_ROOT` kosong. Android SDK belum tersedia.
- Studi referensi baru parsial: halaman ArtCraft dan README/struktur beberapa repo diperiksa; Orion-Store dan Rhythm menyatakan GPL-3.0; jangan salin kode/aset. Pernyataan sebelumnya bahwa versi Material 3 Expressive telah terverifikasi terlalu kuat: baru dilihat di konfigurasi repo pihak ketiga, belum diverifikasi di Google Maven atau dokumentasi resmi.
Selesaikan studi A0 beserta referensi dan ADR; verifikasi artefak dari sumber resmi dan siapkan toolchain yang sesuai. Tambahkan Gradle wrapper/proyek Android, parser bertipe dan tes kontrak; lalu implementasikan UI sesuai prompt. Belum ada APK, UI, hasil statistik, tes Gradle, atau audit penyelesaian.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Setelah push `74c81b4`, GitHub Actions run `49788822659` gagal karena kesalahan sintaks YAML pada baris pemanggilan actionlint. Diperbaiki dengan block scalar dan ketiga workflow dibaca ulang menggunakan PyYAML; hasil CI perbaikan masih perlu diperiksa.
- GitHub Actions PR #6 pada commit `3fbce0e`: run guard `49788945912` sukses untuk job guard dan actionlint; run oracle `49788945931` sukses untuk pembuatan fixture, tes pembanding, validasi dan upload artefak. Ini tidak membuktikan kesesuaian mesin.
- Toleransi fixture deterministik dipersempit menjadi absolut `1e-10`, relatif `0` sesuai batas Charter. Generator diulang pada webR dan 36 fixture lulus validator.
- `scripts/status.sh --github-issues` menghasilkan status dari progres lokal dan issue terbuka; katalog/laporan mesin yang tidak diberikan dilaporkan tidak tersedia. `python3 -m unittest discover -s qa/guard -v`: 9 tes lulus termasuk dua tes status. Issue dibatasi ke 100 terbaru dan diberi label demikian di hasil.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 0 (maksimum 100 issue terbaru diperiksa)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 0 (maksimum 100 issue terbaru diperiksa)
