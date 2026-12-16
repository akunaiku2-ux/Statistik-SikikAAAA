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

- `qa/contract-tests/check_catalog.py` memeriksa skema, 121 ID A.8 (singkatan dikembangkan), duplikasi, dan panic text pada katalog yang disediakan. `PYTHONPATH=/tmp/statforge-contract-deps python3 -m unittest discover -s qa/contract-tests -v`: 7 tes sintetis lulus; mesin belum tersedia, sehingga katalog nyata belum diuji. Varian di dalam tanda kurung A.8 belum dianggap ID terpisah.
- `scripts/check_cargo_licenses.py` memeriksa metadata SPDX dengan allowlist A.9 dan pengecualian crate proyek yang dibatasi nama dan path. `PYTHONPATH=/tmp/statforge-lic python3 -m unittest discover -s qa/licenses -v`: 4 tes lulus, termasuk LGPL/GPL, ekspresi gabungan dan metadata kosong. Pemeriksaan metadata tidak menggantikan cargo-deny, audit teks, Gradle/APK, advisori atau kewajiban GPL; metadata nyata belum tersedia untuk diaudit.
- Main bergerak ke `190bb7d`, sehingga Rust workspace `stat-linalg` sekarang ada. Dalam PR #8, CI `49790734500` mengaktifkan toolchain dan cache dan gagal pada `cargo fmt --all -- --check` (exit 1); sandbox tidak dapat mengunduh log runner karena host logs dibatasi. Issue lintas-agen [#9](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9) dibuat agar CORE memeriksa dan memperbaiki wilayahnya. CI tidak dilonggarkan; clippy, tes dan audit metadata dibuat berjalan independen setelah kegagalan fmt agar bukti lain tetap terkumpul, dengan kegagalan fmt tetap menggagalkan job.
- GitHub Actions `49790734266` berhasil menghasilkan dan memvalidasi 72 fixture pada R Linux; ini tetap bukan hasil mesin.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] rustfmt check fails for rust-core on main](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 0 (maksimum 100 issue terbaru diperiksa)
