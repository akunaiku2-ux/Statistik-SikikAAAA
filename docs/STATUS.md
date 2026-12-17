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

- PR #47 merge `bd1aeeb`; release main `50026943347` lulus pembuatan kandidat nyata, rekonsiliasi arsip Cargo dan pengikatan laporan ke SHA256SUMS kandidat. Mode signing tidak dikonfirmasi; laporan bukan audit distribusi.
- PR #48 run `50027702204`: `NativeEngineGateway` dan binding Kotlin UniFFI ter-generate memanggil cdylib Rust host melalui JNA, memuat sample, menjalankan summary dan menerima error; XML tes dinyatakan lulus. Ini bukan JNI Android/perangkat. Request APP #12 ditanggapi: API daftar self-hosted runner menolak integrasi HTTP 403, runner KVM tepercaya/perangkat dan akses administrasi masih diperlukan.
- PR #48 merge `59e516a`; CI main `50028926406` lulus host bridge/JNA nyata. PR #49 merge `1a616ff` memperluas pembandingan 12 fixture summary R lewat gateway Kotlin host; main `50029670014` lulus. PR #50 merge `e4c9445`: PR run `50029874909` lulus masing-masing 12/12 summary dan OLS lewat Kotlin/JNA, pemeriksaan data impor serta koefisien/SE/fit OLS. Ini bukan JNI Android/perangkat, seluruh metode atau profil; runner KVM tetap blocker.
- Harness Rust terpisah `qa/oracle-harness` kini menjalankan `run_method`/`poll` facade terhadap fixture nyata dan menghasilkan JSON/Markdown; `50034379597` lulus 24 pass numerik (12 summary + 12 OLS), 96 planned diuji dengan request minimal dan benar-benar gagal `E_METHOD_NOT_IMPLEMENTED`. Lock harness SHA-256 `22a4ad3c6d61539e6781858dcc17f3e8f48b9a6a8fca5e68e89a216b9e6aa5e6`, 45 paket registry cocok dengan lock CORE; bukan JNI/perangkat atau cakupan seluruh profil. Penyiapan issue otomatis untuk selisih numerik hanya pada push main dibuat dan diuji unit; uji integrasi dengan mutasi fixture sementara masih menunggu hasil CI, dan belum membuat issue nyata.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
