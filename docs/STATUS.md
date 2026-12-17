# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- PR #27 merged pada `f000e09`; Guard/ownership/actionlint run `49832144917` succeeded. Bridge baseline SHA `35a65971dcb0a08122dd50dcdc7f4c0e3b968206` lulus `49831871853`, CSV/TSV SHA `3ff4fc1cbdb834242cde7f6d2a3f3c3c8a984b9d` lulus `49836399563`, dan bounded-history/lockfile SHA `c97f98286dbe80bbda3f48ef5adbb3250b4868a3` lulus `49861867454`. Sample catalog/loading/templates lulus pada `49943588652`; profile/export fixture tests dan full CORE host validation terbaru lulus exact-target run `49945190719` pada SHA `397f9bfb052d7c9ab7f4c247b74365e199d5f16c`.
- PLATFORM PR #8 tetap OPEN. Rust run `49838993558` dan native run `49838993693` membuktikan dependency/native gates pada PLATFORM PR tree, bukan exact current CORE source. Lockfile handoff diverifikasi dan diadopsi di `rust-core/Cargo.lock`; exact-current cargo metadata/SPDX/cargo-deny, native ARM64/16 KB/Kotlin/APK, dan JNI/device masih terbuka. Android check `49838994841` gagal generik tanpa diagnosis. Issue #22 tetap OPEN; Issue #28 CORE sample/template implementation dan tests lulus di host run `49945190719`, tetapi APP tidak mengubah DTO/consumption; request/PR reference tetap dilacak terpisah. Issue #29 ditutup.
- Lanjutkan pekerjaan CORE tanpa menunggu PLATFORM: pertahankan C1 terbuka dan teruskan acceptance secara urut. Empat sample A.7.7 kini tertanam; profile/export v1 shapes memiliki fixture/test; lockfile checked-in. Exact-target Cargo metadata/SPDX/cargo-deny, Kotlin/native ARM64 `.so` + ELF 16 KB, JNI/device evidence, Android check yang belum terdiagnosis, dan API A.7.1 lain yang masih kurang harus diselesaikan atau diblokir dengan bukti. Jangan klaim C1/C2/DoD penuh; jangan mengubah area APP/PLATFORM.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- Pengguna dapat membuka daftar sample kembali meskipun dataset sudah aktif; memilih sample lain meminta konfirmasi bahwa form analisis dan output saat ini dibersihkan. Sampel awal tetap satu ketukan; ini tidak mengklaim data CORE tertanam tersedia. Tes Compose alur konfirmasi ditambahkan, belum dijalankan di perangkat.
- Perbaikan penggantian dataset: daftar sample duplikat yang melewati konfirmasi dihapus (sekaligus menghindari key LazyColumn duplikat); impor saat dataset aktif meminta konfirmasi. Callback picker impor diikat pada ID/revisi dataset, dan menolak callback usang atau ketika operasi lain berjalan. Hasil `loadSampleDataset`/`datasetOpen` yang gagal atau tidak dapat dibaca kini menginvalidasi dataset lama secara konservatif; file impor privat yang mungkin masih dirujuk engine disimpan hingga sesi ditutup. Empat tes `DatasetWindowControllerTest` lulus di JVM dengan stub Android; harness tambahan memeriksa callback usang, respons impor rusak, dan pembersihan file setelah sesi ditutup. Kedua harness bukan pengujian SAF perangkat. Tes Compose konfirmasi impor ditambahkan dan menunggu emulator.
- CI run 49943958106 pada `f004816` lulus unit/lint/debug build, release-flow, audit APK dan perakitan APK instrumentasi; tahap emulator belum selesai pada pemeriksaan terakhir. PR #31 digabung sebagai `6117eda`. Perintah Gradle lokal dan tes perangkat tetap belum terbukti.
- Perbaikan lifecycle: `LinkageError` saat meminta pembatalan native kini ditangani tanpa melewatkan penutupan sesi dan pembersihan file sementara. Ini tidak menjamin native job kooperatif berhenti bila bridge rusak: close tetap menunggu operasi yang sedang memegang lock. Regresi stub yang mensimulasikan kegagalan cancel lalu menghentikan job lulus; total 15 tes controller/validasi terfokus lulus. Sebelumnya 113 tes langsung (modul non-Android serta controller dengan stub) lulus; percobaan kompilasi pertama dari seluruh tes menyertakan `WorkspaceControllerTest` tanpa dependensi `kotlinx-coroutines-test` dan gagal sebelum tes, lalu kelompok yang dependensinya tersedia dikompilasi dan dijalankan ulang. Ini bukan build Gradle atau bukti JNI.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Diagnostik E2E `49944305274` pada `becc535` lulus kompilasi APK native/test dan pemeriksaan engine x86_64 nonkosong; SHA-256 lock sementara `edf918e39fb9ac4752afd318001f887fbed2b6cc549d444b54db160132d3a6dd`. Gate KVM gagal sebelum emulator dijalankan, maka JNI/test dan sample tidak terbukti. PR compile `49944314657`, Android `49944314651`, native bridge `49944314625`, cross-agent `49944314553`, guard `49944314902`, Rust, kontrak, oracle, NIST, performa, dan validasi release lulus pada `becc535`. Main APP #31 (`6117eda`) telah digabung; CI perlu berjalan lagi terhadap tree gabungan.
- CORE PR #33 exact `912e0870f6f4ece90d003c4ddeb6bc6884b919ee` lulus pengujian independen host `49945983093` (fmt/Clippy/workspace, kontrak, planned, OLS dan summary plus batas). Setelah APP #31 digabung, bridge `49945412026` dan PR E2E compile `49945412142` pada `c578256` lulus; bukan eksekusi perangkat.
- Probe independen sample ditambahkan: katalog kosong dilaporkan NOT RUN, katalog berisi sample harus memuat survey, memvalidasi kolom numerik dan menghasilkan summary yang tidak kosong; bukan JNI. Masih perlu bukti kompilasi dan run pada CORE lama maupun calon sample.
- CORE #33 dan APP #32 bergabung pada main `60ec887`, digabung ke PLATFORM `952827e`. Lock CORE teradopsi, SHA-256 cocok handoff (`edf918e39fb9ac4752afd318001f887fbed2b6cc549d444b54db160132d3a6dd`). Probe host sample survey/summary pada exact CORE `912e087` memberi annotation `passed` (`49946404378`); bukan JNI. Dispatch E2E `49946547537` memakai lock yang di-check-in: APK native/test dan pemeriksaan engine x86_64 lulus, tetapi gate KVM gagal sebelum emulator atau tes perangkat. CORE #22 diinformasikan.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 2 (maksimum 100 issue terbaru diperiksa)
  - [\[APP→CORE\] Optional sample quick-template role mappings](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/28)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
