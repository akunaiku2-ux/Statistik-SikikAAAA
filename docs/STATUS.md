# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- Commit CORE awal `e4e00f9`, `0df90ca`, `0c7cf7b`, `d782824` berada di riwayat branch aktif. PR #1 dan PR #5 sudah merged; PR PLATFORM #8 masih terbuka pada branch terpisah.
- Commit C1 `bbe6035` berisi lima crate dan cancellation kooperatif; `ba640f5` menambahkan request Rust CI; `0c6af4d` menambahkan SPDX `GPL-3.0-only` pada kelima manifest dan tes sumber pembatalan summary melalui Job FFI. Run `49799201886` lulus `guard`, `ownership`, `actionlint` saja; Cargo-deny dan Rust gates belum dijalankan. Workflow Rust belum ada; request fallback PLATFORM ada di `docs/requests/from-core/20261216T123335Z-to-platform-rust-ci-for-core.md`. Jangan menyatakan CI sebagai pengganti Rust tests.
- Lanjutkan C1: review statis seluruh jalur, tambah uji kontrak pada boundary, catat/atasi semua kekurangan yang dapat dikerjakan tanpa toolchain; jangan menyebut C1 selesai sampai UniFFI, Rust gate, cancellation, dan Android alignment memiliki bukti nyata.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- Run CI SHA `0265f1a` gagal saat resolusi plugin Kotlin, meskipun SHA `4433107` sebelumnya berhasil dengan versi sama. Penyebab gangguan resolusi belum terkonfirmasi; run berikutnya masih diperlukan. Hasil SHA `4433107` tidak berlaku otomatis untuk perubahan terbaru.
- Issue validasi kini menampilkan tingkat error/peringatan/informasi dan label `fix` yang dilokalkan sebagai saran teks. Aksi tidak dijalankan karena skema payload/perubahan dataset belum ditentukan; APP meminta CORE mendokumentasikan operasi `datasetApply` dan aksi fix di `docs/requests/from-app/20261216T131500Z-to-core-data-operation-fix-contract.md`. Tampilan belum diuji di perangkat.
- Konsol dapat membaca file skrip pilihan SAF sebagai UTF-8 (BOM opsional), dengan pembacaan pada IO dan batas 100.000 karakter; UTF-8 rusak/berkas terlalu besar ditolak dengan pesan manusiawi. Bahasa yang dipilih tetap terikat pada impor; payload file tidak otomatis dijalankan. Dua tes parser dokumen menambah total menjadi 46 tes JVM non-Android, selain 10 tes controller/fake dengan stub Android, semuanya lulus. SAF dan provider nyata belum diuji.
- CI pada SHA `289c0f9` melewati `testDebugUnitTest lintDebug assembleDebug` ([job 153443012461](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49803946884/job/153443012461)), tetapi audit APK kandidat gagal karena empat ABI dalam APK, bukan hanya arm64-v8a. APP kini membatasi ABI default ke arm64-v8a, dengan opsi x86_64 eksplisit untuk eksperimen UI emulator saja (ADR APP-0001). Pengaturan dan SHA baru harus diuji ulang; belum ada klaim audit APK atau release lulus.

## PLATFORM

[Progres lengkap](progress/platform.md)

- `origin/main` diperbarui ke `4d025ce` setelah PR APP #13 digabung; main kini memiliki proyek Gradle lengkap. Main digabung ke branch PLATFORM tanpa mengedit wilayah APP. APP terbaru memilih arm64 secara default dan x86_64 melalui opt-in; hasil uji build/ABI pada commit merge baru masih perlu dikonfirmasi, tidak menggunakan hasil SHA lama.
- Menambahkan job dispatch isolasi tanpa secret untuk menjalankan `scripts/release_apk.sh` aktual terhadap SHA APP, dengan output jelas debug-signed, bukan rilis produksi. Hanya mengunggah bila gerbang ABI, ELF, zipalign dan signature lulus; hasil aktual masih menunggu CI. Artefak semacam ini tidak membuktikan keberadaan bridge.
- Pada APP merge commit `4d025ceaea649b29131fbc2cf7c035a32f60f577`, run `49805315638` lulus `testDebugUnitTest`, `lintDebug`, `assembleDebug`; job audit APK lulus ABI arm64 saja, ELF 16 KiB, zipalign dan verifikasi tanda tangan. Job `app-release-flow` menjalankan skrip rilis nyata tanpa secret dan berhasil mengunggah APK debug-signed + checksum/catatan. Ini bukan APK produksi dan belum memuat bridge UniFFI; issue #12 telah diberi tautan bukti.
- CORE PR #11 digabung ke main `c4740f4`; main terbaru sudah digabung ke branch PLATFORM. Pada SHA CORE `7226a17` yang diuji sebelumnya, katalog valid dan fmt masih gagal; clippy/test tidak menunjukkan anotasi kegagalan dan OLS masih partial. CI gabungan dan cargo-deny pada main baru harus dijalankan ulang, bukan diasumsikan hijau.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 4 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] Hasil run_script tidak sesuai bentuk Result pada job v1](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/16)
  - [\[CORE\] OLS oracle: standard error koefisien belum tersedia dalam output](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/14)
  - [\[CORE\] Cargo manifest lacks SPDX license metadata](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/10)
  - [\[CORE\] rustfmt check fails for rust-core on main](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
