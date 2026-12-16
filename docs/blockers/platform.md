# Hambatan PLATFORM

Diperbarui 2026-12-16.

- **Kualitas CORE:** `cargo fmt --all -- --check` gagal pada `rust-core/stat-linalg/src/lib.rs:62`; pekerjaan di jalur CORE tidak boleh diubah PLATFORM. Issue [#9](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9) memuat diagnostik dan langkah reproduksi. `cargo clippy`, `cargo test --workspace`, dan tiga tes NIST justru lulus di runner CI; kegagalan fmt tidak disembunyikan.
- **Metadata lisensi CORE:** `cargo deny check` berakhir dengan kode 4 (pemeriksaan lisensi), dengan peringatan manifest `stat-linalg` tidak menyatakan lisensi. Issue [#10](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/10) meminta CORE meninjau metadata yang sah. Tidak mengasumsikan relisensi atau melonggarkan kebijakan.
- **Toolchain lokal:** R native, Cargo dan Android SDK tidak ditemukan di PATH sandbox. Alternatif yang telah dipakai: R WebAssembly lewat npm untuk oracle; GitHub Actions untuk R native, Cargo, actionlint dan `cargo-deny`; diagnostik diformat sebagai anotasi karena host unduhan log runner terhalang. Ini bukan klaim semua alternatif instalasi sudah habis.
- **Android/bridge:** belum ada wrapper Gradle, settings dan root Gradle lengkap atau `rust-core/stat-ffi` pada main yang diaudit. CI Android dan rilis mendeteksi kondisi ini dan melewati build; tidak ada APK nyata/signing/tes emulator yang bisa diklaim. Saat komponen masuk, jalankan kembali workflow dan validasi integrasi.
- **Rilis/distribusi:** metadata SPDX dari Cargo belum cukup untuk audit teks lisensi, Gradle, dependensi APK atau kewajiban GPL; signing nyata dan `THIRD_PARTY_LICENSES` belum diverifikasi. Jangan perlakukan artefak kandidat sebagai rilis produksi.
