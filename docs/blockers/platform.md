# Hambatan PLATFORM

Diperbarui 2026-12-16.

- **Kualitas CORE:** `cargo fmt --all -- --check` gagal pada `rust-core/stat-linalg/src/lib.rs:62`; pekerjaan di jalur CORE tidak boleh diubah PLATFORM. Issue [#9](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9) memuat diagnostik dan langkah reproduksi. `cargo clippy`, `cargo test --workspace`, dan tiga tes NIST justru lulus di runner CI; kegagalan fmt tidak disembunyikan.
- **Metadata lisensi CORE (teratasi):** `cargo-deny` sebelumnya gagal karena `stat-linalg` tidak memiliki metadata; pada main `c4740f4` pemeriksaan metadata dan cargo-deny lulus (run `49806301415`), dan issue #10 ditutup. Ini bukan audit kewajiban distribusi APK.
- **Toolchain lokal:** R native, Cargo dan Android SDK tidak ditemukan di PATH sandbox. Alternatif yang telah dipakai: R WebAssembly lewat npm untuk oracle; GitHub Actions untuk R native, Cargo, actionlint dan `cargo-deny`; diagnostik diformat sebagai anotasi karena host unduhan log runner terhalang. Ini bukan klaim semua alternatif instalasi sudah habis.
- **Android/bridge:** APP dan facade CORE sudah masuk main (`c4740f4`); `stat-ffi` masih tanpa UniFFI/cdylib sehingga bridge belum tersedia. APK debug standalone pada commit APP `4d025ce` lulus build dan pemeriksaan ABI arm64, ELF, zipalign serta signature; fallback debug-signed `release_apk.sh` juga lulus pada Actions. Belum ada signing produksi, bridge, audit lisensi APK atau tes emulator. Saat komponen masuk, jalankan kembali workflow dan validasi integrasi.
- **Rilis/distribusi:** metadata SPDX dari Cargo belum cukup untuk audit teks lisensi, Gradle, dependensi APK atau kewajiban GPL; signing nyata dan `THIRD_PARTY_LICENSES` belum diverifikasi. Jangan perlakukan artefak kandidat sebagai rilis produksi.
