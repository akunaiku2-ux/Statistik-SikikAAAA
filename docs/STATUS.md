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

- PR #6 di-merge ke main setelah GitHub Actions pada commit `a7f9c6f`: guard, actionlint dan generator oracle sukses. Ini menyelesaikan unit kerja, bukan seluruh DoD.
- `python3 scripts/check_bridge_readiness.py` melaporkan `ready: false`: antarmuka engine-api ada, tetapi manifest workspace/FFI, lock UniFFI, wrapper dan konfigurasi Gradle lengkap belum ada pada main yang diperiksa. `python3 -m unittest discover -s qa/bridge -v`: 2 tes lulus, termasuk versi UniFFI ambigu dan TOML tidak valid.
- Tidak membuat direktori `android-app/engine-bridge` placeholder, karena itu dapat memicu include modul yang tidak bisa dibangun oleh APP. Rencana dan batas pemeriksaan ada di `qa/bridge/README.md` dan `docs/release/README.md`. Rilis dan APK tetap belum ada.
- Memisahkan job ownership agar mengambil skrip dan peta dari commit base, bukan checkout head PR, dan mengambil ref PR untuk diff. Ini mengurangi risiko PR mengubah aturan evaluasi sendiri, tetapi belum merupakan batas keamanan penuh karena definisi workflow PR masih dapat diubah; ruleset/workflow wajib yang tepercaya tetap diperlukan. Perubahan job harus diuji pada Actions.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 0 (maksimum 100 issue terbaru diperiksa)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 0 (maksimum 100 issue terbaru diperiksa)
