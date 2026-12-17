# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- PR #27 merged pada `f000e09`; Guard/ownership/actionlint run `49832144917` succeeded. Older milestones: bridge baseline SHA `35a65971dcb0a08122dd50dcdc7f4c0e3b968206` lulus `49831871853`, CSV/TSV SHA `3ff4fc1cbdb834242cde7f6d2a3f3c3c8a984b9d` lulus `49836399563`, bounded-history/lockfile SHA `c97f98286dbe80bbda3f48ef5adbb3250b4868a3` lulus `49861867454`, dan sample/template tests lulus `49943588652`. Earlier exact-target CORE validation, including the subsequent row-sort implementation, ran as `49989028329` on SHA `b133c1b412d46e3d3d04957ac9f5dd543c141ee7`.
- Bounded safe `compute` includes raw-order one-stored-row `lag(expr)` and first-difference `diff(expr)`. `lag` passed PR Rust/workspace run `50121476956` at code SHA `250f281d8309d1fe770f501e866bab50a7489127`; `diff` (current minus immediately previous stored-row value, first row/missing operands missing, without filter/Split Group compaction) passed exact-head Rust run [`50135541856`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50135541856) at code SHA `a1f33ef4606db08d25eb15ca91933fb8ca48ad7b` and companion `compile-test` [`50135541827`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50135541827). Rust formatting, Clippy, workspace tests, NIST, metadata/license, and the recorded PR checks passed; `native-engine` and report jobs were skipped, so JNI/device runtime is not established. PR #58 remains open.
- PLATFORM PR #8 tetap OPEN. Rust run `49838993558` dan native run `49838993693` membuktikan dependency/native gates pada PLATFORM PR tree, bukan exact current CORE source. Lockfile handoff diverifikasi dan diadopsi di `rust-core/Cargo.lock`. At tested PR code head `250f281d8309d1fe770f501e866bab50a7489127`, Rust metadata/license steps, Android build/audit, and native prerequisites passed in run `50121476956`; JNI/device runtime and distribution approval remain unproven. Older Android check `49838994841` failed generically without diagnosis. Issue #22 tetap OPEN; Issue #28 CORE sample/template implementation and tests passed on earlier host run `49945190719` and were rerun in the broader current workspace validation `49989028329`, but APP DTO integration is not claimed. Issue #29 ditutup.
- Lanjutkan pekerjaan CORE tanpa menunggu PLATFORM: pertahankan C1 terbuka dan teruskan acceptance secara urut. Empat sample A.7.7 kini tertanam; profile/export v1 shapes memiliki fixture/test; lockfile checked-in. At tested code head `a1f33ef4606db08d25eb15ca91933fb8ca48ad7b`, the `diff` Rust/workspace run `50135541856`, companion `compile-test` `50135541827`, and listed PR checks passed; `native-engine` and report jobs were skipped. Source-license review, JNI/device runtime, distribution approval, and remaining A.7.1 surfaces still need evidence or explicit blockers. Jangan klaim C1/C2/DoD penuh; jangan mengubah area APP/PLATFORM.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- Kompilasi Kotlin 2.5.0 langsung dengan serialisasi 1.13.0 dari sumber, stub Android dan runner asersi ringan: **18 tes** parser/nama/paging/controller/mutasi lulus (termasuk kode missing dan respons tidak cocok). Ini bukan JUnit/Gradle resmi atau tes perangkat. Tree-sitter mem-parsing file produksi dan UI test yang berubah; resource Inggris/Indonesia cocok. Compose cancellation test ditambahkan, belum dijalankan. PR #41 dokumentasi digabung sebagai `fef2290`.
- Inspector kini juga dapat menambah satu label nilai dengan teks kode persis sebagaimana dimasukkan; peta label yang ada dipertahankan, kode duplikat dan input tidak valid/terlalu besar ditolak. Tidak menebak bagaimana engine menghubungkan kode dengan nilai. Konfirmasi menyatakan dampak metadata/form/output; snapshot dan peta respons diverifikasi, edit/hapus label lama belum tersedia.
- Setelah penambahan label, kompilasi langsung Kotlin dengan runtime serialisasi aktual dan stub Android menjalankan **21 tes** controller/paging/parser dengan runner asersi ringan: seluruhnya lulus. Lima file Kotlin yang berubah ter-parse dan 164 resource APP serta 55 resource Data Studio cocok lintas bahasa. Compose, JNI dan Gradle lokal tetap belum terbukti; dispatch sebelumnya untuk PR #42 terhalang HTTP 403 rate limit API.
- Verifikasi tambahan pada kode `76ff3fb`: runtime serialisasi 1.13.0 dan JUnit 4.13.2 dikompilasi dari sumber resmi di direktori sementara; kompilasi Kotlin langsung dengan stub Android dan `org.junit.runner.JUnitCore` menjalankan **135 tes**, semuanya lulus. Ini termasuk controller, parser dan pengujian lintas modul yang dependensinya tersedia, bukan `testDebugUnitTest` Gradle, Compose/instrumentasi atau JNI. Percobaan awal membangun runtime serialisasi membutuhkan opt-in internal dan manifest versi; setelah diperbaiki, kompilasi dan perintah JUnit di atas berhasil. PR #42 masih menunggu Android CI; dispatch `76ff3fb` kembali ditolak HTTP 403 rate limit, dan PLATFORM diminta membantu melalui issue #12.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Memperkuat checker batch script dengan referensi independen terbatas (n/mean summary dan intercept/slope OLS) selain schema/provenance, serta tes mutasi nilai, duplikasi baris/kolom dan tabel hilang. 35 tes kontrak sintetis lulus lokal; hasil engine nyata menunggu CI.
- Hasil JNI APP `09032184b03f91b00a65ccea0f7df0749b95ed7f` yang sebelumnya terhalang batas API kemudian terverifikasi: `50118713017` lulus tepat satu smoke gateway/sample/summary pada emulator. Bukan seluruh metode/perangkat fisik/rilis.
- PR #84 merge `fc30b7b`: pemeriksaan numerik batch skrip lulus pada CI `50134014456` dan CORE `5a433a4` `50134006490`. CORE `09f98b27c81e262cce6cbc10452d6a331672950f` juga lulus Rust/contract/host oracle default+polynomial `50135152102`. Hasil kandidat terbatas dan bukan JNI.
- APP `c79857eae3004ca6a4217a08c1bb881357cd9d85` lulus JNI emulator `50135163507` namun UI `50135157594` gagal dengan 63 passed/2 failed XML records; detail #69/#43. Penyebab belum pasti; uji ulang exact SHA telah didispatch, hasil belum diketahui. Bukan bukti rilis.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 3 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] NIST polynomial OLS facade exceeds certified-value tolerance](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/59)
  - [\[APP→CORE\] Contract and capability for model/project interoperability](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/55)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[APP\] Emulator instrumentation reports WorkspaceUiTest failures](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/69)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
