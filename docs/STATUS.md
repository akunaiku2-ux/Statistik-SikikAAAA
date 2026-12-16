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

- CI Rust `49791046501` terhadap workspace nyata: `cargo fmt` gagal; `cargo clippy`, `cargo test --workspace`, dan pemeriksaan ekspresi lisensi metadata masing-masing sukses. Hasil ini tidak membuktikan APK, bridge atau kepatuhan lisensi distribusi; issue #9 masih terbuka.
- Menyiapkan crate QA independen yang memanggil `stat-linalg` dengan dataset Longley dan koefisien bersertifikat NIST. Sumber primer NIST tidak dapat diakses dari sandbox; salinan dari arsip statsmodels pada commit tetap, sumber dan SHA-256 dicatat, serta skrip unduh sumber primer disiapkan. Uji memakai batas relatif 1e-10 untuk NIST Longley berpresisi terbatas dan bukan pengganti toleransi absolut Charter Rust-vs-R. Compiler native tidak tersedia di sandbox; hasil tes Rust QA ini harus menunggu CI.
- CI `49791337993`: tes Rust independen `qa/nist-check` terhadap data dan koefisien Longley lulus; clippy, tes workspace dan audit metadata lulus. Job tetap gagal akibat `cargo fmt` pada kode CORE (issue #9). Ini bukti numerik untuk satu dataset `stat-linalg`, bukan hasil `run_method` atau keseluruhan oracle.
- Pembanding oracle sekarang menghasilkan ringkasan per metode dalam JSON/Markdown dan menolak status planned/implemented yang saling bertentangan; `python3 -m unittest discover -s qa/oracle-harness -v` menghasilkan 6 tes lulus.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] rustfmt check fails for rust-core on main](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 0 (maksimum 100 issue terbaru diperiksa)
