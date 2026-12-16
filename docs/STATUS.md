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

- Merancang probe performa Rust nyata 100.000 baris × 30 kolom, puncak RSS Linux dan pembatalan <=1 detik; comparator menolak input tidak valid dan mendeteksi regresi waktu/memori >25% hanya bila baseline tepercaya diberikan. Tiga tes comparator lulus lokal. CI belum dijalankan, baseline otomatis dan bootstrap 5.000× belum ada; tanpa baseline laporan tegas menyatakan perbandingan regresi tidak dijalankan.
- APP SHA `6a77de4` lulus unit/lint/debug arm64, audit APK dan alur debug-signed, namun `assembleDebugAndroidTest` gagal unresolved import `assertExists`. Agen APP menghapus import pada SHA `963e313`; run instrumen baru masih berjalan. Emulator tidak diklaim lulus.
- Probe performa nyata pada engine main `c4740f4`, run `49809849136/job/153463688139`: dataset deterministik 100.000 × 30, ringkasan 192,529 ms, peak RSS 100.488 KiB, respons cancel 5,117 ms dengan `E_CANCELLED` (runner GitHub, release mode, satu pengukuran). Tidak ada baseline tepercaya; CI menyatakan perbandingan regresi TIDAK DIJALANKAN. Belum ada bootstrap 5.000× dan angka tunggal bukan batas performa universal.
- APP SHA `6a77de4` dan `963e313` masing-masing lulus build unit/lint/debug arm64, audit paket dan alur debug-signed; kompilasi APK instrumentasi gagal pada import `assertExists`, kemudian `assertDoesNotExist`. Agen APP memperbaiki keduanya; instrumen untuk SHA `7654fd5` sedang berjalan, emulator belum dibuktikan.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 3 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] Hasil run_script tidak sesuai bentuk Result pada job v1](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/16)
  - [\[CORE\] OLS oracle: standard error koefisien belum tersedia dalam output](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/14)
  - [\[CORE\] rustfmt check fails for rust-core on main](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
