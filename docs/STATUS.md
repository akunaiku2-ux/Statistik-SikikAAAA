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

- Guard `49811241151` lulus validasi YAML/invarian dan actionlint asli setelah perubahan emulator. Performance `49811241262` lulus, pelapor issue dilewati karena tidak ada regresi.
- Menambahkan audit fail-closed deklarasi POM untuk graf Gradle `releaseRuntimeClasspath` transitif, penolakan POM hilang/tidak dikenal/opaque/GPL, laporan inventaris dan gate sebelum build kandidat di `release.yml`; lima tes unit/integrasi shell menggunakan Gradle palsu lulus, pemeriksaan YAML lokal lulus. Pemeriksaan ini belum pernah dijalankan pada Gradle nyata karena JDK/Gradle lokal tidak tersedia dan koneksi GitHub gagal; jangan mengklaim CI hijau. Ini bukan audit isi APK/teks lisensi atau `THIRD_PARTY_LICENSES` untuk distribusi.
- Setelah perubahan workflow, fork actionlint `actionlint.kjanat.dev 1.17.1` dari paket npm diperiksa lokal dan lulus. Ini berbeda dari actionlint upstream yang lulus pada CI sebelum perubahan; CI actionlint upstream untuk perubahan terbaru masih belum diverifikasi karena GitHub tidak terjangkau.
- Audit Gradle kini diuji pula untuk penghapusan laporan usang saat resolusi gagal, escaping anotasi dari POM tak tepercaya, serta urutan gate sebelum signing. Total enam tes audit dan tiga tes validasi workflow lulus; 74 tes lokal lintas 12 suite lulus. Actionlint fork lokal tetap lulus. Audit POM Gradle nyata dan upstream CI masih belum dibuktikan karena GitHub terputus; alternatif npm WASM actionlint yang dicoba mengalami runtime trap dan tidak dihitung sebagai validasi.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

Daftar issue tidak diambil.
