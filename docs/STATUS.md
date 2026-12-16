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

- `git fetch --all` melihat main masih belum memiliki Cargo manifest/Gradle lengkap; PR CORE #5 berisi manifest Rust tetapi belum digabung. Workflow Rust sekarang mendeteksi manifest, dan hanya mengaktifkan setup/cache/build bila benar-benar ada; bila tidak, ringkasan CI menyatakan tidak ada tes Rust. Nama action dan input diverifikasi melalui GitHub API. Belum ada klaim build Rust lulus.
- Generator oracle diperluas menjadi 72 kasus deterministik untuk enam metode: OLS, t satu sampel, Welch, t berpasangan, Pearson dan ANOVA satu arah. `node /tmp/statforge-webr/run.mjs` menjalankan R WebAssembly 4.6.0; validator Python memeriksa 72 kasus termasuk rumus t, derajat kebebasan dan korelasi; seluruh 72 request lulus skema. Belum dibandingkan dengan mesin.
- `qa/contract-tests/check_catalog.py` memeriksa skema, 121 ID A.8 (singkatan dikembangkan), duplikasi, dan panic text pada katalog yang disediakan. `PYTHONPATH=/tmp/statforge-contract-deps python3 -m unittest discover -s qa/contract-tests -v`: 7 tes sintetis lulus; mesin belum tersedia, sehingga katalog nyata belum diuji. Varian di dalam tanda kurung A.8 belum dianggap ID terpisah.
- `scripts/check_cargo_licenses.py` memeriksa metadata SPDX dengan allowlist A.9 dan pengecualian crate proyek yang dibatasi nama dan path. `PYTHONPATH=/tmp/statforge-lic python3 -m unittest discover -s qa/licenses -v`: 4 tes lulus, termasuk LGPL/GPL, ekspresi gabungan dan metadata kosong. Pemeriksaan metadata tidak menggantikan cargo-deny, audit teks, Gradle/APK, advisori atau kewajiban GPL; metadata nyata belum tersedia untuk diaudit.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 0 (maksimum 100 issue terbaru diperiksa)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 0 (maksimum 100 issue terbaru diperiksa)
