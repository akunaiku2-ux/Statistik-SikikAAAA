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

- `git fetch --all`: main pada `190bb7d`; `rust-core/Cargo.toml` ada, Android Gradle lengkap dan `stat-ffi` belum ada. PR #8 masih terbuka; issue #9 untuk format CORE masih terbuka. Tidak mengubah wilayah CORE.
- Menambah `ci-android.yml` bersyarat: cache Gradle setup v5 diaktifkan hanya jika wrapper/settings benar-benar ada; tes/lint/debug menggunakan wrapper, release dipisahkan supaya tidak dibangun dua kali. `release.yml` disiapkan untuk kandidat arm64 debug-signed bila secret kosong atau release-signed jika semua secret ada; verifikasi ABI, ELF, ZIP alignment dan tanda tangan diwajibkan. Tanpa proyek nyata, tidak ada klaim build APK atau signing nyata.
- Menambahkan `deny.toml` dan langkah `cargo deny check`; pengecualian lisensi untuk nama crate proyek dipasangkan dengan pemeriksa metadata yang membatasi path dan menolak lisensi tidak permisif pada dependensi lain. Cargo-deny dan tindakan Android/release bersyarat masih menunggu hasil CI aktual; audit Gradle/APK dan kewajiban distribusi belum selesai.
- Guard ditambah validasi YAML dan invarian anti-run-ganda; `PYTHONPATH=/tmp/statforge-yaml python3 scripts/validate_workflows.py` membaca 7 workflow, dan dua tes validasi lulus lokal. Tes alur release memakai tool palsu: `python3 -m unittest discover -s qa/release -v` menghasilkan 5 tes lulus, bukan uji signing kriptografis. Alur menolak secret parsial dan tidak meneruskan secret ke Gradle.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] rustfmt check fails for rust-core on main](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 0 (maksimum 100 issue terbaru diperiksa)
