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

- Oracle diperluas ke 108 kasus/9 metode (menambah Spearman dan Kendall tau-b dengan ties, serta Shapiro–Wilk). Generator dijalankan di webR 4.6.0; validator independen dan seluruh skema request lulus. Snapshot 108 fixture disimpan di `tools/oracle_r/fixtures`; CI juga membandingkan nilai yang digenerasi ulang terhadap snapshot, bukan terhadap mesin.
- CI oracle `49791937164` menghasilkan 108 fixture di R Linux, memvalidasi snapshot webR dan menemukan nilai referensi cocok dalam batas absolut 1e-10. Tidak ada keluaran mesin pada perbandingan ini. Peringatan Node 20 dari upload-artifact v4 ditangani dengan menaikkan ke `actions/upload-artifact@v6`, tag dan runtime Node 24 diverifikasi melalui GitHub API; hasil CI ulang belum diketahui.
- Pemeriksa ELF diperketat untuk memeriksa kongruensi `p_offset` dan `p_vaddr` modulo 16 KB, selain alignment segmen. `python3 -m unittest discover -s qa/elf -v`: 3 tes lulus, termasuk ELF yang sengaja dibuat tidak kongruen. Ini tetap tidak menguji ZIP alignment APK.
- CI `49792143755` kembali memvalidasi oracle Linux dan upload artifact v6; CI `49792143769` kembali lulus clippy, tes workspace, tiga NIST dan audit metadata, tetapi gagal format CORE. Agar temuan lintas-agen dapat didiagnosis meski sandbox tidak dapat mengunduh log, CI sekarang menerbitkan hingga 30 baris output rustfmt sebagai anotasi error dan tetap mengembalikan exit code gagal.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] rustfmt check fails for rust-core on main](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 0 (maksimum 100 issue terbaru diperiksa)
