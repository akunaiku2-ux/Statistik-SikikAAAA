# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- PR #27 merged pada `f000e09`; Guard/ownership/actionlint run `49832144917` succeeded. Older milestones: bridge baseline SHA `35a65971dcb0a08122dd50dcdc7f4c0e3b968206` lulus `49831871853`, CSV/TSV SHA `3ff4fc1cbdb834242cde7f6d2a3f3c3c8a984b9d` lulus `49836399563`, bounded-history/lockfile SHA `c97f98286dbe80bbda3f48ef5adbb3250b4868a3` lulus `49861867454`, dan sample/template tests lulus `49943588652`. Latest exact-target CORE validation, including the subsequent row-sort implementation, is run `49989028329` on SHA `b133c1b412d46e3d3d04957ac9f5dd543c141ee7`.
- PLATFORM PR #8 tetap OPEN. Rust run `49838993558` dan native run `49838993693` membuktikan dependency/native gates pada PLATFORM PR tree, bukan exact current CORE source. Lockfile handoff diverifikasi dan diadopsi di `rust-core/Cargo.lock`; exact-current cargo metadata/SPDX/cargo-deny, native ARM64/16 KB/Kotlin/APK, dan JNI/device masih terbuka. Android check `49838994841` gagal generik tanpa diagnosis. Issue #22 tetap OPEN; Issue #28 CORE sample/template implementation and tests passed on earlier host run `49945190719` and were rerun in the broader current workspace validation `49989028329`, but APP DTO integration is not claimed. Issue #29 ditutup.
- Lanjutkan pekerjaan CORE tanpa menunggu PLATFORM: pertahankan C1 terbuka dan teruskan acceptance secara urut. Empat sample A.7.7 kini tertanam; profile/export v1 shapes memiliki fixture/test; lockfile checked-in. Exact-target Cargo metadata/SPDX/cargo-deny, Kotlin/native ARM64 `.so` + ELF 16 KB, JNI/device evidence, Android check yang belum terdiagnosis, dan API A.7.1 lain yang masih kurang harus diselesaikan atau diblokir dengan bukti. Jangan klaim C1/C2/DoD penuh; jangan mengubah area APP/PLATFORM.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- Kompilasi Kotlin 2.5.0 langsung dengan serialisasi 1.13.0 dari sumber, stub Android dan runner asersi ringan: **18 tes** parser/nama/paging/controller/mutasi lulus (termasuk kode missing dan respons tidak cocok). Ini bukan JUnit/Gradle resmi atau tes perangkat. Tree-sitter mem-parsing file produksi dan UI test yang berubah; resource Inggris/Indonesia cocok. Compose cancellation test ditambahkan, belum dijalankan. PR #41 dokumentasi digabung sebagai `fef2290`.
- Inspector kini juga dapat menambah satu label nilai dengan teks kode persis sebagaimana dimasukkan; peta label yang ada dipertahankan, kode duplikat dan input tidak valid/terlalu besar ditolak. Tidak menebak bagaimana engine menghubungkan kode dengan nilai. Konfirmasi menyatakan dampak metadata/form/output; snapshot dan peta respons diverifikasi, edit/hapus label lama belum tersedia.
- Setelah penambahan label, kompilasi langsung Kotlin dengan runtime serialisasi aktual dan stub Android menjalankan **21 tes** controller/paging/parser dengan runner asersi ringan: seluruhnya lulus. Lima file Kotlin yang berubah ter-parse dan 164 resource APP serta 55 resource Data Studio cocok lintas bahasa. Compose, JNI dan Gradle lokal tetap belum terbukti; dispatch sebelumnya untuk PR #42 terhalang HTTP 403 rate limit API.
- Verifikasi tambahan pada kode `76ff3fb`: runtime serialisasi 1.13.0 dan JUnit 4.13.2 dikompilasi dari sumber resmi di direktori sementara; kompilasi Kotlin langsung dengan stub Android dan `org.junit.runner.JUnitCore` menjalankan **135 tes**, semuanya lulus. Ini termasuk controller, parser dan pengujian lintas modul yang dependensinya tersedia, bukan `testDebugUnitTest` Gradle, Compose/instrumentasi atau JNI. Percobaan awal membangun runtime serialisasi membutuhkan opt-in internal dan manifest versi; setelah diperbaiki, kompilasi dan perintah JUnit di atas berhasil. PR #42 masih menunggu Android CI; dispatch `76ff3fb` kembali ditolak HTTP 403 rate limit, dan PLATFORM diminta membantu melalui issue #12.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Siklus pemantauan berikutnya: main `562f69af2c70a6cde5c9c6d1d51a617808e9badf` memakai Rust/Cargo, Android Gradle/Kotlin, R dan Python; tidak ditemukan proyek Node atau Flutter. Oracle main `50052837405`, kontrak `50052837157`, Rust `50052837290` dan guard `50052837186` lulus. Laporan artefak tidak dapat diunduh di sandbox (host penyimpanan Actions tidak tersedia), jadi hitungan detail katalog/oracle tidak diada-adakan.
- CORE #58 exact `7e448da6499fc031470eed549219555780bc26b0`, dispatch `50053259584`: Rust fmt/clippy/tests, kontrak host (termasuk split), dan pembanding default R/NIST lulus; diagnostik polynomial opsional gagal, dilaporkan pada #59 dan #58. Belum bukti Android JNI. PR #66 sudah merged `562f69a` setelah pemeriksaan PR hijau; penggantian probe kontrol diverifikasi pada run kandidat `50051823222` dan `50052117093`. Pada main, split masih planned dan hanya nonmutasi yang diverifikasi, bukan lulus numerik.
- APP #43 exact `5404d2143c28f0fb15ee2c71f8d0deab3b7e17b1` pada dispatch `50053332463` lulus debug unit test/lint/build, audit APK debug, dan build/audit kandidat debug-signed; instrumentasi tidak dijalankan, bukan bukti JNI/device atau signing produksi. Dispatch awal dengan SHA pendek `50053307923` sengaja ditolak validator input dan bukan kegagalan APP.
- Hambatan aktif tetap: emulator/KVM dan JNI perangkat, akurasi polynomial NIST #59, kelengkapan atribusi/lisensi distribusi dan signing produksi. Tidak ada klaim Completion Audit atau DoD selesai.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 3 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] NIST polynomial OLS facade exceeds certified-value tolerance](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/59)
  - [\[APP→CORE\] Contract and capability for model/project interoperability](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/55)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
